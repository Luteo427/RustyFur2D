# Записи 1167001–1168000

[По модулям](README.md) · [Предыдущий том](symbols-1167.md) · [Следующий том](symbols-1169.md)

<a id="sym-1167001"></a>

## SRichTextTest::SetWrapWidth

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2583 · function

```
void SRichTextTest::SetWrapWidth(float Value)
```

Выполняет присваивание WrapWidth из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2583–2586

```
2585 Записывает в WrapWidth значение Value
```

<a id="sym-1167002"></a>

## SRichTextTest::ShouldWrapRichText

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2588 · function

```
ECheckBoxState SRichTextTest::ShouldWrapRichText() const
```

Выбирает возвращаемое выражение по условию bShouldWrap. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2588–2591

```
2590 Возвращает bShouldWrap ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1167003"></a>

## SRichTextTest::ShouldWrapRichTextChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2593 · function

```
void SRichTextTest::ShouldWrapRichTextChanged(ECheckBoxState CheckState)
```

AST · строки 2593–2596

```
2595 Записывает в bShouldWrap значение CheckState == ECheckBoxState::Checked ? true : false
```

<a id="sym-1167004"></a>

## SRichTextTest::GetRichTextWrapWidthValue

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2598 · function

```
float SRichTextTest::GetRichTextWrapWidthValue() const
```

AST · строки 2598–2606

```
2600 Если ( bShouldWrap )
2602   Возвращает WrapWidth
2605 Возвращает 0
```

<a id="sym-1167005"></a>

## SRichTextTest::GetLineHeight

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2608 · function

```
float SRichTextTest::GetLineHeight() const
```

AST · строки 2608–2611

```
2610 Возвращает LineHeight
```

<a id="sym-1167006"></a>

## SRichTextTest::SetLineHeight

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2613 · function

```
void SRichTextTest::SetLineHeight(float NewValue)
```

Выполняет присваивание LineHeight из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2613–2616

```
2615 Записывает в LineHeight значение NewValue
```

<a id="sym-1167007"></a>

## STextEditTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2638 · function

```
STextEditTest::SLATE_BEGIN_ARGS(STextEditTest)
```

AST · строки 2638–2638

```
2638 Пустое тело функции.
```

<a id="sym-1167008"></a>

## STextEditTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2639 · function

```
STextEditTest::SLATE_END_ARGS()
```

Границы Ctags · строки 2639–2778

```
2648 Записывает в bIsPassword значение true
2650 Записывает в InlineEditableText значение LOCTEXT( "TestingInlineEditableTextBlock", "Testing inline editable text block!" )
2652 Записывает в Animation значение FCurveSequence(0, 5)
2654 Вызывает Animation.Play(this->AsShared(), true)
2656 Операция — this->ChildSlot [ SNew( SScrollBox ) +SScrollBox::Slot() [ SNew( SVerticalBox ) + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .Padding(5) [ SAssignNew( EditableText, SEditableText ) .Text( LOCTEXT( "TestingTextControl", "Testing editable text control (no box)" ) ) .Font( FCoreStyle::GetDefaultFontStyle("Regular", 12) ) .HintText(LOCTEXT("TestingTextControlHint", "Hint Text")) ] + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .Padding(5) [ SNew( SEditableTextBox ) .Text( LOCTEXT( "TestingReadOnlyTextBox", "Read only editable text box (with tool tip!)" ) ) .Font( FCoreStyle::GetDefaultFontStyle("Regular", 20) ) .IsReadOnly( true ) .ToolTipText( LOCTEXT("TestingReadOnlyTextBox_Tooltip", "Testing tool tip for editable text!") ) .HintText(LOCTEXT("TestingReadOnlyTextBoxHint", "Hint Text") ) ] + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .Padding(5) [ SNew( SEditableTextBox ) .Text( LOCTEXT( "TestingLongText", "Here is an editable text box with a very long initial string.  Useful to test scrolling.  Remember, this editable text box has many features, such as cursor navigation, text selection with either the mouse or keyboard, and cut, copy and paste.  You can even undo and redo just how you'd expect to." ) ) .Font( FCoreStyle::GetDefaultFontStyle("Bold", 13) ) .HintText(LOCTEXT("TestingLongTextHint", "Hint Text")) ] + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .Padding(5) [ SNew( SEditableTextBox ) .Text( LOCTEXT( "TestingBigTextBigMargin", "Big text, big margin!" ) ) .Font( FCoreStyle::GetDefaultFontStyle("Bold", 40) ) .RevertTextOnEscape( true ) .BackgroundColor( this, &STextEditTest::GetLoopingColor ) .HintText(LOCTEXT("TestingBigTextMarginHint", "Hint Text")) ] + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .Padding(5) [ SAssignNew(InlineEditableTextBlock, SInlineEditableTextBlock) .Font( FCoreStyle::GetDefaultFontStyle("Regular", 12) ) .Text( InlineEditableText ) .OnTextCommitted( this, &STextEditTest::InlineEditableTextCommited ) .ToolTipText( LOCTEXT("TestingInlineEditableTextBlock_Tooltip", "Testing tool tip for inline editable text block!") ) ] + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding( 5 ) [ SAssignNew( SearchBox, SSearchBox ) //.Text( LOCTEXT("TestingSearchBox", "Testing search boxes tool tip") ) //.Font( FCoreStyle::GetDefaultFontStyle("Bold", 12) ) .ToolTipText( LOCTEXT("TestingSearchBox_Tooltip", "Testing search boxes") ) ] + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding( 5 ) [ SAssignNew( NumericInput, SEditableTextBox ) .Text( LOCTEXT( "NumericInput", "This should be a number" ) ) .OnTextChanged( this, &STextEditTest::OnNumericInputTextChanged ) .RevertTextOnEscape( true ) .HintText(LOCTEXT("NumericInputHint", "Enter a number")) ] + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding( 5 ) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() . HAlign(HAlign_Center) [ SNew(SButton) .Text( LOCTEXT("PopupTest", "PopUp Test") ) .OnClicked( this, &STextEditTest::LaunchPopUp_OnClicked ) ] ] +SVerticalBox::Slot().AutoHeight() .VAlign(VAlign_Bottom) .Padding(0,20,0,0) [ SAssignNew(ErrorText, SErrorText) ] + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding( 5 ) [ SNew( SEditableTextBox ) .Text( LOCTEXT( "CustomContextMenuInput", "This text box has a custom context menu" ) ) .RevertTextOnEscape( true ) .HintText(LOCTEXT("CustomContextMenuHint", "Custom context menu...")) .OnContextMenuOpening( this, &STextEditTest::OnCustomContextMenuOpening ) ] + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding( 5 ) [ SNew( SEditableTextBox ) .Text( LOCTEXT( "DisabledContextMenuInput", "This text box has no context menu" ) ) .RevertTextOnEscape( true ) .HintText(LOCTEXT("DisabledContextMenuHint", "No context menu...")) .OnContextMenuOpening(this, &STextEditTest::OnDisabledContextMenuOpening) ] + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding( 5 ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SEditableTextBox) .IsPassword(this, &STextEditTest::IsPassword) .RevertTextOnEscape(true) .MinDesiredWidth(400) .HintText(LOCTEXT("EditablePasswordHintText", "This text box can be a password")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4, 0)) [ SNew(SCheckBox) .IsChecked(this, &STextEditTest::GetPasswordCheckState) .OnCheckStateChanged(this, &STextEditTest::OnPasswordCheckStateChanged) [ SNew(STextBlock) .Text(LOCTEXT("PasswordCheckBoxText", "Password?")) ] ] ] ] ]
```

<a id="sym-1167009"></a>

## STextEditTest::FocusDefaultWidget

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2780 · function

```
void STextEditTest::FocusDefaultWidget()
```

AST · строки 2780–2786

```
2783 Объявляет — FWidgetPath WidgetToFocusPath;
2784 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked( EditableText.ToSharedRef(), WidgetToFocusPath )
2785 Вызывает FSlateApplication::Get().SetKeyboardFocus( WidgetToFocusPath, EFocusCause::SetDirectly )
```

<a id="sym-1167010"></a>

## STextEditTest::InlineEditableTextCommited

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2788 · function

```
void STextEditTest::InlineEditableTextCommited(const FText & NewText,ETextCommit::Type CommitType)
```

AST · строки 2788–2792

```
2790 Записывает в InlineEditableText значение NewText
2791 Вызывает InlineEditableTextBlock->SetText( InlineEditableText )
```

<a id="sym-1167011"></a>

## STextEditTest::OnNumericInputTextChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2794 · function

```
void STextEditTest::OnNumericInputTextChanged(const FText & NewText)
```

AST · строки 2794–2802

```
2796 Объявляет — const FText Error = (NewText.IsNumeric()) ? FText::GetEmpty() : FText::Format( LOCTEXT("NotANumberWarning", "'{0}' is not a number"), NewText );
2800 Вызывает ErrorText->SetError( Error )
2801 Вызывает NumericInput->SetError( Error )
```

<a id="sym-1167012"></a>

## STextEditTest::OnCustomContextMenuOpening

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2804 · function

```
TSharedPtr<SWidget> STextEditTest::OnCustomContextMenuOpening()
```

AST · строки 2804–2813

```
2806 Возвращает SNew(SBorder) .Padding(5.0f) .BorderImage(FCoreStyle::Get().GetBrush("BoxShadow")) [ SNew(STextBlock) .Text(LOCTEXT("CustomContextMenuContent", "This context menu content is just a text block")) ]
```

<a id="sym-1167013"></a>

## STextEditTest::OnDisabledContextMenuOpening

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2815 · function

```
TSharedPtr<SWidget> STextEditTest::OnDisabledContextMenuOpening()
```

AST · строки 2815–2818

```
2817 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1167014"></a>

## STextEditTest::IsPassword

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2820 · function

```
bool STextEditTest::IsPassword() const
```

AST · строки 2820–2823

```
2822 Возвращает bIsPassword
```

<a id="sym-1167015"></a>

## STextEditTest::GetPasswordCheckState

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2825 · function

```
ECheckBoxState STextEditTest::GetPasswordCheckState() const
```

Выбирает возвращаемое выражение по условию bIsPassword. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2825–2828

```
2827 Возвращает bIsPassword ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1167016"></a>

## STextEditTest::OnPasswordCheckStateChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2830 · function

```
void STextEditTest::OnPasswordCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 2830–2833

```
2832 Записывает в bIsPassword значение NewState == ECheckBoxState::Checked
```

<a id="sym-1167017"></a>

## STextEditTest::ClearSearchBox

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2835 · function

```
void STextEditTest::ClearSearchBox()
```

AST · строки 2835–2838

```
2837 Вызывает SearchBox->SetText( FText::GetEmpty() )
```

<a id="sym-1167018"></a>

## STextEditTest::GetLoopingColor

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2840 · function

```
FSlateColor STextEditTest::GetLoopingColor() const
```

AST · строки 2840–2843

```
2842 Возвращает FLinearColor( 360*Animation.GetLerp(), 0.8f, 1.0f).HSVToLinearRGB()
```

<a id="sym-1167019"></a>

## STextEditTest::LaunchPopUp_OnClicked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2845 · function

```
FReply STextEditTest::LaunchPopUp_OnClicked()
```

AST · строки 2845–2865

```
2847 Объявляет — FText DefaultText( LOCTEXT("EnterThreeChars", "Enter a three character string") );
2849 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SAssignNew( PopupInput, STextEntryPopup ) .Label( DefaultText ) .ClearKeyboardFocusOnCommit ( false ) .OnTextChanged( this, &STextEditTest::OnPopupTextChanged ) .OnTextCommitted( this, &STextEditTest::OnPopupTextCommitted ) .HintText( DefaultText );
2856 Записывает в PopupMenu значение FSlateApplication::Get().PushMenu( AsShared(), // Parent widget should be TestSyuite, not the menu thats open or it will be closed when the menu is dismissed FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), // summon location FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup ) )
2864 Возвращает FReply::Handled()
```

<a id="sym-1167020"></a>

## STextEditTest::OnPopupTextChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2867 · function

```
void STextEditTest::OnPopupTextChanged(const FText & NewText)
```

AST · строки 2867–2875

```
2869 Объявляет — const FText Error = ( NewText.ToString().Len() == 3 ) ? FText::GetEmpty() : FText::Format( LOCTEXT("ThreeCharsError", "'{0}' is not three characters"), NewText);
2873 Вызывает ErrorText->SetError( Error )
2874 Вызывает PopupInput->SetError( Error )
```

<a id="sym-1167021"></a>

## STextEditTest::OnPopupTextCommitted

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2877 · function

```
void STextEditTest::OnPopupTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 2877–2887

```
2879 Если ( (CommitInfo == ETextCommit::OnEnter) && (NewText.ToString().Len() == 3) )
2882   Если (PopupMenu.IsValid())
2884     Вызывает PopupMenu.Pin()->Dismiss()
```

<a id="sym-1167022"></a>

## FTextStyles::FFontFamily::FFontFamily

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2939 · function

```
FTextStyles::FFontFamily::FFontFamily(FText InDisplayName,FName InFamilyName,const TSharedRef<const FCompositeFont> & InCompositeFont)
```

AST · строки 2939–2944

```
2940 Инициализирует — : DisplayName(InDisplayName) , FamilyName(InFamilyName) , CompositeFont(InCompositeFont)
2943 Пустое тело функции.
```

<a id="sym-1167023"></a>

## FTextStyles::GetFontStyleString

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2957 · function

```
FString FTextStyles::GetFontStyleString(const EFontStyle::Flags InFontStyle)
```

AST · строки 2957–2976

```
2959 Объявляет — FString FontStyleString;
2960 Если (InFontStyle == EFontStyle::Regular)
2962   Записывает в FontStyleString значение TEXT("Regular")
2964 Иначе
2966   Если (InFontStyle & EFontStyle::Bold)
2968     Обновляет FontStyleString операцией += с TEXT("Bold")
2970   Если (InFontStyle & EFontStyle::Italic)
2972     Обновляет FontStyleString операцией += с TEXT("Italic")
2975 Возвращает FontStyleString
```

<a id="sym-1167024"></a>

## FTextStyles::CreateRunInfo

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2979 · function

```
FRunInfo FTextStyles::CreateRunInfo(const TSharedPtr<FFontFamily> & InFontFamily,const uint16 InFontSize,const EFontStyle::Flags InFontStyle,const FLinearColor & InFontColor)
```

AST · строки 2979–2987

```
2981 Объявляет — FRunInfo RunInfo(TEXT("TextStyle"));
2982 Вызывает RunInfo.MetaData.Add(TEXT("FontFamily"), InFontFamily->FamilyName.ToString())
2983 Вызывает RunInfo.MetaData.Add(TEXT("FontSize"), FString::FromInt(InFontSize))
2984 Вызывает RunInfo.MetaData.Add(TEXT("FontStyle"), GetFontStyleString(InFontStyle))
2985 Вызывает RunInfo.MetaData.Add(TEXT("FontColor"), InFontColor.ToString())
2986 Возвращает RunInfo
```

<a id="sym-1167025"></a>

## FTextStyles::ExplodeRunInfo

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2990 · function

```
void FTextStyles::ExplodeRunInfo(const FRunInfo & InRunInfo,TSharedPtr<FFontFamily> & OutFontFamily,uint16 & OutFontSize,EFontStyle::Flags & OutFontStyle,FLinearColor & OutFontColor) const
```

AST · строки 2990–3035

```
2992 Вызывает check(AvailableFontFamilies.Num())
2994 Объявляет — const FString* const FontFamilyString = InRunInfo.MetaData.Find(TEXT("FontFamily"));
2995 Если (FontFamilyString)
2997   Записывает в OutFontFamily значение FindFontFamily(FName(**FontFamilyString))
2999 Если (!OutFontFamily.IsValid())
3001   Записывает в OutFontFamily значение AvailableFontFamilies[0]
3004 Записывает в OutFontSize значение 11
3005 Объявляет — const FString* const FontSizeString = InRunInfo.MetaData.Find(TEXT("FontSize"));
3006 Если (FontSizeString)
3008   Записывает в OutFontSize значение static_cast<uint16>(FPlatformString::Atoi(**FontSizeString))
3011 Записывает в OutFontStyle значение EFontStyle::Regular
3012 Объявляет — const FString* const FontStyleString = InRunInfo.MetaData.Find(TEXT("FontStyle"));
3013 Если (FontStyleString)
3015   Если (*FontStyleString == TEXT("Bold"))
3017     Записывает в OutFontStyle значение EFontStyle::Bold
3019   Иначе
3019     Если (*FontStyleString == TEXT("Italic"))
3021       Записывает в OutFontStyle значение EFontStyle::Italic
3023     Иначе
3023       Если (*FontStyleString == TEXT("BoldItalic"))
3025         Записывает в OutFontStyle значение EFontStyle::Bold | EFontStyle::Italic
3029 Записывает в OutFontColor значение FLinearColor::Black
3030 Объявляет — const FString* const FontColorString = InRunInfo.MetaData.Find(TEXT("FontColor"));
3031 Если (FontColorString && !OutFontColor.InitFromString(*FontColorString))
3033   Записывает в OutFontColor значение FLinearColor::Black
```

<a id="sym-1167026"></a>

## FTextStyles::CreateTextBlockStyle

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3038 · function

```
FTextBlockStyle FTextStyles::CreateTextBlockStyle(const TSharedPtr<FFontFamily> & InFontFamily,const uint16 InFontSize,const EFontStyle::Flags InFontStyle,const FLinearColor & InFontColor)
```

AST · строки 3038–3049

```
3040 Объявляет — FSlateFontInfo FontInfo;
3041 Записывает в FontInfo.CompositeFont значение InFontFamily->CompositeFont
3042 Записывает в FontInfo.TypefaceFontName значение *GetFontStyleString(InFontStyle)
3043 Записывает в FontInfo.Size значение InFontSize
3045 Объявляет — FTextBlockStyle TextBlockStyle;
3046 Вызывает TextBlockStyle.SetFont(FontInfo)
3047 Вызывает TextBlockStyle.SetColorAndOpacity(InFontColor)
3048 Возвращает TextBlockStyle
```

<a id="sym-1167027"></a>

## FTextStyles::CreateTextBlockStyle

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3052 · function

```
FTextBlockStyle FTextStyles::CreateTextBlockStyle(const FRunInfo & InRunInfo) const
```

AST · строки 3052–3060

```
3054 Объявляет — TSharedPtr<FFontFamily> FontFamily;
3055 Объявляет — uint16 FontSize;
3056 Объявляет — EFontStyle::Flags FontStyle;
3057 Объявляет — FLinearColor FontColor;
3058 Вызывает ExplodeRunInfo(InRunInfo, FontFamily, FontSize, FontStyle, FontColor)
3059 Возвращает CreateTextBlockStyle(FontFamily, FontSize, FontStyle, FontColor)
```

<a id="sym-1167028"></a>

## FTextStyles::FindFontFamily

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3063 · function

```
TSharedPtr<FFontFamily> FTextStyles::FindFontFamily(const FName InFamilyName) const
```

AST · строки 3063–3070

```
3065 Объявляет — const TSharedPtr<FFontFamily>* const FoundFontFamily = AvailableFontFamilies.FindByPredicate([InFamilyName](TSharedPtr<FFontFamily>& Entry) -> bool { return Entry->FamilyName == InFamilyName; });
3069 Возвращает (FoundFontFamily) ? *FoundFontFamily : nullptr
```

<a id="sym-1167029"></a>

## FTextStyles::FindFontFamily::__anon24c998e10602

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3066 · function

```
bool FTextStyles::FindFontFamily::__anon24c998e10602(TSharedPtr<FFontFamily>& Entry)
```

Лямбда AST · строки 3066–3068

```
3065 Захват лямбды — [InFamilyName]
3067 Возвращает Entry->FamilyName == InFamilyName
```

<a id="sym-1167030"></a>

## FTextStyleDecoratorTest::Create

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3083 · function

```
TSharedRef<FTextStyleDecoratorTest> FTextStyleDecoratorTest::Create(FTextStyles * const InTextStyles)
```

AST · строки 3083–3086

```
3085 Возвращает MakeShareable(new FTextStyleDecoratorTest(InTextStyles))
```

<a id="sym-1167031"></a>

## FTextStyleDecoratorTest::~FTextStyleDecoratorTest

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3088 · function

```
FTextStyleDecoratorTest::~FTextStyleDecoratorTest()
```

AST · строки 3088–3090

```
3089 Пустое тело функции.
```

<a id="sym-1167032"></a>

## FTextStyleDecoratorTest::Supports

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3092 · function

```
bool FTextStyleDecoratorTest::Supports(const FTextRunParseResults & RunParseResult,const FString & Text) const
```

AST · строки 3092–3095

```
3094 Возвращает (RunParseResult.Name == TEXT("TextStyle"))
```

<a id="sym-1167033"></a>

## FTextStyleDecoratorTest::Create

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3097 · function

```
TSharedRef<ISlateRun> FTextStyleDecoratorTest::Create(const TSharedRef<FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

AST · строки 3097–3111

```
3099 Объявляет — FRunInfo RunInfo(RunParseResult.Name);
3100 Перебор — for(const TPair<FString, FTextRange>& Pair : RunParseResult.MetaData)
3102   Вызывает RunInfo.MetaData.Add(Pair.Key, OriginalText.Mid(Pair.Value.BeginIndex, Pair.Value.EndIndex - Pair.Value.BeginIndex))
3105 Объявляет — FTextRange ModelRange;
3106 Записывает в ModelRange.BeginIndex значение InOutModelText->Len()
3107 Обновляет *InOutModelText операцией += с OriginalText.Mid(RunParseResult.ContentRange.BeginIndex, RunParseResult.ContentRange.EndIndex - RunParseResult.ContentRange.BeginIndex)
3108 Записывает в ModelRange.EndIndex значение InOutModelText->Len()
3110 Возвращает FSlateTextRun::Create(RunInfo, InOutModelText, TextStyles->CreateTextBlockStyle(RunInfo), ModelRange)
```

<a id="sym-1167034"></a>

## FTextStyleDecoratorTest::FTextStyleDecoratorTest

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3115 · function

```
FTextStyleDecoratorTest::FTextStyleDecoratorTest(FTextStyles * const InTextStyles)
```

AST · строки 3115–3118

```
3116 Инициализирует — : TextStyles(InTextStyles)
3117 Пустое тело функции.
```

<a id="sym-1167035"></a>

## SRichTextEditTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3126 · function

```
SRichTextEditTest::SLATE_BEGIN_ARGS(SRichTextEditTest)
```

AST · строки 3126–3126

```
3126 Пустое тело функции.
```

<a id="sym-1167036"></a>

## SRichTextEditTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3127 · function

```
SRichTextEditTest::SLATE_END_ARGS()
```

Границы Ctags с фрагментами · строки 3127–3505

```
3137 Вызывает TextStyles.AvailableFontFamilies.Emplace(MakeShareable(new FTextStyles::FFontFamily( LOCTEXT("RobotoFontFamily", "Roboto"), TEXT("Roboto"), FCoreStyle::GetDefaultFont() )))
3144 Записывает в ActiveFontFamily значение TextStyles.AvailableFontFamilies[0]
3145 Записывает в FontSize значение 11
3146 Записывает в FontStyle значение FTextStyles::EFontStyle::Regular
3147 Записывает в FontColor значение FLinearColor::Black
3151 Записывает в RichEditableText значение FText::FromString( TEXT("<TextStyle FontFamily=\"Roboto\" FontSize=\"11\" FontStyle=\"Regular\" FontColor=\"(R=0.000000,G=0.000000,B=0.000000,A=1.000000)\">This is some regular text!</>") TEXT("\n") TEXT("<TextStyle FontFamily=\"Roboto\" FontSize=\"11\" FontStyle=\"Italic\" FontColor=\"(R=0.000000,G=0.000000,B=0.000000,A=1.000000)\">This is some italic text!</>") TEXT("\n") TEXT("<TextStyle FontFamily=\"Roboto\" FontSize=\"11\" FontStyle=\"Bold\" FontColor=\"(R=0.000000,G=0.000000,B=0.000000,A=1.000000)\">This is some bold text!</>") TEXT("\n") TEXT("<TextStyle FontFamily=\"Roboto\" FontSize=\"11\" FontStyle=\"BoldItalic\" FontColor=\"(R=0.000000,G=0.000000,B=0.000000,A=1.000000)\">This is some bold-italic text!</>") TEXT("\n") TEXT("<TextStyle FontFamily=\"Roboto\" FontSize=\"26\" FontStyle=\"BoldItalic\" FontColor=\"(R=1.000000,G=0.457315,B=0.164297,A=1.000000)\">This </><TextStyle FontFamily=\"Roboto\" FontSize=\"21\" FontStyle=\"Italic\" FontColor=\"(R=0.331120,G=0.348415,B=1.000000,A=1.000000)\">is </><TextStyle FontFamily=\"Roboto\" FontSize=\"21\" FontStyle=\"Bold\" FontColor=\"(R=1.000000,G=0.195252,B=0.137910,A=1.000000)\">some </><TextStyle FontFamily=\"Roboto\" FontSize=\"18\" FontStyle=\"BoldItalic\" FontColor=\"(R=1.000000,G=0.167594,B=0.566043,A=1.000000)\">crazy </><TextStyle FontFamily=\"Roboto\" FontSize=\"14\" FontStyle=\"Italic\" FontColor=\"(R=0.175489,G=0.695000,B=0.169137,A=1.000000)\">text!</>") TEXT("\n") TEXT("<TextStyle FontFamily=\"Roboto\" FontSize=\"11\" FontStyle=\"Regular\" FontColor=\"(R=0.000000,G=0.000000,B=0.000000,A=1.000000)\">This is a hyperlink: </><a id=\"browser\" href=\"https://www.unrealengine.com/\" style=\"RichText.Editor.Hyperlink\">Unreal Engine</><TextStyle FontFamily=\"Roboto\" FontSize=\"11\" FontStyle=\"Regular\" FontColor=\"(R=0.000000,G=0.000000,B=0.000000,A=1.000000)\"></>") )
3166 Объявляет — TSharedRef<FRichTextLayoutMarshaller> RichTextMarshaller = FRichTextLayoutMarshaller::Create( TArray<TSharedRef<ITextDecorator>>(), &FTestStyle::Get() );
3172 Записывает в OnHyperlinkClicked значение FSlateHyperlinkRun::FOnClick::CreateStatic(&RichTextHelper::OnBrowserLinkClicked, AsShared())
3173 Вызывает RichTextMarshaller->AppendInlineDecorator(FHyperlinkDecorator::Create(TEXT("browser"), OnHyperlinkClicked))
3174 Вызывает RichTextMarshaller->AppendInlineDecorator(FTextStyleDecoratorTest::Create(&TextStyles))
3177 Записывает в SyntaxHighlighterMarshaller значение FRichTextSyntaxHighlighterTextLayoutMarshaller::Create( FRichTextSyntaxHighlighterTextLayoutMarshaller::FSyntaxTextStyle() )
3181 Операция — this->ChildSlot [ SNew(SScrollBox) +SScrollBox::Slot() [ SNew(SBorder) .BorderImage(FTestStyle::Get().GetBrush("RichText.Background")) [ SNew(SVerticalBox) // Demo title +SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SBorder) .BorderImage(FTestStyle::Get().GetBrush("RichText.Tagline.Background")) .Padding(0) [ SNew(SRichTextBlock) .Text(LOCTEXT("RichTextEdit.Header01", "This WYSIWYG editor has been created to show the flexibility of Slate's <RichText.Tagline.TextHighlight>SMultiLineEditableText</>")) .TextStyle(FTestStyle::Get(), "RichText.Tagline.Text") .DecoratorStyleSet(&FTestStyle::Get()) .AutoWrapText(true) .Justification(ETextJustify::Center) .Margin(FMargin(20)) ] ] // Demo description +SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SRichTextBlock) .Text(LOCTEXT("RichTextEdit.HowItWorks", "<RichText.TextHighlight>SMultiLineEditableText</> utilizes the power of text marshallers to control how the source text is displayed, and the two editors below are demonstrating the <RichText.TextHighlight>FRichTextLayoutMarshaller</> and <RichText.TextHighlight>FRichTextSyntaxHighlighterTextLayoutMarshaller</> implementations.\n\nYou can use the toolbar to control the style of the text in the rich-text editor, or you can directly edit the source text (demonstrating live injection of style information) to update the rich-text view.")) .TextStyle(FTestStyle::Get(), "RichText.Text") .DecoratorStyleSet(&FTestStyle::Get()) .AutoWrapText(true) .Margin(FMargin(40, 20)) ] // Rich-text editor +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(25, 0)) [ SNew(SBorder) .Padding(5.0f) .BorderImage(FCoreStyle::Get().GetBrush("BoxShadow")) [ SNew(SBorder) .BorderImage(FTestStyle::Get().GetBrush("RichText.Interactive.Details.Background")) .Padding(FMargin(4)) [ // Rich-text editor toolbar SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) [ SNew(SBorder) .BorderImage(FTestStyle::Get().GetBrush("RichText.RoundedBackground")) .Padding(FMargin(4)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboBox<TSharedPtr<FTextStyles::FFontFamily>>) .ComboBoxStyle(FTestStyle::Get(), "RichText.Toolbar.ComboBox") .OptionsSource(&TextStyles.AvailableFontFamilies) .OnSelectionChanged(this, &SRichTextEditTest::OnActiveFontFamilyChanged) .OnGenerateWidget(this, &SRichTextEditTest::GenerateFontFamilyComboEntry) .InitiallySelectedItem(ActiveFontFamily) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 2.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &SRichTextEditTest::GetActiveFontFamilyName) ] ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(24) [ SNew(SNumericEntryBox<uint16>) .Value(this, &SRichTextEditTest::GetFontSize) .OnValueCommitted(this, &SRichTextEditTest::SetFontSize) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SCheckBox) .Style(FTestStyle::Get(), "RichText.Toolbar.ToggleButtonCheckbox") .IsChecked(this, &SRichTextEditTest::IsFontStyleBold) .OnCheckStateChanged(this, &SRichTextEditTest::OnFontStyleBoldChanged) [ SNew(SBox) .WidthOverride(24) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FTestStyle::Get(), "RichText.Toolbar.BoldText") .Text(LOCTEXT("BoldLabel", "B")) ] ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Style(FTestStyle::Get(), "RichText.Toolbar.ToggleButtonCheckbox") .IsChecked(this, &SRichTextEditTest::IsFontStyleItalic) .OnCheckStateChanged(this, &SRichTextEditTest::OnFontStyleItalicChanged) [ SNew(SBox) .WidthOverride(24) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FTestStyle::Get(), "RichText.Toolbar.ItalicText") .Text(LOCTEXT("ItalicLabel", "I")) ] ] ] +SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() [ SNew(SButton) .ButtonStyle(FTestStyle::Get(), "RichText.Toolbar.Button") .OnClicked(this, &SRichTextEditTest::OpenFontColorPicker) [ SNew(SOverlay) +SOverlay::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) [ SNew(STextBlock) .TextStyle(FTestStyle::Get(), "RichText.Toolbar.BoldText") .Text(LOCTEXT("ColorLabel", "A")) ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) [ SNew(SColorBlock) .Color(this, &SRichTextEditTest::GetFontColor) .Size(FVector2D(20.0f, 6.0f)) ] ] ] +SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() [ SAssignNew(HyperlinkComboButton, SComboButton) .ComboButtonStyle(FTestStyle::Get(), "RichText.Toolbar.ComboButton") .HasDownArrow(false) .OnComboBoxOpened(this, &SRichTextEditTest::HandleHyperlinkComboOpened) .ButtonContent() [ SNew(SBox) .WidthOverride(20) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FTestStyle::Get().GetBrush("RichText.Toolbar.HyperlinkImage")) ] ] .MenuContent() [ SNew(SGridPanel) .FillColumn(1, 1.0f) +SGridPanel::Slot(0, 0) .HAlign(HAlign_Right) .Padding(FMargin(2.0f)) [ SNew(STextBlock) .TextStyle(FTestStyle::Get(), "RichText.Toolbar.Text") .Text(LOCTEXT("HyperlinkNameLabel", "Name:")) ] +SGridPanel::Slot(1, 0) .Padding(FMargin(2.0f)) [ SNew(SBox) .WidthOverride(300) [ SAssignNew(HyperlinkNameTextBox, SEditableTextBox) ] ] +SGridPanel::Slot(0, 1) .HAlign(HAlign_Right) .Padding(FMargin(2.0f)) [ SNew(STextBlock) .TextStyle(FTestStyle::Get(), "RichText.Toolbar.Text") .Text(LOCTEXT("HyperlinkURLLabel", "URL:")) ] +SGridPanel::Slot(1, 1) .Padding(FMargin(2.0f)) [ SNew(SBox) .WidthOverride(300) [ SAssignNew(HyperlinkURLTextBox, SEditableTextBox) ] ] +SGridPanel::Slot(0, 2) .HAlign(HAlign_Right) .Padding(FMargin(2.0f)) .ColumnSpan(2) [ SNew(SButton) .ButtonStyle(FTestStyle::Get(), "RichText.Toolbar.Button") .OnClicked(this, &SRichTextEditTest::HandleInsertHyperlinkClicked) [ SNew(STextBlock) .TextStyle(FTestStyle::Get(), "RichText.Toolbar.Text") .Text(LOCTEXT("HyperlinkInsertLabel", "Insert Hyperlink")) ] ] ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) [ SAssignNew(RichEditableTextBox, SMultiLineEditableTextBox) .Font(FTestStyle::Get().GetWidgetStyle<FTextBlockStyle>("RichText.Editor.Text").Font) .Text(this, &SRichTextEditTest::GetRichEditableText) .OnTextChanged(this, &SRichTextEditTest::HandleRichEditableTextChanged) .OnTextCommitted(this, &SRichTextEditTest::HandleRichEditableTextCommitted) .OnCursorMoved(this, &SRichTextEditTest::HandleRichEditableTextCursorMoved) .Marshaller(RichTextMarshaller) .ClearTextSelectionOnFocusLoss(false) .AutoWrapText(true) .Margin(4) .LineHeightPercentage(1.1f) ] ] ] ] // Source text editor +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(25, 0, 25, 25)) [ SNew(SBorder) .Padding(5.0f) .BorderImage(FCoreStyle::Get().GetBrush("BoxShadow")) [ SNew(SBorder) .BorderImage(FTestStyle::Get().GetBrush("RichText.Interactive.Details.Background")) .Padding(FMargin(4)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) [ SNew(SMultiLineEditableTextBox) .Text(this, &SRichTextEditTest::GetRichEditableText) .OnTextChanged(this, &SRichTextEditTest::HandleRichEditableTextChanged) .OnTextCommitted(this, &SRichTextEditTest::HandleRichEditableTextCommitted) .Marshaller(SyntaxHighlighterMarshaller) .AutoWrapText(true) .Margin(4) .LineHeightPercentage(1.1f) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FTestStyle::Get().GetBrush("RichText.RoundedBackground")) .Padding(FMargin(4)) .HAlign(HAlign_Right) [ SNew(SCheckBox) .Style(FTestStyle::Get(), "RichText.Toolbar.Checkbox") .IsChecked(this, &SRichTextEditTest::IsEnableSyntaxHighlightingChecked) .OnCheckStateChanged(this, &SRichTextEditTest::OnEnableSyntaxHighlightingChanged) [ SNew(STextBlock) .TextStyle(FTestStyle::Get(), "RichText.Toolbar.Text") .Text(LOCTEXT("EnableSyntaxHighlightingLabel", "Enable Syntax Highlighting")) ] ] ] ] ] ] ] ] ]
```

<a id="sym-1167037"></a>

## SRichTextEditTest::GetRichEditableText

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3509 · function

```
FText SRichTextEditTest::GetRichEditableText() const
```

AST · строки 3509–3512

```
3511 Возвращает RichEditableText
```

<a id="sym-1167038"></a>

## SRichTextEditTest::HandleRichEditableTextChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3514 · function

```
void SRichTextEditTest::HandleRichEditableTextChanged(const FText & Text)
```

Выполняет присваивание RichEditableText из Text. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3514–3517

```
3516 Записывает в RichEditableText значение Text
```

<a id="sym-1167039"></a>

## SRichTextEditTest::HandleRichEditableTextCommitted

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3519 · function

```
void SRichTextEditTest::HandleRichEditableTextCommitted(const FText & Text,ETextCommit::Type Type)
```

Выполняет присваивание RichEditableText из Text. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3519–3522

```
3521 Записывает в RichEditableText значение Text
```

<a id="sym-1167040"></a>

## SRichTextEditTest::HandleRichEditableTextCursorMoved

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3524 · function

```
void SRichTextEditTest::HandleRichEditableTextCursorMoved(const FTextLocation & NewCursorPosition)
```

AST · строки 3524–3533

```
3528 Объявляет — TSharedPtr<const IRun> Run = RichEditableTextBox->GetRunUnderCursor();
3529 Если (Run.IsValid() && Run->GetRunInfo().Name == TEXT("TextStyle"))
3531   Вызывает TextStyles.ExplodeRunInfo(Run->GetRunInfo(), ActiveFontFamily, FontSize, FontStyle, FontColor)
```

<a id="sym-1167041"></a>

## SRichTextEditTest::GetActiveFontFamilyName

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3535 · function

```
FText SRichTextEditTest::GetActiveFontFamilyName() const
```

AST · строки 3535–3538

```
3537 Возвращает ActiveFontFamily->DisplayName
```

<a id="sym-1167042"></a>

## SRichTextEditTest::OnActiveFontFamilyChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3540 · function

```
void SRichTextEditTest::OnActiveFontFamilyChanged(TSharedPtr<FTextStyles::FFontFamily> NewValue,ESelectInfo::Type)
```

AST · строки 3540–3544

```
3542 Записывает в ActiveFontFamily значение NewValue
3543 Вызывает StyleSelectedText()
```

<a id="sym-1167043"></a>

## SRichTextEditTest::GenerateFontFamilyComboEntry

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3546 · function

```
TSharedRef<SWidget> SRichTextEditTest::GenerateFontFamilyComboEntry(TSharedPtr<FTextStyles::FFontFamily> SourceEntry)
```

AST · строки 3546–3549

```
3548 Возвращает SNew(STextBlock).Text(SourceEntry->DisplayName)
```

<a id="sym-1167044"></a>

## SRichTextEditTest::GetFontSize

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3551 · function

```
TOptional<uint16> SRichTextEditTest::GetFontSize() const
```

AST · строки 3551–3554

```
3553 Возвращает FontSize
```

<a id="sym-1167045"></a>

## SRichTextEditTest::SetFontSize

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3556 · function

```
void SRichTextEditTest::SetFontSize(uint16 NewValue,ETextCommit::Type)
```

AST · строки 3556–3560

```
3558 Записывает в FontSize значение NewValue
3559 Вызывает StyleSelectedText()
```

<a id="sym-1167046"></a>

## SRichTextEditTest::IsFontStyleBold

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3562 · function

```
ECheckBoxState SRichTextEditTest::IsFontStyleBold() const
```

AST · строки 3562–3565

```
3564 Возвращает (FontStyle & FTextStyles::EFontStyle::Bold) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1167047"></a>

## SRichTextEditTest::OnFontStyleBoldChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3567 · function

```
void SRichTextEditTest::OnFontStyleBoldChanged(ECheckBoxState InState)
```

AST · строки 3567–3578

```
3569 Если (InState == ECheckBoxState::Checked)
3571   Обновляет FontStyle операцией |= с FTextStyles::EFontStyle::Bold
3573 Иначе
3575   Обновляет FontStyle операцией &= с ~FTextStyles::EFontStyle::Bold
3577 Вызывает StyleSelectedText()
```

<a id="sym-1167048"></a>

## SRichTextEditTest::IsFontStyleItalic

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3580 · function

```
ECheckBoxState SRichTextEditTest::IsFontStyleItalic() const
```

AST · строки 3580–3583

```
3582 Возвращает (FontStyle & FTextStyles::EFontStyle::Italic) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1167049"></a>

## SRichTextEditTest::OnFontStyleItalicChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3585 · function

```
void SRichTextEditTest::OnFontStyleItalicChanged(ECheckBoxState InState)
```

AST · строки 3585–3596

```
3587 Если (InState == ECheckBoxState::Checked)
3589   Обновляет FontStyle операцией |= с FTextStyles::EFontStyle::Italic
3591 Иначе
3593   Обновляет FontStyle операцией &= с ~FTextStyles::EFontStyle::Italic
3595 Вызывает StyleSelectedText()
```

<a id="sym-1167050"></a>

## SRichTextEditTest::GetFontColor

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3598 · function

```
FLinearColor SRichTextEditTest::GetFontColor() const
```

AST · строки 3598–3601

```
3600 Возвращает FontColor
```

<a id="sym-1167051"></a>

## SRichTextEditTest::SetFontColor

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3603 · function

```
void SRichTextEditTest::SetFontColor(FLinearColor NewValue)
```

AST · строки 3603–3607

```
3605 Записывает в FontColor значение NewValue
3606 Вызывает StyleSelectedText()
```

<a id="sym-1167052"></a>

## SRichTextEditTest::OpenFontColorPicker

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3609 · function

```
FReply SRichTextEditTest::OpenFontColorPicker()
```

AST · строки 3609–3623

```
3611 Объявляет — FColorPickerArgs PickerArgs;
3612 Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение true
3613 Записывает в PickerArgs.ParentWidget значение AsShared()
3614 Записывает в PickerArgs.bUseAlpha значение false
3615 Записывает в PickerArgs.bOnlyRefreshOnOk значение false
3616 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &SRichTextEditTest::SetFontColor)
3617 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &SRichTextEditTest::SetFontColor)
3618 Записывает в PickerArgs.InitialColor значение FontColor
3620 Вызывает OpenColorPicker(PickerArgs)
3622 Возвращает FReply::Handled()
```

<a id="sym-1167053"></a>

## SRichTextEditTest::StyleSelectedText

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3625 · function

```
void SRichTextEditTest::StyleSelectedText()
```

AST · строки 3625–3633

```
3629 Объявляет — const FRunInfo RunInfo = TextStyles.CreateRunInfo(ActiveFontFamily, FontSize, FontStyle, FontColor);
3630 Объявляет — const FTextBlockStyle TextBlockStyle = TextStyles.CreateTextBlockStyle(ActiveFontFamily, FontSize, FontStyle, FontColor);
3631 Вызывает RichEditableTextBox->ApplyToSelection(RunInfo, TextBlockStyle)
3632 Вызывает FSlateApplication::Get().SetKeyboardFocus(RichEditableTextBox, EFocusCause::SetDirectly)
```

<a id="sym-1167054"></a>

## SRichTextEditTest::HandleHyperlinkComboOpened

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3635 · function

```
void SRichTextEditTest::HandleHyperlinkComboOpened()
```

AST · строки 3635–3661

```
3638 Объявляет — FString SelectedText = RichEditableTextBox->GetSelectedText().ToString();
3639 Цикл — for(int32 SelectedTextIndex = 0; SelectedTextIndex < SelectedText.Len(); ++SelectedTextIndex)
3641   Если (FChar::IsLinebreak(SelectedText[SelectedTextIndex]))
3643     Вызывает SelectedText.LeftInline(SelectedTextIndex, EAllowShrinking::No)
3644     Выходит из ближайшего цикла или switch — break;
3647 Вызывает HyperlinkNameTextBox->SetText(FText::FromString(SelectedText))
3651 Объявляет — TSharedPtr<const IRun> Run = RichEditableTextBox->GetRunUnderCursor();
3652 Если (Run.IsValid() && Run->GetRunInfo().Name == TEXT("a"))
3654   Объявляет — const FString* const URLUnderCursor = Run->GetRunInfo().MetaData.Find(TEXT("href"));
3655   Вызывает HyperlinkURLTextBox->SetText((URLUnderCursor) ? FText::FromString(*URLUnderCursor) : FText())
3657 Иначе
3659   Вызывает HyperlinkURLTextBox->SetText(FText())
```

<a id="sym-1167055"></a>

## SRichTextEditTest::HandleInsertHyperlinkClicked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3663 · function

```
FReply SRichTextEditTest::HandleInsertHyperlinkClicked()
```

AST · строки 3663–3688

```
3665 Вызывает HyperlinkComboButton->SetIsOpen(false)
3667 Объявляет — const FText& Name = HyperlinkNameTextBox->GetText();
3668 Объявляет — const FText& URL = HyperlinkURLTextBox->GetText();
3671 Объявляет — FRunInfo RunInfo(TEXT("a"));
3672 Вызывает RunInfo.MetaData.Add(TEXT("id"), TEXT("browser"))
3673 Вызывает RunInfo.MetaData.Add(TEXT("href"), URL.ToString())
3674 Вызывает RunInfo.MetaData.Add(TEXT("style"), TEXT("RichText.Editor.Hyperlink"))
3677 Объявляет — TSharedRef<FSlateHyperlinkRun> HyperlinkRun = FSlateHyperlinkRun::Create( RunInfo, MakeShareable(new FString(Name.ToString())), FTestStyle::Get().GetWidgetStyle<FHyperlinkStyle>(FName("RichText.Editor.Hyperlink")), OnHyperlinkClicked, FSlateHyperlinkRun::FOnGenerateTooltip(), FSlateHyperlinkRun::FOnGetTooltipText() );
3685 Вызывает RichEditableTextBox->InsertRunAtCursor(HyperlinkRun)
3687 Возвращает FReply::Handled()
```

<a id="sym-1167056"></a>

## SRichTextEditTest::IsEnableSyntaxHighlightingChecked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3690 · function

```
ECheckBoxState SRichTextEditTest::IsEnableSyntaxHighlightingChecked() const
```

AST · строки 3690–3693

```
3692 Возвращает (SyntaxHighlighterMarshaller->IsSyntaxHighlightingEnabled()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1167057"></a>

## SRichTextEditTest::OnEnableSyntaxHighlightingChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3695 · function

```
void SRichTextEditTest::OnEnableSyntaxHighlightingChanged(ECheckBoxState InState)
```

Передаёт управление SyntaxHighlighterMarshaller->EnableSyntaxHighlighting с аргументами InState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 3695–3698

```
3697 Вызывает SyntaxHighlighterMarshaller->EnableSyntaxHighlighting(InState == ECheckBoxState::Checked)
```

<a id="sym-1167058"></a>

## SLayoutRoundingTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3725 · function

```
SLayoutRoundingTest::SLATE_BEGIN_ARGS(SLayoutRoundingTest)
```

AST · строки 3725–3726

```
3726 Пустое тело функции.
```

<a id="sym-1167059"></a>

## SLayoutRoundingTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3727 · function

```
SLayoutRoundingTest::SLATE_END_ARGS()
```

Границы Ctags · строки 3727–3744

```
3731 Объявляет — TSharedRef<SHorizontalBox> HBox = SNew(SHorizontalBox);
3732 Цикл — for (int ColIndex=0; ColIndex < NumWidgets; ++ColIndex)
3734   Операция — HBox->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FLinearColor(1,1,1,0.5f)) .Image( FCoreStyle::Get().GetBrush("GenericWhiteBox") ) ]
3743 Возвращает HBox
```

<a id="sym-1167060"></a>

## SLayoutRoundingTest::Construct

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3746 · function

```
void SLayoutRoundingTest::Construct(const FArguments & InArgs)
```

AST · строки 3746–3780

```
3748 Объявляет — TSharedRef<SVerticalBox> VBox = SNew(SVerticalBox);
3750 Цикл — for (int RowIndex=0; RowIndex < 15; ++RowIndex)
3752   Операция — VBox->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ MakeRow(15) ]
3760 Операция — this->ChildSlot .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.17) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.17) +SVerticalBox::Slot() .FillHeight(1) [ VBox ] ] ]
```

<a id="sym-1167061"></a>

## FMultiBoxTestCommandList::FMultiBoxTestCommandList

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3790 · function

```
FMultiBoxTestCommandList::FMultiBoxTestCommandList()
```

AST · строки 3790–3794

```
3791 Инициализирует — : TCommands<FMultiBoxTestCommandList>( "MultiBoxTest", LOCTEXT("MultiboxTest", "Multibox Test"), NAME_None, FTestStyle::Get().GetStyleSetName() )
3792 Пустое тело функции.
```

<a id="sym-1167062"></a>

## FMultiBoxTestCommandList::RegisterCommands

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3816 · function

```
void FMultiBoxTestCommandList::RegisterCommands()
```

AST · строки 3816–3830

```
3818 Вызывает UI_COMMAND( FirstCommandInfo, "First Test", "This is the first test menu item", EUserInterfaceActionType::ToggleButton, FInputChord() )
3819 Вызывает UI_COMMAND( SecondCommandInfo, "Second Test", "This is the second test menu item. Shows a keybinding", EUserInterfaceActionType::ToggleButton, FInputChord( EModifierKey::Shift, EKeys::A ) )
3821 Вызывает UI_COMMAND( ThirdCommandInfo, "Third Test", "This is the thrid test menu item", EUserInterfaceActionType::ToggleButton, FInputChord() )
3822 Вызывает UI_COMMAND( FourthCommandInfo, "Fourth Test", "This is the fourth test menu item", EUserInterfaceActionType::ToggleButton, FInputChord() )
3825 Вызывает UI_COMMAND( FifthCommandInfo, "Fifth Test", "This is the fifth test menu item", EUserInterfaceActionType::ToggleButton, FInputChord() )
3826 Вызывает UI_COMMAND( SixthCommandInfo, "Sixth Test", "This is the sixth test menu item. Shows a keybinding", EUserInterfaceActionType::ToggleButton, FInputChord() )
3828 Вызывает UI_COMMAND( SeventhCommandInfo, "Seventh Test", "This is the seventh test menu item", EUserInterfaceActionType::ToggleButton, FInputChord() )
3829 Вызывает UI_COMMAND( EighthCommandInfo, "Eighth Test", "This is the eighth test menu item", EUserInterfaceActionType::ToggleButton, FInputChord() )
```

<a id="sym-1167063"></a>

## FMenus::FillMenu1Entries

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3838 · function

```
void FMenus::FillMenu1Entries(FMenuBuilder & MenuBuilder)
```

AST · строки 3838–3870

```
3840 Вызывает MenuBuilder.BeginSection("Menu1Entries")
3842 Вызывает MenuBuilder.AddMenuEntry( FMultiBoxTestCommandList::Get().FirstCommandInfo )
3843 Вызывает MenuBuilder.AddMenuEntry( FMultiBoxTestCommandList::Get().SecondCommandInfo )
3844 Вызывает MenuBuilder.AddMenuEntry( FMultiBoxTestCommandList::Get().ThirdCommandInfo )
3845 Вызывает MenuBuilder.AddMenuEntry( FMultiBoxTestCommandList::Get().FourthCommandInfo )
3847 Вызывает MenuBuilder.EndSection()
3849 Вызывает MenuBuilder.BeginSection("Menu1Entries2")
3851 Вызывает MenuBuilder.AddMenuEntry( FMultiBoxTestCommandList::Get().FifthCommandInfo )
3852 Вызывает MenuBuilder.AddMenuEntry( FMultiBoxTestCommandList::Get().SixthCommandInfo )
3853 Вызывает MenuBuilder.AddMenuEntry( FMultiBoxTestCommandList::Get().SeventhCommandInfo )
3854 Вызывает MenuBuilder.AddMenuEntry( FMultiBoxTestCommandList::Get().EighthCommandInfo )
3856 Вызывает MenuBuilder.EndSection()
3858 Вызывает MenuBuilder.BeginSection("Menu1Entries3")
3860 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SubMenu", "Sub Menu"), LOCTEXT("OpensASubmenu", "Opens a submenu"), FNewMenuDelegate::CreateStatic( &FMenus::FillSubMenuEntries ) )
3861 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SubMenu2IsALittleLonger", "Sub Menu 2 is a little longer"), LOCTEXT("OpensASubmenu", "Opens a submenu"), FNewMenuDelegate::CreateStatic( &FMenus::FillSubMenuEntries ) )
3863 Вызывает MenuBuilder.EndSection()
3865 Вызывает MenuBuilder.BeginSection("Menu1Entries4")
3867 Вызывает MenuBuilder.AddWidget(SNew(SVolumeControl), LOCTEXT("Volume", "Volume"))
3869 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1167064"></a>

## FMenus::FillMenu2Entries

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3872 · function

```
void FMenus::FillMenu2Entries(FMenuBuilder & MenuBuilder)
```

AST · строки 3872–3883

```
3874 Вызывает MenuBuilder.AddEditableText( LOCTEXT("EditableItem", "Editable Item" ), LOCTEXT("EditableItem_ToolTip", "You can edit this item's text" ), FSlateIcon(), LOCTEXT("DefaultEditableText", "Edit Me!" ))
3876 Вызывает MenuBuilder.AddMenuEntry( FMultiBoxTestCommandList::Get().FirstCommandInfo )
3878 Вызывает MenuBuilder.AddMenuEntry( FMultiBoxTestCommandList::Get().SecondCommandInfo )
3880 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SubMenu", "Sub Menu"), LOCTEXT("OpensASubmenu", "Opens a submenu"), FNewMenuDelegate::CreateStatic( &FMenus::FillSubMenuEntries ) )
3882 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SubMenu2IsALittleLonger", "Sub Menu 2 is a little longer"), LOCTEXT("OpensASubmenu", "Opens a submenu"), FNewMenuDelegate::CreateStatic( &FMenus::FillSubMenuEntries ) )
```

<a id="sym-1167065"></a>

## FMenus::FillSubMenuEntries

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3886 · function

```
void FMenus::FillSubMenuEntries(FMenuBuilder & MenuBuilder)
```

AST · строки 3886–3895

```
3888 Вызывает MenuBuilder.AddMenuEntry( FMultiBoxTestCommandList::Get().FirstCommandInfo )
3890 Вызывает MenuBuilder.AddMenuEntry( FMultiBoxTestCommandList::Get().SecondCommandInfo )
3892 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SubMenu", "Sub Menu"), LOCTEXT("OpensASubmenu", "Opens a submenu"), FNewMenuDelegate::CreateStatic( &FMenus::FillSubMenuEntries ) )
3894 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SubMenu2IsALittleLonger", "Sub Menu 2 is a little longer"), LOCTEXT("OpensASubmenu", "Opens a submenu"), FNewMenuDelegate::CreateStatic( &FMenus::FillSubMenuEntries ) )
```

<a id="sym-1167066"></a>

## SMultiBoxTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3905 · function

```
SMultiBoxTest::SLATE_BEGIN_ARGS(SMultiBoxTest)
```

AST · строки 3905–3905

```
3905 Пустое тело функции.
```

<a id="sym-1167067"></a>

## SMultiBoxTest::SMultiBoxTest

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3908 · function

```
SLATE_END_ARGS () SMultiBoxTest::SMultiBoxTest()
```

AST · строки 3908–3910

```
3909 Инициализирует — : CommandList( new FUICommandList() )
3910 Пустое тело функции.
```

<a id="sym-1167068"></a>

## SMultiBoxTest::Construct

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3917 · function

```
void SMultiBoxTest::Construct(const FArguments & InArgs)
```

AST · строки 3917–4019

```
3919 Вызывает ButtonStates.Reset()
3920 Вызывает ButtonStates.AddZeroed( 8 )
3922 Операция — struct Local { static bool IsButtonEnabled( int32 ButtonIndex ) { return true; } static void OnButtonPressed( int32 ButtonIndex ) { const bool NewState = !ButtonStates[ ButtonIndex ]; ButtonStates[ ButtonIndex ] = NewState; } static bool IsButtonChecked( int32 ButtonIndex ) { return ButtonStates[ ButtonIndex ]; } }
3943 Вызывает FMultiBoxTestCommandList::Register()
3945 Вызывает CommandList->MapAction( FMultiBoxTestCommandList::Get().FirstCommandInfo, FExecuteAction::CreateStatic( &Local::OnButtonPressed, 0), FCanExecuteAction::CreateStatic( &Local::IsButtonEnabled, 0 ), FIsActionChecked::CreateStatic( &Local::IsButtonChecked, 0 ) )
3952 Вызывает CommandList->MapAction( FMultiBoxTestCommandList::Get().SecondCommandInfo, FExecuteAction::CreateStatic( &Local::OnButtonPressed, 1 ), FCanExecuteAction::CreateStatic( &Local::IsButtonEnabled, 1 ), FIsActionChecked::CreateStatic( &Local::IsButtonChecked, 1 ) )
3959 Вызывает CommandList->MapAction( FMultiBoxTestCommandList::Get().ThirdCommandInfo, FExecuteAction::CreateStatic( &Local::OnButtonPressed, 2 ), FCanExecuteAction::CreateStatic( &Local::IsButtonEnabled, 2 ), FIsActionChecked::CreateStatic( &Local::IsButtonChecked, 2 ) )
3966 Вызывает CommandList->MapAction( FMultiBoxTestCommandList::Get().FourthCommandInfo, FExecuteAction::CreateStatic( &Local::OnButtonPressed, 3 ), FCanExecuteAction::CreateStatic( &Local::IsButtonEnabled, 3 ), FIsActionChecked::CreateStatic( &Local::IsButtonChecked, 3 ) )
3974 Вызывает CommandList->MapAction( FMultiBoxTestCommandList::Get().FifthCommandInfo, FExecuteAction::CreateStatic( &Local::OnButtonPressed, 4 ), FCanExecuteAction::CreateStatic( &Local::IsButtonEnabled, 4 ), FIsActionChecked::CreateStatic( &Local::IsButtonChecked, 4 ) )
3981 Вызывает CommandList->MapAction( FMultiBoxTestCommandList::Get().SixthCommandInfo, FExecuteAction::CreateStatic( &Local::OnButtonPressed, 5 ), FCanExecuteAction::CreateStatic( &Local::IsButtonEnabled, 5 ), FIsActionChecked::CreateStatic( &Local::IsButtonChecked, 5 ) )
3988 Вызывает CommandList->MapAction( FMultiBoxTestCommandList::Get().SeventhCommandInfo, FExecuteAction::CreateStatic( &Local::OnButtonPressed, 6 ), FCanExecuteAction::CreateStatic( &Local::IsButtonEnabled, 6 ), FIsActionChecked::CreateStatic( &Local::IsButtonChecked, 6 ) )
3995 Вызывает CommandList->MapAction( FMultiBoxTestCommandList::Get().EighthCommandInfo, FExecuteAction::CreateStatic( &Local::OnButtonPressed, 7 ), FCanExecuteAction::CreateStatic( &Local::IsButtonEnabled, 7 ), FIsActionChecked::CreateStatic( &Local::IsButtonChecked, 7 ) )
4002 Объявляет — FMenuBarBuilder MenuBarBuilder( CommandList );
4004 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("Menu1", "Menu 1"), LOCTEXT("OpensMenu1", "Opens Menu 1"), FNewMenuDelegate::CreateStatic( &FMenus::FillMenu1Entries ) )
4006 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("Menu2", "Menu 2"), LOCTEXT("OpensMenu2", "Opens Menu 2"), FNewMenuDelegate::CreateStatic( &FMenus::FillMenu2Entries ) )
4010 Операция — this->ChildSlot [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ MenuBarBuilder.MakeWidget() ] ]
```

<a id="sym-1167069"></a>

## SMultiBoxTest::Construct::Local::IsButtonEnabled

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3924 · function

```
bool SMultiBoxTest::Construct::Local::IsButtonEnabled(int32 ButtonIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3924–3927

```
3926 Возвращает true
```

<a id="sym-1167070"></a>

## SMultiBoxTest::Construct::Local::OnButtonPressed

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3929 · function

```
void SMultiBoxTest::Construct::Local::OnButtonPressed(int32 ButtonIndex)
```

AST · строки 3929–3933

```
3931 Объявляет — const bool NewState = !ButtonStates[ ButtonIndex ];
3932 Записывает в ButtonStates[ ButtonIndex ] значение NewState
```

<a id="sym-1167071"></a>

## SMultiBoxTest::Construct::Local::IsButtonChecked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 3935 · function

```
bool SMultiBoxTest::Construct::Local::IsButtonChecked(int32 ButtonIndex)
```

AST · строки 3935–3938

```
3937 Возвращает ButtonStates[ ButtonIndex ]
```

<a id="sym-1167072"></a>

## SAnimTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4033 · function

```
SAnimTest::SLATE_BEGIN_ARGS(SAnimTest)
```

AST · строки 4033–4033

```
4033 Пустое тело функции.
```

<a id="sym-1167073"></a>

## SAnimTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4034 · function

```
SAnimTest::SLATE_END_ARGS()
```

Границы Ctags · строки 4034–4193

```
4038 Операция — this->ChildSlot . HAlign( HAlign_Fill ) . VAlign( VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding( 3 ) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) . Text( LOCTEXT("AnimTestDurationLabel", "Duration: ") ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0,0,5,0) [ SNew(SSpinBox<float>) . MinValue(0.0f) . MaxValue(2.0f) . Delta(0.01f) . Value( this, &SAnimTest::GetAnimTime ) . OnValueChanged( this, &SAnimTest::AnimTime_OnChanged ) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) . Text( LOCTEXT("AnimTestPlayButtonLabel", "Play Animation") ) . OnClicked( this, &SAnimTest::PlayAnimation_OnClicked ) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) . Text( LOCTEXT("AnimTestReverseButtonLabel", "Reverse") ) . OnClicked( this, &SAnimTest::Reverse_OnClicked ) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) . Text( LOCTEXT("AnimTestPlayReverseButtonLabel", "PlayReverse") ) . OnClicked( this, &SAnimTest::PlayReverse_OnClicked ) ] ] + SVerticalBox::Slot() . FillHeight(1) [ SNew(SBorder) . ContentScale( this, &SAnimTest::GetContentScale ) . HAlign(HAlign_Center) . VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() . HAlign(HAlign_Fill) . VAlign(VAlign_Top) [ // TITLE AREA SNew(SBorder) . Cursor( EMouseCursor::CardinalCross ) . Padding( 3 ) . HAlign(HAlign_Center) [ SNew(STextBlock) . Text( LOCTEXT("AnimTestLabel", "Animation Testing") ) . ColorAndOpacity( this, &SAnimTest::GetContentColor ) ] ] + SVerticalBox::Slot() . FillHeight(1) . HAlign(HAlign_Fill) . VAlign(VAlign_Fill) [ // NODE CONTENT AREA SNew(SBorder) . HAlign(HAlign_Fill) . VAlign(VAlign_Fill) . Padding( FMargin(3.0f) ) . ColorAndOpacity( this, &SAnimTest::GetContentColorAsLinearColor ) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() . HAlign(HAlign_Left) [ // LEFT SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() . HAlign(HAlign_Center) [ SNew(SImage) . Image( FCoreStyle::Get().GetBrush( TEXT("AppIcon") ) ) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) . Text( LOCTEXT("ButtonTestLabel", "Button Test") ) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) . Text( LOCTEXT("GenericTextItemTestLabel", "Generic Text Item") ) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image( FCoreStyle::Get().GetBrush( TEXT("AppIcon") ) ) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text( LOCTEXT("ButtonTextLabel", "Button with content") ) ] ] ] ] + SHorizontalBox::Slot() . FillWidth(1) . Padding(5) [ // MIDDLE SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() . HAlign(HAlign_Right) [ // RIGHT SNew(SImage) . Image( FTestStyle::Get().GetBrush( TEXT("GammaReference") ) ) ] ] ] ] ] ]
4192 Вызывает AnimTime_OnChanged(0.15f)
```

<a id="sym-1167074"></a>

## SAnimTest::PlayAnimation_OnClicked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4195 · function

```
FReply SAnimTest::PlayAnimation_OnClicked()
```

AST · строки 4195–4200

```
4197 Вызывает SpawnAnimation.Play(this->AsShared())
4199 Возвращает FReply::Handled()
```

<a id="sym-1167075"></a>

## SAnimTest::Reverse_OnClicked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4202 · function

```
FReply SAnimTest::Reverse_OnClicked()
```

AST · строки 4202–4207

```
4204 Вызывает SpawnAnimation.Reverse()
4206 Возвращает FReply::Handled()
```

<a id="sym-1167076"></a>

## SAnimTest::PlayReverse_OnClicked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4209 · function

```
FReply SAnimTest::PlayReverse_OnClicked()
```

AST · строки 4209–4214

```
4211 Вызывает SpawnAnimation.PlayReverse(this->AsShared())
4213 Возвращает FReply::Handled()
```

<a id="sym-1167077"></a>

## SAnimTest::GetAnimTime

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4216 · function

```
float SAnimTest::GetAnimTime() const
```

AST · строки 4216–4219

```
4218 Возвращает AnimTime
```

<a id="sym-1167078"></a>

## SAnimTest::AnimTime_OnChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4221 · function

```
void SAnimTest::AnimTime_OnChanged(float InNewValue)
```

AST · строки 4221–4231

```
4223 Записывает в AnimTime значение InNewValue
4226 Записывает в SpawnAnimation значение FCurveSequence()
4228 Записывает в ZoomCurve значение SpawnAnimation.AddCurve(0, AnimTime)
4229 Записывает в FadeCurve значение SpawnAnimation.AddCurve(AnimTime, AnimTime)
```

<a id="sym-1167079"></a>

## SAnimTest::GetContentColor

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4233 · function

```
FSlateColor SAnimTest::GetContentColor() const
```

Возвращает результат GetContentColorAsLinearColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4233–4236

```
4235 Возвращает GetContentColorAsLinearColor()
```

<a id="sym-1167080"></a>

## SAnimTest::GetContentColorAsLinearColor

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4238 · function

```
FLinearColor SAnimTest::GetContentColorAsLinearColor() const
```

AST · строки 4238–4241

```
4240 Возвращает FMath::Lerp( FLinearColor(1,1,1,0), FLinearColor(1,1,1,1), FadeCurve.GetLerp() )
```

<a id="sym-1167081"></a>

## SAnimTest::GetContentScale

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4243 · function

```
FVector2D SAnimTest::GetContentScale() const
```

AST · строки 4243–4247

```
4245 Объявляет — const float ZoomValue = ZoomCurve.GetLerp();
4246 Возвращает FVector2D(ZoomValue, ZoomValue)
```

<a id="sym-1167082"></a>

## SFxTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4259 · function

```
SFxTest::SLATE_BEGIN_ARGS(SFxTest)
```

AST · строки 4259–4260

```
4260 Пустое тело функции.
```

<a id="sym-1167083"></a>

## SFxTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4261 · function

```
SFxTest::SLATE_END_ARGS()
```

Границы Ctags · строки 4261–4419

```
4265 Записывает в RenderScale значение 1.0f
4266 Записывает в RenderScaleOrigin значение FVector2D(0.5f, 0.5f)
4267 Записывает в LayoutScale значение 1.0f
4268 Записывает в VisualOffset значение FVector2D::ZeroVector
4269 Записывает в FxWidgetIgnoreClippingState значение ECheckBoxState::Checked
4272 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SGridPanel) .FillColumn(1, 1.0f) +SGridPanel::Slot(0,0) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text( LOCTEXT("FxTextVisualScaleLabel", "Visual Scale:") ) ] +SGridPanel::Slot(1,0) .Padding(2) [ SNew(SSpinBox<float>) .MinValue(0.1f) .MaxValue(20.0f) .Value(this, &SFxTest::GetRenderScale) .OnValueChanged(this, &SFxTest::OnRenderScaleChanged) ] +SGridPanel::Slot(0,1) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text( LOCTEXT("FxTextVisualScaleOriginLabel", "Visual Scale Origin:") ) ] +SGridPanel::Slot(1,1) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2) [ SNew(SSpinBox<float>) .MinValue(0.0f) .MaxValue(1.0f) .Value(this, &SFxTest::GetRenderScaleOriginX) .OnValueChanged(this, &SFxTest::OnRenderScaleChangedX) ] +SHorizontalBox::Slot() .Padding(2) [ SNew(SSpinBox<float>) .MinValue(0.0f) .MaxValue(1.0f) .Value(this, &SFxTest::GetRenderScaleOriginY) .OnValueChanged(this, &SFxTest::OnRenderScaleChangedY) ] ] +SGridPanel::Slot(0,2) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text( LOCTEXT("FxTextLayoutScaleLabel", "Layout Scale:") ) ] +SGridPanel::Slot(1,2) .Padding(2) [ SNew(SSpinBox<float>) .MinValue(0.1f) .MaxValue(20.0f) .Value(this, &SFxTest::GetLayoutScale) .OnValueChanged(this, &SFxTest::OnLayoutScaleChanged) ] +SGridPanel::Slot(0,3) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text( LOCTEXT("FxTextVisualOffsetLabel", "Visual Offset:") ) ] +SGridPanel::Slot(1,3) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2) [ SNew(SSpinBox<float>) .MinValue(-10.0f) .MaxValue(10.0f) .Value(this, &SFxTest::GetVisualOffsetOriginX) .OnValueChanged(this, &SFxTest::OnVisualOffsetChangedX) ] +SHorizontalBox::Slot() .Padding(2) [ SNew(SSpinBox<float>) .MinValue(-10.0f) .MaxValue(10.0f) .Value(this, &SFxTest::GetVisualOffsetOriginY) .OnValueChanged(this, &SFxTest::OnVisualOffsetChangedY) ] ] +SGridPanel::Slot(0, 4) .Padding(2) [ SNew(SCheckBox) .IsChecked( this, &SFxTest::GetFxWidgetIgnoreClippingState ) .OnCheckStateChanged( this, &SFxTest::OnFxWidgetIgnoreClippingChanged ) [ SNew(STextBlock) .Text( LOCTEXT("IgnoreClipping", "Ignore Clipping") ) ] ] ] +SHorizontalBox::Slot() [ SNew(SUniformGridPanel) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) [ SNew(STextBlock) .Text(LOCTEXT("FxTextZoomFadeOutLabel", "Zoom Fade Out")) ] ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) [ SNew(STextBlock) .Text(LOCTEXT("FxTextFadeInFromLeftLabel", "Fade in From Left")) ] ] +SUniformGridPanel::Slot(1,1) [ SNew(SButton) [ SNew(STextBlock) .Text(LOCTEXT("FxTextFadeInFromRightLabel", "Fade in From Right")) ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(20) [ SNew(SBorder) [ SNew(SFxWidget) .IgnoreClipping(this, &SFxTest::GetFxWidgetIgnoreClipping) .RenderScale( this, &SFxTest::GetRenderScale ) .RenderScaleOrigin( this, &SFxTest::GetRenderScaleOrigin ) .LayoutScale( this, &SFxTest::GetLayoutScale ) .VisualOffset( this, &SFxTest::GetVisualOffset ) [ SNew(SBorder) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FTestStyle::Get().GetBrush("UEIcon")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text( LOCTEXT("FxTextContentLabel", "Click Me!" ) ) ] ] ] ] ] ]
```

<a id="sym-1167084"></a>

## SFxTest::GetFxWidgetIgnoreClipping

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4421 · function

```
bool SFxTest::GetFxWidgetIgnoreClipping() const
```

Результат определяет оператор == для левого операнда FxWidgetIgnoreClippingState и правого операнда ECheckBoxState::Checked.

AST · строки 4421–4421

```
4421 Возвращает FxWidgetIgnoreClippingState == ECheckBoxState::Checked
```

<a id="sym-1167085"></a>

## SFxTest::GetFxWidgetIgnoreClippingState

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4422 · function

```
ECheckBoxState SFxTest::GetFxWidgetIgnoreClippingState() const
```

AST · строки 4422–4422

```
4422 Возвращает FxWidgetIgnoreClippingState
```

<a id="sym-1167086"></a>

## SFxTest::OnFxWidgetIgnoreClippingChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4423 · function

```
void SFxTest::OnFxWidgetIgnoreClippingChanged(ECheckBoxState InValue)
```

Выполняет присваивание FxWidgetIgnoreClippingState из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4423–4423

```
4423 Записывает в FxWidgetIgnoreClippingState значение InValue
```

<a id="sym-1167087"></a>

## SFxTest::GetRenderScale

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4426 · function

```
float SFxTest::GetRenderScale() const
```

AST · строки 4426–4426

```
4426 Возвращает RenderScale
```

<a id="sym-1167088"></a>

## SFxTest::OnRenderScaleChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4427 · function

```
void SFxTest::OnRenderScaleChanged(float InValue)
```

Выполняет присваивание RenderScale из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4427–4427

```
4427 Записывает в RenderScale значение InValue
```

<a id="sym-1167089"></a>

## SFxTest::GetRenderScaleOrigin

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4430 · function

```
FVector2D SFxTest::GetRenderScaleOrigin() const
```

AST · строки 4430–4430

```
4430 Возвращает RenderScaleOrigin
```

<a id="sym-1167090"></a>

## SFxTest::GetRenderScaleOriginX

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4431 · function

```
float SFxTest::GetRenderScaleOriginX() const
```

AST · строки 4431–4431

```
4431 Возвращает RenderScaleOrigin.X
```

<a id="sym-1167091"></a>

## SFxTest::GetRenderScaleOriginY

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4432 · function

```
float SFxTest::GetRenderScaleOriginY() const
```

AST · строки 4432–4432

```
4432 Возвращает RenderScaleOrigin.Y
```

<a id="sym-1167092"></a>

## SFxTest::OnRenderScaleChangedX

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4433 · function

```
void SFxTest::OnRenderScaleChangedX(float InValue)
```

Выполняет присваивание RenderScaleOrigin.X из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4433–4433

```
4433 Записывает в RenderScaleOrigin.X значение InValue
```

<a id="sym-1167093"></a>

## SFxTest::OnRenderScaleChangedY

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4434 · function

```
void SFxTest::OnRenderScaleChangedY(float InValue)
```

Выполняет присваивание RenderScaleOrigin.Y из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4434–4434

```
4434 Записывает в RenderScaleOrigin.Y значение InValue
```

<a id="sym-1167094"></a>

## SFxTest::GetLayoutScale

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4437 · function

```
float SFxTest::GetLayoutScale() const
```

AST · строки 4437–4437

```
4437 Возвращает LayoutScale
```

<a id="sym-1167095"></a>

## SFxTest::OnLayoutScaleChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4438 · function

```
void SFxTest::OnLayoutScaleChanged(float InValue)
```

Выполняет присваивание LayoutScale из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4438–4438

```
4438 Записывает в LayoutScale значение InValue
```

<a id="sym-1167096"></a>

## SFxTest::GetVisualOffset

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4441 · function

```
FVector2D SFxTest::GetVisualOffset() const
```

AST · строки 4441–4441

```
4441 Возвращает VisualOffset
```

<a id="sym-1167097"></a>

## SFxTest::GetVisualOffsetOriginX

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4442 · function

```
float SFxTest::GetVisualOffsetOriginX() const
```

AST · строки 4442–4442

```
4442 Возвращает VisualOffset.X
```

<a id="sym-1167098"></a>

## SFxTest::GetVisualOffsetOriginY

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4443 · function

```
float SFxTest::GetVisualOffsetOriginY() const
```

AST · строки 4443–4443

```
4443 Возвращает VisualOffset.Y
```

<a id="sym-1167099"></a>

## SFxTest::OnVisualOffsetChangedX

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4444 · function

```
void SFxTest::OnVisualOffsetChangedX(float InValue)
```

Выполняет присваивание VisualOffset.X из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4444–4444

```
4444 Записывает в VisualOffset.X значение InValue
```

<a id="sym-1167100"></a>

## SFxTest::OnVisualOffsetChangedY

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4445 · function

```
void SFxTest::OnVisualOffsetChangedY(float InValue)
```

Выполняет присваивание VisualOffset.Y из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4445–4445

```
4445 Записывает в VisualOffset.Y значение InValue
```

<a id="sym-1167101"></a>

## SDPIScalingTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4453 · function

```
SDPIScalingTest::SLATE_BEGIN_ARGS(SDPIScalingTest)
```

AST · строки 4453–4454

```
4454 Пустое тело функции.
```

<a id="sym-1167102"></a>

## SDPIScalingTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4455 · function

```
SDPIScalingTest::SLATE_END_ARGS()
```

Границы Ctags · строки 4455–4504

```
4459 Записывает в DPIScale значение 1.0f
4461 Операция — this->ChildSlot .Padding(10) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding( 5 ) [ SNew(SSpinBox<float>) .Value( this, &SDPIScalingTest::GetDPIScale ) .OnValueChanged( this, &SDPIScalingTest::SetDPIScale ) ] +SVerticalBox::Slot() .AutoHeight() .Padding( 5 ) [ SNew(SCheckBox) .IsChecked( this, &SDPIScalingTest::IsFillChecked ) .OnCheckStateChanged( this, &SDPIScalingTest::OnFillChecked ) [ SNew(STextBlock) .Text( LOCTEXT("DpiScalingFillSpaceLabel", "Fill Space") ) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding( 5 ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Expose( ScalerSlot ) [ SNew(SDPIScaler) .DPIScale( this, &SDPIScalingTest::GetDPIScale ) [ SNew(SBorder) .BorderImage( FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder") ) .Padding(5) [ SNew(STextBlock) .Text( LOCTEXT("DpiScalingTextLabel", "I am DPI scaled!") ) ] ] ] ]
```

<a id="sym-1167103"></a>

## SDPIScalingTest::GetDPIScale

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4506 · function

```
float SDPIScalingTest::GetDPIScale() const
```

AST · строки 4506–4509

```
4508 Возвращает DPIScale
```

<a id="sym-1167104"></a>

## SDPIScalingTest::SetDPIScale

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4511 · function

```
void SDPIScalingTest::SetDPIScale(float InScale)
```

Выполняет присваивание DPIScale из InScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4511–4514

```
4513 Записывает в DPIScale значение InScale
```

<a id="sym-1167105"></a>

## SDPIScalingTest::IsFillChecked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4516 · function

```
ECheckBoxState SDPIScalingTest::IsFillChecked() const
```

AST · строки 4516–4522

```
4518 Объявляет — const bool bIsFilling = (ScalerSlot->GetHorizontalAlignment() == HAlign_Fill);
4519 Возвращает (bIsFilling) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1167106"></a>

## SDPIScalingTest::OnFillChecked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4524 · function

```
void SDPIScalingTest::OnFillChecked(ECheckBoxState InValue)
```

AST · строки 4524–4528

```
4526 Вызывает ScalerSlot->SetHorizontalAlignment( (InValue == ECheckBoxState::Checked) ? HAlign_Fill : HAlign_Center )
4527 Вызывает ScalerSlot->SetVerticalAlignment( (InValue == ECheckBoxState::Checked) ? VAlign_Fill : VAlign_Center )
```

<a id="sym-1167107"></a>

## SGlobalInvalidationTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4536 · function

```
SGlobalInvalidationTest::SLATE_BEGIN_ARGS(SGlobalInvalidationTest)
```

AST · строки 4536–4537

```
4537 Пустое тело функции.
```

<a id="sym-1167108"></a>

## SGlobalInvalidationTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4538 · function

```
SGlobalInvalidationTest::SLATE_END_ARGS()
```

Границы Ctags · строки 4538–4585

```
4542 Операция — ChildSlot .Padding(10) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .Text_Lambda([]() { return FText::Format(LOCTEXT("ToggleInvalidationMode", "Toggle Slate Global Invalidation [{0}]"), GSlateEnableGlobalInvalidation ? LOCTEXT("Off", "Off") : LOCTEXT("On", "On")); }) .OnClicked_Lambda([this]() { FSlateApplication::Get().ToggleGlobalInvalidation(!GSlateEnableGlobalInvalidation); return FReply::Handled(); }) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(200) .HeightOverride(150) [ SNew(SScrollBox) + SScrollBox::Slot()[SNew(SButton).Text(LOCTEXT("Button", "Button"))] + SScrollBox::Slot()[SNew(SButton).Text(LOCTEXT("Button", "Button"))] + SScrollBox::Slot()[SNew(SButton).Text(LOCTEXT("Button", "Button"))] + SScrollBox::Slot()[SNew(SButton).Text(LOCTEXT("Button", "Button"))] + SScrollBox::Slot()[SNew(SButton).Text(LOCTEXT("Button", "Button"))] + SScrollBox::Slot()[SNew(SButton).Text(LOCTEXT("Button", "Button"))] + SScrollBox::Slot()[SNew(SButton).Text(LOCTEXT("Button", "Button"))] + SScrollBox::Slot()[SNew(SButton).Text(LOCTEXT("Button", "Button"))] + SScrollBox::Slot()[SNew(SButton).Text(LOCTEXT("Button", "Button"))] + SScrollBox::Slot()[SNew(SButton).Text(LOCTEXT("Button", "Button"))] ] ] ]
```

<a id="sym-1167109"></a>

## SGlobalInvalidationTest::SLATE_END_ARGS::__anon24c998e10702

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4551 · function

```
SGlobalInvalidationTest::SLATE_END_ARGS::__anon24c998e10702()
```

Лямбда AST · строки 4551–4554

```
4551 Захват лямбды — []
4552 Возвращает FText::Format(LOCTEXT("ToggleInvalidationMode", "Toggle Slate Global Invalidation [{0}]"), GSlateEnableGlobalInvalidation ? LOCTEXT("Off", "Off") : LOCTEXT("On", "On"))
```

<a id="sym-1167110"></a>

## SGlobalInvalidationTest::SLATE_END_ARGS::__anon24c998e10802

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4556 · function

```
SGlobalInvalidationTest::SLATE_END_ARGS::__anon24c998e10802()
```

Лямбда AST · строки 4556–4559

```
4555 Захват лямбды — [this]
4557 Вызывает FSlateApplication::Get().ToggleGlobalInvalidation(!GSlateEnableGlobalInvalidation)
4558 Возвращает FReply::Handled()
```

<a id="sym-1167111"></a>

## SInvalidationTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4590 · function

```
SInvalidationTest::SLATE_BEGIN_ARGS(SInvalidationTest)
```

AST · строки 4590–4591

```
4591 Пустое тело функции.
```

<a id="sym-1167112"></a>

## SInvalidationTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4592 · function

```
SInvalidationTest::SLATE_END_ARGS()
```

Границы Ctags · строки 4592–4710

```
4596 Операция — ChildSlot .Padding(10) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .Text(LOCTEXT("OpenSlateGlobalInvalidationTestWindow", "Open Slate Global Invalidation Test Window")) .OnClicked_Lambda([this]() { TSharedRef<SWindow> TestWindow = SNew(SWindow) .ClientSize(FVector2D(640,480)) .AutoCenter(EAutoCenter::PrimaryWorkArea) [ SNew(SGlobalInvalidationTest) ]; TestWindow->SetAllowFastUpdate(true); FSlateApplication::Get().AddWindow( TestWindow ); return FReply::Handled(); }) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("Invalidation Panels", "INVALIDATION PANELS")) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(CachePanel1, SInvalidationPanel) .Visibility(EVisibility::Visible) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("StaticText", "This text is static and cached.")) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .Text(LOCTEXT("InvalidateManually", "Manually Invalidate")) .OnClicked(this, &SInvalidationTest::ManuallyInvalidatePanel1) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SInvalidationPanel) .Visibility(EVisibility::Visible) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("StaticTextSupportInput", "Support Input")) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(10) [ SNew(SButton) .Text(LOCTEXT("CachedClickable", "I'm Cached - But Clickable")) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(10) [ SNew(SButton) .ForceVolatile(true) .Text(LOCTEXT("VolatileClickable", "Volatile - But Clickable")) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SInvalidationPanel) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("RelativeCacheMessage", "I cache relative transforms.  Moving the window has no effect on me, woo!")) ] ] ] ]
```

<a id="sym-1167113"></a>

## SInvalidationTest::SLATE_END_ARGS::__anon24c998e10902

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4607 · function

```
SInvalidationTest::SLATE_END_ARGS::__anon24c998e10902()
```

Лямбда AST · строки 4607–4619

```
4606 Захват лямбды — [this]
4608 Объявляет — TSharedRef<SWindow> TestWindow = SNew(SWindow) .ClientSize(FVector2D(640,480)) .AutoCenter(EAutoCenter::PrimaryWorkArea) [ SNew(SGlobalInvalidationTest) ];
4615 Вызывает TestWindow->SetAllowFastUpdate(true)
4617 Вызывает FSlateApplication::Get().AddWindow( TestWindow )
4618 Возвращает FReply::Handled()
```

<a id="sym-1167114"></a>

## SInvalidationTest::ManuallyInvalidatePanel1

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4713 · function

```
FReply SInvalidationTest::ManuallyInvalidatePanel1()
```

AST · строки 4713–4717

```
4715 Вызывает CachePanel1->InvalidateRootChildOrder()
4716 Возвращает FReply::Handled()
```

<a id="sym-1167115"></a>

## SGammaTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4725 · function

```
SGammaTest::SLATE_BEGIN_ARGS(SGammaTest)
```

AST · строки 4725–4726

```
4726 Пустое тело функции.
```

<a id="sym-1167116"></a>

## SGammaTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4727 · function

```
SGammaTest::SLATE_END_ARGS()
```

Границы Ctags · строки 4727–4758

```
4731 Объявляет — FColor Orange(200, 80, 15);
4733 Операция — ChildSlot .Padding(10) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SColorBlock) .Color(Orange) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(Orange.ToString())) ] ] ]
```

<a id="sym-1167117"></a>

## SColorPickerTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4764 · function

```
SColorPickerTest::SLATE_BEGIN_ARGS(SColorPickerTest)
```

AST · строки 4764–4766

```
4765 Инициализирует — : _Color(FLinearColor(1, 1, 1, 0.5f))
4766 Пустое тело функции.
```

<a id="sym-1167118"></a>

## SColorPickerTest::SLATE_ATTRIBUTE

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4768 · function

```
SColorPickerTest::SLATE_ATTRIBUTE(FLinearColor,Color)
```

Границы Ctags · строки 4768–4806

```
4773 Записывает в Color значение InArgs._Color
4775 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text( LOCTEXT("ColorPickerTest-EditColorLabel", "Edit Color") ) .ContentPadding( 5 ) .OnClicked( this, &SColorPickerTest::OpenColorPicker ) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text( LOCTEXT("ColorPickerTest-EditNoAlphaColorLabel", "Edit NoAlpha Color") ) .ContentPadding( 5 ) .OnClicked( this, &SColorPickerTest::OpenColorPickerNoAlpha ) ] +SHorizontalBox::Slot().AutoWidth() .Padding(5) [ SAssignNew(OutputTextBlock, STextBlock) ] ] ]
4805 Вызывает UpdateColor(Color.Get())
```

<a id="sym-1167119"></a>

## SColorPickerTest::OpenColorPicker

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4809 · function

```
FReply SColorPickerTest::OpenColorPicker()
```

AST · строки 4809–4825

```
4811 Объявляет — TSharedRef<SWindow> NewSlateWindow = FSlateApplication::Get().AddWindow( SNew(SWindow) .Title(LOCTEXT("ColorPickerTest-WindowTitle-StandardColor", "Standard Color")) .ClientSize(SColorPicker::DEFAULT_WINDOW_SIZE) );
4817 Объявляет — TSharedPtr<SColorPicker> ColorPicker = SNew(SColorPicker) .TargetColorAttribute(this, &SColorPickerTest::GetColor) .OnColorCommitted( this, &SColorPickerTest::UpdateColor ) .ParentWindow(NewSlateWindow);
4822 Вызывает NewSlateWindow->SetContent(ColorPicker.ToSharedRef())
4824 Возвращает FReply::Handled()
```

<a id="sym-1167120"></a>

## SColorPickerTest::OpenColorPickerNoAlpha

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4827 · function

```
FReply SColorPickerTest::OpenColorPickerNoAlpha()
```

AST · строки 4827–4844

```
4829 Объявляет — TSharedRef<SWindow> NewSlateWindow = FSlateApplication::Get().AddWindow( SNew(SWindow) .Title(LOCTEXT("ColorPickerTest-WindowTitle-NoAlphaColor", "No Alpha Color")) .ClientSize(SColorPicker::DEFAULT_WINDOW_SIZE) );
4835 Объявляет — TSharedPtr<SColorPicker> ColorPicker = SNew(SColorPicker) .UseAlpha(false) .TargetColorAttribute(this, &SColorPickerTest::GetColor) .OnColorCommitted( this, &SColorPickerTest::UpdateColor ) .ParentWindow(NewSlateWindow);
4841 Вызывает NewSlateWindow->SetContent(ColorPicker.ToSharedRef())
4843 Возвращает FReply::Handled()
```

<a id="sym-1167121"></a>

## SColorPickerTest::GetColor

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4846 · function

```
FLinearColor SColorPickerTest::GetColor() const
```

Возвращает результат Color.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4846–4849

```
4848 Возвращает Color.Get()
```

<a id="sym-1167122"></a>

## SColorPickerTest::UpdateColor

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4851 · function

```
void SColorPickerTest::UpdateColor(FLinearColor NewColor)
```

AST · строки 4851–4855

```
4853 Вызывает Color.Set(NewColor)
4854 Вызывает OutputTextBlock->SetText( FText::FromString(Color.Get().ToFColor(false).ToString()) )
```

<a id="sym-1167123"></a>

## STestNotificationWidget::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4866 · function

```
STestNotificationWidget::SLATE_BEGIN_ARGS(STestNotificationWidget)
```

AST · строки 4866–4866

```
4866 Пустое тело функции.
```

<a id="sym-1167124"></a>

## STestNotificationWidget::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4867 · function

```
STestNotificationWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 4867–4898

```
4871 Операция — ChildSlot [ SNew(SBox) .Padding(15.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FTestStyle::Get().GetBrush("UEIcon")) ] + SHorizontalBox::Slot() .Padding(FMargin(15.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("TestingBigNotificationText", "Big notififcation text!")) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 30)) ] + SHorizontalBox::Slot() .Padding(FMargin(15.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SButton) .Text(LOCTEXT("TestButtonInNotificaiton", "Button Test")) ] ] ]
```

<a id="sym-1167125"></a>

## STestNotificationWidget::OnSetCompletionState

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4900 · function

```
void STestNotificationWidget::OnSetCompletionState(SNotificationItem::ECompletionState State)
```

AST · строки 4900–4902

```
4901 Пустое тело функции.
```

<a id="sym-1167126"></a>

## STestNotificationWidget::AsWidget

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4904 · function

```
TSharedRef<SWidget> STestNotificationWidget::AsWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4904–4907

```
4906 Возвращает SharedThis(this)
```

<a id="sym-1167127"></a>

## SNotificationListTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4913 · function

```
SNotificationListTest::SLATE_BEGIN_ARGS(SNotificationListTest)
```

AST · строки 4913–4913

```
4913 Пустое тело функции.
```

<a id="sym-1167128"></a>

## SNotificationListTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 4914 · function

```
SNotificationListTest::SLATE_END_ARGS()
```

Границы Ctags · строки 4914–5036

```
4918 Записывает в bUseLargeFont значение true
4919 Записывает в bAddDummyButtons значение false
4920 Записывает в bAddDummyCheckBox значение false
4921 Записывает в bAddDummyHyperlink значение false
4923 Записывает в DummyCheckBoxState значение ECheckBoxState::Unchecked
4925 Операция — this->ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .OnClicked(this, &SNotificationListTest::SpawnNotification1) .Text( LOCTEXT("NotificationListTest-SpawnNotification1Label", "Spawn Notification1" ) ) ] +SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .OnClicked(this, &SNotificationListTest::SpawnNotification2) .Text( LOCTEXT("NotificationListTest-SpawnNotification2Label", "Spawn Notification2") ) ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .OnClicked(this, &SNotificationListTest::SpawnCustomNotification) .Text(LOCTEXT("NotificationListTest-SpawnCustomNotificationLabel", "Spawn Custom Notification")) ] +SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .OnClicked(this, &SNotificationListTest::SpawnPendingNotification) .Text( LOCTEXT("NotificationListTest-SpawnPendingNotificationLabel", "Spawn Pending Notification") ) ] +SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .OnClicked(this, &SNotificationListTest::FinishPendingNotification_Success) .Text( LOCTEXT("NotificationListTest-FinishPendingNotificationSuccessLabel", "Finish Pending Notification - Success") ) ] +SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .OnClicked(this, &SNotificationListTest::FinishPendingNotification_Fail) .Text( LOCTEXT("NotificationListTest-FinishPendingNotificationFailLabel", "Finish Pending Notification - Fail") ) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SCheckBox) .IsChecked(this, &SNotificationListTest::IsUseLargeFontChecked) .OnCheckStateChanged(this, &SNotificationListTest::OnUseLargeFontCheckStateChanged) [ SNew(STextBlock) .Text( LOCTEXT("NotificationListTest-UseLargeFont", "Use Large Font" ) ) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SCheckBox) .IsChecked(this, &SNotificationListTest::IsAddDummyButtonsChecked) .OnCheckStateChanged(this, &SNotificationListTest::OnAddDummyButtonsCheckStateChanged) [ SNew(STextBlock) .Text( LOCTEXT("NotificationListTest-AddDummyButtons", "Add Dummy Buttons" ) ) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SCheckBox) .IsChecked(this, &SNotificationListTest::IsAddDummyCheckBoxChecked) .OnCheckStateChanged(this, &SNotificationListTest::OnAddDummyCheckBoxCheckStateChanged) [ SNew(STextBlock) .Text( LOCTEXT("NotificationListTest-AddDummyCheckBox", "Add Dummy Check Box" ) ) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SCheckBox) .IsChecked(this, &SNotificationListTest::IsAddDummyHyperlinkChecked) .OnCheckStateChanged(this, &SNotificationListTest::OnAddDummyHyperlinkCheckStateChanged) [ SNew(STextBlock) .Text( LOCTEXT("NotificationListTest-AddDummyHyperlink", "Add Dummy Hyperlink" ) ) ] ] ] +SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(15) [ SAssignNew(NotificationListPtr, SNotificationList) .Visibility(EVisibility::SelfHitTestInvisible) ] ]
```

<a id="sym-1167129"></a>

## SNotificationListTest::IsUseLargeFontChecked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5039 · function

```
ECheckBoxState SNotificationListTest::IsUseLargeFontChecked() const
```

Выбирает возвращаемое выражение по условию bUseLargeFont. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 5039–5042

```
5041 Возвращает bUseLargeFont ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1167130"></a>

## SNotificationListTest::OnUseLargeFontCheckStateChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5044 · function

```
void SNotificationListTest::OnUseLargeFontCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 5044–5047

```
5046 Записывает в bUseLargeFont значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-1167131"></a>

## SNotificationListTest::IsAddDummyButtonsChecked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5049 · function

```
ECheckBoxState SNotificationListTest::IsAddDummyButtonsChecked() const
```

Выбирает возвращаемое выражение по условию bAddDummyButtons. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 5049–5052

```
5051 Возвращает bAddDummyButtons ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1167132"></a>

## SNotificationListTest::OnAddDummyButtonsCheckStateChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5054 · function

```
void SNotificationListTest::OnAddDummyButtonsCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 5054–5057

```
5056 Записывает в bAddDummyButtons значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-1167133"></a>

## SNotificationListTest::IsAddDummyCheckBoxChecked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5059 · function

```
ECheckBoxState SNotificationListTest::IsAddDummyCheckBoxChecked() const
```

Выбирает возвращаемое выражение по условию bAddDummyCheckBox. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 5059–5062

```
5061 Возвращает bAddDummyCheckBox ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1167134"></a>

## SNotificationListTest::OnAddDummyCheckBoxCheckStateChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5064 · function

```
void SNotificationListTest::OnAddDummyCheckBoxCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 5064–5067

```
5066 Записывает в bAddDummyCheckBox значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-1167135"></a>

## SNotificationListTest::IsAddDummyHyperlinkChecked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5069 · function

```
ECheckBoxState SNotificationListTest::IsAddDummyHyperlinkChecked() const
```

Выбирает возвращаемое выражение по условию bAddDummyHyperlink. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 5069–5072

```
5071 Возвращает bAddDummyHyperlink ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1167136"></a>

## SNotificationListTest::OnAddDummyHyperlinkCheckStateChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5074 · function

```
void SNotificationListTest::OnAddDummyHyperlinkCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 5074–5077

```
5076 Записывает в bAddDummyHyperlink значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-1167137"></a>

## SNotificationListTest::SetNotificationInfoFlags

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5079 · function

```
void SNotificationListTest::SetNotificationInfoFlags(FNotificationInfo & Info)
```

AST · строки 5079–5119

```
5082 Операция — struct Local { static void Dummy() { } }
5088 Объявляет — const FSimpleDelegate DummyDelegate = FSimpleDelegate::CreateStatic(&Local::Dummy);
5090 Записывает в Info.bUseLargeFont значение bUseLargeFont
5092 Если (bAddDummyButtons)
5094   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("NotificationListTest-DummyButton1Text", "Dummy Button 1"), FText(), DummyDelegate, SNotificationItem::CS_None))
5095   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("NotificationListTest-DummyButton2Text", "Dummy Button 2"), FText(), DummyDelegate, SNotificationItem::CS_None))
5097   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("NotificationListTest-DummyPendingButton1Text", "Dummy Pending Button 1"), FText(), DummyDelegate, SNotificationItem::CS_Pending))
5098   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("NotificationListTest-DummyPendingButton2Text", "Dummy Pending Button 2"), FText(), DummyDelegate, SNotificationItem::CS_Pending))
5100   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("NotificationListTest-DummySuccessButton1Text", "Dummy Success Button 1"), FText(), DummyDelegate, SNotificationItem::CS_Success))
5101   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("NotificationListTest-DummySuccessButton2Text", "Dummy Success Button 2"), FText(), DummyDelegate, SNotificationItem::CS_Success))
5103   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("NotificationListTest-DummyFailButton1Text", "Dummy Fail Button 1"), FText(), DummyDelegate, SNotificationItem::CS_Fail))
5104   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("NotificationListTest-DummyFailButton2Text", "Dummy Fail Button 2"), FText(), DummyDelegate, SNotificationItem::CS_Fail))
5107 Если (bAddDummyCheckBox)
5109   Записывает в Info.CheckBoxState значение TAttribute<ECheckBoxState>(this, &SNotificationListTest::GetDummyCheckBoxState)
5110   Записывает в Info.CheckBoxStateChanged значение FOnCheckStateChanged::CreateSP(this, &SNotificationListTest::OnDummyCheckBoxStateChanged)
5111   Записывает в Info.CheckBoxText значение LOCTEXT("NotificationListTest-DummyCheckBoxText", "Dummy Check Box")
5114 Если (bAddDummyHyperlink)
5116   Записывает в Info.Hyperlink значение DummyDelegate
5117   Записывает в Info.HyperlinkText значение LOCTEXT("NotificationListTest-DummyHyperlinkText", "Dummy Hyperlink")
```

<a id="sym-1167138"></a>

## SNotificationListTest::SetNotificationInfoFlags::Local::Dummy

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5084 · function

```
void SNotificationListTest::SetNotificationInfoFlags::Local::Dummy()
```

AST · строки 5084–5086

```
5085 Пустое тело функции.
```

<a id="sym-1167139"></a>

## SNotificationListTest::GetDummyCheckBoxState

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5121 · function

```
ECheckBoxState SNotificationListTest::GetDummyCheckBoxState() const
```

AST · строки 5121–5124

```
5123 Возвращает DummyCheckBoxState
```

<a id="sym-1167140"></a>

## SNotificationListTest::OnDummyCheckBoxStateChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5126 · function

```
void SNotificationListTest::OnDummyCheckBoxStateChanged(ECheckBoxState NewState)
```

Выполняет присваивание DummyCheckBoxState из NewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5126–5129

```
5128 Записывает в DummyCheckBoxState значение NewState
```

<a id="sym-1167141"></a>

## SNotificationListTest::SpawnNotification1

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5131 · function

```
FReply SNotificationListTest::SpawnNotification1()
```

AST · строки 5131–5137

```
5133 Объявляет — FNotificationInfo Info( LOCTEXT("TestNotification01", "A Notification" ));
5134 Вызывает SetNotificationInfoFlags(Info)
5135 Вызывает NotificationListPtr->AddNotification(Info)
5136 Возвращает FReply::Handled()
```

<a id="sym-1167142"></a>

## SNotificationListTest::SpawnNotification2

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5139 · function

```
FReply SNotificationListTest::SpawnNotification2()
```

AST · строки 5139–5145

```
5141 Объявляет — FNotificationInfo Info( LOCTEXT("TestNotification02", "Another Notification" ));
5142 Вызывает SetNotificationInfoFlags(Info)
5143 Вызывает NotificationListPtr->AddNotification(Info)
5144 Возвращает FReply::Handled()
```

<a id="sym-1167143"></a>

## SNotificationListTest::SpawnCustomNotification

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5147 · function

```
FReply SNotificationListTest::SpawnCustomNotification()
```

AST · строки 5147–5158

```
5149 Объявляет — FNotificationInfo Info(SNew(STestNotificationWidget));
5150 Записывает в Info.bFireAndForget значение true
5151 Записывает в Info.ExpireDuration значение 3.0f
5152 Записывает в Info.FadeOutDuration значение 3.0f
5154 Вызывает SetNotificationInfoFlags(Info)
5155 Вызывает NotificationListPtr->AddNotification(Info)
5157 Возвращает FReply::Handled()
```

<a id="sym-1167144"></a>

## SNotificationListTest::SpawnPendingNotification

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5160 · function

```
FReply SNotificationListTest::SpawnPendingNotification()
```

AST · строки 5160–5175

```
5162 Если ( PendingProgressPtr.IsValid() )
5164   Вызывает PendingProgressPtr.Pin()->ExpireAndFadeout()
5167 Объявляет — FNotificationInfo Info(LOCTEXT("TestNotificationInProgress", "Operation In Progress" ));
5168 Вызывает SetNotificationInfoFlags(Info)
5169 Записывает в Info.bFireAndForget значение false
5171 Записывает в PendingProgressPtr значение NotificationListPtr->AddNotification(Info)
5173 Вызывает PendingProgressPtr.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
5174 Возвращает FReply::Handled()
```

<a id="sym-1167145"></a>

## SNotificationListTest::FinishPendingNotification_Success

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5177 · function

```
FReply SNotificationListTest::FinishPendingNotification_Success()
```

AST · строки 5177–5191

```
5179 Объявляет — TSharedPtr<SNotificationItem> NotificationItem = PendingProgressPtr.Pin();
5181 Если ( NotificationItem.IsValid() )
5183   Вызывает NotificationItem->SetText( LOCTEXT("TestNotificationSuccess", "Operation Successful!") )
5184   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Success)
5185   Вызывает NotificationItem->ExpireAndFadeout()
5187   Вызывает PendingProgressPtr.Reset()
5190 Возвращает FReply::Handled()
```

<a id="sym-1167146"></a>

## SNotificationListTest::FinishPendingNotification_Fail

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5193 · function

```
FReply SNotificationListTest::FinishPendingNotification_Fail()
```

AST · строки 5193–5207

```
5195 Объявляет — TSharedPtr<SNotificationItem> NotificationItem = PendingProgressPtr.Pin();
5197 Если ( NotificationItem.IsValid() )
5199   Вызывает NotificationItem->SetText( LOCTEXT("TestNotificationFailure", "Operation Failed...") )
5200   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
5201   Вызывает NotificationItem->ExpireAndFadeout()
5203   Вызывает PendingProgressPtr.Reset()
5206 Возвращает FReply::Handled()
```

<a id="sym-1167147"></a>

## SGridPanelTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5232 · function

```
SGridPanelTest::SLATE_BEGIN_ARGS(SGridPanelTest)
```

AST · строки 5232–5233

```
5233 Пустое тело функции.
```

<a id="sym-1167148"></a>

## SGridPanelTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5234 · function

```
SGridPanelTest::SLATE_END_ARGS()
```

Границы Ctags · строки 5234–5353

```
5238 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ SNew(SGridPanel) .FillColumn(1, 1.0f) .FillColumn(2, 2.0f) +SGridPanel::Slot(0,0) [ SNew(STextBlock) .Text( LOCTEXT("GridPanelTest-Label01", "There once was a man from Nantucket") ) ] +SGridPanel::Slot(0,1) [ SNew(STextBlock) .Text( LOCTEXT("GridPanelTest-Label02", "who kept all his cash in a bucket.") ) ] +SGridPanel::Slot(0,2) [ SNew(STextBlock) .Text( LOCTEXT("GridPanelTest-Label03", "But his daughter, named Nan,") ) ] +SGridPanel::Slot(0,3) [ SNew(STextBlock) .Text( LOCTEXT("GridPanelTest-Label04", "Ran away with a man") ) ] +SGridPanel::Slot(0,4) [ SNew(STextBlock) .Text( LOCTEXT("GridPanelTest-Label05", "And as for the bucket, Nantucket.") ) ] +SGridPanel::Slot(1,1) .ColumnSpan(2) [ SNew(SBorder) [ SNew(STextBlock).Text( LOCTEXT("GridPanelTest-Colspan1Label", "Colspan = 1") ) ] ] +SGridPanel::Slot(1,2) [ SNew(SBorder) [ SNew(STextBlock).Text( LOCTEXT("GridPanelTest-Stretch1Label", "Stretch = 1")) ] ] +SGridPanel::Slot(2,3) [ SNew(SBorder) [ SNew(STextBlock).Text( LOCTEXT("GridPanelTest-Stretch2Label", "Stretch = 2")) ] ] ] +SVerticalBox::Slot() .FillHeight(1) [ SNew(SGridPanel) .FillRow(1, 1.0f) .FillRow(2, 2.0f) +SGridPanel::Slot(0,0) [ SNew(STextBlock) .Text( LOCTEXT("GridPanelTest-Label01", "There once was a man from Nantucket") ) ] +SGridPanel::Slot(0,1) [ SNew(STextBlock) .Text( LOCTEXT("GridPanelTest-Label02", "who kept all his cash in a bucket.") ) ] +SGridPanel::Slot(0,2) [ SNew(STextBlock) .Text( LOCTEXT("GridPanelTest-Label03", "But his daughter, named Nan,") ) ] +SGridPanel::Slot(0,3) [ SNew(STextBlock) .Text( LOCTEXT("GridPanelTest-Label04", "Ran away with a man") ) ] +SGridPanel::Slot(0,4) [ SNew(STextBlock) .Text( LOCTEXT("GridPanelTest-Label05", "And as for the bucket, Nantucket.") ) ] +SGridPanel::Slot(1,1) .RowSpan(2) [ SNew(SBorder) [ SNew(STextBlock).Text( LOCTEXT("GridPanelTest-Rowspan2Label", "RowSpan = 2!")) ] ] +SGridPanel::Slot(2,1) [ SNew(SBorder) [ SNew(STextBlock).Text( LOCTEXT("GridPanelTest-Stretch1Label", "Stretch = 1")) ] ] +SGridPanel::Slot(3,2) [ SNew(SBorder) [ SNew(STextBlock).Text( LOCTEXT("GridPanelTest-Stretch2Label", "Stretch = 2")) ] ] ] +SVerticalBox::Slot() .FillHeight(1) ]
```

<a id="sym-1167149"></a>

## SResponsiveGridPanelTestWidget::SLATE_USER_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5361 · function

```
SResponsiveGridPanelTestWidget::SLATE_USER_ARGS(SResponsiveGridPanelTestWidget)
```

AST · строки 5361–5362

```
5362 Пустое тело функции.
```

<a id="sym-1167150"></a>

## SResponsiveGridPanelTestWidget::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5364 · prototype

```
SResponsiveGridPanelTestWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1167151"></a>

## SResponsiveGridPanelTestWidgetImpl::Construct

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5373 · prototype

```
void SResponsiveGridPanelTestWidgetImpl::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167154)

<a id="sym-1167152"></a>

## SResponsiveGridPanelTestWidgetImpl::ConstructBox

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5376 · prototype

```
TSharedRef<SWidget> SResponsiveGridPanelTestWidgetImpl::ConstructBox(const FString & Text) const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167153)

<a id="sym-1167153"></a>

## SResponsiveGridPanelTestWidgetImpl::ConstructBox

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5379 · function

```
TSharedRef<SWidget> SResponsiveGridPanelTestWidgetImpl::ConstructBox(const FString & Text) const
```

AST · строки 5379–5395

```
5381 Возвращает SNew(SBorder) .Padding(1) .BorderImage(FTestStyle::Get().GetBrush("Gray")) [ SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(10) .BorderImage(FTestStyle::Get().GetBrush("RichText.Tagline.Background")) [ SNew(STextBlock).Text(FText::FromString(Text)) ] ]
```

<a id="sym-1167154"></a>

## SResponsiveGridPanelTestWidgetImpl::Construct

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5397 · function

```
void SResponsiveGridPanelTestWidgetImpl::Construct(const FArguments & InArgs)
```

AST · строки 5397–5693

```
5399 Объявляет — TSharedPtr<SResponsiveGridPanel> GridPanel;
5401 Вызывает SUserWidget::Construct(SUserWidget::FArguments() [ SNew(SBorder) .BorderImage(FTestStyle::Get().GetBrush("RichText.Background")) .ForegroundColor(FLinearColor::Black) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SBox) .Padding(FMargin(50, 10)) [ SNew(SBorder) .BorderImage(FTestStyle::Get().GetBrush("RichText.Tagline.DarkBackground")) .Padding(10.0f) [ SAssignNew(GridPanel, SResponsiveGridPanel, 12) .ColumnGutter(5) .RowGutter(5) ] ] ] + SScrollBox::Slot() .Padding(0, 20, 0, 0) [ SNew(SBox) .Padding(FMargin(50, 10)) [ SNew(SBorder) .BorderImage(FTestStyle::Get().GetBrush("RichText.Tagline.DarkBackground")) .Padding(10.0f) [ SNew(SResponsiveGridPanel, 12) .ColumnGutter(5) .RowGutter(5) + SResponsiveGridPanel::Slot(0) .ColumnSpan(SResponsiveGridSize::MediumDevice, 8) .ColumnSpan(SResponsiveGridSize::Mobile, 12) [ ConstructBox(TEXT(".mobile-col-12 .desktop-col-8")) ] + SResponsiveGridPanel::Slot(0) .ColumnSpan(SResponsiveGridSize::MediumDevice, 4) .ColumnSpan(SResponsiveGridSize::Mobile, 6) [ ConstructBox(TEXT(".mobile-col-6 .desktop-col-4")) ] + SResponsiveGridPanel::Slot(1) .ColumnSpan(SResponsiveGridSize::MediumDevice, 4) .ColumnSpan(SResponsiveGridSize::Mobile, 6) [ ConstructBox(TEXT(".mobile-col-6 .desktop-col-4")) ] + SResponsiveGridPanel::Slot(1) .ColumnSpan(SResponsiveGridSize::MediumDevice, 4) .ColumnSpan(SResponsiveGridSize::Mobile, 6) [ ConstructBox(TEXT(".mobile-col-6 .desktop-col-4")) ] + SResponsiveGridPanel::Slot(1) .ColumnSpan(SResponsiveGridSize::MediumDevice, 4) .ColumnSpan(SResponsiveGridSize::Mobile, 6) [ ConstructBox(TEXT(".mobile-col-6 .desktop-col-4")) ] + SResponsiveGridPanel::Slot(2) .ColumnSpan(SResponsiveGridSize::Mobile, 6) [ ConstructBox(TEXT(".mobile-col-6")) ] + SResponsiveGridPanel::Slot(2) .ColumnSpan(SResponsiveGridSize::Mobile, 6) [ ConstructBox(TEXT(".mobile-col-6")) ] ] ] ] + SScrollBox::Slot() .Padding(0, 20, 0, 0) [ SNew(SBox) .Padding(FMargin(50, 10)) [ SNew(SBorder) .BorderImage(FTestStyle::Get().GetBrush("RichText.Tagline.DarkBackground")) .Padding(10.0f) [ SNew(SResponsiveGridPanel, 12) .ColumnGutter(5) .RowGutter(5) + SResponsiveGridPanel::Slot(0) .ColumnSpan(SResponsiveGridSize::MediumDevice, 8) .ColumnSpan(SResponsiveGridSize::Tablet, 6) .ColumnSpan(SResponsiveGridSize::Mobile, 12) [ ConstructBox(TEXT(".mobile-col-12 .tablet-col-6 .desktop-col-8")) ] + SResponsiveGridPanel::Slot(0) .ColumnSpan(SResponsiveGridSize::MediumDevice, 4) .ColumnSpan(SResponsiveGridSize::Mobile, 6) [ ConstructBox(TEXT(".mobile-col-6 .desktop-col-4")) ] + SResponsiveGridPanel::Slot(1) .ColumnSpan(SResponsiveGridSize::Tablet, 4) .ColumnSpan(SResponsiveGridSize::Mobile, 6) [ ConstructBox(TEXT(".mobile-col-6 .tablet-col-4")) ] + SResponsiveGridPanel::Slot(1) .ColumnSpan(SResponsiveGridSize::Tablet, 4) .ColumnSpan(SResponsiveGridSize::Mobile, 6) [ ConstructBox(TEXT(".mobile-col-6 .tablet-col-4")) ] + SResponsiveGridPanel::Slot(1) .ColumnSpan(SResponsiveGridSize::Tablet, 4) .ColumnSpan(SResponsiveGridSize::Mobile, 6) [ ConstructBox(TEXT(".mobile-col-6 .tablet-col-4")) ] ] ] ] + SScrollBox::Slot() .Padding(0, 20, 0, 0) [ SNew(SBox) .Padding(FMargin(50, 10)) [ SNew(SBorder) .BorderImage(FTestStyle::Get().GetBrush("RichText.Tagline.DarkBackground")) .Padding(10.0f) [ SNew(SResponsiveGridPanel, 12) .ColumnGutter(5) .RowGutter(5) + SResponsiveGridPanel::Slot(0) .ColumnSpan(SResponsiveGridSize::Mobile, 9) [ ConstructBox(TEXT(".mobile-col-9")) ] + SResponsiveGridPanel::Slot(0) .ColumnSpan(SResponsiveGridSize::Mobile, 4) [ ConstructBox(TEXT(".mobile-col-4 \nSince 9 + 4 = 13 > 12, this 4 column wide slot\ngets wrapped onto a new line as one contiguous unit.")) ] + SResponsiveGridPanel::Slot(0) .ColumnSpan(SResponsiveGridSize::Mobile, 6) [ ConstructBox(TEXT(".mobile-col-6 \nSubsequent columns continue along the new line.")) ] ] ] ] + SScrollBox::Slot() .Padding(0, 20, 0, 0) [ SNew(SBox) .Padding(FMargin(50, 10)) [ SNew(SBorder) .BorderImage(FTestStyle::Get().GetBrush("RichText.Tagline.DarkBackground")) .Padding(10.0f) [ SNew(SResponsiveGridPanel, 12) .ColumnGutter(5) .RowGutter(5) + SResponsiveGridPanel::Slot(0) .ColumnSpan(SResponsiveGridSize::MediumDevice, 4) [ ConstructBox(TEXT(".desktop-col-4")) ] + SResponsiveGridPanel::Slot(0) .ColumnSpan(SResponsiveGridSize::MediumDevice, 4, 4) [ ConstructBox(TEXT(".desktop-col-4-offset-4")) ] + SResponsiveGridPanel::Slot(1) .ColumnSpan(SResponsiveGridSize::MediumDevice, 3, 3) [ ConstructBox(TEXT(".desktop-col-3-offset-3")) ] + SResponsiveGridPanel::Slot(1) .ColumnSpan(SResponsiveGridSize::MediumDevice, 3, 3) [ ConstructBox(TEXT(".desktop-col-3-offset-3")) ] + SResponsiveGridPanel::Slot(2) .ColumnSpan(SResponsiveGridSize::MediumDevice, 6, 3) [ ConstructBox(TEXT(".desktop-col-6-offset-3")) ] ] ] ] + SScrollBox::Slot() .Padding(0, 20, 0, 0) [ SNew(SBox) .Padding(FMargin(50, 10)) .HeightOverride(800) [ SNew(SBorder) .BorderImage(FTestStyle::Get().GetBrush("RichText.Tagline.DarkBackground")) .Padding(10.0f) [ SNew(SResponsiveGridPanel, 12) .ColumnGutter(5) .RowGutter(5) .FillRow(1, 1.0f) + SResponsiveGridPanel::Slot(0) .ColumnSpan(SResponsiveGridSize::MediumDevice, 4) [ ConstructBox(TEXT(".desktop-col-4")) ] + SResponsiveGridPanel::Slot(0) .ColumnSpan(SResponsiveGridSize::MediumDevice, 4) [ ConstructBox(TEXT(".desktop-col-4")) ] + SResponsiveGridPanel::Slot(0) .ColumnSpan(SResponsiveGridSize::MediumDevice, 4) [ ConstructBox(TEXT(".desktop-col-4")) ] + SResponsiveGridPanel::Slot(1) .ColumnSpan(SResponsiveGridSize::MediumDevice, 3) .ColumnSpan(SResponsiveGridSize::Mobile, 0) [ ConstructBox(TEXT(".desktop-col-3")) ] + SResponsiveGridPanel::Slot(1) .ColumnSpan(SResponsiveGridSize::MediumDevice, 9) [ ConstructBox(TEXT(".desktop-col-9")) ] + SResponsiveGridPanel::Slot(2) .ColumnSpan(SResponsiveGridSize::MediumDevice, 6, 3) [ ConstructBox(TEXT(".desktop-col-6-offset-3")) ] ] ] ] ] ])
5655 Цикл — for (int32 Index = 0; Index < 12; ++Index)
5657   Операция — GridPanel->AddSlot(0) .ColumnSpan(SResponsiveGridSize::MediumDevice, 1) [ ConstructBox(TEXT(".desktop-col-1")) ]
5664 Операция — GridPanel->AddSlot(1) .ColumnSpan(SResponsiveGridSize::MediumDevice, 8) [ ConstructBox(TEXT(".desktop-col-8")) ]
5670 Операция — GridPanel->AddSlot(1) .ColumnSpan(SResponsiveGridSize::MediumDevice, 4) [ ConstructBox(TEXT(".desktop-col-4")) ]
5676 Цикл — for (int32 Index = 0; Index < 3; ++Index)
5678   Операция — GridPanel->AddSlot(2) .ColumnSpan(SResponsiveGridSize::MediumDevice, 4) [ ConstructBox(TEXT(".desktop-col-4")) ]
5685 Цикл — for (int32 Index = 0; Index < 2; ++Index)
5687   Операция — GridPanel->AddSlot(3) .ColumnSpan(SResponsiveGridSize::MediumDevice, 6) [ ConstructBox(TEXT(".desktop-col-6")) ]
```

<a id="sym-1167155"></a>

## SResponsiveGridPanelTestWidget::New

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5695 · function

```
TSharedRef<SResponsiveGridPanelTestWidget> SResponsiveGridPanelTestWidget::New()
```

AST · строки 5695–5698

```
5697 Возвращает MakeShareable(new SResponsiveGridPanelTestWidgetImpl())
```

<a id="sym-1167156"></a>

## SRenderTransformManipulatorWidget::SLATE_USER_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5708 · function

```
SRenderTransformManipulatorWidget::SLATE_USER_ARGS(SRenderTransformManipulatorWidget)
```

AST · строки 5708–5709

```
5709 Пустое тело функции.
```

<a id="sym-1167157"></a>

## SRenderTransformManipulatorWidget::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5711 · prototype

```
SRenderTransformManipulatorWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1167158"></a>

## SRenderTransformManipulatorWidgetImpl::Construct

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5728 · prototype

```
void SRenderTransformManipulatorWidgetImpl::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167162)

<a id="sym-1167159"></a>

## SRenderTransformManipulatorWidgetImpl::GetStyle

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5732 · function

```
const ISlateStyle & SRenderTransformManipulatorWidgetImpl::GetStyle()
```

Границы Ctags · строки 5732–5744

```
5734 Объявляет — static FSlateStyleSet Style("RenderTransformManipulatorStyle");
5735 Объявляет — static bool IsInit = false;
5736 Если (!IsInit)
5738   Вызывает check(IsInGameThread())
5739   Вызывает Style.SetContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
5740   Вызывает Style.Set("UEIcon", new FSlateVectorImageBrush(Style.RootToContentDir(TEXT("Starship/Common/unreal.svg")), FVector2D(50, 50)))
5741   Записывает в IsInit значение true
5743 Возвращает Style
```

<a id="sym-1167160"></a>

## GetTestRenderTransform

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5750 · function

```
TOptional<FSlateRenderTransform> GetTestRenderTransform()
```

AST · строки 5750–5753

```
5752 Возвращает TransformCast<FSlateRenderTransform>(Concatenate(TestSuiteNS::Shear, TestSuiteNS::Scale, TestSuiteNS::Rot))
```

<a id="sym-1167161"></a>

## GetTestRenderTransformPivot

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5755 · function

```
FVector2D GetTestRenderTransformPivot()
```

Возвращает результат FVector2D с аргументами TestSuiteNS::Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5755–5758

```
5757 Возвращает FVector2D(TestSuiteNS::Offset)
```

<a id="sym-1167162"></a>

## SRenderTransformManipulatorWidgetImpl::Construct

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5760 · function

```
void SRenderTransformManipulatorWidgetImpl::Construct(const FArguments & InArgs)
```

AST · строки 5760–5886

```
5762 Вызывает SUserWidget::Construct(SUserWidget::FArguments() [ SNew(SVerticalBox) + SVerticalBox::Slot().Padding(4) [ SAssignNew(ImageWidget, SImage) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) .Image(GetStyle().GetBrush("UEIcon")) ] + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock).Text(LOCTEXT("RD", "Rotation degrees")) ] + SHorizontalBox::Slot().HAlign(HAlign_Fill) [ SNew(SSpinBox<float>) .MinValue(0.0f) .MaxValue(360.0f) .OnValueChanged_Static([](float val) { TestSuiteNS::RotDeg = val; TestSuiteNS::Rot = FQuat2D(FMath::DegreesToRadians(val)); }) .Value_Static([] { return TestSuiteNS::RotDeg; }) ] ] + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock).Text(LOCTEXT("XO", "X Offset")) ] + SHorizontalBox::Slot().HAlign(HAlign_Fill) [ SNew(SSpinBox<float>) .MinValue(-2.0f) .MaxValue(2.0f) .OnValueChanged_Static([](float val) { TestSuiteNS::Offset.X = val; }) .Value_Static([] { return TestSuiteNS::Offset.X; }) ] ] + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock).Text(LOCTEXT("YO", "Y Offset")) ] + SHorizontalBox::Slot().HAlign(HAlign_Fill) [ SNew(SSpinBox<float>) .MinValue(-2.0f) .MaxValue(2.0f) .OnValueChanged_Static([](float val) { TestSuiteNS::Offset.Y = val; }) .Value_Static([] { return TestSuiteNS:: Offset.Y; }) ] ] + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock).Text(LOCTEXT("XS", "X Scale")) ] + SHorizontalBox::Slot().HAlign(HAlign_Fill) [ SNew(SSpinBox<float>) .MinValue(-10.0f) .MaxValue(10.0f) .OnValueChanged_Static([](float val) { TestSuiteNS::Scale = FScale2D(val, TestSuiteNS::Scale.GetVector().Y); }) .Value_Static([] { return TestSuiteNS::Scale.GetVector().X; }) ] ] + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock).Text(LOCTEXT("YS", "Y Scale")) ] + SHorizontalBox::Slot().HAlign(HAlign_Fill) [ SNew(SSpinBox<float>) .MinValue(-10.0f) .MaxValue(10.0f) .OnValueChanged_Static([](float val) { TestSuiteNS::Scale = FScale2D(TestSuiteNS::Scale.GetVector().X, val); }) .Value_Static([] { return TestSuiteNS::Scale.GetVector().Y; }) ] ] + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock).Text(LOCTEXT("XSH", "X Shear")) ] + SHorizontalBox::Slot().HAlign(HAlign_Fill) [ SNew(SSpinBox<float>) .MinValue(-4.f) .MaxValue(4.f) .OnValueChanged_Static([](float val) { TestSuiteNS::Shear = FShear2D(val, TestSuiteNS::Shear.GetVector().Y); }) .Value_Static([] { return TestSuiteNS::Shear.GetVector().X; }) ] ] + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock).Text(LOCTEXT("YSH", "Y Shear")) ] + SHorizontalBox::Slot().HAlign(HAlign_Fill) [ SNew(SSpinBox<float>) .MinValue(-4.f) .MaxValue(4.f) .OnValueChanged_Static([](float val) { TestSuiteNS::Shear = FShear2D(TestSuiteNS::Shear.GetVector().X, val); }) .Value_Static([] { return TestSuiteNS::Shear.GetVector().Y; }) ] ] ] )
```

<a id="sym-1167163"></a>

## SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e10a02

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5784 · function

```
SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e10a02(float val)
```

Лямбда AST · строки 5784–5784

```
5784 Захват лямбды — []
5784 Записывает в TestSuiteNS::RotDeg значение val
5784 Записывает в TestSuiteNS::Rot значение FQuat2D(FMath::DegreesToRadians(val))
```

<a id="sym-1167164"></a>

## SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e10b02

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5785 · function

```
SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e10b02
```

Лямбда AST · строки 5785–5785

```
5785 Захват лямбды — []
5785 Возвращает TestSuiteNS::RotDeg
```

<a id="sym-1167165"></a>

## SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e10c02

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5800 · function

```
SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e10c02(float val)
```

Лямбда AST · строки 5800–5800

```
5800 Захват лямбды — []
5800 Записывает в TestSuiteNS::Offset.X значение val
```

<a id="sym-1167166"></a>

## SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e10d02

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5801 · function

```
SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e10d02
```

Лямбда AST · строки 5801–5801

```
5801 Захват лямбды — []
5801 Возвращает TestSuiteNS::Offset.X
```

<a id="sym-1167167"></a>

## SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e10e02

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5816 · function

```
SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e10e02(float val)
```

Лямбда AST · строки 5816–5816

```
5816 Захват лямбды — []
5816 Записывает в TestSuiteNS::Offset.Y значение val
```

<a id="sym-1167168"></a>

## SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e10f02

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5817 · function

```
SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e10f02
```

Лямбда AST · строки 5817–5817

```
5817 Захват лямбды — []
5817 Возвращает TestSuiteNS:: Offset.Y
```

<a id="sym-1167169"></a>

## SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11002

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5832 · function

```
SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11002(float val)
```

Лямбда AST · строки 5832–5832

```
5832 Захват лямбды — []
5832 Записывает в TestSuiteNS::Scale значение FScale2D(val, TestSuiteNS::Scale.GetVector().Y)
```

<a id="sym-1167170"></a>

## SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11102

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5833 · function

```
SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11102
```

Лямбда AST · строки 5833–5833

```
5833 Захват лямбды — []
5833 Возвращает TestSuiteNS::Scale.GetVector().X
```

<a id="sym-1167171"></a>

## SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11202

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5848 · function

```
SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11202(float val)
```

Лямбда AST · строки 5848–5848

```
5848 Захват лямбды — []
5848 Записывает в TestSuiteNS::Scale значение FScale2D(TestSuiteNS::Scale.GetVector().X, val)
```

<a id="sym-1167172"></a>

## SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11302

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5849 · function

```
SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11302
```

Лямбда AST · строки 5849–5849

```
5849 Захват лямбды — []
5849 Возвращает TestSuiteNS::Scale.GetVector().Y
```

<a id="sym-1167173"></a>

## SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11402

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5864 · function

```
SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11402(float val)
```

Лямбда AST · строки 5864–5864

```
5864 Захват лямбды — []
5864 Записывает в TestSuiteNS::Shear значение FShear2D(val, TestSuiteNS::Shear.GetVector().Y)
```

<a id="sym-1167174"></a>

## SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11502

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5865 · function

```
SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11502
```

Лямбда AST · строки 5865–5865

```
5865 Захват лямбды — []
5865 Возвращает TestSuiteNS::Shear.GetVector().X
```

<a id="sym-1167175"></a>

## SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11602

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5880 · function

```
SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11602(float val)
```

Лямбда AST · строки 5880–5880

```
5880 Захват лямбды — []
5880 Записывает в TestSuiteNS::Shear значение FShear2D(TestSuiteNS::Shear.GetVector().X, val)
```

<a id="sym-1167176"></a>

## SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11702

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5881 · function

```
SRenderTransformManipulatorWidgetImpl::Construct::__anon24c998e11702
```

Лямбда AST · строки 5881–5881

```
5881 Захват лямбды — []
5881 Возвращает TestSuiteNS::Shear.GetVector().Y
```

<a id="sym-1167177"></a>

## SRenderTransformManipulatorWidget::New

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5891 · function

```
TSharedRef<SRenderTransformManipulatorWidget> SRenderTransformManipulatorWidget::New()
```

AST · строки 5891–5894

```
5893 Возвращает MakeShareable(new SRenderTransformManipulatorWidgetImpl())
```

<a id="sym-1167178"></a>

## SpawnTab

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 5898 · function

```
TSharedRef<SDockTab> SpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

AST с фрагментами · строки 5898–6207

```
5900 Если (TabIdentifier == FName("AnimationTestTab"))
5902   Возвращает SNew(SDockTab) .Label( LOCTEXT("AnimationTestTabLabel", "Animation Test") ) .Clipping(EWidgetClipping::ClipToBounds) . ToolTip ( SNew(SToolTip) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f ) [ SNew(SImage) .Image( FCoreStyle::Get().GetBrush( TEXT("AppIcon") ) ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign( VAlign_Center ) [ SNew(STextBlock) .Text( ( LOCTEXT("AnimationTestLabel", "Bring up some test for animation.") ) ) ] ] ) [ SNew(SVerticalBox) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) +SVerticalBox::Slot() [ SNew(SAnimTest) ] +SVerticalBox::Slot() [ SNew(SFxTest) ] ]
5942 Иначе
5942   Если ( TabIdentifier == FName("DocumentsTestTab") )
5944     Объявляет — FTabManager* TabManagerRef = &(TestSuite1TabManager.ToSharedRef().Get());
5946     Возвращает SNew(SDockTab) .Label(NSLOCTEXT("TestSuite1", "DocumentsTab", "Documents")) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SDocumentsTest, TabManagerRef) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) .AddMetaData<FTagMetaData>(FTagMetaData("DocumentSpawner")) ]
5957   Иначе
5957     Если (TabIdentifier == FName("TableViewTestTab"))
5959       Возвращает SNew(SDockTab) .Label( LOCTEXT("ListViewTestTab", "ListView Test") ) .ToolTipText( LOCTEXT( "ListViewTestToolTip", "Switches to the List View test tab, which allows you to test list widgets in Slate." ) ) .Clipping(EWidgetClipping::ClipToBounds) [ MakeTableViewTesting() ]
5967     Иначе
5967       Если (TabIdentifier == FName("LayoutExampleTab"))
5969         Возвращает SNew(SDockTab) .Label( LOCTEXT("LayoutExampleTab", "Layout Example") ) .ToolTipText( LOCTEXT( "LayoutExampleTabToolTip", "Switches to the Layout Example tab, which shows off examples of various Slate layout primitives." ) ) .Clipping(EWidgetClipping::ClipToBounds) [ MakeLayoutExample() ]
5977 Ветка препроцессора — #if WITH_FANCY_TEXT
5978   Объявляет — else if (TabIdentifier == FName("RichTextTab"))
5980   Возвращает SNew(SDockTab) .Label( LOCTEXT("RichTextTestTab", "Rich Text") ) .Clipping(EWidgetClipping::ClipToBounds) [ SNew( SRichTextTest ) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) ]
5989   Объявляет — else if ( TabIdentifier == FName( "MultiLineEditTab" ) )
5991   Фрагмент с неоднозначным синтаксисом — return SNew(SDockTab) .Label( LOCTEXT("MultiLineEditTab", "MultiLine Edit") ) .Clipping(EWidgetClipping::ClipToBounds) [
5995   Ветка препроцессора — #if WITH_FANCY_TEXT
5996     Вызывает SNew( SMultiLineEditingTest )
5997     Ветка препроцессора — #else
5998       Вызывает SNew( SSpacer )
6000   Фрагмент с неоднозначным синтаксисом — .
6000   Вызывает RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot)
6005 Объявляет — else if (TabIdentifier == FName("EditableTextTab"))
6007 Возвращает SNew(SDockTab) .Label( LOCTEXT("EditableTextTestTab", "Editable Text") ) .ToolTipText( LOCTEXT( "EditableTextTestTabToolTip", "Switches to the Editable Text tab, where you can test the various inline text editing controls." ) ) .Clipping(EWidgetClipping::ClipToBounds) [ SNew( STextEditTest ) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) ]
6017 Ветка препроцессора — #if WITH_FANCY_TEXT
6018   Объявляет — else if (TabIdentifier == FName("RichEditableTextTab"))
6020   Возвращает SNew(SDockTab) .Label( LOCTEXT("RichEditableTextTestTab", "Rich Editable Text") ) .ToolTipText( LOCTEXT( "RichEditableTextTestTabToolTip", "Switches to the Rich Editable Text tab, where you can test the various rich editable text features." ) ) .Clipping(EWidgetClipping::ClipToBounds) [ SNew( SRichTextEditTest ) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) ]
6031 Объявляет — else if (TabIdentifier == FName("LayoutRoundingTab"))
6033 Возвращает SNew(SDockTab) . Label( LOCTEXT("LayoutRoundingTab", "Layout Rounding") ) .Clipping(EWidgetClipping::ClipToBounds) [ SNew( SLayoutRoundingTest ) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) ]
6042 Объявляет — else if (TabIdentifier == FName("SplineTestTab"))
6044 Возвращает SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SUniformGridPanel) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) .SlotPadding(FMargin(10.0f)) +SUniformGridPanel::Slot(0,0) [ SNew(SBorder) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SSplineTest) .P0(FVector2f(64, 64)) .P1(FVector2f(256, 64)) .P2(FVector2f(64, 256)) .P3(FVector2f(256, 256)) ] ] + SUniformGridPanel::Slot(1, 0) [ SNew(SBorder) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SSplineTest) .P0(FVector2f(128 - 32, 32)) .P1(FVector2f(128 + 32, 128)) .P2(FVector2f(128 - 32, 128)) .P3(FVector2f(128 + 32, 32)) ] ] + SUniformGridPanel::Slot(0, 1) [ SNew(SBorder) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SSplineTest) .P0(FVector2f(64, 64)) .P1(FVector2f(256, 64)) .P2(FVector2f(256, 256)) .P3(FVector2f(64, 256)) ] ] + SUniformGridPanel::Slot(1, 1) [ SNew(SBorder) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SSplineTest) .P0(FVector2f(64, 64)) .P1(FVector2f(128, 128)) .P2(FVector2f(196, 196)) .P3(FVector2f(256, 256)) ] ] ]
6102 Объявляет — else if (TabIdentifier == FName("ElementTestsTab"))
6104 Возвращает SNew(SDockTab) . Label( LOCTEXT("ElementTestsTab", "Element Tests") ) . ToolTipText( LOCTEXT( "ElementTestsTabToolTip", "Switches to the Element Tests tab, which allows you to view various rendering-related features of Slate." ) ) .Clipping(EWidgetClipping::ClipToBounds) [ SNew( SElementTesting ) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) ]
6114 Объявляет — else if (TabIdentifier == FName("SplitterTestTab"))
6116 Возвращает SNew(SDockTab) .Label( LOCTEXT("SplitterTestTab", "Splitter Test") ) .ToolTipText( LOCTEXT( "SplitterTestTabToolTip", "Switches to the Splitter Test tab, which you can use to test splitters." ) ) .Clipping(EWidgetClipping::ClipToBounds) [ SNew( SSplitterTest ) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) ]
6126 Объявляет — else if (TabIdentifier == FName("MultiBoxTestTab"))
6128 Возвращает SNew(SDockTab) .Label( LOCTEXT("MultiBoxTextTab", "MultiBox Text") ) .ToolTipText( LOCTEXT( "MultiBoxTextTabToolTip", "Switches to the MultiBox tab, where you can test out MultiBoxes and MultiBlocks." ) ) .Clipping(EWidgetClipping::ClipToBounds) [ SNew( SMultiBoxTest ) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) ]
6138 Объявляет — else if (TabIdentifier == FName("ColorPickerTestTab"))
6140 Возвращает SNew(SDockTab) .Label( LOCTEXT("ColorPickerTestTab", "Color Picker Test") ) .ToolTipText( LOCTEXT( "ColorPickerTestTabToolTip", "Switches to the Color Picker tab, where you can test out the color picker." ) ) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SColorPickerTest) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) ]
6150 Объявляет — else if (TabIdentifier == "DPIScalingTest")
6152 Возвращает SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SDPIScalingTest) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) ]
6160 Объявляет — else if ( TabIdentifier == FName("InvalidationTest") )
6162 Возвращает SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SInvalidationTest) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) ]
6170 Объявляет — else if ( TabIdentifier == FName("GammaTest") )
6172 Возвращает SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SGammaTest) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) ]
6180 Объявляет — else if (TabIdentifier == FName("NotificationListTestTab"))
6182 Возвращает SNew(SDockTab) .Label( LOCTEXT("NotificationListTestTab", "Notification List Test") ) .ToolTipText( LOCTEXT( "NotificationListTestTabToolTip", "Switches to the Notification List tab, where you can test out the notification list." ) ) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SNotificationListTest) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) ]
6192 Объявляет — else if (TabIdentifier == FName("GridPanelTest"))
6194 Возвращает SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SGridPanelTest) .RenderTransform_Static(&::GetTestRenderTransform) .RenderTransformPivot_Static(&::GetTestRenderTransformPivot) ]
6202 Операция — else { ensure(false)
6205 Возвращает SNew(SDockTab)
```

<a id="sym-1167179"></a>

## SpawnResponsiveGrid

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 6209 · function

```
TSharedRef<SDockTab> SpawnResponsiveGrid(const FSpawnTabArgs & Args)
```

AST · строки 6209–6221

```
6211 Объявляет — TSharedRef<SDockTab> ResponsiveGridTab = SNew(SDockTab) .Label(LOCTEXT("ResponsiveGridTabLabel", "Responsive Grid"));
6215 Вызывает ResponsiveGridTab->SetContent ( SNew(SResponsiveGridPanelTestWidget) )
6220 Возвращает ResponsiveGridTab
```

<a id="sym-1167180"></a>

## SpawnTestSuite1

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 6234 · function

```
TSharedRef<SDockTab> SpawnTestSuite1(const FSpawnTabArgs & Args)
```

AST с фрагментами · строки 6234–6375

```
6236 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout( "TestSuite1_Layout" ) ->AddArea ( // The primary area will be restored and returned as a widget. // Unlike other areas it will not get its own window. // This allows the caller to explicitly place the primary area somewhere in the widget hierarchy. FTabManager::NewPrimaryArea() ->Split ( //The first cell in the primary area will be occupied by a stack of tabs. // They are all opened. FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab("LayoutExampleTab", ETabState::OpenedTab) ->AddTab("DocumentsTestTab", ETabState::OpenedTab) ) ->Split ( // We can subdivide a cell further by using an additional splitter FTabManager::NewSplitter() ->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient(0.8f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->AddTab("MultiBoxTestTab", ETabState::OpenedTab) ->AddTab("ResponsiveGrid", ETabState::OpenedTab) // The DocTest tab will be closed by default. ->AddTab("DocTest", ETabState::ClosedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.75f) #if PLATFORM_SUPPORTS_MULTIPLE_NATIVE_WINDOWS ->AddTab("TableViewTestTab", ETabState::OpenedTab) ->SetForegroundTab(FName("TableViewTestTab")) #endif ->AddTab("LayoutRoundingTab", ETabState::OpenedTab) ->AddTab("EditableTextTab", ETabState::OpenedTab) #if WITH_FANCY_TEXT ->AddTab("RichTextTab", ETabState::OpenedTab) ->AddTab("MultiLineEditTab", ETabState::OpenedTab) ->AddTab("RichEditableTextTab", ETabState::OpenedTab) ->AddTab("WebBrowserTab", ETabState::OpenedTab) #endif //WITH_FANCY_TEXT ) ) )
6286 Ветка препроцессора — #if PLATFORM_SUPPORTS_MULTIPLE_NATIVE_WINDOWS
6287   Операция — ->AddArea ( FTabManager::NewArea(320,240) ->SetWindow( FVector2D(600, 50), false ) ->Split ( FTabManager::NewStack() ->AddTab("SplitterTestTab", ETabState::ClosedTab) ) )
6302   Объявляет — TSharedRef<SDockTab> TestSuite1Tab = SNew(SDockTab) . TabRole( ETabRole::MajorTab ) . Label( LOCTEXT("TestSuite1TabLabel", "Test Suite 1") ) . ToolTipText( LOCTEXT( "TestSuite1TabToolTip", "The App for the first Test Suite." ) );
6309   Записывает в TestSuite1TabManager значение FGlobalTabmanager::Get()->NewTabManager(TestSuite1Tab)
6310   Вызывает TestSuite1TabManager->RegisterTabSpawner( "LayoutExampleTab", FOnSpawnTab::CreateStatic( &SpawnTab, FName("LayoutExampleTab") ) ) .SetDisplayName( NSLOCTEXT("TestSuite1", "LayoutExampleTab", "Layout Example") ) .SetGroup(TestSuiteMenu::SuiteTabs)
6314   Вызывает TestSuite1TabManager->RegisterTabSpawner( "SplitterTestTab", FOnSpawnTab::CreateStatic( &SpawnTab, FName("SplitterTestTab") ) ) .SetDisplayName( NSLOCTEXT("TestSuite1", "SplitterTestTab", "Splitter Test") ) .SetGroup(TestSuiteMenu::SuiteTabs)
6318   Вызывает TestSuite1TabManager->RegisterTabSpawner( "EditableTextTab", FOnSpawnTab::CreateStatic( &SpawnTab, FName("EditableTextTab") ) ) .SetDisplayName( NSLOCTEXT("TestSuite1", "EditableTextTab", "Editable Text Test") ) .SetGroup(TestSuiteMenu::SuiteTabs)
6322   Вызывает TestSuite1TabManager->RegisterTabSpawner( "RichTextTab", FOnSpawnTab::CreateStatic( &SpawnTab, FName("RichTextTab") ) ) .SetDisplayName( NSLOCTEXT("TestSuite1", "RichTextTab", "Rich Text Test") ) .SetGroup(TestSuiteMenu::SuiteTabs)
6326   Вызывает TestSuite1TabManager->RegisterTabSpawner( "MultiLineEditTab", FOnSpawnTab::CreateStatic( &SpawnTab, FName( "MultiLineEditTab" ) ) ) .SetDisplayName( NSLOCTEXT( "TestSuite1", "MultiLineEditTab", "Multiline Edit" ) ) .SetGroup( TestSuiteMenu::SuiteTabs )
6330   Вызывает TestSuite1TabManager->RegisterTabSpawner( "RichEditableTextTab", FOnSpawnTab::CreateStatic( &SpawnTab, FName("RichEditableTextTab") ) ) .SetDisplayName( NSLOCTEXT("TestSuite1", "RichEditableTextTab", "Rich Editable Text Test") ) .SetGroup(TestSuiteMenu::SuiteTabs)
6334   Вызывает TestSuite1TabManager->RegisterTabSpawner( "LayoutRoundingTab", FOnSpawnTab::CreateStatic( &SpawnTab, FName("LayoutRoundingTab") ) ) .SetDisplayName( NSLOCTEXT("TestSuite1", "LayoutRoundingTab", "Layout Rounding") ) .SetGroup(TestSuiteMenu::SuiteTabs)
6338   Вызывает TestSuite1TabManager->RegisterTabSpawner("ResponsiveGrid", FOnSpawnTab::CreateStatic(&SpawnResponsiveGrid)) .SetGroup(TestSuiteMenu::SuiteTabs)
6341   Вызывает TestSuite1TabManager->RegisterTabSpawner( "MultiBoxTestTab", FOnSpawnTab::CreateStatic( &SpawnTab, FName("MultiBoxTestTab") ) ) .SetDisplayName( NSLOCTEXT("TestSuite1", "MultiBoxTestTab", "MultiBox Test") ) .SetGroup(TestSuiteMenu::NestedCategory)
6345   Вызывает TestSuite1TabManager->RegisterTabSpawner( "TableViewTestTab", FOnSpawnTab::CreateStatic( &SpawnTab, FName("TableViewTestTab") ) ) .SetDisplayName( NSLOCTEXT("TestSuite1", "TableViewTestTab", "TableView Test") ) .SetGroup(TestSuiteMenu::NestedCategory)
6349   Вызывает TestSuite1TabManager->RegisterTabSpawner( "DocumentsTestTab", FOnSpawnTab::CreateStatic( &SpawnTab, FName("DocumentsTestTab") ) ) .SetDisplayName( NSLOCTEXT("TestSuite1", "DocumentsTestTab", "Document Spawner") )
6353   Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder( TSharedPtr<FUICommandList>() );
6354   Вызывает MenuBarBuilder.AddPullDownMenu( NSLOCTEXT("TestSuite", "WindowMenuLabel", "Window"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(TestSuite1TabManager.ToSharedRef(), &FTabManager::PopulateTabSpawnerMenu, TestSuiteMenu::MenuRoot))
6359   Вызывает TestSuite1Tab->SetContent ( SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ MenuBarBuilder.MakeWidget() ] +SVerticalBox::Slot() .FillHeight( 1.0f ) [ TestSuite1TabManager->RestoreFrom(Layout, Args.GetOwnerWindow() ).ToSharedRef() ] )
6374   Возвращает TestSuite1Tab
```

<a id="sym-1167181"></a>

## SpawnTestSuite2

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 6380 · function

```
TSharedRef<SDockTab> SpawnTestSuite2(const FSpawnTabArgs & Args)
```

AST · строки 6380–6468

```
6382 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout( "TestSuite2_Layout" ) ->AddArea ( FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->AddTab("AnimationTestTab", ETabState::OpenedTab) ->AddTab("ElementTestsTab", ETabState::OpenedTab) ->AddTab("ColorPickerTestTab", ETabState::OpenedTab) ->AddTab("NotificationListTestTab", ETabState::OpenedTab) ->AddTab("GridPanelTest", ETabState::OpenedTab) ->AddTab("DPIScalingTest", ETabState::OpenedTab) ->AddTab("InvalidationTest", ETabState::OpenedTab) ->AddTab("GammaTest", ETabState::OpenedTab) ->AddTab("SplineTestTab", ETabState::OpenedTab) ) );
6401 Объявляет — TSharedRef<SDockTab> TestSuite2Tab = SNew(SDockTab) . TabRole( ETabRole::MajorTab ) . Label( LOCTEXT("TestSuite2TabLabel", "Test Suite 2") ) . ToolTipText( LOCTEXT("TestSuite2TabToolTip", "The App for the first Test Suite." ) );
6407 Записывает в TestSuite2TabManager значение FGlobalTabmanager::Get()->NewTabManager( TestSuite2Tab )
6409 Вызывает TestSuite2TabManager->RegisterTabSpawner( "AnimationTestTab", FOnSpawnTab::CreateStatic( &SpawnTab, FName("AnimationTestTab") ) ) .SetDisplayName( NSLOCTEXT("TestSuite2", "AnimationTestTab", "Animation Test") ) .SetGroup(TestSuiteMenu::SuiteTabs)
6413 Вызывает TestSuite2TabManager->RegisterTabSpawner("SplineTestTab", FOnSpawnTab::CreateStatic(&SpawnTab, FName("SplineTestTab"))) .SetDisplayName(NSLOCTEXT("TestSuite2", "SplineTestTab", "Spline Test")) .SetGroup(TestSuiteMenu::SuiteTabs)
6417 Вызывает TestSuite2TabManager->RegisterTabSpawner( "ElementTestsTab", FOnSpawnTab::CreateStatic( &SpawnTab, FName("ElementTestsTab") ) ) .SetDisplayName( NSLOCTEXT("TestSuite2", "ElementTestsTab", "Elements Test") ) .SetGroup(TestSuiteMenu::SuiteTabs)
6421 Вызывает TestSuite2TabManager->RegisterTabSpawner( "ColorPickerTestTab", FOnSpawnTab::CreateStatic( &SpawnTab, FName("ColorPickerTestTab") ) ) .SetDisplayName( NSLOCTEXT("TestSuite2", "ColorPickerTestTab", "Color Picker Test") ) .SetGroup(TestSuiteMenu::SuiteTabs)
6425 Вызывает TestSuite2TabManager->RegisterTabSpawner( "NotificationListTestTab", FOnSpawnTab::CreateStatic( &SpawnTab, FName("NotificationListTestTab") ) ) .SetDisplayName( NSLOCTEXT("TestSuite2", "NotificationListTestTab", "Notifications Test") ) .SetGroup(TestSuiteMenu::SuiteTabs)
6429 Вызывает TestSuite2TabManager->RegisterTabSpawner( "GridPanelTest", FOnSpawnTab::CreateStatic( &SpawnTab, FName("GridPanelTest") ) ) .SetDisplayName( NSLOCTEXT("TestSuite2", "GridPanelTest", "Grid Panel") ) .SetGroup(TestSuiteMenu::SuiteTabs)
6433 Вызывает TestSuite2TabManager->RegisterTabSpawner( "DPIScalingTest", FOnSpawnTab::CreateStatic( &SpawnTab, FName("DPIScalingTest") ) ) .SetDisplayName( NSLOCTEXT("TestSuite2", "DPIScalingTest", "DPI Scaling") ) .SetGroup(TestSuiteMenu::SuiteTabs)
6437 Вызывает TestSuite2TabManager->RegisterTabSpawner("InvalidationTest", FOnSpawnTab::CreateStatic(&SpawnTab, FName("InvalidationTest"))) .SetDisplayName(NSLOCTEXT("TestSuite2", "InvalidationTest", "Invalidation")) .SetGroup(TestSuiteMenu::SuiteTabs)
6441 Вызывает TestSuite2TabManager->RegisterTabSpawner("GammaTest", FOnSpawnTab::CreateStatic(&SpawnTab, FName("GammaTest"))) .SetDisplayName(NSLOCTEXT("TestSuite2", "GammaTest", "Gamma")) .SetGroup(TestSuiteMenu::SuiteTabs)
6446 Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder( TSharedPtr<FUICommandList>() );
6447 Вызывает MenuBarBuilder.AddPullDownMenu( NSLOCTEXT("TestSuite", "WindowMenuLabel", "Window"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(TestSuite2TabManager.ToSharedRef(), &FTabManager::PopulateTabSpawnerMenu, TestSuiteMenu::MenuRoot))
6452 Вызывает TestSuite2Tab->SetContent ( SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ MenuBarBuilder.MakeWidget() ] +SVerticalBox::Slot() .FillHeight( 1.0f ) [ TestSuite2TabManager->RestoreFrom( Layout, Args.GetOwnerWindow() ).ToSharedRef() ] )
6467 Возвращает TestSuite2Tab
```

<a id="sym-1167182"></a>

## SpawnRenderTransformManipulator

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 6470 · function

```
TSharedRef<SDockTab> SpawnRenderTransformManipulator(const FSpawnTabArgs & Args)
```

AST · строки 6470–6484

```
6472 Объявляет — TSharedRef<SDockTab> RenderTransformManipulatorTab = SNew(SDockTab) .TabRole(ETabRole::MajorTab) .Label(LOCTEXT("RenderTransformTabLabel", "Render Transform")) .ToolTipText(LOCTEXT("RenderTransformTabToolTip", "Allows manipulating the render transform of all test tabs at a global level."));
6478 Вызывает RenderTransformManipulatorTab->SetContent ( SNew( SRenderTransformManipulatorWidget ) )
6483 Возвращает RenderTransformManipulatorTab
```

<a id="sym-1167183"></a>

## SpawnWidgetGallery

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 6486 · function

```
TSharedRef<SDockTab> SpawnWidgetGallery(const FSpawnTabArgs & Args)
```

AST · строки 6486–6496

```
6488 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(LOCTEXT("WidgetGalleryTab", "Widget Gallery")) .ToolTipText(LOCTEXT("WidgetGalleryTabTextToolTip", "Switch to the widget gallery.")) .Clipping(EWidgetClipping::ClipToBounds) [ MakeWidgetGallery() ]
```

<a id="sym-1167184"></a>

## RestoreSlateTestSuite

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 6498 · function

```
void RestoreSlateTestSuite()
```

AST с фрагментами · строки 6498–6552

```
6501 Вызывает FModuleManager::LoadModuleChecked<ISlateReflectorModule>("SlateReflector")
6503 Вызывает FTestStyle::ResetToDefault()
6505 Вызывает FGlobalTabmanager::Get()->RegisterTabSpawner("TestSuite1", FOnSpawnTab::CreateStatic( &SpawnTestSuite1 ) )
6506 Вызывает FGlobalTabmanager::Get()->RegisterTabSpawner("TestSuite2", FOnSpawnTab::CreateStatic( &SpawnTestSuite2 ) )
6507 Вызывает FGlobalTabmanager::Get()->RegisterTabSpawner("RenderTransformManipulator", FOnSpawnTab::CreateStatic(&SpawnRenderTransformManipulator))
6508 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner("WidgetGalleryTab", FOnSpawnTab::CreateStatic(&SpawnWidgetGallery)) .SetDisplayName(LOCTEXT("WidgetGalleryTab", "Widget Gallery")) .SetGroup(TestSuiteMenu::MenuRoot)
6512 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout( "SlateTestSuite_Layout" ) ->AddArea ( FTabManager::NewArea(1600, 1200) #if PLATFORM_MAC ->SetWindow( FVector2D(420, 32), false ) #else ->SetWindow( FVector2D(420, 10), false ) #endif ->Split ( FTabManager::NewStack() ->AddTab( "TestSuite2", ETabState::OpenedTab ) ->AddTab( "TestSuite1", ETabState::OpenedTab ) ->AddTab("RenderTransformManipulator", ETabState::OpenedTab) ->AddTab("WidgetGalleryTab", ETabState::OpenedTab) ->SetForegroundTab(FName("TestSuite1")) ) )
6531 Ветка препроцессора — #if PLATFORM_SUPPORTS_MULTIPLE_NATIVE_WINDOWS
6532   Операция — ->AddArea ( // This area will get a 400x600 window at 10,10 FTabManager::NewArea(400, 600) #if PLATFORM_MAC ->SetWindow( FVector2D(10, 32), false ) #else ->SetWindow( FVector2D(10, 10), false ) #endif ->Split ( // The area contains a single tab with the widget reflector. FTabManager::NewStack()->AddTab( "WidgetReflector", ETabState::OpenedTab ) ) )
6548 Операция — ;
6551 Вызывает FGlobalTabmanager::Get()->RestoreFrom( Layout, TSharedPtr<SWindow>() )
```

<a id="sym-1167185"></a>

## MakeSplitterTest

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 6554 · function

```
void MakeSplitterTest()
```

AST · строки 6554–6564

```
6556 Объявляет — TSharedRef<SWindow> TestWindow = SNew(SWindow) .ClientSize(FVector2D(640,480)) .AutoCenter(EAutoCenter::PrimaryWorkArea) [ SNew(SSplitterTest) ];
6563 Вызывает FSlateApplication::Get().AddWindow( TestWindow )
```

<a id="sym-1167186"></a>

## SWizard::CanShowPage

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 19 · function

```
bool SWizard::CanShowPage(int32 PageIndex) const
```

AST · строки 19–27

```
21 Если (Pages.IsValidIndex(PageIndex))
23   Возвращает Pages[PageIndex].CanShow()
26 Возвращает false
```

<a id="sym-1167187"></a>

## SWizard::Construct

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 29 · function

```
void SWizard::Construct(const FArguments & InArgs)
```

AST · строки 29–244

```
31 Записывает в DesiredSize значение InArgs._DesiredSize.Get()
32 Записывает в OnCanceled значение InArgs._OnCanceled
33 Записывает в OnFinished значение InArgs._OnFinished
34 Записывает в OnFirstPageBackClicked значение InArgs._OnFirstPageBackClicked
35 Записывает в bShowHistoryButtons значение InArgs._ShowHistoryButtons
37 Объявляет — TSharedPtr<SVerticalBox> PageListBox;
38 Объявляет — TSharedPtr< SUniformGridPanel > ButtonGrid;
40 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(10.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(BreadcrumbTrail, SBreadcrumbTrail<int32>) .OnCrumbClicked(this, &SWizard::HandleBreadcrumbClicked) .Visibility(InArgs._ShowBreadcrumbs ? EVisibility::Visible : EVisibility::Collapsed) ] + SVerticalBox::Slot() .AutoHeight() .Padding(InArgs._ShowBreadcrumbs ? FMargin(0, 10, 0, 0) : FMargin(0)) [ SNew(STextBlock) .TextStyle(InArgs._PageTitleTextStyle) .Text(this, &SWizard::HandleGetPageTitle) .Visibility(InArgs._ShowPageTitle ? EVisibility::Visible : EVisibility::Collapsed) ] + SVerticalBox::Slot() .FillHeight(1.0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 20.0f, 0.0f) [ SAssignNew(PageListBox, SVerticalBox) .Visibility(InArgs._ShowPageList ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .FillWidth(1.0f) [ // widget switcher SAssignNew(WidgetSwitcher, SWidgetSwitcher) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0) [ InArgs._PageFooter.Widget ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(0.0f, 10.0f, 0.0f, 0.0f) [ SAssignNew(ButtonGrid, SUniformGridPanel) .SlotPadding(FCoreStyle::Get().GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FCoreStyle::Get().GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FCoreStyle::Get().GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ // 'Prev' button SNew(SButton) .ButtonStyle(InArgs._ButtonStyle) .TextStyle(InArgs._ButtonTextStyle) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FCoreStyle::Get().GetMargin("StandardDialog.ContentPadding")) .IsEnabled(this, &SWizard::HandlePrevButtonIsEnabled) .OnClicked(this, &SWizard::HandlePrevButtonClicked) .Visibility(this, &SWizard::HandlePrevButtonVisibility) .ToolTipText(LOCTEXT("PrevButtonTooltip", "Go back to the previous step")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Wizard.BackIcon")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(InArgs._ButtonTextStyle) .Text(LOCTEXT("PrevButtonLabel", "Back")) ] ] ] + SUniformGridPanel::Slot(1, 0) [ // 'Next' button SNew(SButton) .ButtonStyle(InArgs._FinishButtonStyle) .TextStyle(InArgs._ButtonTextStyle) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FCoreStyle::Get().GetMargin("StandardDialog.ContentPadding")) .IsEnabled(this, &SWizard::HandleNextButtonIsEnabled) .OnClicked(this, &SWizard::HandleNextButtonClicked) .Visibility(this, &SWizard::HandleNextButtonVisibility) .ToolTipText(LOCTEXT("NextButtonTooltip", "Go to the next step")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(InArgs._ButtonTextStyle) .Text(LOCTEXT("NextButtonLabel", "Next")) ] +SHorizontalBox::Slot() .Padding(2.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Wizard.NextIcon")) ] ] ] + SUniformGridPanel::Slot(2,0) [ // 'Finish' button SAssignNew(FinishButton, SButton) .ButtonStyle(InArgs._FinishButtonStyle) .TextStyle(InArgs._ButtonTextStyle) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FCoreStyle::Get().GetMargin("StandardDialog.ContentPadding")) .IsEnabled(InArgs._CanFinish) .OnClicked(this, &SWizard::HandleFinishButtonClicked) .ToolTipText(InArgs._FinishButtonToolTip) .Text(InArgs._FinishButtonText) ] ] ] ]
192 Если (InArgs._ShowCancelButton)
194   Операция — ButtonGrid->AddSlot(3, 0) [ // cancel button SNew(SButton) .ButtonStyle(InArgs._CancelButtonStyle) .TextStyle(InArgs._ButtonTextStyle) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FCoreStyle::Get().GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SWizard::HandleCancelButtonClicked) .ToolTipText(LOCTEXT("CancelButtonTooltip", "Cancel this wizard")) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) ]
210 Цикл — for (int32 SlotIndex = 0; SlotIndex < InArgs.Slots.Num(); ++SlotIndex)
212   Объявляет — FWizardPage* Page = InArgs.Slots[SlotIndex];
214   Вызывает Pages.Add(Page)
216   Если (InArgs._ShowPageList)
218     Операция — PageListBox->AddSlot() .AutoHeight() [ SNew(SCheckBox) .IsChecked(this, &SWizard::HandlePageButtonIsChecked, SlotIndex) .IsEnabled(this, &SWizard::HandlePageButtonIsEnabled, SlotIndex) .OnCheckStateChanged(this, &SWizard::HandlePageButtonCheckStateChanged, SlotIndex) .Padding(FMargin(8.0f, 4.0f, 24.0f, 4.0f)) .Style(&FCoreStyle::Get().GetWidgetStyle< FCheckBoxStyle >("ToggleButtonCheckbox")) [ Page->GetButtonContent() ] ]
233   Операция — WidgetSwitcher->AddSlot() [ Page->GetPageContent() ]
239 Записывает в OnGetNextPageIndex значение InArgs._OnGetNextPageIndex
240 Записывает в OnTryToMoveToPage значение InArgs._OnTryToMoveToPage
242 Вызывает WidgetSwitcher->SetActiveWidgetIndex(INDEX_NONE)
243 Вызывает ShowPage(InArgs._InitialPageIndex.Get())
```

<a id="sym-1167188"></a>

## SWizard::ShowPage

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 246 · function

```
void SWizard::ShowPage(int32 PageIndex)
```

AST · строки 246–274

```
248 Объявляет — int32 ActivePageIndex = WidgetSwitcher->GetActiveWidgetIndex();
250 Если (Pages.IsValidIndex(ActivePageIndex))
252   Вызывает Pages[ActivePageIndex].OnLeave().ExecuteIfBound()
255 Если (Pages.IsValidIndex(PageIndex) && Pages[PageIndex].CanShow())
257   Вызывает WidgetSwitcher->SetActiveWidgetIndex(PageIndex)
260   Вызывает Pages[PageIndex].OnEnter().ExecuteIfBound()
262 Иначе
262   Если (Pages.IsValidIndex(0) && Pages[0].CanShow())
264     Вызывает WidgetSwitcher->SetActiveWidgetIndex(0)
267     Вызывает Pages[0].OnEnter().ExecuteIfBound()
269   Иначе
271     Вызывает ensure(false)
272     Вызывает WidgetSwitcher->SetActiveWidgetIndex(INDEX_NONE)
```

<a id="sym-1167189"></a>

## SWizard::ComputeDesiredSize

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 280 · function

```
FVector2D SWizard::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 280–288

```
282 Если (DesiredSize.IsZero())
284   Возвращает SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier)
287 Возвращает DesiredSize
```

<a id="sym-1167190"></a>

## SWizard::HandleCancelButtonClicked

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 294 · function

```
FReply SWizard::HandleCancelButtonClicked()
```

AST · строки 294–299

```
296 Вызывает OnCanceled.ExecuteIfBound()
298 Возвращает FReply::Handled()
```

<a id="sym-1167191"></a>

## SWizard::HandleFinishButtonClicked

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 302 · function

```
FReply SWizard::HandleFinishButtonClicked()
```

AST · строки 302–307

```
304 Вызывает OnFinished.ExecuteIfBound()
306 Возвращает FReply::Handled()
```

<a id="sym-1167192"></a>

## SWizard::GetNextPageIndex

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 309 · function

```
int32 SWizard::GetNextPageIndex() const
```

AST · строки 309–320

```
311 Объявляет — int32 ActivePage = WidgetSwitcher->GetActiveWidgetIndex();
312 Объявляет — int32 NextPage = ActivePage + 1;
314 Если (OnGetNextPageIndex.IsBound())
316   Записывает в NextPage значение OnGetNextPageIndex.Execute(ActivePage)
319 Возвращает NextPage
```

<a id="sym-1167193"></a>

## SWizard::GetPrevPageIndex

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 322 · function

```
int32 SWizard::GetPrevPageIndex() const
```

AST · строки 322–333

```
324 Объявляет — TArray<int32> PageHistory;
325 Вызывает BreadcrumbTrail->GetAllCrumbData(PageHistory)
327 Если (PageHistory.Num() < 1)
329   Возвращает INDEX_NONE
332 Возвращает PageHistory[PageHistory.Num() - 1]
```

<a id="sym-1167194"></a>

## SWizard::AdvanceToPage

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 335 · function

```
void SWizard::AdvanceToPage(int32 PageIndex)
```

AST · строки 335–349

```
337 Объявляет — int32 CurrentPage = GetCurrentPageIndex();
338 Если (CurrentPage != INDEX_NONE)
340   Вызывает BreadcrumbTrail->PushCrumb(Pages[CurrentPage].GetName(), CurrentPage)
343 Если (OnTryToMoveToPage.IsBound())
345   Записывает в PageIndex значение OnTryToMoveToPage.Execute(PageIndex)
348 Вызывает ShowPage(PageIndex)
```

<a id="sym-1167195"></a>

## SWizard::GetWidgetToFocusOnActivate

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 351 · function

```
TSharedPtr<SWidget> SWizard::GetWidgetToFocusOnActivate()
```

AST · строки 351–354

```
353 Возвращает FinishButton
```

<a id="sym-1167196"></a>

## SWizard::HandleNextButtonClicked

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 356 · function

```
FReply SWizard::HandleNextButtonClicked()
```

AST · строки 356–362

```
358 Объявляет — int32 NextPage = GetNextPageIndex();
359 Вызывает AdvanceToPage(NextPage)
361 Возвращает FReply::Handled()
```

<a id="sym-1167197"></a>

## SWizard::HandleNextButtonIsEnabled

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 364 · function

```
bool SWizard::HandleNextButtonIsEnabled() const
```

AST · строки 364–373

```
366 Если (!bShowHistoryButtons)
368   Возвращает false
371 Объявляет — int32 NextPage = GetNextPageIndex();
372 Возвращает CanShowPage(NextPage)
```

<a id="sym-1167198"></a>

## SWizard::HandleNextButtonVisibility

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 375 · function

```
EVisibility SWizard::HandleNextButtonVisibility() const
```

AST · строки 375–389

```
377 Если (!bShowHistoryButtons)
379   Возвращает EVisibility::Collapsed
382 Объявляет — int32 NextPage = GetNextPageIndex();
383 Если (Pages.IsValidIndex(NextPage))
385   Возвращает EVisibility::Visible
388 Возвращает EVisibility::Hidden
```

<a id="sym-1167199"></a>

## SWizard::HandlePageButtonCheckStateChanged

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 391 · function

```
void SWizard::HandlePageButtonCheckStateChanged(ECheckBoxState NewState,int32 PageIndex)
```

AST · строки 391–397

```
393 Если (NewState == ECheckBoxState::Checked)
395   Вызывает ShowPage(PageIndex)
```

<a id="sym-1167200"></a>

## SWizard::HandlePageButtonIsChecked

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 399 · function

```
ECheckBoxState SWizard::HandlePageButtonIsChecked(int32 PageIndex) const
```

AST · строки 399–407

```
401 Если (PageIndex == WidgetSwitcher->GetActiveWidgetIndex())
403   Возвращает ECheckBoxState::Checked
406 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1167201"></a>

## SWizard::HandlePageButtonIsEnabled

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 409 · function

```
bool SWizard::HandlePageButtonIsEnabled(int32 PageIndex) const
```

Возвращает результат CanShowPage с аргументами PageIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает CanShowPage(PageIndex)
```

<a id="sym-1167202"></a>

## SWizard::HandlePrevButtonClicked

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 414 · function

```
FReply SWizard::HandlePrevButtonClicked()
```

AST · строки 414–426

```
416 Если ( WidgetSwitcher->GetActiveWidgetIndex() == 0 && OnFirstPageBackClicked.IsBound() )
418   Возвращает OnFirstPageBackClicked.Execute()
421 Объявляет — int32 PrevPage = GetPrevPageIndex();
422 Вызывает ShowPage(PrevPage)
423 Вызывает BreadcrumbTrail->PopCrumb()
425 Возвращает FReply::Handled()
```

<a id="sym-1167203"></a>

## SWizard::HandlePrevButtonIsEnabled

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 428 · function

```
bool SWizard::HandlePrevButtonIsEnabled() const
```

AST · строки 428–437

```
430 Если (bShowHistoryButtons && WidgetSwitcher->GetActiveWidgetIndex() == 0 && OnFirstPageBackClicked.IsBound())
432   Возвращает true
435 Объявляет — int32 PrevPage = GetPrevPageIndex();
436 Возвращает CanShowPage(PrevPage)
```

<a id="sym-1167204"></a>

## SWizard::HandlePrevButtonVisibility

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 439 · function

```
EVisibility SWizard::HandlePrevButtonVisibility() const
```

AST · строки 439–453

```
441 Если (!bShowHistoryButtons)
443   Возвращает EVisibility::Collapsed
446 Объявляет — int32 PrevPage = GetPrevPageIndex();
447 Если (PrevPage != INDEX_NONE || OnFirstPageBackClicked.IsBound())
449   Возвращает EVisibility::Visible
452 Возвращает EVisibility::Hidden
```

<a id="sym-1167205"></a>

## SWizard::GetNumPages

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 455 · function

```
int32 SWizard::GetNumPages() const
```

Возвращает результат WidgetSwitcher->GetNumWidgets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает WidgetSwitcher->GetNumWidgets()
```

<a id="sym-1167206"></a>

## SWizard::GetCurrentPageIndex

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 460 · function

```
int32 SWizard::GetCurrentPageIndex() const
```

Возвращает результат WidgetSwitcher->GetActiveWidgetIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает WidgetSwitcher->GetActiveWidgetIndex()
```

<a id="sym-1167207"></a>

## SWizard::GetPageIndex

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 465 · function

```
int32 SWizard::GetPageIndex(const TSharedPtr<SWidget> & PageWidget) const
```

AST · строки 465–473

```
467 Если (!PageWidget.IsValid())
469   Возвращает INDEX_NONE
472 Возвращает WidgetSwitcher->GetWidgetIndex(PageWidget.ToSharedRef())
```

<a id="sym-1167208"></a>

## SWizard::HandleBreadcrumbClicked

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 475 · function

```
void SWizard::HandleBreadcrumbClicked(const int32 & PageIndex)
```

AST · строки 475–486

```
477 Объявляет — int32 CurrentCrumb = BreadcrumbTrail->PeekCrumb();
478 Цикл с условием — while (CurrentCrumb != PageIndex)
480   Вызывает BreadcrumbTrail->PopCrumb()
481   Записывает в CurrentCrumb значение BreadcrumbTrail->PeekCrumb()
484 Вызывает BreadcrumbTrail->PopCrumb()
485 Вызывает ShowPage(PageIndex)
```

<a id="sym-1167209"></a>

## SWizard::HandleGetPageTitle

Source/Runtime/AppFramework/Private/Widgets/Workflow/SWizard.cpp, строка 488 · function

```
FText SWizard::HandleGetPageTitle() const
```

AST · строки 488–496

```
490 Объявляет — int32 PageIndex = GetCurrentPageIndex();
491 Если (Pages.IsValidIndex(PageIndex))
493   Возвращает Pages[PageIndex].GetName()
495 Возвращает FText::GetEmpty()
```

<a id="sym-1167210"></a>

## SColorGradingPicker::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 42 · prototype

```
SColorGradingPicker::DECLARE_MULTICAST_DELEGATE_FourParams(FOnNumericEntryBoxDynamicSliderMinMaxValueChanged,float,TWeakPtr<SWidget>,bool,bool)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNumericEntryBoxDynamicSliderMinMaxValueChanged,float,TWeakPtr<SWidget>,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1167211"></a>

## SColorGradingPicker::DECLARE_DELEGATE_TwoParams

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 45 · prototype

```
SColorGradingPicker::DECLARE_DELEGATE_TwoParams(FOnColorGradingPickerValueChanged,FVector4 &,bool)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColorGradingPickerValueChanged,FVector4 &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1167212"></a>

## SColorGradingPicker::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 48 · function

```
SColorGradingPicker::SLATE_BEGIN_ARGS(SColorGradingPicker)
```

AST · строки 48–60

```
49 Инициализирует — : _AllowSpin(true) , _SupportDynamicSliderMaxValue(false) , _SupportDynamicSliderMinValue(false) , _MainDelta(0.01f) , _MainShiftMultiplier(10.f) , _MainCtrlMultiplier(0.1f) PRAGMA_DISABLE_DEPRECATION_WARNINGS , _ColorGradingModes(EColorGradingModes::Saturation) PRAGMA_ENABLE_DEPRECATION_WARNINGS , _OnColorCommitted() , _OnQueryCurrentColor()
60 Пустое тело функции.
```

<a id="sym-1167213"></a>

## SColorGradingPicker::SLATE_ARGUMENT

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 62 · prototype

```
SColorGradingPicker::SLATE_ARGUMENT(TOptional<float>,ValueMin)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1167214"></a>

## SColorGradingPicker::Construct

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 120 · prototype

```
void SColorGradingPicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166673)

Комментарий исходника

```
Construct the widget

@param InArgs Declaration from which to construct the widget.
```

<a id="sym-1167215"></a>

## SColorGradingPicker::GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 122 · function

```
FOnNumericEntryBoxDynamicSliderMinMaxValueChanged & SColorGradingPicker::GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate()
```

Границы Ctags · строки 122–122

```
122 Возвращает OnNumericEntryBoxDynamicSliderMaxValueChanged
```

<a id="sym-1167216"></a>

## SColorGradingPicker::GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 123 · function

```
FOnNumericEntryBoxDynamicSliderMinMaxValueChanged & SColorGradingPicker::GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate()
```

Границы Ctags · строки 123–123

```
123 Возвращает OnNumericEntryBoxDynamicSliderMinValueChanged
```

<a id="sym-1167217"></a>

## SColorGradingPicker::OnDynamicSliderMaxValueChanged

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 126 · prototype

```
void SColorGradingPicker::OnDynamicSliderMaxValueChanged(float NewMaxSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfHigher)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166688)

Комментарий исходника

```
Callback when the max/min spinner value are changed (only apply if SupportDynamicSliderMaxValue or SupportDynamicSliderMinValue are true)
```

<a id="sym-1167218"></a>

## SColorGradingPicker::OnDynamicSliderMinValueChanged

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 127 · prototype

```
void SColorGradingPicker::OnDynamicSliderMinValueChanged(float NewMinSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfLower)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166689)

<a id="sym-1167219"></a>

## SColorGradingPicker::TransformLinearColorRangeToColorGradingRange

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 131 · prototype

```
void SColorGradingPicker::TransformLinearColorRangeToColorGradingRange(FVector4 & VectorValue) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166683)

<a id="sym-1167220"></a>

## SColorGradingPicker::TransformColorGradingRangeToLinearColorRange

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 132 · prototype

```
void SColorGradingPicker::TransformColorGradingRangeToLinearColorRange(FVector4 & VectorValue) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166684)

<a id="sym-1167221"></a>

## SColorGradingPicker::TransformColorGradingRangeToLinearColorRange

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 133 · prototype

```
void SColorGradingPicker::TransformColorGradingRangeToLinearColorRange(float & FloatValue)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166685)

<a id="sym-1167222"></a>

## SColorGradingPicker::OnGetMainValue

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 135 · prototype

```
TOptional<float> SColorGradingPicker::OnGetMainValue() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166682)

<a id="sym-1167223"></a>

## SColorGradingPicker::OnMainValueChanged

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 136 · prototype

```
void SColorGradingPicker::OnMainValueChanged(float InValue,bool ShouldCommitValueChanges)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166680)

<a id="sym-1167224"></a>

## SColorGradingPicker::OnMainValueCommitted

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 137 · prototype

```
void SColorGradingPicker::OnMainValueCommitted(float InValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166681)

<a id="sym-1167225"></a>

## SColorGradingPicker::GetCurrentLinearColor

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 139 · prototype

```
FLinearColor SColorGradingPicker::GetCurrentLinearColor()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166686)

<a id="sym-1167226"></a>

## SColorGradingPicker::IsEntryBoxEnabled

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 141 · prototype

```
bool SColorGradingPicker::IsEntryBoxEnabled() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166674)

<a id="sym-1167227"></a>

## SColorGradingPicker::HandleCurrentColorValueChanged

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 144 · prototype

```
void SColorGradingPicker::HandleCurrentColorValueChanged(const FLinearColor & NewValue,bool ShouldCommitValueChanges)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166687)

Комментарий исходника

```
Callback for value changes in the color spectrum picker.
```

<a id="sym-1167228"></a>

## SColorGradingPicker::HandleColorWheelMouseCaptureBegin

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 146 · prototype

```
void SColorGradingPicker::HandleColorWheelMouseCaptureBegin(const FLinearColor & InValue)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166675)

<a id="sym-1167229"></a>

## SColorGradingPicker::HandleColorWheelMouseCaptureEnd

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 147 · prototype

```
void SColorGradingPicker::HandleColorWheelMouseCaptureEnd(const FLinearColor & InValue)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166676)

<a id="sym-1167230"></a>

## SColorGradingPicker::OnBeginSliderMovement

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 149 · prototype

```
void SColorGradingPicker::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166677)

<a id="sym-1167231"></a>

## SColorGradingPicker::OnEndSliderMovement

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 150 · prototype

```
void SColorGradingPicker::OnEndSliderMovement(float NewValue)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166678)

<a id="sym-1167232"></a>

## SColorGradingPicker::AdjustRatioValue

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorGradingPicker.h, строка 151 · prototype

```
void SColorGradingPicker::AdjustRatioValue(FVector4 & NewValue)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166679)

<a id="sym-1167233"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 25 · prototype

```
DECLARE_DELEGATE_OneParam(FOnColorPickerCancelled,FLinearColor)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColorPickerCancelled,FLinearColor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1167234"></a>

## FColorChannels::FColorChannels

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 68 · function

```
FColorChannels::FColorChannels()
```

AST · строки 68–71

```
70 Записывает в Red значение Green = Blue = Alpha = nullptr
```

<a id="sym-1167235"></a>

## SColorPicker::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 89 · function

```
SColorPicker::SLATE_BEGIN_ARGS(SColorPicker)
```

AST · строки 89–109

```
90 Инициализирует — : _TargetColorAttribute(FLinearColor(ForceInit)) , _ColorWheelBrush(FCoreStyle::Get().GetBrush("ColorWheel.HueValueCircle")) , _UseAlpha(true) , _OnlyRefreshOnMouseUp(false) , _OnlyRefreshOnOk(false) , _OnColorCommitted() , _PreColorCommitted() , _OnColorPickerCancelled() , _OnColorPickerWindowClosed() , _OnInteractivePickBegin() , _OnInteractivePickEnd() , _ParentWindow() , _DisplayGamma(2.2f) , _sRGBOverride() , _DisplayInlineVersion(false) , _OverrideColorPickerCreation(false) , _ExpandAdvancedSection(false) , _ClampValue(false) , _OptionalOwningDetailsView(nullptr)
109 Пустое тело функции.
```

<a id="sym-1167236"></a>

## SColorPicker::SLATE_ATTRIBUTE

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 112 · prototype

```
SColorPicker::SLATE_ATTRIBUTE(FLinearColor,TargetColorAttribute)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The color that is being targeted as a TAttribute
```

<a id="sym-1167237"></a>

## SColorPicker::~SColorPicker

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 187 · prototype

```
SColorPicker::~SColorPicker()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166690)

Комментарий исходника

```
Destructor.
```

<a id="sym-1167238"></a>

## SColorPicker::Construct

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 196 · prototype

```
void SColorPicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166691)

Комментарий исходника

```
Construct the widget

@param InArgs Declaration from which to construct the widget.
```

<a id="sym-1167239"></a>

## SColorPicker::GetOptionalOwningDetailsView

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 199 · function

```
TSharedPtr<SWidget> SColorPicker::GetOptionalOwningDetailsView()
```

AST · строки 199–209

```
201 Если (OptionalOwningDetailsView.IsValid())
203   Возвращает OptionalOwningDetailsView.Pin()
205 Иначе
207   Возвращает nullptr
```

<a id="sym-1167240"></a>

## SColorPicker::DECLARE_DELEGATE_OneParam

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 212 · prototype

```
SColorPicker::DECLARE_DELEGATE_OneParam(FOnColorPickerCreationOverride,const TSharedRef<SColorPicker> &)
```

Явное объявление · строки 212–212

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColorPickerCreationOverride,const TSharedRef<SColorPicker> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1167241"></a>

## SColorPicker::DECLARE_DELEGATE

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 216 · prototype

```
SColorPicker::DECLARE_DELEGATE(FOnColorPickerDestructionOverride)
```

Явное объявление · строки 216–216

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColorPickerDestructionOverride). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1167242"></a>

## SColorPicker::CreateStandaloneEyeDropperButton

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 236 · prototype

```
TSharedRef<SButton> SColorPicker::CreateStandaloneEyeDropperButton(const FEyeDropperButtonArgs & InArgs)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166698)

Комментарий исходника

```
Creates a standalone eye dropper button that functions identically to the button within the color picker
```

<a id="sym-1167243"></a>

## SColorPicker::BackupColors

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 241 · prototype

```
void SColorPicker::BackupColors()
```

Комментарий исходника

```
Backup all the colors that are being modified
```

<a id="sym-1167244"></a>

## SColorPicker::ApplyNewTargetColor

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 243 · prototype

```
bool SColorPicker::ApplyNewTargetColor(bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166699)

<a id="sym-1167245"></a>

## SColorPicker::GenerateDefaultColorPickerContent

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 245 · prototype

```
void SColorPicker::GenerateDefaultColorPickerContent(bool bAdvancedSectionExpanded)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 119](symbols-1167.md#sym-1166691)

<a id="sym-1167246"></a>

## SColorPicker::GenerateInlineColorPickerContent

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 246 · prototype

```
void SColorPicker::GenerateInlineColorPickerContent()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166694)

<a id="sym-1167247"></a>

## SColorPicker::GetCurrentColor

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 248 · function

```
FLinearColor SColorPicker::GetCurrentColor() const
```

AST · строки 248–251

```
250 Возвращает CurrentColorHSV
```

<a id="sym-1167248"></a>

## SColorPicker::DiscardColor

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 254 · prototype

```
void SColorPicker::DiscardColor()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166695)

Комментарий исходника

```
Calls the user defined delegate for when the color changes are discarded
```

<a id="sym-1167249"></a>

## SColorPicker::SetNewTargetColorRGB

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 257 · prototype

```
bool SColorPicker::SetNewTargetColorRGB(const FLinearColor & NewValue,bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166697)

Комментарий исходника

```
Sets new color in ether RGB or HSV
```

<a id="sym-1167250"></a>

## SColorPicker::SetNewTargetColorHSV

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 258 · prototype

```
bool SColorPicker::SetNewTargetColorHSV(const FLinearColor & NewValue,bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166696)

<a id="sym-1167251"></a>

## SColorPicker::UpdateColorPick

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 260 · prototype

```
void SColorPicker::UpdateColorPick()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166701)

<a id="sym-1167252"></a>

## SColorPicker::UpdateColorPickMouseUp

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 261 · prototype

```
void SColorPicker::UpdateColorPickMouseUp()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166700)

<a id="sym-1167253"></a>

## SColorPicker::BeginAnimation

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 263 · prototype

```
void SColorPicker::BeginAnimation(FLinearColor Start,FLinearColor End)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166702)

<a id="sym-1167254"></a>

## SColorPicker::HideSmallTrash

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 266 · prototype

```
void SColorPicker::HideSmallTrash()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166703)

<a id="sym-1167255"></a>

## SColorPicker::ShowSmallTrash

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 269 · prototype

```
void SColorPicker::ShowSmallTrash()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166704)

<a id="sym-1167256"></a>

## SColorPicker::CycleMode

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 272 · prototype

```
void SColorPicker::CycleMode()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166705)

Комментарий исходника

```
Cycles the color picker's mode.
```

<a id="sym-1167257"></a>

## SColorPicker::MakeColorSlider

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 280 · prototype

```
TSharedRef<SWidget> SColorPicker::MakeColorSlider(EColorPickerChannels Channel) const
```

Комментарий исходника

```
Creates a color slider widget for the specified channel.

@param Channel The color channel to create the widget for.
@return The new slider.
```

<a id="sym-1167258"></a>

## SColorPicker::MakeColorSpinBox

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 288 · prototype

```
TSharedRef<SWidget> SColorPicker::MakeColorSpinBox(EColorPickerChannels Channel) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166707)

Комментарий исходника

```
Creates a color spin box widget for the specified channel.

@param Channel The color channel to create the widget for.
@return The new spin box.
```

<a id="sym-1167259"></a>

## SColorPicker::MakeColorPreviewBox

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 295 · prototype

```
TSharedRef<SWidget> SColorPicker::MakeColorPreviewBox() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166708)

Комментарий исходника

```
Creates the color preview box widget.

@return The new color preview box.
```

<a id="sym-1167260"></a>

## SColorPicker::AnimatePostConstruct

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 300 · prototype

```
EActiveTimerReturnType SColorPicker::AnimatePostConstruct(double InCurrentTime,float InDeltaTime)
```

Комментарий исходника

```
Callback for the active timer to animate the color post-construct
```

<a id="sym-1167261"></a>

## SColorPicker::GetGradientEndColor

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 303 · prototype

```
FLinearColor SColorPicker::GetGradientEndColor(EColorPickerChannels Channel) const
```

Комментарий исходника

```
Callback for getting the end color of a color spin box gradient.
```

<a id="sym-1167262"></a>

## SColorPicker::GetGradientStartColor

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 306 · prototype

```
FLinearColor SColorPicker::GetGradientStartColor(EColorPickerChannels Channel) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166710)

Комментарий исходника

```
Callback for getting the start color of a color spin box gradient.
```

<a id="sym-1167263"></a>

## SColorPicker::GetGradientColors

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 309 · prototype

```
TArray<FLinearColor> SColorPicker::GetGradientColors(EColorPickerChannels Channel) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166711)

Комментарий исходника

```
Callback for getting the array of colors for a color spin box gradient.
```

<a id="sym-1167264"></a>

## SColorPicker::HandleColorPreviewAlphaMode

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 312 · prototype

```
EColorBlockAlphaDisplayMode SColorPicker::HandleColorPreviewAlphaMode() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166712)

Комментарий исходника

```
Callback for getting the alpha display mode of the color preview swatches.
```

<a id="sym-1167265"></a>

## SColorPicker::HandleCancelButtonClicked

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 315 · prototype

```
FReply SColorPicker::HandleCancelButtonClicked()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166713)

Комментарий исходника

```
Callback for clicking the Cancel button.
```

<a id="sym-1167266"></a>

## SColorPicker::HandleColorAreaMouseDown

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 318 · prototype

```
FReply SColorPicker::HandleColorAreaMouseDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166738)

Комментарий исходника

```
Callback for pressing a mouse button in the color area.
```

<a id="sym-1167267"></a>

## SColorPicker::HandleColorPickerModeButtonClicked

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 321 · prototype

```
FReply SColorPicker::HandleColorPickerModeButtonClicked()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166739)

Комментарий исходника

```
Callback for clicking the color picker mode button.
```

<a id="sym-1167268"></a>

## SColorPicker::HandleColorPickerModeVisibility

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 324 · prototype

```
EVisibility SColorPicker::HandleColorPickerModeVisibility(EColorPickerModes Mode) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166714)

Комментарий исходника

```
Callback for getting the visibility of the given color picker mode.
```

<a id="sym-1167269"></a>

## SColorPicker::ToggleThemePanelVisibility

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 327 · prototype

```
FReply SColorPicker::ToggleThemePanelVisibility()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166747)

Комментарий исходника

```
Callback for setting the visibility of the themes panel.
```

<a id="sym-1167270"></a>

## SColorPicker::HandleThemePanelButtonImageBrush

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 330 · prototype

```
const FSlateBrush * SColorPicker::HandleThemePanelButtonImageBrush() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166717)

Комментарий исходника

```
Callback for getting the icon to display on the Show/Hide themes panel button.
```

<a id="sym-1167271"></a>

## SColorPicker::HandleThemesPanelVisibility

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 333 · prototype

```
EVisibility SColorPicker::HandleThemesPanelVisibility() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166715)

Комментарий исходника

```
Callback for getting the visibility of the themes panel.
```

<a id="sym-1167272"></a>

## SColorPicker::GetColorThemePanelToolTipText

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 336 · prototype

```
FText SColorPicker::GetColorThemePanelToolTipText() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166716)

Комментарий исходника

```
Callback for getting the tooltip for the color theme panel
```

<a id="sym-1167273"></a>

## SColorPicker::HandleColorSliderEndColor

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 339 · prototype

```
FLinearColor SColorPicker::HandleColorSliderEndColor(EColorPickerChannels Channel) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166719)

Комментарий исходника

```
Callback for getting the end color of a color slider.
```

<a id="sym-1167274"></a>

## SColorPicker::HandleColorSliderStartColor

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 342 · prototype

```
FLinearColor SColorPicker::HandleColorSliderStartColor(EColorPickerChannels Channel) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166720)

Комментарий исходника

```
Callback for getting the start color of a color slider.
```

<a id="sym-1167275"></a>

## SColorPicker::HandleColorWheelValueChanged

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 345 · prototype

```
void SColorPicker::HandleColorWheelValueChanged(FLinearColor NewValue)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166721)

Комментарий исходника

```
Callback for value changes in the color wheel picker.
```

<a id="sym-1167276"></a>

## SColorPicker::HandleColorSpectrumValueChanged

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 348 · prototype

```
void SColorPicker::HandleColorSpectrumValueChanged(FLinearColor NewValue)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166722)

Комментарий исходника

```
Callback for value changes in the color spectrum picker.
```

<a id="sym-1167277"></a>

## SColorPicker::HandleColorSpinBoxValue

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 351 · prototype

```
float SColorPicker::HandleColorSpinBoxValue(EColorPickerChannels Channel) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166723)

Комментарий исходника

```
Callback for getting the value of a color spin box.
```

<a id="sym-1167278"></a>

## SColorPicker::HandleColorSpinBoxValueChanged

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 354 · prototype

```
void SColorPicker::HandleColorSpinBoxValueChanged(float NewValue,EColorPickerChannels Channel)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166724)

Комментарий исходника

```
Callback for value changes in a color spin box.
```

<a id="sym-1167279"></a>

## SColorPicker::HandleEyeDropperButtonBegin

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 357 · prototype

```
void SColorPicker::HandleEyeDropperButtonBegin()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166725)

Комментарий исходника

```
Callback for start of eye dropper interactions.
```

<a id="sym-1167280"></a>

## SColorPicker::HandleEyeDropperButtonComplete

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 360 · prototype

```
void SColorPicker::HandleEyeDropperButtonComplete(bool bCancelled)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166726)

Комментарий исходника

```
Callback for completed eye dropper interactions.
```

<a id="sym-1167281"></a>

## SColorPicker::HandleHexBoxText

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 363 · prototype

```
FText SColorPicker::HandleHexBoxText() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166727)

Комментарий исходника

```
Callback for getting the text in the hex linear box.
```

<a id="sym-1167282"></a>

## SColorPicker::HandleHexInputTextCommitted

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 366 · prototype

```
void SColorPicker::HandleHexInputTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166728)

Комментарий исходника

```
Callback for committed text in the hex input box (sRGB gamma).
```

<a id="sym-1167283"></a>

## SColorPicker::HandleHSVColorChanged

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 369 · prototype

```
void SColorPicker::HandleHSVColorChanged(FLinearColor NewValue)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166734)

Комментарий исходника

```
Callback for changing the HSV value of the current color.
```

<a id="sym-1167284"></a>

## SColorPicker::HandleInteractiveChangeBegin

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 372 · prototype

```
void SColorPicker::HandleInteractiveChangeBegin()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166735)

Комментарий исходника

```
Callback for when interactive user input begins.
```

<a id="sym-1167285"></a>

## SColorPicker::HandleInteractiveChangeEnd

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 375 · prototype

```
void SColorPicker::HandleInteractiveChangeEnd()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166736)

Комментарий исходника

```
Callback for when interactive user input ends.
```

<a id="sym-1167286"></a>

## SColorPicker::HandleInteractiveChangeEnd

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 378 · prototype

```
void SColorPicker::HandleInteractiveChangeEnd(float NewValue)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166737)

Комментарий исходника

```
Callback for when interactive user input ends.
```

<a id="sym-1167287"></a>

## SColorPicker::HandleNewColorPreviewClicked

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 381 · prototype

```
FReply SColorPicker::HandleNewColorPreviewClicked()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166745)

Комментарий исходника

```
Callback for clicking the new color preview block.
```

<a id="sym-1167288"></a>

## SColorPicker::HandleOldColorPreviewClicked

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 384 · prototype

```
FReply SColorPicker::HandleOldColorPreviewClicked()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166746)

Комментарий исходника

```
Callback for clicking the old color preview block.
```

<a id="sym-1167289"></a>

## SColorPicker::HandleColorPreviewButtonVisibility

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 387 · prototype

```
EVisibility SColorPicker::HandleColorPreviewButtonVisibility() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166740)

Комментарий исходника

```
Callback for getting the visibility of the old/new color buttons
```

<a id="sym-1167290"></a>

## SColorPicker::SetNewColorPreviewImageVisibility

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 390 · prototype

```
void SColorPicker::SetNewColorPreviewImageVisibility(EVisibility InButtonVisibility)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166741)

Комментарий исходника

```
Callback for setting the visibility of the new color preview button image
```

<a id="sym-1167291"></a>

## SColorPicker::SetOldColorPreviewImageVisibility

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 393 · prototype

```
void SColorPicker::SetOldColorPreviewImageVisibility(EVisibility InButtonVisibility)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166742)

Комментарий исходника

```
Callback for setting the visibility of the old color preview button image
```

<a id="sym-1167292"></a>

## SColorPicker::GetNewColorPreviewImageVisibility

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 396 · prototype

```
EVisibility SColorPicker::GetNewColorPreviewImageVisibility() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166743)

Комментарий исходника

```
Callback for getting the visibility of the new color preview button image
```

<a id="sym-1167293"></a>

## SColorPicker::GetOldColorPreviewImageVisibility

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 399 · prototype

```
EVisibility SColorPicker::GetOldColorPreviewImageVisibility() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166744)

Комментарий исходника

```
Callback for getting the visibility of the old color preview button image
```

<a id="sym-1167294"></a>

## SColorPicker::HandleOkButtonClicked

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 402 · prototype

```
FReply SColorPicker::HandleOkButtonClicked()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166748)

Комментарий исходника

```
Callback for clicking the OK button.
```

<a id="sym-1167295"></a>

## SColorPicker::HandleColorPickerUseSRGB

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 405 · prototype

```
bool SColorPicker::HandleColorPickerUseSRGB() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166749)

Комментарий исходника

```
Callback for checking whether sRGB colors should be rendered.
```

<a id="sym-1167296"></a>

## SColorPicker::HandleParentWindowClosed

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 408 · prototype

```
void SColorPicker::HandleParentWindowClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166750)

Комментарий исходника

```
Callback for when the parent window has been closed.
```

<a id="sym-1167297"></a>

## SColorPicker::HandleRGBColorChanged

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 411 · prototype

```
void SColorPicker::HandleRGBColorChanged(FLinearColor NewValue)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166751)

Комментарий исходника

```
Callback for changing the RGB value of the current color.
```

<a id="sym-1167298"></a>

## SColorPicker::HandleSRGBCheckBoxCheckStateChanged

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 414 · prototype

```
void SColorPicker::HandleSRGBCheckBoxCheckStateChanged(ECheckBoxState InIsChecked)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166752)

Комментарий исходника

```
Callback for changing the checked state of the sRGB check box.
```

<a id="sym-1167299"></a>

## SColorPicker::HandleSRGBCheckBoxIsChecked

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 417 · prototype

```
ECheckBoxState SColorPicker::HandleSRGBCheckBoxIsChecked() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166753)

Комментарий исходника

```
Callback for determining whether the sRGB check box should be checked.
```

<a id="sym-1167300"></a>

## SColorPicker::HandleThemeBarColorSelected

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 420 · prototype

```
void SColorPicker::HandleThemeBarColorSelected(FLinearColor NewValue)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166718)

Комментарий исходника

```
Callback for selecting a color in the color theme bar.
```

<a id="sym-1167301"></a>

## SColorPicker::MakeHexModeMenu

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 423 · prototype

```
TSharedRef<SWidget> SColorPicker::MakeHexModeMenu()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166729)

Комментарий исходника

```
Build the menu widget for selecting the hexadecimal text mode
```

<a id="sym-1167302"></a>

## SColorPicker::HandleHexModeButtonText

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 426 · prototype

```
FText SColorPicker::HandleHexModeButtonText() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166732)

Комментарий исходника

```
Get the text to display on the hexadecimal text mode button
```

<a id="sym-1167303"></a>

## SColorPicker::OnHexModeSelected

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 429 · prototype

```
void SColorPicker::OnHexModeSelected(EColorPickerHexMode InHexMode)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166733)

Комментарий исходника

```
Callback for when the hexadecimal text mode changes
```

<a id="sym-1167304"></a>

## FColorPickerArgs::FColorPickerArgs

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 616 · prototype

```
FColorPickerArgs::FColorPickerArgs()
```

Явное объявление · строки 616–616

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1167305"></a>

## FColorPickerArgs::FColorPickerArgs

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 618 · function

```
FColorPickerArgs::FColorPickerArgs(FLinearColor InInitialColor,FOnLinearColorValueChanged InOnColorCommitted)
```

AST · строки 618–621

```
619 Инициализирует — : OnColorCommitted(MoveTemp(InOnColorCommitted)) , InitialColor(InInitialColor)
621 Пустое тело функции.
```

<a id="sym-1167306"></a>

## FColorPickerArgs::FColorPickerArgs

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 624 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FColorPickerArgs::FColorPickerArgs(const FColorPickerArgs &)
```

Явное объявление · строки 624–624

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1167307"></a>

## FColorPickerArgs::FColorPickerArgs

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 625 · prototype

```
FColorPickerArgs::FColorPickerArgs(FColorPickerArgs &&)
```

Явное объявление · строки 625–625

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1167308"></a>

## GetColorPicker

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 630 · prototype

```
TSharedPtr<SColorPicker> GetColorPicker()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166754)

Комментарий исходника

```
Get a pointer to the static color picker, or nullptr if it does not exist.
```

<a id="sym-1167309"></a>

## OpenColorPicker

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 633 · prototype

```
bool OpenColorPicker(const FColorPickerArgs & Args)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166755)

Комментарий исходника

```
Open up the static color picker, destroying any previously existing one.
```

<a id="sym-1167310"></a>

## DestroyColorPicker

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorPicker.h, строка 639 · prototype

```
void DestroyColorPicker()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166756)

Комментарий исходника

```
Destroy the current color picker. Necessary if the values the color picker
currently targets become invalid.
```

<a id="sym-1167311"></a>

## FColorInfo::FColorInfo

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 34 · function

```
FColorInfo::FColorInfo(TSharedPtr<FLinearColor> InColor)
```

AST · строки 34–38

```
36 Записывает в Color значение InColor
37 Записывает в Label значение FText()
```

<a id="sym-1167312"></a>

## FColorInfo::FColorInfo

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 40 · function

```
FColorInfo::FColorInfo(TSharedPtr<FLinearColor> InColor,FText InLabel)
```

AST · строки 40–44

```
42 Записывает в Color значение InColor
43 Записывает в Label значение InLabel
```

<a id="sym-1167313"></a>

## FColorTheme::FColorTheme

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 55 · prototype

```
FColorTheme::FColorTheme(const FString & InName=TEXT (""),const TArray<TSharedPtr<FColorInfo>> & InColors=TArray<TSharedPtr<FColorInfo>> ())
```

[Разбор связанной реализации](symbols-1167.md#sym-1166776)

<a id="sym-1167314"></a>

## FColorTheme::GetColors

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 58 · function

```
const TArray<TSharedPtr<FColorInfo>> & FColorTheme::GetColors() const
```

Границы Ctags · строки 58–61

```
60 Возвращает Colors
```

<a id="sym-1167315"></a>

## FColorTheme::InsertNewColor

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 64 · prototype

```
void FColorTheme::InsertNewColor(TSharedPtr<FLinearColor> InColor,int32 InsertPosition)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166778)

Комментарий исходника

```
Insert a color at a specific point in the list and broadcast change
```

<a id="sym-1167316"></a>

## FColorTheme::InsertNewColor

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 65 · prototype

```
void FColorTheme::InsertNewColor(TSharedPtr<FColorInfo> InColor,int32 InsertPosition)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166777)

<a id="sym-1167317"></a>

## FColorTheme::FindApproxColor

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 68 · prototype

```
int32 FColorTheme::FindApproxColor(const FLinearColor & InColor,float Tolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166779)

Комментарий исходника

```
Check to see if a color is already present in the list
```

<a id="sym-1167318"></a>

## FColorTheme::RemoveAll

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 71 · prototype

```
void FColorTheme::RemoveAll()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166780)

Комментарий исходника

```
Remove all colors from the list, broadcast change
```

<a id="sym-1167319"></a>

## FColorTheme::RemoveColor

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 74 · prototype

```
int32 FColorTheme::RemoveColor(const TSharedPtr<FLinearColor> InColor)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166781)

Комментарий исходника

```
Remove specific color from the list, broadcast change
```

<a id="sym-1167320"></a>

## FColorTheme::DECLARE_EVENT

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 78 · prototype

```
FColorTheme::DECLARE_EVENT(FColorTheme,FRefreshEvent)
```

Явное объявление · строки 78–78

```
Объявляет событие. Аргументы объявления — (FColorTheme,FRefreshEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1167321"></a>

## FColorTheme::OnRefresh

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 79 · function

```
FRefreshEvent & FColorTheme::OnRefresh()
```

Границы Ctags · строки 79–82

```
81 Возвращает RefreshEvent
```

<a id="sym-1167322"></a>

## SColorTrash::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 101 · function

```
SColorTrash::SLATE_BEGIN_ARGS(SColorTrash)
```

AST · строки 101–103

```
102 Инициализирует — : _UsesSmallIcon(false)
103 Пустое тело функции.
```

<a id="sym-1167323"></a>

## SColorTrash::SLATE_ATTRIBUTE

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 105 · prototype

```
SColorTrash::SLATE_ATTRIBUTE(bool,UsesSmallIcon)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1167324"></a>

## SColorTrash::OnDragEnter

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 119 · prototype

```
void SColorTrash::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166784)

Комментарий исходника

```
Called during drag and drop when the drag enters a widget.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.
@return A reply that indicated whether this event was handled.
```

<a id="sym-1167325"></a>

## SColorTrash::OnDragLeave

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 127 · prototype

```
void SColorTrash::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166785)

Комментарий исходника

```
Called during drag and drop when the drag leaves a widget.

@param DragDropEvent   The drag and drop event.
@return A reply that indicated whether this event was handled.
```

<a id="sym-1167326"></a>

## SColorTrash::OnDrop

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 136 · prototype

```
FReply SColorTrash::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166786)

Комментарий исходника

```
Called when the user is dropping something onto a widget; terminates drag and drop.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.
@return A reply that indicated whether this event was handled.
```

<a id="sym-1167327"></a>

## SColorTrash::GetBorderStyle

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 138 · prototype

```
const FSlateBrush * SColorTrash::GetBorderStyle() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166787)

<a id="sym-1167328"></a>

## SThemeColorBlock::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 157 · function

```
SThemeColorBlock::SLATE_BEGIN_ARGS(SThemeColorBlock)
```

AST · строки 157–167

```
158 Инициализирует — : _Color() , _ColorInfo() , _OnSelectColor() , _Parent() , _ShowTrashCallback() , _HideTrashCallback() , _UseSRGB() , _UseAlpha() , _SupportsDrag(true)
167 Пустое тело функции.
```

<a id="sym-1167329"></a>

## SThemeColorBlock::SLATE_ATTRIBUTE

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 170 · prototype

```
SThemeColorBlock::SLATE_ATTRIBUTE(TSharedPtr<FLinearColor>,Color)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
A pointer to the color this block uses
```

<a id="sym-1167330"></a>

## SThemeColorBlock::OnColorBlockRename

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 207 · prototype

```
void SThemeColorBlock::OnColorBlockRename()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166789)

<a id="sym-1167331"></a>

## SThemeColorBlock::GetLabel

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 208 · prototype

```
FText SThemeColorBlock::GetLabel() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166790)

<a id="sym-1167332"></a>

## SThemeColorBlock::SetLabel

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 209 · prototype

```
void SThemeColorBlock::SetLabel(const FText & NewColorLabel,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166791)

<a id="sym-1167333"></a>

## SThemeColorBlock::OnMouseButtonDown

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 210 · prototype

```
FReply SThemeColorBlock::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166792)

<a id="sym-1167334"></a>

## SThemeColorBlock::OnMouseButtonUp

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 211 · prototype

```
FReply SThemeColorBlock::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166793)

<a id="sym-1167335"></a>

## SThemeColorBlock::OnDragDetected

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 212 · prototype

```
FReply SThemeColorBlock::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166794)

<a id="sym-1167336"></a>

## SThemeColorBlock::GetColor

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 214 · prototype

```
FLinearColor SThemeColorBlock::GetColor() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166795)

<a id="sym-1167337"></a>

## SThemeColorBlock::GetRedText

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 216 · prototype

```
FText SThemeColorBlock::GetRedText() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166796)

<a id="sym-1167338"></a>

## SThemeColorBlock::GetGreenText

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 217 · prototype

```
FText SThemeColorBlock::GetGreenText() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166797)

<a id="sym-1167339"></a>

## SThemeColorBlock::GetBlueText

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 218 · prototype

```
FText SThemeColorBlock::GetBlueText() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166798)

<a id="sym-1167340"></a>

## SThemeColorBlock::GetAlphaText

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 219 · prototype

```
FText SThemeColorBlock::GetAlphaText() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166799)

<a id="sym-1167341"></a>

## SThemeColorBlock::GetHueText

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 220 · prototype

```
FText SThemeColorBlock::GetHueText() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166800)

<a id="sym-1167342"></a>

## SThemeColorBlock::GetSaturationText

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 221 · prototype

```
FText SThemeColorBlock::GetSaturationText() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166801)

<a id="sym-1167343"></a>

## SThemeColorBlock::GetValueText

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 222 · prototype

```
FText SThemeColorBlock::GetValueText() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166802)

<a id="sym-1167344"></a>

## SThemeColorBlock::FormatToolTipText

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 227 · prototype

```
FText SThemeColorBlock::FormatToolTipText(const FText & ColorIdentifier,float Value) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166803)

Комментарий исходника

```
Function for formatting text for the tooltip which has limited space.
```

<a id="sym-1167345"></a>

## SThemeColorBlock::OnGetAlphaDisplayMode

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 229 · prototype

```
EColorBlockAlphaDisplayMode SThemeColorBlock::OnGetAlphaDisplayMode() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166804)

<a id="sym-1167346"></a>

## SThemeColorBlock::OnReadShowBackgroundForAlpha

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 230 · prototype

```
bool SThemeColorBlock::OnReadShowBackgroundForAlpha() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166805)

<a id="sym-1167347"></a>

## SThemeColorBlock::OnGetAlphaVisibility

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 231 · prototype

```
EVisibility SThemeColorBlock::OnGetAlphaVisibility() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166806)

<a id="sym-1167348"></a>

## SThemeColorBlock::OnGetLabelVisibility

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 233 · prototype

```
EVisibility SThemeColorBlock::OnGetLabelVisibility() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166807)

<a id="sym-1167349"></a>

## SColorThemeBar::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 275 · function

```
SColorThemeBar::SLATE_BEGIN_ARGS(SColorThemeBar)
```

AST · строки 275–282

```
276 Инициализирует — : _ColorTheme() , _OnCurrentThemeChanged() , _ShowTrashCallback() , _HideTrashCallback() , _UseSRGB() , _UseAlpha()
282 Пустое тело функции.
```

<a id="sym-1167350"></a>

## SColorThemeBar::SLATE_ATTRIBUTE

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 285 · prototype

```
SColorThemeBar::SLATE_ATTRIBUTE(TSharedPtr<FColorTheme>,ColorTheme)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The color theme that this bar is displaying
```

<a id="sym-1167351"></a>

## SColorThemeBar::OnMouseButtonDown

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 312 · prototype

```
FReply SColorThemeBar::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166833)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse button was pressed within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1167352"></a>

## SColorThemeBar::GetThemeName

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 316 · prototype

```
FText SColorThemeBar::GetThemeName() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166832)

<a id="sym-1167353"></a>

## SColorThemesViewer::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 348 · function

```
SColorThemesViewer::SLATE_BEGIN_ARGS(SColorThemesViewer)
```

AST · строки 348–349

```
349 Пустое тело функции.
```

<a id="sym-1167354"></a>

## SColorThemesViewer::SLATE_END_ARGS

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 353 · prototype

```
bool,UseAlpha,5.6,"UseAlpha is deprecated. Set the UseAlpha attribute of SThemeColorBlocksBar to control the opacity of theme colors." SColorThemesViewer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1167355"></a>

## SColorThemesViewer::GetCurrentColorTheme

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 358 · prototype

```
TSharedPtr<FColorTheme> SColorThemesViewer::GetCurrentColorTheme() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166836)

Комментарий исходника

```
Gets the current color theme
```

<a id="sym-1167356"></a>

## SColorThemesViewer::GetRecents

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 361 · prototype

```
TSharedPtr<FColorTheme> SColorThemesViewer::GetRecents() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166837)

Комментарий исходника

```
Gets the recents color theme
```

<a id="sym-1167357"></a>

## SColorThemesViewer::SetUseAlpha

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 364 · prototype

```
void SColorThemesViewer::SetUseAlpha(const TAttribute<bool> & InUseAlpha)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166849)

<a id="sym-1167358"></a>

## SColorThemesViewer::LoadColorThemesFromIni

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 367 · prototype

```
void SColorThemesViewer::LoadColorThemesFromIni()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166861)

Комментарий исходника

```
Load the color theme settings from the config
```

<a id="sym-1167359"></a>

## SColorThemesViewer::SaveColorThemesToIni

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 370 · prototype

```
void SColorThemesViewer::SaveColorThemesToIni()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166862)

Комментарий исходника

```
Save the color theme settings to the config
```

<a id="sym-1167360"></a>

## SColorThemesViewer::DECLARE_EVENT

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 373 · prototype

```
SColorThemesViewer::DECLARE_EVENT(SColorThemesViewer,FCurrentThemeChangedEvent)
```

Явное объявление · строки 373–373

```
Объявляет событие. Аргументы объявления — (SColorThemesViewer,FCurrentThemeChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1167361"></a>

## SColorThemesViewer::OnCurrentThemeChanged

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 374 · function

```
FCurrentThemeChangedEvent & SColorThemesViewer::OnCurrentThemeChanged()
```

Границы Ctags · строки 374–377

```
376 Возвращает CurrentThemeChangedEvent
```

<a id="sym-1167362"></a>

## SColorThemesViewer::MenuToStandardNoReturn

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 383 · prototype

```
void SColorThemesViewer::MenuToStandardNoReturn()
```

Реализация для этой записи пока не установлена.

<a id="sym-1167363"></a>

## SColorThemesViewer::IsRecentsThemeActive

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 386 · prototype

```
bool SColorThemesViewer::IsRecentsThemeActive() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166839)

Комментарий исходника

```
Returns true if the currently chosen theme is the "Recents" theme
```

<a id="sym-1167364"></a>

## SColorThemesViewer::BuildMenu

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 390 · prototype

```
void SColorThemesViewer::BuildMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166841)

Комментарий исходника

```
Generate the content for the dropdown menu
```

<a id="sym-1167365"></a>

## SColorThemesViewer::StartRename

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 393 · prototype

```
void SColorThemesViewer::StartRename()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166847)

Комментарий исходника

```
Initiate a rename interaction
```

<a id="sym-1167366"></a>

## SColorThemesViewer::StopRename

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 396 · prototype

```
void SColorThemesViewer::StopRename()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166848)

Комментарий исходника

```
Terminate a rename interaction
```

<a id="sym-1167367"></a>

## SColorThemesViewer::RefreshMenuWidget

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 399 · prototype

```
void SColorThemesViewer::RefreshMenuWidget()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166846)

Комментарий исходника

```
Redraw the dropdown menu widget to update while keeping the menu open
```

<a id="sym-1167368"></a>

## SColorThemesViewer::NewColorTheme

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 401 · prototype

```
void SColorThemesViewer::NewColorTheme()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166858)

<a id="sym-1167369"></a>

## SColorThemesViewer::DuplicateColorTheme

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 402 · prototype

```
void SColorThemesViewer::DuplicateColorTheme()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166859)

<a id="sym-1167370"></a>

## SColorThemesViewer::DeleteColorTheme

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 403 · prototype

```
void SColorThemesViewer::DeleteColorTheme()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166860)

<a id="sym-1167371"></a>

## SColorThemesViewer::CommitThemeName

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 406 · prototype

```
void SColorThemesViewer::CommitThemeName(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166856)

Комментарий исходника

```
Rename theme if the user has pressed Enter in the RenameTextBox
```

<a id="sym-1167372"></a>

## SColorThemesViewer::UpdateThemeNameFromTextBox

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 407 · prototype

```
void SColorThemesViewer::UpdateThemeNameFromTextBox()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166857)

<a id="sym-1167373"></a>

## SColorThemesViewer::SetCurrentColorTheme

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 410 · prototype

```
void SColorThemesViewer::SetCurrentColorTheme(TSharedPtr<FColorTheme> NewTheme)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166850)

Комментарий исходника

```
Sets the current color theme to the existing theme
```

<a id="sym-1167374"></a>

## SColorThemesViewer::OnMenuOpenChanged

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 413 · prototype

```
void SColorThemesViewer::OnMenuOpenChanged(bool bIsOpen)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166840)

Комментарий исходника

```
Callback when the dropdown menu is opened/closed
```

<a id="sym-1167375"></a>

## SColorThemesViewer::GetComboButtonImage

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 415 · prototype

```
const FSlateBrush * SColorThemesViewer::GetComboButtonImage() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166838)

<a id="sym-1167376"></a>

## SColorThemesViewer::GetDefaultColorTheme

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 418 · prototype

```
TSharedPtr<FColorTheme> SColorThemesViewer::GetDefaultColorTheme(bool bCreateNew=false)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166855)

Комментарий исходника

```
Gets the default color theme, optionally creates it if not present
```

<a id="sym-1167377"></a>

## SColorThemesViewer::GetColorTheme

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 420 · prototype

```
TSharedPtr<FColorTheme> SColorThemesViewer::GetColorTheme(const FString & ThemeName)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166852)

Комментарий исходника

```
Gets the color theme, creates it if not present
```

<a id="sym-1167378"></a>

## SColorThemesViewer::IsColorTheme

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 422 · prototype

```
TSharedPtr<FColorTheme> SColorThemesViewer::IsColorTheme(const FString & ThemeName)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166851)

Комментарий исходника

```
Checks to see if this is a color theme, returns success
```

<a id="sym-1167379"></a>

## SColorThemesViewer::MakeUniqueThemeName

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 424 · prototype

```
FString SColorThemesViewer::MakeUniqueThemeName(const FString & ThemeName)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166853)

Комментарий исходника

```
Makes the passed theme name unique so it doesn't clash with pre-existing themes
```

<a id="sym-1167380"></a>

## SColorThemesViewer::NewColorTheme

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 426 · prototype

```
TSharedPtr<FColorTheme> SColorThemesViewer::NewColorTheme(const FString & ThemeName,const TArray<TSharedPtr<FColorInfo>> & ThemeColors=TArray<TSharedPtr<FColorInfo>> ())
```

[Разбор связанной реализации](symbols-1167.md#sym-1166854)

Комментарий исходника

```
Creates a new theme, ensuring the name is unique
```

<a id="sym-1167381"></a>

## SThemeColorBlocksBar::DECLARE_DELEGATE_RetVal

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 460 · prototype

```
SThemeColorBlocksBar::DECLARE_DELEGATE_RetVal(FLinearColor,FOnGetActiveColor)
```

Явное объявление · строки 460–460

```
Объявляет одноадресный делегат. Аргументы объявления — (FLinearColor,FOnGetActiveColor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1167382"></a>

## SThemeColorBlocksBar::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 462 · function

```
SThemeColorBlocksBar::SLATE_BEGIN_ARGS(SThemeColorBlocksBar)
```

AST · строки 462–467

```
463 Инициализирует — : _OnSelectColor() , _OnGetActiveColor() , _UseSRGB() , _UseAlpha()
467 Пустое тело функции.
```

<a id="sym-1167383"></a>

## SThemeColorBlocksBar::SLATE_EVENT

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 473 · prototype

```
TSharedPtr<FColorTheme>,ColorTheme,5.6,"ColorTheme Attribute is deprecated. This widget owns a SColorThemesViewer which supplies the current color theme." SThemeColorBlocksBar::SLATE_EVENT(FOnLinearColorValueChanged,OnSelectColor)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Event called when a color block is clicked
```

<a id="sym-1167384"></a>

## SThemeColorBlocksBar::Construct

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 497 · prototype

```
void SThemeColorBlocksBar::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166830)

<a id="sym-1167385"></a>

## SThemeColorBlocksBar::OnArrangeChildren

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 500 · prototype

```
void SThemeColorBlocksBar::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166809)

Комментарий исходника

```
Begin SWidget overrides
```

<a id="sym-1167386"></a>

## SThemeColorBlocksBar::ComputeDesiredSize

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 501 · prototype

```
FVector2D SThemeColorBlocksBar::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166810)

<a id="sym-1167387"></a>

## SThemeColorBlocksBar::GetChildren

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 502 · prototype

```
FChildren * SThemeColorBlocksBar::GetChildren()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166811)

<a id="sym-1167388"></a>

## SThemeColorBlocksBar::OnDragEnter

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 503 · prototype

```
void SThemeColorBlocksBar::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166812)

<a id="sym-1167389"></a>

## SThemeColorBlocksBar::OnDragLeave

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 504 · prototype

```
void SThemeColorBlocksBar::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166813)

<a id="sym-1167390"></a>

## SThemeColorBlocksBar::OnDragOver

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 505 · prototype

```
FReply SThemeColorBlocksBar::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166814)

<a id="sym-1167391"></a>

## SThemeColorBlocksBar::OnDrop

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 506 · prototype

```
FReply SThemeColorBlocksBar::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166815)

<a id="sym-1167392"></a>

## SThemeColorBlocksBar::AddNewColorBlock

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 514 · prototype

```
void SThemeColorBlocksBar::AddNewColorBlock(FLinearColor Color,int32 InsertPosition,bool bAllowRepeat=false)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166816)

Комментарий исходника

```
Adds a new color block to the Bar
@param Color				The	color the new block will be
@param InsertPosition	The location the block will be at
```

<a id="sym-1167393"></a>

## SThemeColorBlocksBar::AddToRecents

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 517 · prototype

```
void SThemeColorBlocksBar::AddToRecents(FLinearColor Color)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166817)

Комментарий исходника

```
Adds a new color block to the Recents color theme
```

<a id="sym-1167394"></a>

## SThemeColorBlocksBar::IsRecentsThemeActive

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 520 · prototype

```
bool SThemeColorBlocksBar::IsRecentsThemeActive() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166818)

Комментарий исходника

```
Returns true if the currently selected theme is Recents
```

<a id="sym-1167395"></a>

## SThemeColorBlocksBar::RemoveColorBlock

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 527 · prototype

```
int32 SThemeColorBlocksBar::RemoveColorBlock(TSharedPtr<FLinearColor> ColorToRemove)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166819)

Комментарий исходника

```
@param ColorToRemove		The pointer to the color that should be removed

@return					The index of the removed color block, INDEX_NONE if it can't be found
```

<a id="sym-1167396"></a>

## SThemeColorBlocksBar::RemoveRefreshCallback

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 530 · prototype

```
void SThemeColorBlocksBar::RemoveRefreshCallback()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166820)

<a id="sym-1167397"></a>

## SThemeColorBlocksBar::AddRefreshCallback

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 533 · prototype

```
void SThemeColorBlocksBar::AddRefreshCallback()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166821)

<a id="sym-1167398"></a>

## SThemeColorBlocksBar::Refresh

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 538 · prototype

```
void SThemeColorBlocksBar::Refresh()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166826)

Комментарий исходника

```
Rebuilds the entire bar, regenerating all the constituent color blocks
```

<a id="sym-1167399"></a>

## SThemeColorBlocksBar::SetPlaceholderGrabOffset

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 541 · prototype

```
void SThemeColorBlocksBar::SetPlaceholderGrabOffset(FVector2D GrabOffset)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166827)

<a id="sym-1167400"></a>

## SThemeColorBlocksBar::ShowDeleteButton

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 544 · prototype

```
void SThemeColorBlocksBar::ShowDeleteButton()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166824)

Комментарий исходника

```
Make the delete button visible and hide the add button
```

<a id="sym-1167401"></a>

## SThemeColorBlocksBar::HideDeleteButton

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 547 · prototype

```
void SThemeColorBlocksBar::HideDeleteButton()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166825)

Комментарий исходника

```
Hide the delete button and make the add button visible
```

<a id="sym-1167402"></a>

## SThemeColorBlocksBar::OnAddButtonClicked

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 551 · prototype

```
FReply SThemeColorBlocksBar::OnAddButtonClicked()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166823)

Комментарий исходника

```
Callback when the add button is clicked to add the current color picker color to the current theme
```

<a id="sym-1167403"></a>

## SThemeColorBlocksBar::OnThemeChanged

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 554 · prototype

```
void SThemeColorBlocksBar::OnThemeChanged()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166822)

Комментарий исходника

```
Callback when the user changes the currently selected theme, which prompts this widget to update the color blocks being displayed
```

<a id="sym-1167404"></a>

## SThemeColorBlocksBar::GetAddButtonVisibility

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 557 · prototype

```
EVisibility SThemeColorBlocksBar::GetAddButtonVisibility() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166828)

Комментарий исходника

```
Get the visibility of the add button (which is hidden if the delete button is visible)
```

<a id="sym-1167405"></a>

## SThemeColorBlocksBar::GetDeleteButtonVisibility

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 560 · prototype

```
EVisibility SThemeColorBlocksBar::GetDeleteButtonVisibility() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166829)

Комментарий исходника

```
Get the visibility of the delete button (which is hidden unless the user is dragging a color block)
```

<a id="sym-1167406"></a>

## FColorDragDrop::DRAG_DROP_OPERATOR_TYPE

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 617 · prototype

```
FColorDragDrop::DRAG_DROP_OPERATOR_TYPE(FColorDragDrop,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1167407"></a>

## FColorDragDrop::OnDrop

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 622 · prototype

```
void FColorDragDrop::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166769)

Комментарий исходника

```
Begin FDragDropOperation overrides
```

<a id="sym-1167408"></a>

## FColorDragDrop::OnDragged

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 623 · prototype

```
void FColorDragDrop::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166770)

<a id="sym-1167409"></a>

## FColorDragDrop::GetDefaultDecorator

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 624 · prototype

```
TSharedPtr<SWidget> FColorDragDrop::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166772)

<a id="sym-1167410"></a>

## FColorDragDrop::MarkForAdd

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 628 · prototype

```
void FColorDragDrop::MarkForAdd()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166775)

Комментарий исходника

```
Makes the decorator window fully opaque to visually indicate that the color will be added when dropped
```

<a id="sym-1167411"></a>

## FColorDragDrop::MarkForDelete

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 631 · prototype

```
void FColorDragDrop::MarkForDelete()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166774)

Комментарий исходника

```
Makes the decorator window slightly transparent to visually indicate that the color will be deleted when dropped
```

<a id="sym-1167412"></a>

## FColorDragDrop::New

Source/Runtime/AppFramework/Public/Widgets/Colors/SColorThemes.h, строка 643 · prototype

```
TSharedRef<FColorDragDrop> FColorDragDrop::New(FLinearColor InColor,bool bSRGB,bool bUseAlpha,FSimpleDelegate TrashShowCallback=FSimpleDelegate (),FSimpleDelegate TrashHideCallback=FSimpleDelegate (),TSharedPtr<SThemeColorBlocksBar> Origin=TSharedPtr<SThemeColorBlocksBar> (),int32 OriginPosition=0)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166771)

Комментарий исходника

```
Makes a new FColorDragDrop to hold on to
@param InColor			The color to be dragged and dropped
@param bSRGB				Whether the color is sRGB
@param bUseAlpha			Whether the colors alpha is important
@param TrashShowCallback	Called when this operation is created
@param TrashHideCallback Called when this operation is dropped
@param Origin			The SThemeColorBlockBar that this operation is from
@param OriginPosition	The position in it's origin that it is from
```

<a id="sym-1167413"></a>

## SummonPerfTestSuite

Source/Runtime/AppFramework/Public/Widgets/Testing/SPerfSuite.h, строка 9 · prototype

```
void SummonPerfTestSuite()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166898)

<a id="sym-1167414"></a>

## RegisterStarshipGalleryTabSpawner

Source/Runtime/AppFramework/Public/Widgets/Testing/SStarshipSuite.h, строка 11 · prototype

```
void RegisterStarshipGalleryTabSpawner()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166900)

<a id="sym-1167415"></a>

## UnregisterStarshipGalleryTabSpawner

Source/Runtime/AppFramework/Public/Widgets/Testing/SStarshipSuite.h, строка 12 · prototype

```
void UnregisterStarshipGalleryTabSpawner()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166902)

<a id="sym-1167416"></a>

## RestoreStarshipSuite

Source/Runtime/AppFramework/Public/Widgets/Testing/SStarshipSuite.h, строка 13 · prototype

```
void RestoreStarshipSuite()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166903)

<a id="sym-1167417"></a>

## RestoreSlateTestSuite

Source/Runtime/AppFramework/Public/Widgets/Testing/STestSuite.h, строка 9 · prototype

```
void RestoreSlateTestSuite()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167184)

<a id="sym-1167418"></a>

## MakeSplitterTest

Source/Runtime/AppFramework/Public/Widgets/Testing/STestSuite.h, строка 10 · prototype

```
void MakeSplitterTest()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167185)

<a id="sym-1167419"></a>

## SOptionTableRow::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 38 · function

```
SOptionTableRow::SLATE_BEGIN_ARGS(SOptionTableRow)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1167420"></a>

## SOptionTableRow::Construct

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 53 · function

```
void SOptionTableRow::Construct(const FArguments & InArgs)
```

AST · строки 53–61

```
55 Записывает в Option значение InArgs._Option
56 Записывает в OnCheckStateChanged значение InArgs._OnCheckStateChanged
57 Записывает в IsChecked значение InArgs._IsChecked
58 Записывает в OnGenerateWidget значение InArgs._OnGenerateWidget
60 Вызывает SMultiColumnTableRow< TSharedPtr<OptionType> >::Construct(FOptionTableRowArgs(), InArgs._OwnerTableView.ToSharedRef())
```

<a id="sym-1167421"></a>

## SOptionTableRow::GenerateWidgetForColumn

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 70 · function

```
TSharedRef<SWidget> SOptionTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 70–83

```
72 Если (ColumnName == "IsSelected")
74   Возвращает SAssignNew(CheckBox, SCheckBox) .IsChecked(this, &SOptionTableRow::HandleCheckBoxIsChecked) .OnCheckStateChanged(this, &SOptionTableRow::HandleCheckBoxCheckStateChanged) [ OnGenerateWidget.Execute(Option) ]
82 Возвращает SNullWidget::NullWidget
```

<a id="sym-1167422"></a>

## SOptionTableRow::HandleCheckBoxCheckStateChanged

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 87 · function

```
void SOptionTableRow::HandleCheckBoxCheckStateChanged(ECheckBoxState NewState)
```

Передаёт управление OnCheckStateChanged.Execute с аргументами NewState. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает OnCheckStateChanged.Execute(NewState)
```

<a id="sym-1167423"></a>

## SOptionTableRow::HandleCheckBoxIsChecked

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 93 · function

```
ECheckBoxState SOptionTableRow::HandleCheckBoxIsChecked() const
```

Возвращает результат IsChecked.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает IsChecked.Get()
```

<a id="sym-1167424"></a>

## SMultipleOptionTable::DECLARE_DELEGATE

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 115 · prototype

```
SMultipleOptionTable::DECLARE_DELEGATE(FOnPreBatchSelect)
```

Явное объявление · строки 115–115

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPreBatchSelect). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1167425"></a>

## SMultipleOptionTable::DECLARE_DELEGATE

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 118 · prototype

```
SMultipleOptionTable::DECLARE_DELEGATE(FOnPostBatchSelect)
```

Явное объявление · строки 118–118

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPostBatchSelect). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1167426"></a>

## SMultipleOptionTable::DECLARE_DELEGATE_TwoParams

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 120 · prototype

```
SMultipleOptionTable::DECLARE_DELEGATE_TwoParams(FOnOptionSelectionChanged,bool,OptionType)
```

Явное объявление · строки 120–120

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOptionSelectionChanged,bool,OptionType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1167427"></a>

## SMultipleOptionTable::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 121 · prototype

```
SMultipleOptionTable::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsOptionSelected,OptionType)
```

Явное объявление · строки 121–121

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsOptionSelected,OptionType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1167428"></a>

## SMultipleOptionTable::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 123 · function

```
SMultipleOptionTable::SLATE_BEGIN_ARGS(SMultipleOptionTable<OptionType>)
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1167429"></a>

## SMultipleOptionTable::Construct

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 133 · prototype

```
void SMultipleOptionTable::Construct(const FArguments & InArgs,const TArray<OptionType> * const InOptions)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167438)

<a id="sym-1167430"></a>

## SMultipleOptionTable::RequestTableRefresh

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 136 · prototype

```
void SMultipleOptionTable::RequestTableRefresh()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167439)

Комментарий исходника

```
Refreshes the list view. Useful if the options array is modified.
```

<a id="sym-1167431"></a>

## SMultipleOptionTable::HandleOptionListViewGenerateRow

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 140 · prototype

```
TSharedRef<class ITableRow> SMultipleOptionTable::HandleOptionListViewGenerateRow(OptionType Option,const TSharedRef<class STableViewBase> & OwnerTableView)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167440)

Комментарий исходника

```
Generates the special row widget for this list view widget.
```

<a id="sym-1167432"></a>

## SMultipleOptionTable::GenerateWidgetForOption

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 143 · prototype

```
TSharedRef<SWidget> SMultipleOptionTable::GenerateWidgetForOption(OptionType Option)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167441)

Комментарий исходника

```
Calls the provided user callback to generate a widget to display the specified option.
```

<a id="sym-1167433"></a>

## SMultipleOptionTable::HandleCheckBoxCheckStateChanged

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 146 · prototype

```
void SMultipleOptionTable::HandleCheckBoxCheckStateChanged(ECheckBoxState NewState,OptionType Option) const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167442)

Комментарий исходника

```
Calls the provided user callback to notify them that an option has been checked or unchecked.
```

<a id="sym-1167434"></a>

## SMultipleOptionTable::HandleCheckBoxIsChecked

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 149 · prototype

```
ECheckBoxState SMultipleOptionTable::HandleCheckBoxIsChecked(OptionType Option) const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167443)

Комментарий исходника

```
Calls the provided user callback to be notified that an option is selected or unselected in some way.
```

<a id="sym-1167435"></a>

## SMultipleOptionTable::HandleAllHyperlinkNavigate

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 152 · prototype

```
void SMultipleOptionTable::HandleAllHyperlinkNavigate()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167444)

Комментарий исходника

```
Selects all options.
```

<a id="sym-1167436"></a>

## SMultipleOptionTable::HandleNoneHyperlinkNavigate

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 155 · prototype

```
void SMultipleOptionTable::HandleNoneHyperlinkNavigate()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167445)

Комментарий исходника

```
Deselects all options.
```

<a id="sym-1167437"></a>

## SMultipleOptionTable::HandleHyperlinkVisibility

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 158 · prototype

```
EVisibility SMultipleOptionTable::HandleHyperlinkVisibility() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167446)

Комментарий исходника

```
Collapses hyperlinks for selecting/deselecting all options based on whether there are multiple options.
```

<a id="sym-1167438"></a>

## SMultipleOptionTable::Construct

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 173 · function

```
void SMultipleOptionTable::Construct(const FArguments & InArgs,const TArray<OptionType> * const InOptions)
```

AST · строки 173–256

```
175 Записывает в Options значение InOptions
176 Записывает в OnPreBatchSelect значение InArgs._OnPreBatchSelect
177 Записывает в OnPostBatchSelect значение InArgs._OnPostBatchSelect
178 Записывает в OnGenerateOptionWidget значение InArgs._OnGenerateOptionWidget
179 Записывает в OnOptionSelectionChanged значение InArgs._OnOptionSelectionChanged
180 Записывает в IsOptionSelected значение InArgs._IsOptionSelected
181 Записывает в ListHeight значение InArgs._ListHeight
183 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SBox) .HeightOverride(ListHeight) [ // Options menu SAssignNew(OptionListView, SListView<OptionType>) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column("IsSelected") .DefaultLabel(LOCTEXT("OptionListIsSelectedColumnHeader", "IsSelected")) .FillWidth(1.0f) ) .ListItemsSource(Options) .OnGenerateRow(this, &SMultipleOptionTable::HandleOptionListViewGenerateRow) .SelectionMode(ESelectionMode::None) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 6.0f, 0.0f, 4.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("SelectLabel", "Select:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f) [ // Select all options hyper link SNew(SHyperlink) .OnNavigate(this, &SMultipleOptionTable::HandleAllHyperlinkNavigate) .Text(LOCTEXT("AllHyperlinkLabel", "All")) .ToolTipText(LOCTEXT("AllHyperlinkToolTip", "Select all options.")) .Visibility(this, &SMultipleOptionTable::HandleHyperlinkVisibility) ] + SHorizontalBox::Slot() .AutoWidth() [ // Deselect all options hyper link SNew(SHyperlink) .OnNavigate(this, &SMultipleOptionTable::HandleNoneHyperlinkNavigate) .Text(LOCTEXT("NoneHyperlinkLabel", "None")) .ToolTipText(LOCTEXT("NoneHyperlinkToolTip", "Deselect all.")) .Visibility(this, &SMultipleOptionTable::HandleHyperlinkVisibility) ] ] ]
```

<a id="sym-1167439"></a>

## SMultipleOptionTable::RequestTableRefresh

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 259 · function

```
void SMultipleOptionTable::RequestTableRefresh()
```

Передаёт управление OptionListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает OptionListView->RequestListRefresh()
```

<a id="sym-1167440"></a>

## SMultipleOptionTable::HandleOptionListViewGenerateRow

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 265 · function

```
TSharedRef<class ITableRow> SMultipleOptionTable::HandleOptionListViewGenerateRow(OptionType Option,const TSharedRef<class STableViewBase> & OwnerTableView)
```

AST · строки 265–273

```
267 Возвращает SNew(SOptionTableRow<OptionType>) .Option(Option) .OwnerTableView(OwnerTableView) .OnCheckStateChanged(this, &SMultipleOptionTable::HandleCheckBoxCheckStateChanged, Option) .IsChecked(this, &SMultipleOptionTable::HandleCheckBoxIsChecked, Option) .OnGenerateWidget(this, &SMultipleOptionTable::GenerateWidgetForOption)
```

<a id="sym-1167441"></a>

## SMultipleOptionTable::GenerateWidgetForOption

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 276 · function

```
TSharedRef<SWidget> SMultipleOptionTable::GenerateWidgetForOption(OptionType Option)
```

Возвращает результат OnGenerateOptionWidget.Execute с аргументами Option. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает OnGenerateOptionWidget.Execute(Option)
```

<a id="sym-1167442"></a>

## SMultipleOptionTable::HandleCheckBoxCheckStateChanged

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 282 · function

```
void SMultipleOptionTable::HandleCheckBoxCheckStateChanged(ECheckBoxState NewState,OptionType Option) const
```

Передаёт управление OnOptionSelectionChanged.Execute с аргументами NewState == ECheckBoxState::Checked, Option. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает OnOptionSelectionChanged.Execute(NewState == ECheckBoxState::Checked, Option)
```

<a id="sym-1167443"></a>

## SMultipleOptionTable::HandleCheckBoxIsChecked

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 288 · function

```
ECheckBoxState SMultipleOptionTable::HandleCheckBoxIsChecked(OptionType Option) const
```

AST · строки 288–291

```
290 Возвращает IsOptionSelected.Execute(Option) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1167444"></a>

## SMultipleOptionTable::HandleAllHyperlinkNavigate

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 294 · function

```
void SMultipleOptionTable::HandleAllHyperlinkNavigate()
```

AST · строки 294–302

```
296 Вызывает OnPreBatchSelect.ExecuteIfBound()
297 Перебор — for (const OptionType& Option : *Options)
299   Вызывает HandleCheckBoxCheckStateChanged(ECheckBoxState::Checked, Option)
301 Вызывает OnPostBatchSelect.ExecuteIfBound()
```

<a id="sym-1167445"></a>

## SMultipleOptionTable::HandleNoneHyperlinkNavigate

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 305 · function

```
void SMultipleOptionTable::HandleNoneHyperlinkNavigate()
```

AST · строки 305–313

```
307 Вызывает OnPreBatchSelect.ExecuteIfBound()
308 Перебор — for (const OptionType& Option : *Options)
310   Вызывает HandleCheckBoxCheckStateChanged(ECheckBoxState::Unchecked, Option)
312 Вызывает OnPostBatchSelect.ExecuteIfBound()
```

<a id="sym-1167446"></a>

## SMultipleOptionTable::HandleHyperlinkVisibility

Source/Runtime/AppFramework/Public/Widgets/Views/SMultipleOptionTable.h, строка 316 · function

```
EVisibility SMultipleOptionTable::HandleHyperlinkVisibility() const
```

AST · строки 316–324

```
318 Если (Options->Num() > 1)
320   Возвращает EVisibility::Visible
323 Возвращает EVisibility::Collapsed
```

<a id="sym-1167447"></a>

## SWizard::FWizardPage::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 45 · function

```
SWizard::FWizardPage::SLATE_BEGIN_ARGS(FWizardPage)
```

AST · строки 45–49

```
46 Инициализирует — : _ButtonContent() , _CanShow(true) , _PageContent()
49 Пустое тело функции.
```

<a id="sym-1167448"></a>

## SWizard::FWizardPage::FWizardPage

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 78 · function

```
SWizard::FWizardPage::FWizardPage(const FArguments & InArgs)
```

AST · строки 78–85

```
79 Инициализирует — : ButtonContent(InArgs._ButtonContent) , Showable(InArgs._CanShow) , OnEnterDelegate(InArgs._OnEnter) , OnLeaveDelegate(InArgs._OnLeave) , PageContent(InArgs._PageContent) , Name(InArgs._Name)
85 Пустое тело функции.
```

<a id="sym-1167449"></a>

## SWizard::FWizardPage::CanShow

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 94 · function

```
bool SWizard::FWizardPage::CanShow() const
```

Возвращает результат Showable.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает Showable.Get()
```

<a id="sym-1167450"></a>

## SWizard::FWizardPage::GetName

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 100 · function

```
FText SWizard::FWizardPage::GetName() const
```

Возвращает результат Name.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает Name.Get()
```

<a id="sym-1167451"></a>

## SWizard::FWizardPage::GetButtonContent

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 110 · function

```
const TSharedRef<SWidget> & SWizard::FWizardPage::GetButtonContent() const
```

Границы Ctags · строки 110–113

```
112 Возвращает ButtonContent.Widget
```

<a id="sym-1167452"></a>

## SWizard::FWizardPage::GetPageContent

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 120 · function

```
const TSharedRef<SWidget> & SWizard::FWizardPage::GetPageContent() const
```

Границы Ctags · строки 120–123

```
122 Возвращает PageContent.Widget
```

<a id="sym-1167453"></a>

## SWizard::FWizardPage::OnEnter

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 130 · function

```
FSimpleDelegate & SWizard::FWizardPage::OnEnter()
```

Границы Ctags · строки 130–133

```
132 Возвращает OnEnterDelegate
```

<a id="sym-1167454"></a>

## SWizard::FWizardPage::OnLeave

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 140 · function

```
FSimpleDelegate & SWizard::FWizardPage::OnLeave()
```

Границы Ctags · строки 140–143

```
142 Возвращает OnLeaveDelegate
```

<a id="sym-1167455"></a>

## SWizard::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 168 · function

```
SWizard::SLATE_BEGIN_ARGS(SWizard)
```

AST · строки 168–187

```
169 Инициализирует — : _ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) , _CancelButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) , _FinishButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) , _ButtonTextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("DialogButtonText")) , _CanFinish(true) , _FinishButtonText(NSLOCTEXT("SWizard", "DefaultFinishButtonText", "Finish")) , _FinishButtonToolTip(NSLOCTEXT("SWizard", "DefaultFinishButtonTooltip", "Finish the wizard")) , _InitialPageIndex(0) , _DesiredSize(FVector2D(0, 0)) , _ShowPageList(true) , _ShowCancelButton(true) , _ShowBreadcrumbs(false) , _BreadcrumbButtonStyle(&FCoreStyle::Get().GetWidgetStyle< FButtonStyle >("BreadcrumbButton")) , _BreadcrumbTextStyle(&FCoreStyle::Get().GetWidgetStyle< FTextBlockStyle >("NormalText")) , _ShowHistoryButtons(true) , _ShowPageTitle(false) , _PageTitleTextStyle(&FCoreStyle::Get().GetWidgetStyle< FTextBlockStyle >("Wizard.PageTitle")) , _PageFooter()
187 Пустое тело функции.
```

<a id="sym-1167456"></a>

## SWizard::SLATE_STYLE_ARGUMENT

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 192 · prototype

```
FWizardPage SWizard::SLATE_STYLE_ARGUMENT(FButtonStyle,ButtonStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The button style used by next and back.
```

<a id="sym-1167457"></a>

## SWizard::SLATE_STYLE_ARGUMENT

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 255 · prototype

```
SWizard::SLATE_STYLE_ARGUMENT(FTextBlockStyle,BreadcrumbTextStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The text style to use for breadcrumbs if ShowBreadcrumbs is set to true.
```

<a id="sym-1167458"></a>

## SWizard::SLATE_ARGUMENT

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 258 · prototype

```
SWizard::SLATE_ARGUMENT(bool,ShowHistoryButtons)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Holds a flag indicating whether the previous and next buttons can be shown (default = true)
```

<a id="sym-1167459"></a>

## SWizard::CanShowPage

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 279 · prototype

```
bool SWizard::CanShowPage(int32 PageIndex) const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167186)

Комментарий исходника

```
Checks whether the page with the specified index can be shown.

@param PageIndex The index of the page to check.
@return true if the page can be shown, false otherwise.
```

<a id="sym-1167460"></a>

## SWizard::Construct

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 286 · prototype

```
void SWizard::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167187)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
```

<a id="sym-1167461"></a>

## SWizard::GetNumPages

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 293 · prototype

```
int32 SWizard::GetNumPages() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167205)

Комментарий исходника

```
Gets the number of pages that this wizard contains.

@return The number of pages.
```

<a id="sym-1167462"></a>

## SWizard::GetCurrentPageIndex

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 299 · prototype

```
int32 SWizard::GetCurrentPageIndex() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167206)

Комментарий исходника

```
Get the index of the current page.
@return The index of the current page.
```

<a id="sym-1167463"></a>

## SWizard::GetPageIndex

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 307 · prototype

```
int32 SWizard::GetPageIndex(const TSharedPtr<SWidget> & PageWidget) const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167207)

Комментарий исходника

```
Gets the index of the specified wizard page widget.

@param PageWidget The page widget to get the index for.
@return The index of the page, or INDEX_NONE if not found.
```

<a id="sym-1167464"></a>

## SWizard::ShowPage

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 314 · prototype

```
void SWizard::ShowPage(int32 PageIndex)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167188)

Комментарий исходника

```
Attempts to show the page with the specified index.

@param PageIndex The index of the page to show.
```

<a id="sym-1167465"></a>

## SWizard::AdvanceToPage

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 317 · prototype

```
void SWizard::AdvanceToPage(int32 PageIndex)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167194)

Комментарий исходника

```
Shows the page with the specified index, but preserves page history.
```

<a id="sym-1167466"></a>

## SWizard::GetWidgetToFocusOnActivate

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 320 · prototype

```
TSharedPtr<SWidget> SWizard::GetWidgetToFocusOnActivate()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167195)

Комментарий исходника

```
Get the widget to focus on activation
```

<a id="sym-1167467"></a>

## SWizard::ComputeDesiredSize

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 326 · prototype

```
FVector2D SWizard::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167189)

<a id="sym-1167468"></a>

## SWizard::Page

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 336 · function

```
FWizardPage::FArguments SWizard::Page()
```

AST · строки 336–340

```
338 Объявляет — FWizardPage::FArguments Args;
339 Возвращает Args
```

<a id="sym-1167469"></a>

## SWizard::HandleCancelButtonClicked

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 345 · prototype

```
FReply SWizard::HandleCancelButtonClicked()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167190)

Комментарий исходника

```
Callback for clicking the 'Cancel' button.
```

<a id="sym-1167470"></a>

## SWizard::HandleFinishButtonClicked

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 348 · prototype

```
FReply SWizard::HandleFinishButtonClicked()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167191)

Комментарий исходника

```
Callback for clicking the 'Launch' button.
```

<a id="sym-1167471"></a>

## SWizard::HandleNextButtonClicked

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 351 · prototype

```
FReply SWizard::HandleNextButtonClicked()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167196)

Комментарий исходника

```
Callback for clicking the 'Next' button.
```

<a id="sym-1167472"></a>

## SWizard::HandleNextButtonIsEnabled

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 354 · prototype

```
bool SWizard::HandleNextButtonIsEnabled() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167197)

Комментарий исходника

```
Callback for getting the enabled state of the 'Next' button.
```

<a id="sym-1167473"></a>

## SWizard::HandleNextButtonVisibility

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 357 · prototype

```
EVisibility SWizard::HandleNextButtonVisibility() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167198)

Комментарий исходника

```
Callback for getting the visibility of the 'Next' button.
```

<a id="sym-1167474"></a>

## SWizard::HandlePageButtonCheckStateChanged

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 360 · prototype

```
void SWizard::HandlePageButtonCheckStateChanged(ECheckBoxState NewState,int32 PageIndex)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167199)

Комментарий исходника

```
Callback for getting the checked state of a page button.
```

<a id="sym-1167475"></a>

## SWizard::HandlePageButtonIsChecked

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 363 · prototype

```
ECheckBoxState SWizard::HandlePageButtonIsChecked(int32 PageIndex) const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167200)

Комментарий исходника

```
Callback for clicking a page button.
```

<a id="sym-1167476"></a>

## SWizard::HandlePageButtonIsEnabled

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 366 · prototype

```
bool SWizard::HandlePageButtonIsEnabled(int32 PageIndex) const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167201)

Комментарий исходника

```
Callback for getting the enabled state of a page button.
```

<a id="sym-1167477"></a>

## SWizard::HandlePrevButtonClicked

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 369 · prototype

```
FReply SWizard::HandlePrevButtonClicked()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167202)

Комментарий исходника

```
Callback for clicking the 'Previous' button.
```

<a id="sym-1167478"></a>

## SWizard::HandlePrevButtonIsEnabled

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 372 · prototype

```
bool SWizard::HandlePrevButtonIsEnabled() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167203)

Комментарий исходника

```
Callback for getting the enabled state of the 'Previous' button.
```

<a id="sym-1167479"></a>

## SWizard::HandlePrevButtonVisibility

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 375 · prototype

```
EVisibility SWizard::HandlePrevButtonVisibility() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167204)

Комментарий исходника

```
Callback for getting the visibility of the 'Previous' button.
```

<a id="sym-1167480"></a>

## SWizard::HandleBreadcrumbClicked

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 378 · prototype

```
void SWizard::HandleBreadcrumbClicked(const int32 & PageIndex)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167208)

Комментарий исходника

```
Callback for when a breadcrumb is clicked.
```

<a id="sym-1167481"></a>

## SWizard::GetNextPageIndex

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 381 · prototype

```
int32 SWizard::GetNextPageIndex() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167192)

Комментарий исходника

```
Get the next page index to display.
```

<a id="sym-1167482"></a>

## SWizard::GetPrevPageIndex

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 384 · prototype

```
int32 SWizard::GetPrevPageIndex() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167193)

Комментарий исходника

```
Get the previous page index to display.
```

<a id="sym-1167483"></a>

## SWizard::HandleGetPageTitle

Source/Runtime/AppFramework/Public/Widgets/Workflow/SWizard.h, строка 387 · prototype

```
FText SWizard::HandleGetPageTitle() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167209)

Комментарий исходника

```
Get the page title to display for the current page.
```

<a id="sym-1167484"></a>

## FAudioMixerModuleAudioUnit::StartupModule

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerAudioUnit.cpp, строка 16 · function

```
void FAudioMixerModuleAudioUnit::StartupModule()
```

AST · строки 16–21

```
18 Вызывает IAudioDeviceModule::StartupModule()
20 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("AudioMixerCore"))
```

<a id="sym-1167485"></a>

## FAudioMixerModuleAudioUnit::IsAudioMixerModule

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerAudioUnit.cpp, строка 23 · function

```
bool FAudioMixerModuleAudioUnit::IsAudioMixerModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1167486"></a>

## FAudioMixerModuleAudioUnit::CreateAudioMixerPlatformInterface

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerAudioUnit.cpp, строка 25 · function

```
Audio::IAudioMixerPlatformInterface * FAudioMixerModuleAudioUnit::CreateAudioMixerPlatformInterface()
```

AST · строки 25–28

```
27 Возвращает new Audio::FMixerPlatformAudioUnit()
```

<a id="sym-1167487"></a>

## IMPLEMENT_MODULE

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerAudioUnit.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FAudioMixerModuleAudioUnit,AudioMixerAudioUnit)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1167488"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 31 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioMixerAudioUnit,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1167489"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioMixerAudioUnit)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1167490"></a>

## Audio::IncrementIOSAudioMixerPlatformSuspendCounter

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 40 · function

```
void Audio::IncrementIOSAudioMixerPlatformSuspendCounter()
```

Передаёт управление FMixerPlatformAudioUnit::IncrementSuspendCounter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает FMixerPlatformAudioUnit::IncrementSuspendCounter()
```

<a id="sym-1167491"></a>

## Audio::DecrementIOSAudioMixerPlatformSuspendCounter

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 45 · function

```
void Audio::DecrementIOSAudioMixerPlatformSuspendCounter()
```

Передаёт управление FMixerPlatformAudioUnit::DecrementSuspendCounter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает FMixerPlatformAudioUnit::DecrementSuspendCounter()
```

<a id="sym-1167492"></a>

## Audio::FMixerPlatformAudioUnit::FMixerPlatformAudioUnit

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 50 · function

```
Audio::FMixerPlatformAudioUnit::FMixerPlatformAudioUnit()
```

AST · строки 50–61

```
51 Инициализирует — : bSuspended(false) , bInitialized(false) , bInCallback(false) , SubmittedBufferPtr(nullptr) , RemainingBytesInCurrentSubmittedBuffer(0) , BytesPerSubmittedBuffer(0) , GraphSampleRate(DefaultSampleRate) , NumSamplesPerRenderCallback(0) , NumSamplesPerDeviceCallback(0)
60 Пустое тело функции.
```

<a id="sym-1167493"></a>

## Audio::FMixerPlatformAudioUnit::~FMixerPlatformAudioUnit

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 63 · function

```
Audio::FMixerPlatformAudioUnit::~FMixerPlatformAudioUnit()
```

AST · строки 63–69

```
65 Если (bInitialized)
67   Вызывает TeardownHardware()
```

<a id="sym-1167494"></a>

## Audio::FMixerPlatformAudioUnit::GetNumFrames

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 71 · function

```
int32 Audio::FMixerPlatformAudioUnit::GetNumFrames(const int32 InNumReqestedFrames)
```

Возвращает результат AlignArbitrary с аргументами InNumReqestedFrames, 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает AlignArbitrary(InNumReqestedFrames, 4)
```

<a id="sym-1167495"></a>

## Audio::FMixerPlatformAudioUnit::InitializeHardware

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 76 · function

```
bool Audio::FMixerPlatformAudioUnit::InitializeHardware()
```

AST с фрагментами · строки 76–224

```
78 Если (bInitialized)
80   Возвращает false
83 Записывает в bSupportsBackgroundAudio значение false
84 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsBackgroundAudio"), bSupportsBackgroundAudio, GEngineIni)
86 Объявляет — OSStatus Status;
87 Записывает в GraphSampleRate значение (double) InternalPlatformSettings.SampleRate
88 Объявляет — UInt32 BufferSize = (UInt32) GetNumFrames(InternalPlatformSettings.CallbackBufferFrameSize);
90 Объявляет — const int32 NumChannels = 2;
92 Если (GraphSampleRate == 0)
94   Записывает в GraphSampleRate значение DefaultSampleRate
97 Если (BufferSize == 0)
99   Записывает в BufferSize значение DefaultBufferSize
102 Записывает в BytesPerSubmittedBuffer значение BufferSize * NumChannels * sizeof(float)
103 Вызывает check(BytesPerSubmittedBuffer != 0)
105 Объявляет — NSError* error;
107 Объявляет — AVAudioSession* AudioSession = [AVAudioSession sharedInstance];
110 Объявляет — bool Success = [AudioSession setPreferredSampleRate:GraphSampleRate error:&error];
112 Если (!Success)
114   Вызывает UE_LOGF(LogAudioMixerAudioUnit, Display, "Error setting sample rate.")
117 Ветка препроцессора — #if PLATFORM_VISIONOS
118   Операция — Success = [AudioSession setIntendedSpatialExperience:AVAudioSessionSpatialExperienceBypassed options:nil error:&error];
119   Если (!Success)
121     Вызывает UE_LOGF(LogAudioMixerAudioUnit, Display, "Error while setting spatial experience to bypass for VisionOS.")
126 Объявляет — float AudioMixerBufferSizeInSec = InternalPlatformSettings.CallbackBufferFrameSize / GraphSampleRate;
127 Операция — Success = [AudioSession setPreferredIOBufferDuration:AudioMixerBufferSizeInSec error: &error];
129 Объявляет — int32 FinalBufferSize = [AudioSession IOBufferDuration] * GraphSampleRate;
130 Объявляет — int32 FinalPreferredBufferSize = [AudioSession preferredIOBufferDuration] * GraphSampleRate;
132 Записывает в BytesPerSubmittedBuffer значение FinalBufferSize * NumChannels * sizeof(float)
133 Вызывает check(BytesPerSubmittedBuffer != 0)
135 Вызывает UE_LOGF(LogAudioMixerAudioUnit, Display, "Device Sample Rate: %f", GraphSampleRate)
136 Вызывает check(GraphSampleRate != 0)
138 Операция — Success
140 Если (!Success)
142   Вызывает UE_LOGF(LogAudioMixerAudioUnit, Display, "Error starting audio session.")
145 Вызывает UE_LOGF(LogAudioMixerAudioUnit, Display, "Bytes per submitted buffer: %d", BytesPerSubmittedBuffer)
148 Записывает в OutputFormat.mFormatID значение kAudioFormatLinearPCM
149 Записывает в OutputFormat.mFormatFlags значение kAudioFormatFlagIsFloat | kAudioFormatFlagsNativeEndian | kAudioFormatFlagIsPacked
150 Записывает в OutputFormat.mChannelsPerFrame значение 2
151 Записывает в OutputFormat.mBytesPerFrame значение sizeof(float) * OutputFormat.mChannelsPerFrame
152 Записывает в OutputFormat.mFramesPerPacket значение 1
153 Записывает в OutputFormat.mBytesPerPacket значение OutputFormat.mBytesPerFrame * OutputFormat.mFramesPerPacket
154 Записывает в OutputFormat.mBitsPerChannel значение 8 * sizeof(float)
155 Записывает в OutputFormat.mSampleRate значение GraphSampleRate
157 Записывает в Status значение NewAUGraph(&AudioUnitGraph)
158 Если (Status != noErr)
160   Вызывает HandleError(TEXT("Failed to create audio unit graph!"))
161   Возвращает false
164 Объявляет — AudioComponentDescription UnitDescription;
167 Записывает в UnitDescription.componentType значение kAudioUnitType_Output
170 Записывает в UnitDescription.componentSubType значение kAudioUnitSubType_RemoteIO
171 Записывает в UnitDescription.componentManufacturer значение kAudioUnitManufacturer_Apple
172 Записывает в UnitDescription.componentFlags значение 0
173 Записывает в UnitDescription.componentFlagsMask значение 0
174 Записывает в Status значение AUGraphAddNode(AudioUnitGraph, &UnitDescription, &OutputNode)
175 Если (Status != noErr)
177   Вызывает HandleError(TEXT("Failed to initialize audio output node!"), true)
178   Возвращает false
181 Записывает в Status значение AUGraphOpen(AudioUnitGraph)
182 Если (Status != noErr)
184   Вызывает HandleError(TEXT("Failed to open audio unit graph"), true)
185   Возвращает false
188 Записывает в Status значение AUGraphNodeInfo(AudioUnitGraph, OutputNode, nullptr, &OutputUnit)
189 Если (Status != noErr)
191   Вызывает HandleError(TEXT("Failed to retrieve output unit reference!"), true)
192   Возвращает false
195 Записывает в Status значение AudioUnitSetProperty(OutputUnit, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Input, 0, &OutputFormat, sizeof(AudioStreamBasicDescription))
201 Если (Status != noErr)
203   Вызывает HandleError(TEXT("Failed to set output format!"), true)
204   Возвращает false
208 Записывает в AudioStreamInfo.DeviceInfo значение GetPlatformDeviceInfo()
210 Объявляет — AURenderCallbackStruct InputCallback;
211 Записывает в InputCallback.inputProc значение &AudioRenderCallback
212 Записывает в InputCallback.inputProcRefCon значение this
213 Записывает в Status значение AUGraphSetNodeInputCallback(AudioUnitGraph, OutputNode, 0, &InputCallback)
217 Вызывает UE_CLOGF(Status != noErr, LogAudioMixerAudioUnit, Error, "Failed to set input callback for audio output node")
219 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Closed
221 Записывает в bInitialized значение true
223 Возвращает true
```

<a id="sym-1167496"></a>

## Audio::FMixerPlatformAudioUnit::CheckAudioDeviceChange

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 226 · function

```
bool Audio::FMixerPlatformAudioUnit::CheckAudioDeviceChange()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 226–230

```
229 Возвращает false
```

<a id="sym-1167497"></a>

## Audio::FMixerPlatformAudioUnit::TeardownHardware

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 232 · function

```
bool Audio::FMixerPlatformAudioUnit::TeardownHardware()
```

AST · строки 232–251

```
234 Если (!bInitialized)
236   Возвращает true
239 Вызывает StopAudioStream()
240 Вызывает CloseAudioStream()
242 Вызывает DisposeAUGraph(AudioUnitGraph)
244 Записывает в AudioUnitGraph значение nullptr
245 Записывает в OutputNode значение -1
246 Записывает в OutputUnit значение nullptr
248 Записывает в bInitialized значение false
250 Возвращает true
```

<a id="sym-1167498"></a>

## Audio::FMixerPlatformAudioUnit::IsInitialized

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 253 · function

```
bool Audio::FMixerPlatformAudioUnit::IsInitialized() const
```

AST · строки 253–256

```
255 Возвращает bInitialized
```

<a id="sym-1167499"></a>

## Audio::FMixerPlatformAudioUnit::GetNumOutputDevices

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 258 · function

```
bool Audio::FMixerPlatformAudioUnit::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

AST · строки 258–263

```
260 Записывает в OutNumOutputDevices значение 1
262 Возвращает true
```

<a id="sym-1167500"></a>

## Audio::FMixerPlatformAudioUnit::GetOutputDeviceInfo

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 265 · function

```
bool Audio::FMixerPlatformAudioUnit::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

AST · строки 265–269

```
267 Записывает в OutInfo значение AudioStreamInfo.DeviceInfo
268 Возвращает true
```

<a id="sym-1167501"></a>

## Audio::FMixerPlatformAudioUnit::GetDefaultOutputDeviceIndex

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 271 · function

```
bool Audio::FMixerPlatformAudioUnit::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

AST · строки 271–276

```
273 Записывает в OutDefaultDeviceIndex значение 0
275 Возвращает true
```

<a id="sym-1167502"></a>

## Audio::FMixerPlatformAudioUnit::OpenAudioStream

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 278 · function

```
bool Audio::FMixerPlatformAudioUnit::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

AST · строки 278–316

```
280 Если (!bInitialized || AudioStreamInfo.StreamState != EAudioOutputStreamState::Closed)
282   Возвращает false
285 Записывает в OpenStreamParams значение Params
287 Вызывает AudioStreamInfo.Reset()
288 Записывает в AudioStreamInfo.OutputDeviceIndex значение OpenStreamParams.OutputDeviceIndex
289 Записывает в AudioStreamInfo.NumOutputFrames значение OpenStreamParams.NumFrames
290 Записывает в AudioStreamInfo.NumBuffers значение OpenStreamParams.NumBuffers
291 Записывает в AudioStreamInfo.AudioMixer значение OpenStreamParams.AudioMixer
292 Записывает в AudioStreamInfo.DeviceInfo значение GetPlatformDeviceInfo()
296 Записывает в NumSamplesPerRenderCallback значение AudioStreamInfo.NumOutputFrames * AudioStreamInfo.DeviceInfo.NumChannels
297 Записывает в NumSamplesPerDeviceCallback значение InternalPlatformSettings.CallbackBufferFrameSize * AudioStreamInfo.DeviceInfo.NumChannels
300 Вызывает GrowCircularBufferIfNeeded(NumSamplesPerRenderCallback, NumSamplesPerDeviceCallback)
303 Объявляет — OSStatus Status = AUGraphInitialize(AudioUnitGraph);
304 Если (Status != noErr)
306   Вызывает HandleError(TEXT("Failed to initialize audio graph!"), true)
307   Возвращает false
309 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Open
311 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.AddRaw(this, &FMixerPlatformAudioUnit::SuspendContext)
312 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.AddRaw(this, &FMixerPlatformAudioUnit::ResumeContext)
313 Вызывает FCoreDelegates::AudioInterruptionDelegate.AddRaw(this, &FMixerPlatformAudioUnit::InterruptContext)
315 Возвращает true
```

<a id="sym-1167503"></a>

## Audio::FMixerPlatformAudioUnit::CloseAudioStream

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 318 · function

```
bool Audio::FMixerPlatformAudioUnit::CloseAudioStream()
```

AST · строки 318–332

```
320 Если (!bInitialized || (AudioStreamInfo.StreamState != EAudioOutputStreamState::Open && AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped))
322   Возвращает false
325 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Closed
327 Вызывает FCoreDelegates::AudioInterruptionDelegate.RemoveAll(this)
328 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.RemoveAll(this)
329 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.RemoveAll(this)
331 Возвращает true
```

<a id="sym-1167504"></a>

## Audio::FMixerPlatformAudioUnit::StartAudioStream

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 334 · function

```
bool Audio::FMixerPlatformAudioUnit::StartAudioStream()
```

AST · строки 334–352

```
336 Если (!bInitialized || (AudioStreamInfo.StreamState != EAudioOutputStreamState::Open && AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped))
338   Возвращает false
341 Вызывает BeginGeneratingAudio()
344 Объявляет — OSStatus Status = AUGraphStart(AudioUnitGraph);
345 Если (Status != noErr)
347   Вызывает HandleError(TEXT("Failed to start audio graph!"), true)
348   Возвращает false
351 Возвращает true
```

<a id="sym-1167505"></a>

## Audio::FMixerPlatformAudioUnit::StopAudioStream

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 354 · function

```
bool Audio::FMixerPlatformAudioUnit::StopAudioStream()
```

AST · строки 354–365

```
356 Если (!bInitialized || AudioStreamInfo.StreamState != EAudioOutputStreamState::Running)
358   Возвращает false
361 Вызывает StopGeneratingAudio()
362 Вызывает AUGraphStop(AudioUnitGraph)
364 Возвращает true
```

<a id="sym-1167506"></a>

## Audio::FMixerPlatformAudioUnit::MoveAudioStreamToNewAudioDevice

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 367 · function

```
bool Audio::FMixerPlatformAudioUnit::MoveAudioStreamToNewAudioDevice(const FString & InNewDeviceId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 367–372

```
371 Возвращает false
```

<a id="sym-1167507"></a>

## Audio::FMixerPlatformAudioUnit::GetPlatformDeviceInfo

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 374 · function

```
FAudioPlatformDeviceInfo Audio::FMixerPlatformAudioUnit::GetPlatformDeviceInfo() const
```

AST с фрагментами · строки 374–389

```
376 Объявляет — FAudioPlatformDeviceInfo DeviceInfo;
378 Объявляет — AVAudioSession* AudioSession = [AVAudioSession sharedInstance];
379 Объявляет — double SampleRate = [AudioSession preferredSampleRate]; DeviceInfo.SampleRate = (int32)SampleRate;
381 Записывает в DeviceInfo.NumChannels значение 2
382 Записывает в DeviceInfo.Format значение EAudioMixerStreamDataFormat::Float
383 Вызывает DeviceInfo.OutputChannelArray.SetNum(2)
384 Записывает в DeviceInfo.OutputChannelArray[0] значение EAudioMixerChannel::FrontLeft
385 Записывает в DeviceInfo.OutputChannelArray[1] значение EAudioMixerChannel::FrontRight
386 Записывает в DeviceInfo.bIsSystemDefault значение true
388 Возвращает DeviceInfo
```

<a id="sym-1167508"></a>

## Audio::FMixerPlatformAudioUnit::SubmitBuffer

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 391 · function

```
void Audio::FMixerPlatformAudioUnit::SubmitBuffer(const uint8 * Buffer)
```

AST · строки 391–402

```
393 Если (!Buffer || bIsUsingNullDevice)
395   Завершает вызов без значения
398 Объявляет — const int32 BytesToSubmitToAudioMixer = NumSamplesPerRenderCallback * sizeof(float);
400 Объявляет — int32 PushResult = CircularOutputBuffer.Push((const int8*)Buffer, BytesToSubmitToAudioMixer);
401 Вызывает check(PushResult == BytesToSubmitToAudioMixer)
```

<a id="sym-1167509"></a>

## Audio::FMixerPlatformAudioUnit::GetDefaultDeviceName

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 404 · function

```
FString Audio::FMixerPlatformAudioUnit::GetDefaultDeviceName()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает FString()
```

<a id="sym-1167510"></a>

## Audio::FMixerPlatformAudioUnit::GetPlatformSettings

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 409 · function

```
FAudioPlatformSettings Audio::FMixerPlatformAudioUnit::GetPlatformSettings() const
```

AST с фрагментами · строки 409–452

```
411 Записывает в InternalPlatformSettings значение FAudioPlatformSettings::GetPlatformSettings(FPlatformProperties::GetRuntimeSettingsClassName())
414 Объявляет — FString TempString;
417 Если (FParse::Value(FCommandLine::Get(), TEXT("-ForceIOSAudioMixerBufferSize="), TempString))
419   Записывает в InternalPlatformSettings.CallbackBufferFrameSize значение FCString::Atoi(*TempString)
423 Если (FParse::Value(FCommandLine::Get(), TEXT("-ForceIOSAudioMixerNumBuffers="), TempString))
425   Записывает в InternalPlatformSettings.NumBuffers значение FCString::Atoi(*TempString)
428 Объявляет — AVAudioSession* AudioSession = [AVAudioSession sharedInstance];
429 Объявляет — double PreferredBufferSizeInSec = [AudioSession preferredIOBufferDuration];
430 Объявляет — double BufferSizeInSec = [AudioSession IOBufferDuration];
431 Объявляет — double SampleRate = [AudioSession preferredSampleRate];
433 Объявляет — int32 NumFrames;
435 Если (BufferSizeInSec == 0.0)
437   Записывает в NumFrames значение DefaultBufferSize
439 Иначе
441   Записывает в NumFrames значение (int32)(SampleRate * BufferSizeInSec)
444 Если (FMath::IsNearlyZero(SampleRate))
446   Записывает в SampleRate значение DefaultSampleRate
449 Записывает в InternalPlatformSettings.SampleRate значение SampleRate
451 Возвращает InternalPlatformSettings
```

<a id="sym-1167511"></a>

## Audio::FMixerPlatformAudioUnit::IncrementSuspendCounter

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 454 · function

```
void Audio::FMixerPlatformAudioUnit::IncrementSuspendCounter()
```

AST · строки 454–460

```
456 Если (SuspendCounter == 0)
458   Вызывает FPlatformAtomics::InterlockedIncrement(&SuspendCounter)
```

<a id="sym-1167512"></a>

## Audio::FMixerPlatformAudioUnit::DecrementSuspendCounter

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 462 · function

```
void Audio::FMixerPlatformAudioUnit::DecrementSuspendCounter()
```

AST · строки 462–468

```
464 Если (SuspendCounter > 0)
466   Вызывает FPlatformAtomics::InterlockedDecrement(&SuspendCounter)
```

<a id="sym-1167513"></a>

## Audio::FMixerPlatformAudioUnit::ResumeContext

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 470 · function

```
void Audio::FMixerPlatformAudioUnit::ResumeContext()
```

AST · строки 470–494

```
472 Если (SuspendCounter > 0)
474   Вызывает FPlatformAtomics::InterlockedDecrement(&SuspendCounter)
476   Если (bIsUsingNullDevice)
478     Вызывает StopRunningNullDevice()
481   Если (AudioUnitGraph != NULL)
483     Вызывает AUGraphStart(AudioUnitGraph)
486   Если (OutputUnit != NULL)
488     Вызывает AudioOutputUnitStart(OutputUnit)
491   Вызывает UE_LOGF(LogAudioMixerAudioUnit, Display, "Resuming Audio")
492   Записывает в bSuspended значение false
```

<a id="sym-1167514"></a>

## Audio::FMixerPlatformAudioUnit::SuspendContext

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 496 · function

```
void Audio::FMixerPlatformAudioUnit::SuspendContext()
```

AST · строки 496–521

```
498 Ветка препроцессора — #if PLATFORM_IOS
499   Если (bSupportsBackgroundAudio)
501     Завершает вызов без значения
504 Если (SuspendCounter == 0)
506   Вызывает FPlatformAtomics::InterlockedIncrement(&SuspendCounter)
508   Если (AudioUnitGraph != NULL)
510     Вызывает AUGraphStop(AudioUnitGraph)
513   Если (OutputUnit != NULL)
515     Вызывает AudioOutputUnitStop(OutputUnit)
518   Вызывает UE_LOGF(LogAudioMixerAudioUnit, Display, "Suspending Audio")
519   Записывает в bSuspended значение true
```

<a id="sym-1167515"></a>

## Audio::FMixerPlatformAudioUnit::HandleError

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 523 · function

```
void Audio::FMixerPlatformAudioUnit::HandleError(const TCHAR * InLogOutput,bool bTeardown)
```

AST · строки 523–530

```
525 Вызывает UE_LOGF(LogAudioMixerAudioUnit, Log, "%ls", InLogOutput)
526 Если (bTeardown)
528   Вызывает TeardownHardware()
```

<a id="sym-1167516"></a>

## Audio::FMixerPlatformAudioUnit::GrowCircularBufferIfNeeded

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 532 · function

```
void Audio::FMixerPlatformAudioUnit::GrowCircularBufferIfNeeded(const int32 InNumSamplesPerRenderCallback,const int32 InNumSamplesPerDeviceCallback)
```

AST · строки 532–542

```
534 Объявляет — const int32 MaxCircularBufferCapacity = 2 * sizeof(float) * FMath::Max<int32>(NumSamplesPerRenderCallback, NumSamplesPerDeviceCallback);
536 Если (CircularOutputBuffer.GetCapacity() < MaxCircularBufferCapacity)
539   Вызывает CircularOutputBuffer.SetCapacity(MaxCircularBufferCapacity)
540   Вызывает UE_LOGF(LogAudioMixerAudioUnit, Display, "Growing iOS circular buffer to %i bytes.", MaxCircularBufferCapacity)
```

<a id="sym-1167517"></a>

## Audio::FMixerPlatformAudioUnit::InterruptContext

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 544 · function

```
void Audio::FMixerPlatformAudioUnit::InterruptContext(bool Interrupted)
```

AST · строки 544–554

```
546 Если (Interrupted)
548   Вызывает StartRunningNullDevice()
550 Иначе
552   Вызывает StopRunningNullDevice()
```

<a id="sym-1167518"></a>

## Audio::FMixerPlatformAudioUnit::PerformCallback

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 556 · function

```
bool Audio::FMixerPlatformAudioUnit::PerformCallback(AudioBufferList * OutputBufferData)
```

AST · строки 556–589

```
558 Записывает в bInCallback значение true
560 Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::Running)
563   Записывает в BytesPerSubmittedBuffer значение OutputBufferData->mBuffers[0].mDataByteSize
564   Объявляет — uint8* OutputBufferPtr = (uint8*)OutputBufferData->mBuffers[0].mData;
567   Записывает в NumSamplesPerDeviceCallback значение BytesPerSubmittedBuffer / static_cast<float>(sizeof(float))
568   Вызывает GrowCircularBufferIfNeeded(NumSamplesPerRenderCallback, NumSamplesPerDeviceCallback)
570   Цикл с условием — while (CircularOutputBuffer.Num() < BytesPerSubmittedBuffer)
572     Вызывает ReadNextBuffer()
575   Объявляет — int32 PopResult = CircularOutputBuffer.Pop((int8*)OutputBufferPtr, BytesPerSubmittedBuffer);
576   Вызывает check(PopResult == BytesPerSubmittedBuffer)
578 Иначе
580   Цикл — for (uint32 bufferItr = 0; bufferItr < OutputBufferData->mNumberBuffers; ++bufferItr)
582     Вызывает memset(OutputBufferData->mBuffers[bufferItr].mData, 0, OutputBufferData->mBuffers[bufferItr].mDataByteSize)
586 Записывает в bInCallback значение false
588 Возвращает true
```

<a id="sym-1167519"></a>

## Audio::FMixerPlatformAudioUnit::AudioRenderCallback

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.cpp, строка 591 · function

```
OSStatus Audio::FMixerPlatformAudioUnit::AudioRenderCallback(void * RefCon,AudioUnitRenderActionFlags * ActionFlags,const AudioTimeStamp * TimeStamp,UInt32 BusNumber,UInt32 NumFrames,AudioBufferList * IOData)
```

AST · строки 591–601

```
596 Объявляет — FMixerPlatformAudioUnit* me = (FMixerPlatformAudioUnit*) RefCon;
598 Вызывает me->PerformCallback(IOData)
600 Возвращает noErr
```

<a id="sym-1167520"></a>

## Audio::FMixerPlatformAudioUnit::FMixerPlatformAudioUnit

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 19 · prototype

```
Audio::FMixerPlatformAudioUnit::FMixerPlatformAudioUnit()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167492)

<a id="sym-1167521"></a>

## Audio::FMixerPlatformAudioUnit::~FMixerPlatformAudioUnit

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 20 · prototype

```
Audio::FMixerPlatformAudioUnit::~FMixerPlatformAudioUnit()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167493)

<a id="sym-1167522"></a>

## Audio::FMixerPlatformAudioUnit::GetPlatformApi

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 23 · function

```
FString Audio::FMixerPlatformAudioUnit::GetPlatformApi() const
```

Возвращает результат TEXT с аргументами "AudioUnit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("AudioUnit")
```

<a id="sym-1167523"></a>

## Audio::FMixerPlatformAudioUnit::InitializeHardware

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 24 · prototype

```
bool Audio::FMixerPlatformAudioUnit::InitializeHardware()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167495)

<a id="sym-1167524"></a>

## Audio::FMixerPlatformAudioUnit::CheckAudioDeviceChange

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 25 · prototype

```
bool Audio::FMixerPlatformAudioUnit::CheckAudioDeviceChange()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167496)

<a id="sym-1167525"></a>

## Audio::FMixerPlatformAudioUnit::TeardownHardware

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 26 · prototype

```
bool Audio::FMixerPlatformAudioUnit::TeardownHardware()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167497)

<a id="sym-1167526"></a>

## Audio::FMixerPlatformAudioUnit::IsInitialized

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 27 · prototype

```
bool Audio::FMixerPlatformAudioUnit::IsInitialized() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167498)

<a id="sym-1167527"></a>

## Audio::FMixerPlatformAudioUnit::GetNumOutputDevices

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 28 · prototype

```
bool Audio::FMixerPlatformAudioUnit::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167499)

<a id="sym-1167528"></a>

## Audio::FMixerPlatformAudioUnit::GetOutputDeviceInfo

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 29 · prototype

```
bool Audio::FMixerPlatformAudioUnit::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167500)

<a id="sym-1167529"></a>

## Audio::FMixerPlatformAudioUnit::GetDefaultOutputDeviceIndex

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 30 · prototype

```
bool Audio::FMixerPlatformAudioUnit::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167501)

<a id="sym-1167530"></a>

## Audio::FMixerPlatformAudioUnit::OpenAudioStream

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 31 · prototype

```
bool Audio::FMixerPlatformAudioUnit::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167502)

<a id="sym-1167531"></a>

## Audio::FMixerPlatformAudioUnit::CloseAudioStream

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 32 · prototype

```
bool Audio::FMixerPlatformAudioUnit::CloseAudioStream()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167503)

<a id="sym-1167532"></a>

## Audio::FMixerPlatformAudioUnit::StartAudioStream

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 33 · prototype

```
bool Audio::FMixerPlatformAudioUnit::StartAudioStream()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167504)

<a id="sym-1167533"></a>

## Audio::FMixerPlatformAudioUnit::StopAudioStream

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 34 · prototype

```
bool Audio::FMixerPlatformAudioUnit::StopAudioStream()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167505)

<a id="sym-1167534"></a>

## Audio::FMixerPlatformAudioUnit::MoveAudioStreamToNewAudioDevice

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 35 · prototype

```
bool Audio::FMixerPlatformAudioUnit::MoveAudioStreamToNewAudioDevice(const FString & InNewDeviceId)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167506)

<a id="sym-1167535"></a>

## Audio::FMixerPlatformAudioUnit::GetPlatformDeviceInfo

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 36 · prototype

```
FAudioPlatformDeviceInfo Audio::FMixerPlatformAudioUnit::GetPlatformDeviceInfo() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167507)

<a id="sym-1167536"></a>

## Audio::FMixerPlatformAudioUnit::SubmitBuffer

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 37 · prototype

```
void Audio::FMixerPlatformAudioUnit::SubmitBuffer(const uint8 * Buffer)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167508)

<a id="sym-1167537"></a>

## Audio::FMixerPlatformAudioUnit::GetDefaultDeviceName

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 38 · prototype

```
FString Audio::FMixerPlatformAudioUnit::GetDefaultDeviceName()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167509)

<a id="sym-1167538"></a>

## Audio::FMixerPlatformAudioUnit::GetPlatformSettings

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 39 · prototype

```
FAudioPlatformSettings Audio::FMixerPlatformAudioUnit::GetPlatformSettings() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167510)

<a id="sym-1167539"></a>

## Audio::FMixerPlatformAudioUnit::GetNumFrames

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 40 · prototype

```
int32 Audio::FMixerPlatformAudioUnit::GetNumFrames(const int32 InNumReqestedFrames)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167494)

<a id="sym-1167540"></a>

## Audio::FMixerPlatformAudioUnit::ResumeContext

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 41 · prototype

```
void Audio::FMixerPlatformAudioUnit::ResumeContext()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167513)

<a id="sym-1167541"></a>

## Audio::FMixerPlatformAudioUnit::SuspendContext

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 42 · prototype

```
void Audio::FMixerPlatformAudioUnit::SuspendContext()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167514)

<a id="sym-1167542"></a>

## Audio::FMixerPlatformAudioUnit::IncrementSuspendCounter

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 46 · prototype

```
void Audio::FMixerPlatformAudioUnit::IncrementSuspendCounter()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167511)

<a id="sym-1167543"></a>

## Audio::FMixerPlatformAudioUnit::DecrementSuspendCounter

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 47 · prototype

```
void Audio::FMixerPlatformAudioUnit::DecrementSuspendCounter()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167512)

<a id="sym-1167544"></a>

## Audio::FMixerPlatformAudioUnit::GrowCircularBufferIfNeeded

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 75 · prototype

```
void Audio::FMixerPlatformAudioUnit::GrowCircularBufferIfNeeded(const int32 InNumSamplesPerRenderCallback,const int32 InNumSamplesPerDeviceCallback)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167516)

Комментарий исходника

```
We may have to grow the circular buffer capacity since Audio Unit callback size is not guaranteed to be constant
Currently, this just zero's-out and reallocates, so it will pop. (We always keep largest capacity)
```

<a id="sym-1167545"></a>

## Audio::FMixerPlatformAudioUnit::InterruptContext

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 86 · prototype

```
void Audio::FMixerPlatformAudioUnit::InterruptContext(bool Interrupted)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167517)

<a id="sym-1167546"></a>

## Audio::FMixerPlatformAudioUnit::PerformCallback

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 88 · prototype

```
bool Audio::FMixerPlatformAudioUnit::PerformCallback(AudioBufferList * OutputBufferData)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167518)

<a id="sym-1167547"></a>

## Audio::FMixerPlatformAudioUnit::HandleError

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 89 · prototype

```
void Audio::FMixerPlatformAudioUnit::HandleError(const TCHAR * InLogOutput,bool bTeardown=true)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167515)

<a id="sym-1167548"></a>

## Audio::FMixerPlatformAudioUnit::AudioRenderCallback

Source/Runtime/Apple/AudioMixerAudioUnit/Private/AudioMixerPlatformAudioUnit.h, строка 90 · prototype

```
OSStatus Audio::FMixerPlatformAudioUnit::AudioRenderCallback(void * RefCon,AudioUnitRenderActionFlags * ActionFlags,const AudioTimeStamp * TimeStamp,UInt32 BusNumber,UInt32 NumFrames,AudioBufferList * IOData)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167519)

<a id="sym-1167549"></a>

## Audio::IncrementIOSAudioMixerPlatformSuspendCounter

Source/Runtime/Apple/AudioMixerAudioUnit/Public/AudioMixerPlatformAudioUnitUtils.h, строка 7 · prototype

```
void Audio::IncrementIOSAudioMixerPlatformSuspendCounter()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167490)

<a id="sym-1167550"></a>

## Audio::DecrementIOSAudioMixerPlatformSuspendCounter

Source/Runtime/Apple/AudioMixerAudioUnit/Public/AudioMixerPlatformAudioUnitUtils.h, строка 8 · prototype

```
void Audio::DecrementIOSAudioMixerPlatformSuspendCounter()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167491)

<a id="sym-1167551"></a>

## FAudioMixerModuleCoreAudio::StartupModule

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerCoreAudio.cpp, строка 14 · function

```
void FAudioMixerModuleCoreAudio::StartupModule()
```

AST · строки 14–19

```
16 Вызывает IAudioDeviceModule::StartupModule()
18 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("AudioMixerCore"))
```

<a id="sym-1167552"></a>

## FAudioMixerModuleCoreAudio::IsAudioMixerModule

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerCoreAudio.cpp, строка 21 · function

```
bool FAudioMixerModuleCoreAudio::IsAudioMixerModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1167553"></a>

## FAudioMixerModuleCoreAudio::CreateAudioMixerPlatformInterface

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerCoreAudio.cpp, строка 23 · function

```
Audio::IAudioMixerPlatformInterface * FAudioMixerModuleCoreAudio::CreateAudioMixerPlatformInterface()
```

AST · строки 23–26

```
25 Возвращает new Audio::FMixerPlatformCoreAudio()
```

<a id="sym-1167554"></a>

## IMPLEMENT_MODULE

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerCoreAudio.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FAudioMixerModuleCoreAudio,AudioMixerCoreAudio)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1167555"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioMixerAudioUnit,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1167556"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioMixerAudioUnit)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1167557"></a>

## Audio::FMixerPlatformCoreAudio::FMixerPlatformCoreAudio

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 31 · function

```
Audio::FMixerPlatformCoreAudio::FMixerPlatformCoreAudio()
```

AST · строки 31–39

```
32 Инициализирует — : bInitialized(false) , bInCallback(false) , SubmittedBufferPtr(nullptr) , RemainingBytesInCurrentSubmittedBuffer(0) , BytesPerSubmittedBuffer(0) , GraphSampleRate(DefaultSampleRate)
38 Пустое тело функции.
```

<a id="sym-1167558"></a>

## Audio::FMixerPlatformCoreAudio::~FMixerPlatformCoreAudio

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 41 · function

```
Audio::FMixerPlatformCoreAudio::~FMixerPlatformCoreAudio()
```

AST · строки 41–47

```
43 Если (bInitialized)
45   Вызывает TeardownHardware()
```

<a id="sym-1167559"></a>

## Audio::FMixerPlatformCoreAudio::GetNumFrames

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 49 · function

```
int32 Audio::FMixerPlatformCoreAudio::GetNumFrames(const int32 InNumReqestedFrames)
```

AST · строки 49–53

```
52 Возвращает DefaultBufferSize
```

<a id="sym-1167560"></a>

## Audio::FMixerPlatformCoreAudio::InitializeHardware

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 55 · function

```
bool Audio::FMixerPlatformCoreAudio::InitializeHardware()
```

AST · строки 55–198

```
57 Если (bInitialized)
59   Возвращает false
62 Объявляет — OSStatus Status;
63 Записывает в GraphSampleRate значение (double) AudioStreamInfo.DeviceInfo.SampleRate
64 Объявляет — UInt32 BufferSize = (UInt32) GetNumFrames(OpenStreamParams.NumFrames);
65 Объявляет — const int32 NumChannels = 2;
67 Если (GraphSampleRate == 0)
69   Записывает в GraphSampleRate значение DefaultSampleRate
72 Если (BufferSize == 0)
74   Записывает в BufferSize значение DefaultBufferSize
77 Записывает в BytesPerSubmittedBuffer значение BufferSize * NumChannels * sizeof(float)
78 Вызывает check(BytesPerSubmittedBuffer != 0)
79 Вызывает UE_LOGF(LogAudioMixerAudioUnit, Display, "Bytes per submitted buffer: %d", BytesPerSubmittedBuffer)
81 Объявляет — AudioObjectID DeviceAudioObjectID;
82 Объявляет — AudioObjectPropertyAddress DevicePropertyAddress;
83 Объявляет — UInt32 AudioDeviceQuerySize;
86 Записывает в DevicePropertyAddress.mSelector значение kAudioHardwarePropertyDefaultOutputDevice
87 Записывает в DevicePropertyAddress.mScope значение kAudioObjectPropertyScopeGlobal
88 Записывает в DevicePropertyAddress.mElement значение 0
89 Записывает в AudioDeviceQuerySize значение sizeof(AudioDeviceID)
90 Записывает в Status значение AudioObjectGetPropertyData(kAudioObjectSystemObject, &DevicePropertyAddress, 0, nullptr, &AudioDeviceQuerySize, &DeviceAudioObjectID)
92 Если (Status != 0)
94   Вызывает UE_LOGF(LogAudioMixerAudioUnit, Warning, "Error querying Audio Device ID: %i", Status)
97 Записывает в Status значение AudioObjectGetPropertyData(DeviceAudioObjectID, &DevicePropertyAddress, 0, nullptr, &AudioDeviceQuerySize, &GraphSampleRate)
99 Если (Status == 0)
101   Вызывает UE_LOGF(LogAudioMixerAudioUnit, Display, "Sample Rate: %f", GraphSampleRate)
103 Иначе
105   Вызывает UE_LOGF(LogAudioMixerAudioUnit, Warning, "Error querying Sample Rate: %i", Status)
110 Записывает в OutputFormat.mFormatID значение kAudioFormatLinearPCM
111 Записывает в OutputFormat.mFormatFlags значение kAudioFormatFlagIsFloat | kAudioFormatFlagsNativeEndian | kAudioFormatFlagIsPacked
112 Записывает в OutputFormat.mChannelsPerFrame значение 2
113 Записывает в OutputFormat.mBytesPerFrame значение sizeof(float) * OutputFormat.mChannelsPerFrame
114 Записывает в OutputFormat.mFramesPerPacket значение 1
115 Записывает в OutputFormat.mBytesPerPacket значение OutputFormat.mBytesPerFrame * OutputFormat.mFramesPerPacket
116 Записывает в OutputFormat.mBitsPerChannel значение 8 * sizeof(float)
117 Записывает в OutputFormat.mSampleRate значение GraphSampleRate
119 Записывает в Status значение NewAUGraph(&AudioUnitGraph)
120 Если (Status != noErr)
122   Вызывает HandleError(TEXT("Failed to create audio unit graph!"))
123   Возвращает false
126 Объявляет — AudioComponentDescription UnitDescription;
129 Записывает в UnitDescription.componentType значение kAudioUnitType_Output
131 Записывает в UnitDescription.componentSubType значение kAudioUnitSubType_DefaultOutput
132 Записывает в UnitDescription.componentManufacturer значение kAudioUnitManufacturer_Apple
133 Записывает в UnitDescription.componentFlags значение 0
134 Записывает в UnitDescription.componentFlagsMask значение 0
135 Записывает в Status значение AUGraphAddNode(AudioUnitGraph, &UnitDescription, &OutputNode)
136 Если (Status != noErr)
138   Вызывает HandleError(TEXT("Failed to initialize audio output node!"), true)
139   Возвращает false
142 Записывает в Status значение AUGraphOpen(AudioUnitGraph)
143 Если (Status != noErr)
145   Вызывает HandleError(TEXT("Failed to open audio unit graph"), true)
146   Возвращает false
149 Записывает в Status значение AUGraphNodeInfo(AudioUnitGraph, OutputNode, nullptr, &OutputUnit)
150 Если (Status != noErr)
152   Вызывает HandleError(TEXT("Failed to retrieve output unit reference!"), true)
153   Возвращает false
156 Записывает в Status значение AudioUnitSetProperty(OutputUnit, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Input, 0, &OutputFormat, sizeof(AudioStreamBasicDescription))
162 Если (Status != noErr)
164   Вызывает HandleError(TEXT("Failed to set output format!"), true)
165   Возвращает false
168 Записывает в DevicePropertyAddress.mSelector значение kAudioDevicePropertyBufferFrameSize
169 Записывает в DevicePropertyAddress.mScope значение kAudioObjectPropertyScopeGlobal
170 Записывает в DevicePropertyAddress.mElement значение 0
171 Записывает в AudioDeviceQuerySize значение sizeof(AUBufferSize)
172 Записывает в Status значение AudioObjectSetPropertyData(DeviceAudioObjectID, &DevicePropertyAddress, 0, nullptr, AudioDeviceQuerySize, &AUBufferSize)
173 Если (Status != 0)
175   Вызывает HandleError(TEXT("Failed to set buffer size!"), true)
176   Возвращает false
179 Записывает в AudioStreamInfo.NumOutputFrames значение BufferSize
181 Записывает в AudioStreamInfo.DeviceInfo значение GetPlatformDeviceInfo()
183 Объявляет — AURenderCallbackStruct InputCallback;
184 Записывает в InputCallback.inputProc значение &AudioRenderCallback
185 Записывает в InputCallback.inputProcRefCon значение this
186 Записывает в Status значение AUGraphSetNodeInputCallback(AudioUnitGraph, OutputNode, 0, &InputCallback)
190 Вызывает UE_CLOGF(Status != noErr, LogAudioMixerAudioUnit, Error, "Failed to set input callback for audio output node")
192 Записывает в OpenStreamParams.NumFrames значение BufferSize
193 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Closed
195 Записывает в bInitialized значение true
197 Возвращает true
```

<a id="sym-1167561"></a>

## Audio::FMixerPlatformCoreAudio::CheckAudioDeviceChange

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 200 · function

```
bool Audio::FMixerPlatformCoreAudio::CheckAudioDeviceChange()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 200–204

```
203 Возвращает false
```

<a id="sym-1167562"></a>

## Audio::FMixerPlatformCoreAudio::TeardownHardware

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 206 · function

```
bool Audio::FMixerPlatformCoreAudio::TeardownHardware()
```

AST · строки 206–225

```
208 Если (!bInitialized)
210   Возвращает true
213 Вызывает StopAudioStream()
214 Вызывает CloseAudioStream()
216 Вызывает DisposeAUGraph(AudioUnitGraph)
218 Записывает в AudioUnitGraph значение nullptr
219 Записывает в OutputNode значение -1
220 Записывает в OutputUnit значение nullptr
222 Записывает в bInitialized значение false
224 Возвращает true
```

<a id="sym-1167563"></a>

## Audio::FMixerPlatformCoreAudio::IsInitialized

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 227 · function

```
bool Audio::FMixerPlatformCoreAudio::IsInitialized() const
```

AST · строки 227–230

```
229 Возвращает bInitialized
```

<a id="sym-1167564"></a>

## Audio::FMixerPlatformCoreAudio::GetNumOutputDevices

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 232 · function

```
bool Audio::FMixerPlatformCoreAudio::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

AST · строки 232–237

```
234 Записывает в OutNumOutputDevices значение 1
236 Возвращает true
```

<a id="sym-1167565"></a>

## Audio::FMixerPlatformCoreAudio::GetOutputDeviceInfo

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 239 · function

```
bool Audio::FMixerPlatformCoreAudio::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

AST · строки 239–243

```
241 Записывает в OutInfo значение AudioStreamInfo.DeviceInfo
242 Возвращает true
```

<a id="sym-1167566"></a>

## Audio::FMixerPlatformCoreAudio::GetDefaultOutputDeviceIndex

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 245 · function

```
bool Audio::FMixerPlatformCoreAudio::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

AST · строки 245–250

```
247 Записывает в OutDefaultDeviceIndex значение 0
249 Возвращает true
```

<a id="sym-1167567"></a>

## Audio::FMixerPlatformCoreAudio::OpenAudioStream

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 252 · function

```
bool Audio::FMixerPlatformCoreAudio::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

AST · строки 252–275

```
254 Если (!bInitialized || AudioStreamInfo.StreamState != EAudioOutputStreamState::Closed)
256   Возвращает false
259 Записывает в AudioStreamInfo.OutputDeviceIndex значение Params.OutputDeviceIndex
260 Записывает в AudioStreamInfo.AudioMixer значение Params.AudioMixer
262 Записывает в OpenStreamParams значение Params
265 Объявляет — OSStatus Status = AUGraphInitialize(AudioUnitGraph);
266 Если (Status != noErr)
268   Вызывает HandleError(TEXT("Failed to initialize audio graph!"), true)
269   Возвращает false
272 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Open
274 Возвращает true
```

<a id="sym-1167568"></a>

## Audio::FMixerPlatformCoreAudio::CloseAudioStream

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 277 · function

```
bool Audio::FMixerPlatformCoreAudio::CloseAudioStream()
```

AST · строки 277–287

```
279 Если (!bInitialized || (AudioStreamInfo.StreamState != EAudioOutputStreamState::Open && AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped))
281   Возвращает false
284 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Closed
286 Возвращает true
```

<a id="sym-1167569"></a>

## Audio::FMixerPlatformCoreAudio::StartAudioStream

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 289 · function

```
bool Audio::FMixerPlatformCoreAudio::StartAudioStream()
```

AST · строки 289–307

```
291 Если (!bInitialized || (AudioStreamInfo.StreamState != EAudioOutputStreamState::Open && AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped))
293   Возвращает false
296 Вызывает BeginGeneratingAudio()
299 Объявляет — OSStatus Status = AUGraphStart(AudioUnitGraph);
300 Если (Status != noErr)
302   Вызывает HandleError(TEXT("Failed to start audio graph!"), true)
303   Возвращает false
306 Возвращает true
```

<a id="sym-1167570"></a>

## Audio::FMixerPlatformCoreAudio::StopAudioStream

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 309 · function

```
bool Audio::FMixerPlatformCoreAudio::StopAudioStream()
```

AST · строки 309–330

```
311 Если (!bInitialized)
313   Возвращает false
316 Если (AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped && AudioStreamInfo.StreamState != EAudioOutputStreamState::Closed)
318   Вызывает AUGraphStop(AudioUnitGraph)
320   Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::Running)
322     Вызывает StopGeneratingAudio()
325   Вызывает check(AudioStreamInfo.StreamState == EAudioOutputStreamState::Stopped)
329 Возвращает true
```

<a id="sym-1167571"></a>

## Audio::FMixerPlatformCoreAudio::MoveAudioStreamToNewAudioDevice

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 332 · function

```
bool Audio::FMixerPlatformCoreAudio::MoveAudioStreamToNewAudioDevice(const FString & InNewDeviceId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 332–336

```
335 Возвращает false
```

<a id="sym-1167572"></a>

## Audio::FMixerPlatformCoreAudio::GetPlatformDeviceInfo

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 338 · function

```
FAudioPlatformDeviceInfo Audio::FMixerPlatformCoreAudio::GetPlatformDeviceInfo() const
```

AST · строки 338–351

```
340 Объявляет — FAudioPlatformDeviceInfo DeviceInfo;
342 Записывает в DeviceInfo.SampleRate значение GraphSampleRate
343 Записывает в DeviceInfo.NumChannels значение 2
344 Записывает в DeviceInfo.Format значение EAudioMixerStreamDataFormat::Float
345 Вызывает DeviceInfo.OutputChannelArray.SetNum(2)
346 Записывает в DeviceInfo.OutputChannelArray[0] значение EAudioMixerChannel::FrontLeft
347 Записывает в DeviceInfo.OutputChannelArray[1] значение EAudioMixerChannel::FrontRight
348 Записывает в DeviceInfo.bIsSystemDefault значение true
350 Возвращает DeviceInfo
```

<a id="sym-1167573"></a>

## Audio::FMixerPlatformCoreAudio::SubmitBuffer

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 353 · function

```
void Audio::FMixerPlatformCoreAudio::SubmitBuffer(const uint8 * Buffer)
```

AST · строки 353–358

```
355 Записывает в SubmittedBufferPtr значение (uint8*) Buffer
356 Записывает в SubmittedBytes значение 0
357 Записывает в RemainingBytesInCurrentSubmittedBuffer значение BytesPerSubmittedBuffer
```

<a id="sym-1167574"></a>

## Audio::FMixerPlatformCoreAudio::GetDefaultDeviceName

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 360 · function

```
FString Audio::FMixerPlatformCoreAudio::GetDefaultDeviceName()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает FString()
```

<a id="sym-1167575"></a>

## Audio::FMixerPlatformCoreAudio::GetPlatformSettings

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 365 · function

```
FAudioPlatformSettings Audio::FMixerPlatformCoreAudio::GetPlatformSettings() const
```

AST · строки 365–373

```
367 Объявляет — FAudioPlatformSettings Settings;
368 Записывает в Settings.NumBuffers значение 2
369 Записывает в Settings.SampleRate значение GraphSampleRate
370 Записывает в Settings.CallbackBufferFrameSize значение DefaultBufferSize
372 Возвращает Settings
```

<a id="sym-1167576"></a>

## Audio::FMixerPlatformCoreAudio::ResumeContext

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 375 · function

```
void Audio::FMixerPlatformCoreAudio::ResumeContext()
```

AST · строки 375–384

```
377 Если (SuspendCounter > 0)
379   Вызывает FPlatformAtomics::InterlockedDecrement(&SuspendCounter)
380   Вызывает AUGraphStart(AudioUnitGraph)
381   Вызывает UE_LOGF(LogAudioMixerAudioUnit, Display, "Resuming Audio")
382   Записывает в bSuspended значение false
```

<a id="sym-1167577"></a>

## Audio::FMixerPlatformCoreAudio::SuspendContext

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 386 · function

```
void Audio::FMixerPlatformCoreAudio::SuspendContext()
```

AST · строки 386–395

```
388 Если (SuspendCounter == 0)
390   Вызывает FPlatformAtomics::InterlockedIncrement(&SuspendCounter)
391   Вызывает AUGraphStop(AudioUnitGraph)
392   Вызывает UE_LOGF(LogAudioMixerAudioUnit, Display, "Suspending Audio")
393   Записывает в bSuspended значение true
```

<a id="sym-1167578"></a>

## Audio::FMixerPlatformCoreAudio::HandleError

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 397 · function

```
void Audio::FMixerPlatformCoreAudio::HandleError(const TCHAR * InLogOutput,bool bTeardown)
```

AST · строки 397–404

```
399 Вызывает UE_LOGF(LogAudioMixerAudioUnit, Log, "%ls", InLogOutput)
400 Если (bTeardown)
402   Вызывает TeardownHardware()
```

<a id="sym-1167579"></a>

## Audio::FMixerPlatformCoreAudio::PerformCallback

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 406 · function

```
bool Audio::FMixerPlatformCoreAudio::PerformCallback(AudioBufferList * OutputBufferData)
```

AST · строки 406–462

```
408 Записывает в bInCallback значение true
410 Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::Running)
412   Если (!SubmittedBufferPtr)
414     Вызывает ReadNextBuffer()
418   Объявляет — int32 SubmittedBufferBytesLeft = BytesPerSubmittedBuffer - SubmittedBytes;
419   Объявляет — int32 OutputBufferBytesLeft = OutputBufferData->mBuffers[0].mDataByteSize;
420   Объявляет — uint8* OutputBufferPtr = (uint8*) OutputBufferData->mBuffers[0].mData;
421   Цикл с условием — while (OutputBufferBytesLeft > 0)
423     Объявляет — const int32 BytesToCopy = FMath::Min(SubmittedBufferBytesLeft, OutputBufferBytesLeft);
425     Вызывает FMemory::Memcpy((void*) OutputBufferPtr, SubmittedBufferPtr + SubmittedBytes, BytesToCopy)
427     Обновляет OutputBufferBytesLeft операцией -= с BytesToCopy
428     Обновляет SubmittedBufferBytesLeft операцией -= с BytesToCopy
430     Если (SubmittedBufferBytesLeft <= 0)
432       Вызывает ReadNextBuffer()
433       Записывает в SubmittedBytes значение 0
434       Записывает в SubmittedBufferBytesLeft значение BytesPerSubmittedBuffer
436     Иначе
438       Обновляет SubmittedBytes операцией += с BytesToCopy
441     Если (OutputBufferBytesLeft <= 0)
443       Выходит из ближайшего цикла или switch — break;
445     Иначе
447       Обновляет OutputBufferPtr операцией += с BytesToCopy
451 Иначе
453   Цикл — for (uint32 bufferItr = 0; bufferItr < OutputBufferData->mNumberBuffers; ++bufferItr)
455     Вызывает memset(OutputBufferData->mBuffers[bufferItr].mData, 0, OutputBufferData->mBuffers[bufferItr].mDataByteSize)
459 Записывает в bInCallback значение false
461 Возвращает true
```

<a id="sym-1167580"></a>

## Audio::FMixerPlatformCoreAudio::AudioRenderCallback

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.cpp, строка 464 · function

```
OSStatus Audio::FMixerPlatformCoreAudio::AudioRenderCallback(void * RefCon,AudioUnitRenderActionFlags * ActionFlags,const AudioTimeStamp * TimeStamp,UInt32 BusNumber,UInt32 NumFrames,AudioBufferList * IOData)
```

AST · строки 464–474

```
469 Объявляет — FMixerPlatformCoreAudio* me = (FMixerPlatformCoreAudio*) RefCon;
471 Вызывает me->PerformCallback(IOData)
473 Возвращает noErr
```

<a id="sym-1167581"></a>

## Audio::FMixerPlatformCoreAudio::FMixerPlatformCoreAudio

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 20 · prototype

```
Audio::FMixerPlatformCoreAudio::FMixerPlatformCoreAudio()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167557)

<a id="sym-1167582"></a>

## Audio::FMixerPlatformCoreAudio::~FMixerPlatformCoreAudio

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 21 · prototype

```
Audio::FMixerPlatformCoreAudio::~FMixerPlatformCoreAudio()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167558)

<a id="sym-1167583"></a>

## Audio::FMixerPlatformCoreAudio::GetPlatformApi

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 24 · function

```
FString Audio::FMixerPlatformCoreAudio::GetPlatformApi() const
```

Возвращает результат TEXT с аргументами "CoreAudio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("CoreAudio")
```

<a id="sym-1167584"></a>

## Audio::FMixerPlatformCoreAudio::InitializeHardware

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 25 · prototype

```
bool Audio::FMixerPlatformCoreAudio::InitializeHardware()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167560)

<a id="sym-1167585"></a>

## Audio::FMixerPlatformCoreAudio::CheckAudioDeviceChange

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 26 · prototype

```
bool Audio::FMixerPlatformCoreAudio::CheckAudioDeviceChange()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167561)

<a id="sym-1167586"></a>

## Audio::FMixerPlatformCoreAudio::TeardownHardware

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 27 · prototype

```
bool Audio::FMixerPlatformCoreAudio::TeardownHardware()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167562)

<a id="sym-1167587"></a>

## Audio::FMixerPlatformCoreAudio::IsInitialized

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 28 · prototype

```
bool Audio::FMixerPlatformCoreAudio::IsInitialized() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167563)

<a id="sym-1167588"></a>

## Audio::FMixerPlatformCoreAudio::GetNumOutputDevices

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 29 · prototype

```
bool Audio::FMixerPlatformCoreAudio::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167564)

<a id="sym-1167589"></a>

## Audio::FMixerPlatformCoreAudio::GetOutputDeviceInfo

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 30 · prototype

```
bool Audio::FMixerPlatformCoreAudio::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167565)

<a id="sym-1167590"></a>

## Audio::FMixerPlatformCoreAudio::GetDefaultOutputDeviceIndex

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 31 · prototype

```
bool Audio::FMixerPlatformCoreAudio::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167566)

<a id="sym-1167591"></a>

## Audio::FMixerPlatformCoreAudio::OpenAudioStream

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 32 · prototype

```
bool Audio::FMixerPlatformCoreAudio::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167567)

<a id="sym-1167592"></a>

## Audio::FMixerPlatformCoreAudio::CloseAudioStream

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 33 · prototype

```
bool Audio::FMixerPlatformCoreAudio::CloseAudioStream()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167568)

<a id="sym-1167593"></a>

## Audio::FMixerPlatformCoreAudio::StartAudioStream

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 34 · prototype

```
bool Audio::FMixerPlatformCoreAudio::StartAudioStream()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167569)

<a id="sym-1167594"></a>

## Audio::FMixerPlatformCoreAudio::StopAudioStream

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 35 · prototype

```
bool Audio::FMixerPlatformCoreAudio::StopAudioStream()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167570)

<a id="sym-1167595"></a>

## Audio::FMixerPlatformCoreAudio::MoveAudioStreamToNewAudioDevice

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 36 · prototype

```
bool Audio::FMixerPlatformCoreAudio::MoveAudioStreamToNewAudioDevice(const FString & InNewDeviceId)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167571)

<a id="sym-1167596"></a>

## Audio::FMixerPlatformCoreAudio::GetPlatformDeviceInfo

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 37 · prototype

```
FAudioPlatformDeviceInfo Audio::FMixerPlatformCoreAudio::GetPlatformDeviceInfo() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167572)

<a id="sym-1167597"></a>

## Audio::FMixerPlatformCoreAudio::SubmitBuffer

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 38 · prototype

```
void Audio::FMixerPlatformCoreAudio::SubmitBuffer(const uint8 * Buffer)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167573)

<a id="sym-1167598"></a>

## Audio::FMixerPlatformCoreAudio::GetDefaultDeviceName

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 39 · prototype

```
FString Audio::FMixerPlatformCoreAudio::GetDefaultDeviceName()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167574)

<a id="sym-1167599"></a>

## Audio::FMixerPlatformCoreAudio::GetPlatformSettings

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 40 · prototype

```
FAudioPlatformSettings Audio::FMixerPlatformCoreAudio::GetPlatformSettings() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167575)

<a id="sym-1167600"></a>

## Audio::FMixerPlatformCoreAudio::GetNumFrames

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 41 · prototype

```
int32 Audio::FMixerPlatformCoreAudio::GetNumFrames(const int32 InNumReqestedFrames)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167559)

<a id="sym-1167601"></a>

## Audio::FMixerPlatformCoreAudio::ResumeContext

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 42 · prototype

```
void Audio::FMixerPlatformCoreAudio::ResumeContext()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167576)

<a id="sym-1167602"></a>

## Audio::FMixerPlatformCoreAudio::SuspendContext

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 43 · prototype

```
void Audio::FMixerPlatformCoreAudio::SuspendContext()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167577)

<a id="sym-1167603"></a>

## Audio::FMixerPlatformCoreAudio::PerformCallback

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 68 · prototype

```
bool Audio::FMixerPlatformCoreAudio::PerformCallback(AudioBufferList * OutputBufferData)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167579)

<a id="sym-1167604"></a>

## Audio::FMixerPlatformCoreAudio::HandleError

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 69 · prototype

```
void Audio::FMixerPlatformCoreAudio::HandleError(const TCHAR * InLogOutput,bool bTeardown=true)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167578)

<a id="sym-1167605"></a>

## Audio::FMixerPlatformCoreAudio::AudioRenderCallback

Source/Runtime/Apple/AudioMixerCoreAudio/Private/AudioMixerPlatformCoreAudio.h, строка 70 · prototype

```
OSStatus Audio::FMixerPlatformCoreAudio::AudioRenderCallback(void * RefCon,AudioUnitRenderActionFlags * ActionFlags,const AudioTimeStamp * TimeStamp,UInt32 BusNumber,UInt32 NumFrames,AudioBufferList * IOData)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167580)

<a id="sym-1167606"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 61 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIOSBackgroundDownload,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1167607"></a>

## LogIOSBackgroundDownloadMessage

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 63 · function

```
void LogIOSBackgroundDownloadMessage(NSString * Message)
```

AST с фрагментами · строки 63–74

```
65 Если (bReportToNSLog)
67   Вызывает NSLog(@"LogIOSBackgroundDownload %@", Message)
69 Иначе
69   Если (UE_LOG_ACTIVE(LogIOSBackgroundDownload, Log))
71     Объявляет — const FString MessageWrapper(Message);
72     Вызывает UE_LOGF(LogIOSBackgroundDownload, Log, "%ls", *MessageWrapper)
```

<a id="sym-1167608"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 710 · function

```
synchronized(self)
```

AST с фрагментами · строки 710–713

```
712 Фрагмент с неоднозначным синтаксисом — [self GetFileHashHelper]->
712 Вызывает SaveData()
```

<a id="sym-1167609"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 718 · function

```
synchronized(self)
```

AST с фрагментами · строки 718–733

```
720 Объявляет — BackgroundHttpFileHashHelperRef HelperRef = [self GetFileHashHelper];
722 Объявляет — const FString TaskURL(URL.absoluteString);
723 Объявляет — const FString& TempFileName = HelperRef->FindOrAddTempFilenameMappingForURL(TaskURL, RequestID);
724 Объявляет — const FString& DestinationPath = HelperRef->GetFullPathOfTempFilename(TempFileName);
726 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
727 Объявляет — const FString ConvertedPath = PlatformFile.ConvertToAbsolutePathForExternalAppForWrite(*DestinationPath);
729 Объявляет — const FString DestinationDir = FPaths::GetPath(ConvertedPath);
730 Вызывает PlatformFile.CreateDirectory(*DestinationDir)
732 Возвращает ConvertedPath.GetNSString()
```

<a id="sym-1167610"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 775 · function

```
synchronized(_CDNInfo)
```

AST с фрагментами · строки 775–781

```
777 Если ([_CDNInfo count] != 0)
779   Возвращает [self OrderURLs:URLs ByCDNs:_CDNInfo]
```

<a id="sym-1167611"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 784 · function

```
synchronized(_CDNProbeGate)
```

AST с фрагментами · строки 784–952

```
787 Фрагмент с неоднозначным синтаксисом — @
787 Вложенное определение — synchronized (_CDNInfo)
795 Вызывает UE_DNLD_LOG(@"Starting to check for CDN reachability")
799 Объявляет — NSMutableArray<__kindof FBackgroundNSURLCDNInfo*>* Pending = [NSMutableArray array]; std::shared_ptr<std::atomic<int32>> InflightCount = std::make_shared<std::atomic<int32>>((int32)URLs.count);
802 Объявляет — std::shared_ptr<std::promise<void>> Done = std::make_shared<std::promise<void>>();
803 Объявляет — std::shared_ptr<std::atomic<bool>> AcceptWrites = std::make_shared<std::atomic<bool>>(true);
805 Объявляет — NSDate* StartTime = [NSDate date];
807 Перебор — for (NSURL* URL in URLs) { NSMutableURLRequest* Request = [NSMutableURLRequest requestWithURL:URL]; // Use HEAD request because we want the smallest response possible from the CDN to see if the connection works at all. [Request setHTTPMethod:@"HEAD"]; UE_DNLD_LOG(@"Create data task for '%@'", Request.URL.absoluteString); // Note, completion handler might be invoked after end of this method. NSURLSessionDataTask* Task = [_HeadRequestSession dataTaskWithRequest:Request completionHandler:^(NSData* _Nullable Data, NSURLResponse* _Nullable Response, NSError* _Nullable Error) { // Fast reject — handler may fire after wait_for; skipping the decrement is fine since Done is no longer awaited. if (!AcceptWrites->load()) { return; } const NSTimeInterval ResponseTime = -[StartTime timeIntervalSinceNow]; bool bIsOk = false; const bool bIsTimeout = (Error != nil) ? (Error.code == NSURLErrorTimedOut || Error.code == NSURLErrorCancelled) : false; if (Response != nil && [Response isKindOfClass:[NSHTTPURLResponse class]]) { NSHTTPURLResponse* HTTPResponse = (NSHTTPURLResponse*)Response; UE_DNLD_LOG(@"Finished data task for '%@' (host '%@') with status code %li and response time %f", Request.URL.absoluteString, Request.URL.host, HTTPResponse.statusCode, ResponseTime); if (HTTPResponse.statusCode < HTTPStatusCodeErrorBadRequest) { bIsOk = true; } } else { UE_DNLD_LOG(@"Finished data task for '%@' with error '%@' (%i, %i) and response time %f", Request.URL.absoluteString, (Error != nil ? Error.localizedDescription : @"nil"), (Error != nil ? (int32)Error.code : 0), bIsTimeout ? 1 : 0, ResponseTime); } FBackgroundNSURLCDNInfo* Info = [[FBackgroundNSURLCDNInfo alloc] init]; [Info SetFromURL:Request.URL]; if (bIsOk) { [Info setResponse:EBackgroundNSURLCDNInfoResponse::Ok]; } else if (bIsTimeout) { [Info setResponse:EBackgroundNSURLCDNInfoResponse::Timeout]; } else { [Info setResponse:EBackgroundNSURLCDNInfoResponse::Error]; } [Info setResponseTime:ResponseTime]; @synchronized (Pending) { if (AcceptWrites->load()) { [Pending addObject:Info]; } } [Info release]; if (InflightCount->fetch_sub(1) == 1)
871   Вызывает UE_DNLD_LOG(@"Finished all data tasks for CDN reachability")
872   Вызывает Done->set_value()
```

<a id="sym-1167612"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 957 · function

```
synchronized(_CDNInfo)
```

AST с фрагментами · строки 957–960

```
959 Возвращает [[_CDNInfo copy] autorelease]
```

<a id="sym-1167613"></a>

## wait

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1012 · prototype

```
_AllDownloadsFuture. wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1167614"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1047 · function

```
synchronized(_AllDownloads)
```

AST файла с фрагментами · строки 1047–1127

```
1049 Объявляет — __block NSUInteger ExistingDownloadId = InvalidDownloadId;
1050 Объявляет — __block NSURLSessionDownloadTask* ExistingTask = nil;
1051 Фрагмент с неоднозначным синтаксисом — [_AllDownloads enumerateKeysAndObjectsUsingBlock:^(NSNumber* IterKey, NSURLSessionDownloadTask* IterTask, BOOL* IterStop)
1053 Если ((IterTask.originalRequest != nil && [IterTask.originalRequest.URL.path isEqualToString:AssetPath]) || (IterTask.currentRequest != nil && [IterTask.currentRequest.URL.path isEqualToString:AssetPath]))
1056   Объявляет — FBackgroundNSURLSessionDownloadTaskData* IterTaskData = [FBackgroundNSURLSessionDownloadTaskData TaskDataFromSerializedString:IterTask.taskDescription];
1057   Если (TaskData == nil || [IterTaskData.RequestID isEqualToString:RequestID]) { ExistingDownloadId = IterKey.unsignedIntegerValue; ExistingTask = [IterTask retain]; // Retain in case if task gets killed in another thread. *IterStop = YES; } } }]; if (ExistingDownloadId != InvalidDownloadId && ExistingTask != nil)
1068     Вызывает UE_DNLD_LOG(@"Found existing download task for path '%@' requestID '%@' with DownloadId %lu", AssetPath, RequestID, ExistingDownloadId)
1071     Фрагмент с неоднозначным синтаксисом — [ExistingTask setTaskDescription:[TaskData ToSerializedString]]; [ExistingTask resume]; // Resume task just in case if it was not running before. [ExistingTask release]
1074     Операция — ;
1076     Возвращает ExistingDownloadId
1081 Объявляет — NSURL* URL = [TaskData GetFirstURL]; NSURLSessionDownloadTask* DownloadTask = [self CreateDownloadForURL:URL WithPriority:Priority WithTaskData:TaskData];
1084 Объявляет — const NSUInteger DownloadId = [self EnsureTaskIsTracked:DownloadTask]; // Do not start the Download yet, use HEAD request to get more accurate expected size first, also may trigger CDN cache fetching NSMutableURLRequest* Request = [NSMutableURLRequest requestWithURL:URL]; [Request setHTTPMethod:@"HEAD"]; UE_DNLD_LOG(@"Create HEAD request for '%@'", Request.URL.absoluteString);
1092 Операция — NSURLSessionDataTask* HeadRequestTask = [_HeadRequestSession dataTaskWithRequest:Request completionHandler:^(NSData* _Nullable Data, NSURLResponse* _Nullable Response, NSError* _Nullable Error)
1094 Если (Response != nil && [Response isKindOfClass:[NSHTTPURLResponse class]]) { NSHTTPURLResponse* HTTPResponse = (NSHTTPURLResponse*)Response; [TaskData setExpectedResultSizeFromHeadRequest: (NSUInteger)[[HTTPResponse valueForHTTPHeaderField:@"Content-Length"] integerValue]]; UE_DNLD_LOG(@"Finished HEAD request for '%@' (host '%@') with status code %li and Content-Length %llu", Request.URL.absoluteString, Request.URL.host, HTTPResponse.statusCode, TaskData.ExpectedResultSizeFromHeadRequest); }
1100   Операция — else { UE_DNLD_LOG(@"Finished HEAD request for '%@' with error '%@' %i", Request.URL.absoluteString, (Error != nil ? Error.localizedDescription : @"nil"), (Error != nil ? (int32)Error.code : 0)); } [DownloadTask setTaskDescription:[TaskData ToSerializedString]]
1106 Если (TaskData.ExpectedResultSizeFromHeadRequest > 0)
1108   Если (TaskData.ExpectedResultSizeFromHeadRequest != TaskData.ExpectedResultSize)
1110     Вызывает UE_DNLD_LOG(@"Mismatch expectedSize from '%@' between HEAD request %llu and config %llu", URL.absoluteString, TaskData.ExpectedResultSizeFromHeadRequest, TaskData.ExpectedResultSize)
1112   Фрагмент с неоднозначным синтаксисом — [DownloadTask setCountOfBytesClientExpectsToReceive:TaskData.ExpectedResultSizeFromHeadRequest + TypicalSizeForDownloadResponseHeader]
1112   Операция — ;
1114 Иначе
1116   Вызывает UE_DNLD_LOG(@"ExpectedSize from HEAD request is missing for '%@', using size from DownloadConfig %llu", URL.absoluteString, TaskData.ExpectedResultSize)
1117   Фрагмент с неоднозначным синтаксисом — [DownloadTask setCountOfBytesClientExpectsToReceive:TaskData.ExpectedResultSize + TypicalSizeForDownloadResponseHeader]
1117   Операция — ;
1120 Фрагмент с неоднозначным синтаксисом — [DownloadTask resume]
1120 Операция — ;
1121 Фрагмент с неоднозначным синтаксисом — ]
1121 Операция — ;
1123 Фрагмент с неоднозначным синтаксисом — [HeadRequestTask setPriority:NSURLSessionTaskPriorityHigh]; [HeadRequestTask resume]
1124 Операция — ;
1126 Возвращает DownloadId
```

<a id="sym-1167615"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1321 · function

```
synchronized(_AllDownloads)
```

AST с фрагментами · строки 1321–1339

```
1323 Фрагмент с неоднозначным синтаксисом — [_AllDownloads enumerateKeysAndObjectsUsingBlock:^(NSNumber* Key, NSURLSessionDownloadTask* Task, BOOL* IterStop)
1332 Объявляет — const bool bHasReceivedData = Task.countOfBytesReceived > 0;
1333 Объявляет — const bool bHasReceivedHeaders = Task.countOfBytesExpectedToReceive > 0 && Task.countOfBytesExpectedToReceive != NSURLSessionTransferSizeUnknown;
1334 Если (Task.state == NSURLSessionTaskStateRunning && (bHasReceivedData || bHasReceivedHeaders))
1336   Вызывает OutActiveIDs.Add(Key.unsignedLongLongValue)
1338 Фрагмент с неоднозначным синтаксисом — ]
1338 Операция — ;
```

<a id="sym-1167616"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1447 · function

```
synchronized(_AllDownloads)
```

AST с фрагментами · строки 1447–1450

```
1449 Операция — AllKeys
1449 Фрагмент с неоднозначным синтаксисом — = [_AllDownloads allKeys]
```

<a id="sym-1167617"></a>

## dispatch_get_main_queue

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1572 · prototype

```
dispatch_async (,^{ if (_ForegroundStaleDownloadCheckTimer == nil && _CheckForForegroundStaleDownloadsWithInterval > 0.0) { _ForegroundStaleDownloadCheckTimer = ; _ForegroundStaleDownloadCheckTimer.tolerance = _CheckForForegroundStaleDownloadsWithInterval * 0.5; [_ForegroundStaleDownloadCheckTimer fire]; UE_DNLD_LOG(@"Start checking for stale downloads"); } }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1167618"></a>

## dispatch_get_main_queue

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1596 · prototype

```
dispatch_async (,^{ if (_ForegroundStaleDownloadCheckTimer != nil) { [_ForegroundStaleDownloadCheckTimer invalidate]; [_ForegroundStaleDownloadCheckTimer release]; _ForegroundStaleDownloadCheckTimer = nil; UE_DNLD_LOG(@"Stop checking for stale downloads"); } }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1167619"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1620 · function

```
synchronized(_AllDownloads)
```

AST с фрагментами · строки 1620–1623

```
1622 Операция — AllKeys
1622 Фрагмент с неоднозначным синтаксисом — = [_AllDownloads allKeys]
```

<a id="sym-1167620"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1631 · function

```
synchronized(_AllDownloads)
```

AST с фрагментами · строки 1631–1634

```
1633 Операция — Task
1633 Фрагмент с неоднозначным синтаксисом — = [_AllDownloads objectForKey:IterKey]
```

<a id="sym-1167621"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1676 · function

```
synchronized(_AllDownloads)
```

AST с фрагментами · строки 1676–1697

```
1678 Фрагмент с неоднозначным синтаксисом — [_AllDownloads enumerateKeysAndObjectsUsingBlock:^(NSNumber* Key, NSURLSessionDownloadTask* Task, BOOL* IterStop) { NSNumber* ResultStatusCode = [Task.progress.userInfo objectForKey:NSProgressDownloadResultStatusCode]; // If task was not complete if (ResultStatusCode == nil) { NSNumber* LastUpdateTimeNumber = [Task.progress.userInfo objectForKey:NSProgressDownloadLastUpdateTime]; // But has last update time if (LastUpdateTimeNumber != nil) { // Refresh task update time so stale timer doesn't retry task for first N seconds after app goes to foreground
					[Task.progress setUserInfoObject:[NSNumber numberWithDouble:[[NSDate date] timeIntervalSince1970]] forKey:NSProgressDownloadLastUpdateTime];

					UE_DNLD_LOG(@"Refreshing last update time for task '%@' taskIdentifier %lu", Task.taskDescription, Task.taskIdentifier); } } }]
1696 Операция — ;
```

<a id="sym-1167622"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1702 · function

```
synchronized(_AllDownloads)
```

AST с фрагментами · строки 1702–1705

```
1704 Возвращает [_AllDownloads objectForKey:[NSNumber numberWithUnsignedInteger:DownloadId]]
```

<a id="sym-1167623"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1712 · function

```
synchronized(_AllDownloads)
```

AST с фрагментами · строки 1712–1722

```
1714 Фрагмент с неоднозначным синтаксисом — [_AllDownloads enumerateKeysAndObjectsUsingBlock:^(NSNumber* IterKey, NSURLSessionDownloadTask* IterTask, BOOL* IterStop)
1716 Если (IterTask == Task)
1718   Записывает в ExistingDownloadId значение IterKey.unsignedIntegerValue
1719   Записывает в *IterStop значение YES
1721 Фрагмент с неоднозначным синтаксисом — ]
1721 Операция — ;
```

<a id="sym-1167624"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1735 · function

```
synchronized(_AllDownloads)
```

AST с фрагментами · строки 1735–1744

```
1737 Объявляет — const NSUInteger DownloadId = _NextDownloadId++;
1738 Фрагмент с неоднозначным синтаксисом — [_AllDownloads setObject:Task forKey:[NSNumber numberWithUnsignedInteger:DownloadId]]; // start timer as long as we have active tasks [self StartCheckingForStaleDownloads]
1741 Операция — ;
1743 Возвращает DownloadId
```

<a id="sym-1167625"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1749 · function

```
synchronized(_AllDownloads)
```

AST с фрагментами · строки 1749–1755

```
1751 Фрагмент с неоднозначным синтаксисом — [_AllDownloads setObject:NewTask forKey:[NSNumber numberWithUnsignedInteger:DownloadId]]; // in case if all downloads were drained, we need to restart a timer as a new task was inserted [self StartCheckingForStaleDownloads]
1754 Операция — ;
```

<a id="sym-1167626"></a>

## synchronized

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1763 · function

```
synchronized(_AllDownloads)
```

AST с фрагментами · строки 1763–1772

```
1765 Фрагмент с неоднозначным синтаксисом — [_AllDownloads removeObjectForKey:[NSNumber numberWithUnsignedInteger:ExistingDownloadId]]
1765 Операция — ;
1767 Если (_AllDownloads.count == 0)
1770   Фрагмент с неоднозначным синтаксисом — [self StopCheckingForStaleDownloads]
1770   Операция — ;
```

<a id="sym-1167627"></a>

## Broadcast

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1800 · prototype

```
FBackgroundURLSessionHandler::OnDownloadCompletedExtended. Broadcast(DownloadId,Result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1167628"></a>

## IsOutOfDiskSpaceError

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 1859 · function

```
bool IsOutOfDiskSpaceError(NSError * Error,int Depth=0)
```

AST с фрагментами · строки 1859–1889

```
1861 Если (!Error)
1863   Возвращает false
1867 Если (Depth >= 5)
1869   Возвращает false
1872 Если ([Error.domain isEqualToString:NSCocoaErrorDomain] && Error.code == NSFileWriteOutOfSpaceError)
1874   Возвращает true
1877 Если ([Error.domain isEqualToString:NSPOSIXErrorDomain] && Error.code == ENOSPC)
1879   Возвращает true
1882 Объявляет — NSError* Underlying = Error.userInfo[NSUnderlyingErrorKey];
1883 Если (Underlying)
1885   Возвращает IsOutOfDiskSpaceError(Underlying, Depth + 1)
1888 Возвращает false
```

<a id="sym-1167629"></a>

## FBackgroundURLSessionHandler::AllowCellular

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2094 · function

```
void FBackgroundURLSessionHandler::AllowCellular(bool bAllow)
```

AST с фрагментами · строки 2094–2108

```
2096 Фрагмент с неоднозначным синтаксисом — @autoreleasepool { const BOOL bCurrentValue = [FBackgroundNSURLSession Shared].AllowCellular;
2099 Объявляет — const BOOL bNewValue = bAllow ? YES : NO;
2100 Если (bCurrentValue == bNewValue)
2102   Завершает вызов без значения
2105 Фрагмент с неоднозначным синтаксисом — [[FBackgroundNSURLSession Shared] setAllowCellular:bNewValue]
2105 Операция — ;
2106 Фрагмент с неоднозначным синтаксисом — [[FBackgroundNSURLSession Shared] RecreateDownloads]
2106 Операция — ;
```

<a id="sym-1167630"></a>

## FBackgroundURLSessionHandler::AllowConstrained

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2110 · function

```
void FBackgroundURLSessionHandler::AllowConstrained(bool bAllow)
```

AST с фрагментами · строки 2110–2124

```
2112 Фрагмент с неоднозначным синтаксисом — @autoreleasepool { const BOOL bCurrentValue = [FBackgroundNSURLSession Shared].AllowConstrained;
2115 Объявляет — const BOOL bNewValue = bAllow ? YES : NO;
2116 Если (bCurrentValue == bNewValue)
2118   Завершает вызов без значения
2121 Фрагмент с неоднозначным синтаксисом — [[FBackgroundNSURLSession Shared] setAllowConstrained:bNewValue]
2121 Операция — ;
2122 Фрагмент с неоднозначным синтаксисом — [[FBackgroundNSURLSession Shared] RecreateDownloads]
2122 Операция — ;
```

<a id="sym-1167631"></a>

## FBackgroundURLSessionHandler::CreateOrFindDownload

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2126 · function

```
uint64 FBackgroundURLSessionHandler::CreateOrFindDownload(const TArray<FString> & URLs,const float Priority,BackgroundHttpFileHashHelperRef HelperRef,const uint64 ExpectedResultSize,const FString & RequestID)
```

AST с фрагментами · строки 2126–2139

```
2128 Фрагмент с неоднозначным синтаксисом — @autoreleasepool { NSMutableArray* URLArray = [NSMutableArray arrayWithCapacity:URLs.Num()];
2131 Перебор — for (const FString& URL: URLs)
2133   Фрагмент с неоднозначным синтаксисом — [URLArray addObject:URL.GetNSString()]; } [[FBackgroundNSURLSession Shared] SetFileHashHelper:HelperRef]; return [[FBackgroundNSURLSession Shared] CreateOrFindDownloadForURLs:URLArray WithPriority:Priority WithExpectedResultSize:ExpectedResultSize WithRequestID:RequestID.GetNSString()]
2137   Операция — ;
```

<a id="sym-1167632"></a>

## FBackgroundURLSessionHandler::PauseDownload

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2141 · function

```
void FBackgroundURLSessionHandler::PauseDownload(const uint64 DownloadId)
```

Текст тела в диапазоне Ctags · строки 2141–2147

```
2143 Строка реализации — @autoreleasepool
2145 Строка реализации — [[FBackgroundNSURLSession Shared] PauseDownload:DownloadId];
```

<a id="sym-1167633"></a>

## FBackgroundURLSessionHandler::ResumeDownload

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2149 · function

```
void FBackgroundURLSessionHandler::ResumeDownload(const uint64 DownloadId)
```

Текст тела в диапазоне Ctags · строки 2149–2155

```
2151 Строка реализации — @autoreleasepool
2153 Строка реализации — [[FBackgroundNSURLSession Shared] ResumeDownload:DownloadId];
```

<a id="sym-1167634"></a>

## FBackgroundURLSessionHandler::CancelDownload

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2157 · function

```
void FBackgroundURLSessionHandler::CancelDownload(const uint64 DownloadId)
```

Текст тела в диапазоне Ctags · строки 2157–2163

```
2159 Строка реализации — @autoreleasepool
2161 Строка реализации — [[FBackgroundNSURLSession Shared] CancelDownload:DownloadId];
```

<a id="sym-1167635"></a>

## FBackgroundURLSessionHandler::SetPriority

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2165 · function

```
void FBackgroundURLSessionHandler::SetPriority(const uint64 DownloadId,const float Priority)
```

Текст тела в диапазоне Ctags · строки 2165–2171

```
2167 Строка реализации — @autoreleasepool
2169 Строка реализации — [[FBackgroundNSURLSession Shared] SetPriority:Priority ForDownload:DownloadId];
```

<a id="sym-1167636"></a>

## FBackgroundURLSessionHandler::GetCurrentDownloadedBytes

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2173 · function

```
uint64 FBackgroundURLSessionHandler::GetCurrentDownloadedBytes(const uint64 DownloadId)
```

Текст тела в диапазоне Ctags · строки 2173–2179

```
2175 Строка реализации — @autoreleasepool
2177 Возвращает — return [[FBackgroundNSURLSession Shared] GetCurrentDownloadedBytes:DownloadId];
```

<a id="sym-1167637"></a>

## FBackgroundURLSessionHandler::GetActiveDownloadIDs

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2181 · function

```
void FBackgroundURLSessionHandler::GetActiveDownloadIDs(TSet<uint64> & OutActiveIDs)
```

AST с фрагментами · строки 2181–2188

```
2183 Фрагмент с неоднозначным синтаксисом — @autoreleasepool { OutActiveIDs.Reset()
2185 Операция — ;
2186 Фрагмент с неоднозначным синтаксисом — [[FBackgroundNSURLSession Shared] GetActiveDownloadIDs:OutActiveIDs]
2186 Операция — ;
```

<a id="sym-1167638"></a>

## FBackgroundURLSessionHandler::IsDownloadFinished

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2190 · function

```
bool FBackgroundURLSessionHandler::IsDownloadFinished(const uint64 DownloadId,int32 & OutResultHTTPCode,FString & OutTemporaryFilePath)
```

AST с фрагментами · строки 2190–2215

```
2192 Фрагмент с неоднозначным синтаксисом — @autoreleasepool { BOOL Status = NO
2194 Операция — ;
2195 Объявляет — NSInteger StatusCode = 0;
2196 Объявляет — NSString* TempFile = [[FBackgroundNSURLSession Shared] GetDownloadResult:DownloadId OutStatus:&Status OutStatusCode:&StatusCode]; if (!Status) { return false; }
2202 Записывает в OutResultHTTPCode значение (int32)StatusCode
2203 Если (TempFile != nil)
2205   Записывает в OutTemporaryFilePath значение FString(TempFile)
2206   Вызывает UE_DNLD_LOG(@"DownloadId %lli finished with status code %li and path '%@'", DownloadId, (long)StatusCode, TempFile)
2208 Иначе
2210   Вызывает UE_DNLD_LOG(@"DownloadId %lli finished with status code %li and no path", DownloadId, (long)StatusCode)
2213 Возвращает true
```

<a id="sym-1167639"></a>

## FBackgroundURLSessionHandler::HandleEventsForBackgroundURLSession

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2217 · function

```
void FBackgroundURLSessionHandler::HandleEventsForBackgroundURLSession(const FString & SessionIdentifier)
```

AST с фрагментами · строки 2217–2232

```
2219 Фрагмент с неоднозначным синтаксисом — @autoreleasepool { NSString* Identifier = SessionIdentifier.GetNSString()
2221 Операция — ;
2222 Если (![[FBackgroundNSURLSession GetNSURLSessionIdentifier] isEqualToString:Identifier]) { UE_DNLD_LOG(@"HandleEventsForBackgroundURLSession ignoring session identifier '%@'", Identifier); return; }
2228   Вызывает UE_DNLD_LOG(@"HandleEventsForBackgroundURLSession will initializes session with identifier '%@'", Identifier)
2229 Фрагмент с неоднозначным синтаксисом — [FBackgroundNSURLSession Shared]
2229 Операция — ;
```

<a id="sym-1167640"></a>

## FBackgroundURLSessionHandler::HandleDidEnterBackground

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2234 · function

```
void FBackgroundURLSessionHandler::HandleDidEnterBackground()
```

Текст тела в диапазоне Ctags · строки 2234–2240

```
2236 Строка реализации — @autoreleasepool
2238 Строка реализации — [[FBackgroundNSURLSession Shared] HandleDidEnterBackground];
```

<a id="sym-1167641"></a>

## FBackgroundURLSessionHandler::HandleWillEnterForeground

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2242 · function

```
void FBackgroundURLSessionHandler::HandleWillEnterForeground()
```

Текст тела в диапазоне Ctags · строки 2242–2248

```
2244 Строка реализации — @autoreleasepool
2246 Строка реализации — [[FBackgroundNSURLSession Shared] HandleWillEnterForeground];
```

<a id="sym-1167642"></a>

## FBackgroundURLSessionHandler::SaveBackgroundHttpFileHashHelperState

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2250 · function

```
void FBackgroundURLSessionHandler::SaveBackgroundHttpFileHashHelperState()
```

Текст тела в диапазоне Ctags · строки 2250–2256

```
2252 Строка реализации — @autoreleasepool
2254 Строка реализации — [[FBackgroundNSURLSession Shared] SaveFileHashHelperState];
```

<a id="sym-1167643"></a>

## FBackgroundURLSessionHandler::GetCDNAnalyticsData

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2258 · function

```
TArray<TTuple<FString,uint32,FString>> FBackgroundURLSessionHandler::GetCDNAnalyticsData()
```

AST с фрагментами · строки 2258–2286

```
2260 Объявляет — TArray<TTuple<FString, uint32, FString>> Result;
2262 Фрагмент с неоднозначным синтаксисом — @
2262 Операция — autoreleasepool { NSArray<__kindof FBackgroundNSURLCDNInfo*>* CDNInfo = [[FBackgroundNSURLSession Shared] GetCDNInfo]; for (FBackgroundNSURLCDNInfo* Info in CDNInfo) { FString StatusString; switch (Info.Response) { case EBackgroundNSURLCDNInfoResponse::Ok: StatusString = TEXT("OK"); break; case EBackgroundNSURLCDNInfoResponse::Timeout: StatusString = TEXT("Timeout"); break; case EBackgroundNSURLCDNInfoResponse::Error: default: StatusString = TEXT("Error"); break; } Result.Emplace(TTuple<FString, uint32, FString>(Info.CDNAbsoluteURL, (uint32)(Info.ResponseTime * MSEC_PER_SEC), StatusString)); } }
2285 Возвращает Result
```

<a id="sym-1167644"></a>

## FBackgroundURLSessionHandler::GetDownloadDebugText

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2289 · function

```
void FBackgroundURLSessionHandler::GetDownloadDebugText(const uint64 DownloadId,TArray<FString> & Output)
```

AST с фрагментами · строки 2289–2296

```
2291 Фрагмент с неоднозначным синтаксисом — @autoreleasepool { const FString DebugText([[FBackgroundNSURLSession Shared] GetDownloadDebugText:DownloadId])
2293 Операция — ;
2294 Вызывает Output.Add(DebugText)
```

<a id="sym-1167645"></a>

## FBackgroundURLSessionHandler::CleanupOldTempDownloads

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2299 · function

```
void FBackgroundURLSessionHandler::CleanupOldTempDownloads()
```

AST · строки 2299–2322

```
2301 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
2302 Объявляет — const FString TempPath = FBackgroundHttpFileHashHelper::GetTemporaryRootPath();
2303 Вызывает UE_LOGF(LogIOSBackgroundDownload, VeryVerbose, "CleanupOldTempDownloads: cleaning up %ls", *TempPath)
2304 Если (PlatformFile.DirectoryExists(*TempPath))
2306   Объявляет — const FString BranchName = BuildSettings::GetBranchName();
2307   Вызывает UE_LOGF(LogIOSBackgroundDownload, VeryVerbose, "CleanupOldTempDownloads: keeping directory: %ls", *BranchName)
2308   Вызывает PlatformFile.IterateDirectory(*TempPath, [&BranchName, &PlatformFile](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { UE_LOGF(LogIOSBackgroundDownload, VeryVerbose, "CleanupOldTempDownloads: considering: %ls | %d", FilenameOrDirectory, (int)bIsDirectory); if (bIsDirectory) { const FString DirectoryName = FPaths::GetCleanFilename(FilenameOrDirectory); if (DirectoryName != TEXT("URLMap") && DirectoryName != BranchName) { UE_LOGF(LogIOSBackgroundDownload, VeryVerbose, "CleanupOldTempDownloads: deleting: %ls", FilenameOrDirectory); PlatformFile.DeleteDirectoryRecursively(FilenameOrDirectory); } } return true; })
```

<a id="sym-1167646"></a>

## FBackgroundURLSessionHandler::CleanupOldTempDownloads::__anonf514a9a30102

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2308 · function

```
bool FBackgroundURLSessionHandler::CleanupOldTempDownloads::__anonf514a9a30102(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 2308–2320

```
2308 Захват лямбды — [&BranchName, &PlatformFile]
2309 Вызывает UE_LOGF(LogIOSBackgroundDownload, VeryVerbose, "CleanupOldTempDownloads: considering: %ls | %d", FilenameOrDirectory, (int)bIsDirectory)
2310 Если (bIsDirectory)
2312   Объявляет — const FString DirectoryName = FPaths::GetCleanFilename(FilenameOrDirectory);
2313   Если (DirectoryName != TEXT("URLMap") && DirectoryName != BranchName)
2315     Вызывает UE_LOGF(LogIOSBackgroundDownload, VeryVerbose, "CleanupOldTempDownloads: deleting: %ls", FilenameOrDirectory)
2316     Вызывает PlatformFile.DeleteDirectoryRecursively(FilenameOrDirectory)
2319 Возвращает true
```

<a id="sym-1167647"></a>

## FBackgroundURLSessionHandler::ClearPreExistingRequestsAtStartup

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2324 · function

```
void FBackgroundURLSessionHandler::ClearPreExistingRequestsAtStartup(bool bEnable)
```

Выполняет присваивание bCancelExistingDownloads из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2324–2327

```
2326 Записывает в bCancelExistingDownloads значение bEnable
```

<a id="sym-1167648"></a>

## BackgroundURLSessionHandler_SwitchToForegroundSession

Source/Runtime/Apple/BackgroundHttpIOS/Private/BackgroundURLSessionHandler.cpp, строка 2330 · function

```
void BackgroundURLSessionHandler_SwitchToForegroundSession()
```

Текст тела в диапазоне Ctags · строки 2330–2336

```
2332 Строка реализации — @autoreleasepool
2334 Строка реализации — [[FBackgroundNSURLSession Shared] SwitchToForegroundSession];
```

<a id="sym-1167649"></a>

## FBackgroundURLSessionHandler::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 31 · prototype

```
FBackgroundURLSessionHandler::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDownloadCompleted,const uint64,const bool)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDownloadCompleted,const uint64,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1167650"></a>

## FBackgroundURLSessionHandler::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 34 · prototype

```
FBackgroundURLSessionHandler::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDownloadCompletedExtended,const uint64,EBackgroundHttpRequestCompletionResult)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDownloadCompletedExtended,const uint64,EBackgroundHttpRequestCompletionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1167651"></a>

## FBackgroundURLSessionHandler::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 39 · prototype

```
FBackgroundURLSessionHandler::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnDownloadMetrics,const uint64,const int32,const float)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDownloadMetrics,const uint64,const int32,const float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1167652"></a>

## FBackgroundURLSessionHandler::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 44 · prototype

```
FBackgroundURLSessionHandler::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDownloadMetricsExtended,const uint64,const FBackgroundHttpRequestMetricsExtended)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDownloadMetricsExtended,const uint64,const FBackgroundHttpRequestMetricsExtended). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1167653"></a>

## FBackgroundURLSessionHandler::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 50 · prototype

```
FBackgroundURLSessionHandler::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDownloadsCompletedWhileAppWasNotRunning,const bool)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDownloadsCompletedWhileAppWasNotRunning,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1167654"></a>

## FBackgroundURLSessionHandler::AllowCellular

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 58 · prototype

```
void FBackgroundURLSessionHandler::AllowCellular(bool bAllow)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167629)

Комментарий исходника

```
Sets if cellular network is allowed to be used for new downloads.
Existing downloads will be recreated to reflect new setting value.
```

<a id="sym-1167655"></a>

## FBackgroundURLSessionHandler::AllowConstrained

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 62 · prototype

```
void FBackgroundURLSessionHandler::AllowConstrained(bool bAllow)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167630)

Комментарий исходника

```
Sets if constrained network is allowed to be used for new downloads.
Existing downloads will be recreated to reflect new setting value.
```

<a id="sym-1167656"></a>

## FBackgroundURLSessionHandler::CreateOrFindDownload

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 69 · prototype

```
uint64 FBackgroundURLSessionHandler::CreateOrFindDownload(const TArray<FString> & URLs,const float Priority,BackgroundHttpFileHashHelperRef HelperRef,const uint64 ExpectedResultSize,const FString & RequestID)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167631)

Комментарий исходника

```
Creates a new download or finds existing download matching URL path.
All URL's should have same path and only differ in domain.
Priority is a value between 0.0 to 1.0, see NSURLSessionTaskPriorityDefault.
HelperRef is optional shared reference to BackgroundHttpFileHashHelperRef.
In case of HandleEventsForBackgroundURLSession this subsystem will create it's own reference.
```

<a id="sym-1167657"></a>

## FBackgroundURLSessionHandler::CreateOrFindDownload

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 71 · function

```
uint64 FBackgroundURLSessionHandler::CreateOrFindDownload(const TArray<FString> & URLs,const float Priority,BackgroundHttpFileHashHelperRef HelperRef,const uint64 ExpectedResultSize=0)
```

Возвращает результат CreateOrFindDownload с аргументами URLs, Priority, HelperRef, ExpectedResultSize, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает CreateOrFindDownload(URLs, Priority, HelperRef, ExpectedResultSize, {})
```

<a id="sym-1167658"></a>

## FBackgroundURLSessionHandler::PauseDownload

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 73 · prototype

```
void FBackgroundURLSessionHandler::PauseDownload(const uint64 DownloadId)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167632)

<a id="sym-1167659"></a>

## FBackgroundURLSessionHandler::ResumeDownload

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 75 · prototype

```
void FBackgroundURLSessionHandler::ResumeDownload(const uint64 DownloadId)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167633)

<a id="sym-1167660"></a>

## FBackgroundURLSessionHandler::CancelDownload

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 78 · prototype

```
void FBackgroundURLSessionHandler::CancelDownload(const uint64 DownloadId)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167634)

Комментарий исходника

```
Cancels and invalidates DownloadId.
```

<a id="sym-1167661"></a>

## FBackgroundURLSessionHandler::SetPriority

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 81 · prototype

```
void FBackgroundURLSessionHandler::SetPriority(const uint64 DownloadId,const float Priority)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167635)

Комментарий исходника

```
Priority is a value between 0.0 to 1.0, see NSURLSessionTaskPriorityDefault.
```

<a id="sym-1167662"></a>

## FBackgroundURLSessionHandler::GetCurrentDownloadedBytes

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 83 · prototype

```
uint64 FBackgroundURLSessionHandler::GetCurrentDownloadedBytes(const uint64 DownloadId)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167636)

<a id="sym-1167663"></a>

## FBackgroundURLSessionHandler::GetActiveDownloadIDs

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 86 · prototype

```
void FBackgroundURLSessionHandler::GetActiveDownloadIDs(TSet<uint64> & OutActiveIDs)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167637)

Комментарий исходника

```
Returns download IDs of tasks currently in NSURLSessionTaskStateRunning state
```

<a id="sym-1167664"></a>

## FBackgroundURLSessionHandler::IsDownloadFinished

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 88 · prototype

```
bool FBackgroundURLSessionHandler::IsDownloadFinished(const uint64 DownloadId,int32 & OutResultHTTPCode,FString & OutTemporaryFilePath)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167638)

<a id="sym-1167665"></a>

## FBackgroundURLSessionHandler::HandleEventsForBackgroundURLSession

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 91 · prototype

```
void FBackgroundURLSessionHandler::HandleEventsForBackgroundURLSession(const FString & SessionIdentifier)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167639)

Комментарий исходника

```
To be used by app delegate, call it from handleEventsForBackgroundURLSession.
```

<a id="sym-1167666"></a>

## FBackgroundURLSessionHandler::HandleDidEnterBackground

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 94 · prototype

```
void FBackgroundURLSessionHandler::HandleDidEnterBackground()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167640)

Комментарий исходника

```
To be used by app delegate, call it from applicationDidEnterBackground
```

<a id="sym-1167667"></a>

## FBackgroundURLSessionHandler::HandleWillEnterForeground

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 97 · prototype

```
void FBackgroundURLSessionHandler::HandleWillEnterForeground()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167641)

Комментарий исходника

```
To be used by app delegate, call it from applicationWillEnterForeground
```

<a id="sym-1167668"></a>

## FBackgroundURLSessionHandler::SaveBackgroundHttpFileHashHelperState

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 100 · prototype

```
void FBackgroundURLSessionHandler::SaveBackgroundHttpFileHashHelperState()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167642)

Комментарий исходника

```
To be used by ApplePlatformBackgroundHttpManager
```

<a id="sym-1167669"></a>

## FBackgroundURLSessionHandler::GetCDNAnalyticsData

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 105 · prototype

```
TArray<TTuple<FString,uint32,FString>> FBackgroundURLSessionHandler::GetCDNAnalyticsData()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167643)

Комментарий исходника

```
Returns an ordered list of CDNs used to issue actual downloads, including AbosluteURL, ResponseTime (in ms) and Status
A list of URLS provided to CreateOrFindDownload might change order if CDNReorderingTimeout > 0 to ensure better success rate.
List is empty before first CreateOrFindDownload call.
```

<a id="sym-1167670"></a>

## FBackgroundURLSessionHandler::GetDownloadDebugText

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 108 · prototype

```
void FBackgroundURLSessionHandler::GetDownloadDebugText(const uint64 DownloadId,TArray<FString> & Output)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167644)

<a id="sym-1167671"></a>

## FBackgroundURLSessionHandler::CleanupOldTempDownloads

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 112 · prototype

```
void FBackgroundURLSessionHandler::CleanupOldTempDownloads()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167645)

Комментарий исходника

```
Cleans up temp downloads placed in any subdirectory other than the current build one's
```

<a id="sym-1167672"></a>

## FBackgroundURLSessionHandler::ClearPreExistingRequestsAtStartup

Source/Runtime/Apple/BackgroundHttpIOS/Public/BackgroundURLSessionHandler.h, строка 116 · prototype

```
void FBackgroundURLSessionHandler::ClearPreExistingRequestsAtStartup(bool bEnable)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167647)

Комментарий исходника

```
Should be called before any other methods to enable clearing any pre-existing downloads
when the system starts
```

<a id="sym-1167673"></a>

## IMPLEMENT_MODULE

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 18 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,MacMenu)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1167674"></a>

## FMacMenuItemState::FMacMenuItemState

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 32 · function

```
FMacMenuItemState::FMacMenuItemState()
```

AST · строки 32–32

```
32 Инициализирует — : Type(EMultiBlockType::None), Title(nil), KeyEquivalent(nil), KeyModifiers(0), Icon(nil), IsSubMenu(false), IsEnabled(false), State(0)
32 Пустое тело функции.
```

<a id="sym-1167675"></a>

## FMacMenuItemState::~FMacMenuItemState

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 33 · function

```
FMacMenuItemState::~FMacMenuItemState()
```

AST с фрагментами · строки 33–38

```
35 Если (Title)
35   Операция — ;
36 Если (KeyEquivalent)
36   Операция — ;
37 Если (Icon)
37   Операция — ;
```

<a id="sym-1167676"></a>

## Add

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 95 · prototype

```
GCachedMenuState. Add(self,TSharedPtr<TArray<FMacMenuItemState>> (new TArray<FMacMenuItemState> ()))
```

Реализация для этой записи пока не установлена.

<a id="sym-1167677"></a>

## FSlateMacMenu::UpdateMenu

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 101 · prototype

```
FSlateMacMenu::UpdateMenu(self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1167678"></a>

## Remove

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 117 · prototype

```
GCachedMenuState. Remove(self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1167679"></a>

## FMacMenuCommands::FMacMenuCommands

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 128 · function

```
FMacMenuCommands::FMacMenuCommands()
```

AST · строки 128–135

```
128 Инициализирует — : TCommands<FMacMenuCommands> ( TEXT("MacMenu"), NSLOCTEXT("Contexts", "MacMenu", "MacMenu"), NAME_None, "MacMenu" )
135 Пустое тело функции.
```

<a id="sym-1167680"></a>

## FMacMenuCommands::RegisterCommands

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 137 · function

```
void FMacMenuCommands::RegisterCommands()
```

AST с фрагментами · строки 137–151

```
139 Вызывает UI_COMMAND( Preferences, "Preferences...", "Preferences", EUserInterfaceActionType::None, FInputChord( EModifierKey::Control, EKeys::Comma ) )
140 Вызывает UI_COMMAND( Help, "Help", "Help", EUserInterfaceActionType::None, FInputChord( EModifierKey::Shift, EKeys::F1 ) )
141 Вызывает UI_COMMAND( Hide, "Hide", "Hide", EUserInterfaceActionType::None, FInputChord( EModifierKey::Control, EKeys::H ) )
142 Вызывает UI_COMMAND( HideOthers, "Hide Others", "Hide Others", EUserInterfaceActionType::None, FInputChord( EModifierKey::Control | EModifierKey::Alt, EKeys::H ) )
143 Вызывает UI_COMMAND( ShowAll, "Show All", "Show All", EUserInterfaceActionType::None, FInputChord() )
144 Вызывает UI_COMMAND( Minimize, "Minimize", "Minimize", EUserInterfaceActionType::None, FInputChord( EModifierKey::Control, EKeys::M ) )
145 Вызывает UI_COMMAND( Close, "Close", "Close", EUserInterfaceActionType::None, FInputChord( FInputChord() ) )
146 Вызывает UI_COMMAND( About, "About", "About", EUserInterfaceActionType::None, FInputChord( FInputChord() ) )
147 Вызывает UI_COMMAND( Quit, "Quit", "Quit", EUserInterfaceActionType::None, FInputChord( EModifierKey::Control, EKeys::Q ) )
148 Вызывает UI_COMMAND( Zoom, "Zoom", "Zoom", EUserInterfaceActionType::None, FInputChord() )
149 Вызывает UI_COMMAND( ToggleFullScreen, "Enter Full Screen", "Enter Full Screen", EUserInterfaceActionType::None, FInputChord( EModifierKey::Control | EModifierKey::Command, EKeys::F ) )
150 Вызывает UI_COMMAND( BringAllToFront, "Bring All to Front", "Bring All to Front", EUserInterfaceActionType::None, FInputChord() )
```

<a id="sym-1167681"></a>

## MacMenuHelper::GetMenuItemKeyEquivalent

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 190 · function

```
NSString * MacMenuHelper::GetMenuItemKeyEquivalent(const TSharedRef<const FInputChord> & Chord,uint32 * OutModifiers)
```

AST с фрагментами · строки 190–241

```
192 Записывает в *OutModifiers значение 0
193 Объявляет — NSString* Result = @"";
195 Если (Chord->IsValidChord())
197   Если (Chord->NeedsControl())
199     Обновляет *OutModifiers операцией |= с NSEventModifierFlagControl
201   Если (Chord->NeedsShift())
203     Обновляет *OutModifiers операцией |= с NSEventModifierFlagShift
205   Если (Chord->NeedsAlt())
207     Обновляет *OutModifiers операцией |= с NSEventModifierFlagOption
209   Если (Chord->NeedsCommand())
211     Обновляет *OutModifiers операцией |= с NSEventModifierFlagCommand
215   Объявляет — const uint32* KeyCodePtr = nullptr;
216   Объявляет — const uint32* CharCodePtr = nullptr;
217   Вызывает FInputKeyManager::Get().GetCodesFromKey(Chord->Key, KeyCodePtr, CharCodePtr)
219   Объявляет — unichar UniChar = 0;
220   Если (CharCodePtr != nullptr)
222     Записывает в UniChar значение (unichar)(*CharCodePtr)
224   Иначе
224     Если (KeyCodePtr != nullptr)
226       Записывает в UniChar значение FMacApplication::TranslateKeyCodeToUniCode(*KeyCodePtr, *OutModifiers)
229   Если (UniChar != 0)
231     Операция — Result = [[[NSString alloc] initWithCharacters:&UniChar length:1] autorelease];
233   Иначе
235     Объявляет — FString KeyString = Chord->GetKeyText().ToString().ToLower();
236     Записывает в Result значение KeyString.GetNSString()
240 Возвращает Result
```

<a id="sym-1167682"></a>

## MacMenuHelper::GetMenuItemKeyEquivalent

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 243 · function

```
NSString * MacMenuHelper::GetMenuItemKeyEquivalent(const TSharedRef<const class FMenuEntryBlock> & Block,uint32 * OutModifiers)
```

AST с фрагментами · строки 243–252

```
245 Если (Block->GetAction().IsValid())
247   Возвращает GetMenuItemKeyEquivalent(Block->GetAction()->GetFirstValidChord(), OutModifiers)
247   Операция — ;
250 Записывает в *OutModifiers значение 0
251 Возвращает @""
```

<a id="sym-1167683"></a>

## MacMenuHelper::CreateNSMenuItemForCommand

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 254 · function

```
NSMenuItem * MacMenuHelper::CreateNSMenuItemForCommand(TSharedPtr<FUICommandInfo> const & Command,SEL ActionSelector,uint32 TagID=CmdID_DontCare,NSString * OptionalContextStr=nil)
```

AST с фрагментами · строки 254–273

```
256 Вызывает check(ActionSelector)
257 Вызывает check(Command.IsValid())
259 Объявляет — NSString* MenuItemTitle = Command->GetLabel().ToString().GetNSString();
260 Если (OptionalContextStr != nil && OptionalContextStr.length)
262   Операция — MenuItemTitle = [[[NSString alloc] initWithFormat:@"%@ %@", MenuItemTitle, OptionalContextStr
265 Объявляет — uint32 KeyModifier = 0;
266 Объявляет — NSString* KeyEquivalentString = GetMenuItemKeyEquivalent(Command->GetFirstValidChord(), &KeyModifier);
268 Объявляет — NSMenuItem* MenuItem = [[[NSMenuItem alloc] initWithTitle:MenuItemTitle action:ActionSelector keyEquivalent:KeyEquivalentString] autorelease]; [MenuItem setKeyEquivalentModifierMask:KeyModifier]; [MenuItem setTag:TagID];
272 Возвращает MenuItem
```

<a id="sym-1167684"></a>

## MacMenuHelper::UpdateNSMenuItemTitle

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 275 · function

```
void MacMenuHelper::UpdateNSMenuItemTitle(NSMenuItem * MenuItem,TSharedPtr<FUICommandInfo> const & Command,NSString * OptionalContextStr=nil)
```

AST с фрагментами · строки 275–286

```
277 Вызывает check(Command.IsValid())
279 Объявляет — NSString* MenuItemTitle = Command->GetLabel().ToString().GetNSString();
280 Если (OptionalContextStr != nil && OptionalContextStr.length)
282   Операция — MenuItemTitle = [[[NSString alloc] initWithFormat:@"%@ %@", MenuItemTitle, OptionalContextStr
285 Фрагмент с неоднозначным синтаксисом — [MenuItem setTitle:MenuItemTitle]
285 Операция — ;
```

<a id="sym-1167685"></a>

## MacMenuHelper::ComputeAppName

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 288 · function

```
NSString * MacMenuHelper::ComputeAppName()
```

AST · строки 288–303

```
290 Если (GIsEditor)
292   Возвращает NSLOCTEXT("UnrealEditor", "ApplicationTitle", "Unreal Editor").ToString().GetNSString()
295 Объявляет — FText ProjectTitle;
296 Вызывает GConfig->GetText(TEXT("/Script/EngineSettings.GeneralProjectSettings"), TEXT("ProjectDisplayedTitle"), ProjectTitle, GGameIni)
297 Если (!ProjectTitle.IsEmpty())
299   Возвращает ProjectTitle.ToString().GetNSString()
302 Возвращает FString(FApp::GetProjectName()).GetNSString()
```

<a id="sym-1167686"></a>

## MacMenuHelper::ConditionalDelayPostStartup

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 308 · function

```
void MacMenuHelper::ConditionalDelayPostStartup()
```

AST · строки 308–316

```
312 Если (!MacMenuHelper::GMacPostInitStartUpComplete && MacMenuHelper::GMacPostInitStartupRequested)
314   Вызывает FSlateMacMenu::PostInitStartup()
```

<a id="sym-1167687"></a>

## FStartupApplicationToMacMenuBinder::FStartupApplicationToMacMenuBinder

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 323 · function

```
FStartupApplicationToMacMenuBinder::FStartupApplicationToMacMenuBinder()
```

AST · строки 323–331

```
325 Записывает в FMacPlatformApplicationMisc::UpdateCachedMacMenuStateCb значение FSlateMacMenu::UpdateCachedState
326 Записывает в FMacPlatformApplicationMisc::PostInitMacMenuStartupCb значение FSlateMacMenu::PostInitStartup
327 Записывает в FMacPlatformApplicationMisc::UpdateApplicationMenuCb значение FSlateMacMenu::UpdateApplicationMenu
328 Записывает в FMacPlatformApplicationMisc::UpdateWindowMenuCb значение FSlateMacMenu::UpdateWindowMenu
329 Записывает в FMacPlatformApplicationMisc::LanguageChangedCb значение FSlateMacMenu::LanguageChanged
330 Записывает в FMacApplication::MenuBarShutdownFunc значение &FSlateMacMenu::CleanupOnShutdown
```

<a id="sym-1167688"></a>

## FSlateMacMenu::CleanupOnShutdown

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 336 · function

```
void FSlateMacMenu::CleanupOnShutdown()
```

AST с фрагментами · строки 336–352

```
339 Объявляет — FScopeLock CachedMenuStateLock(&GCachedMenuStateCS);
340 Вызывает GCachedMenuState.Reset()
343 Вызывает GameThreadCall(^{ FScopeLock MacMenuEntryBlockLock(&GMacMenuEntryBlockCS); for(auto& Block : GMacMenuEntryBlockDeletionQueue) { Block.Reset(); } GMacMenuEntryBlockDeletionQueue.Empty(); })
```

<a id="sym-1167689"></a>

## FSlateMacMenu::PostInitStartup

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 354 · function

```
void FSlateMacMenu::PostInitStartup()
```

Текст тела в диапазоне Ctags · строки 354–448

```
356 Строка реализации — MacMenuHelper::GMacPostInitStartupRequested = true;
359 Строка реализации — const bool bIsBundledApp = [[[NSBundle mainBundle] bundlePath] hasSuffix:@".app"];
360 Условие в исходнике — if (!MacMenuHelper::GMacPostInitStartUpComplete && bIsBundledApp && MacApplication)
362 Строка реализации — MacMenuHelper::GMacPostInitStartUpComplete = true;
365 Строка реализации — FMacMenuCommands::Register();
368 Строка реализации — MainThreadCall(^{
369 Строка реализации — FCocoaMenu* MenuBar = [[FCocoaMenu new] autorelease];
370 Строка реализации — FCocoaMenu* AppMenu = [[FCocoaMenu new] autorelease];
371 Строка реализации — NSMenuItem* AppMenuItem = [[NSMenuItem new] autorelease];
372 Строка реализации — [AppMenuItem setTitle:@"AppMenuItem"];
373 Строка реализации — [MenuBar addItem:AppMenuItem];
374 Строка реализации — [AppMenuItem setSubmenu:AppMenu];
375 Строка реализации — [NSApp setMainMenu:MenuBar];
377 Строка реализации — NSString* AppName = MacMenuHelper::ComputeAppName();
379 Строка реализации — NSMenu* MainMenu = [NSApp mainMenu];
381 Строка реализации — NSMenuItem* PreferencesItem = GIsEditor ? MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().Preferences, @selector(showPreferencesWindow:), MacMenuHelper::CmdID_Preferences) : nil;
382 Строка реализации — NSMenuItem* HideItem = MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().Hide, @selector(hide:), MacMenuHelper::CmdID_Hide, AppName);
383 Строка реализации — NSMenuItem* HideOthersItem = MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().HideOthers, @selector(hideOtherApplications:), MacMenuHelper::CmdID_HideOthers);
384 Строка реализации — NSMenuItem* ShowAllItem = MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().ShowAll, @selector(unhideAllApplications:), MacMenuHelper::CmdID_ShowAll);
386 Строка реализации — SEL ShowAboutSelector = [[NSApp delegate] respondsToSelector:@selector(showAboutWindow:)] ? @selector(showAboutWindow:) : @selector(orderFrontStandardAboutPanel:);
387 Строка реализации — NSMenuItem* AboutItem = MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().About, ShowAboutSelector, MacMenuHelper::CmdID_About, AppName);
389 Строка реализации — SEL RequestQuitSelector = [[NSApp delegate] respondsToSelector:@selector(requestQuit:)] ? @selector(requestQuit:) : @selector(terminate:);
390 Строка реализации — NSMenuItem* QuitItem = MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().Quit, RequestQuitSelector, MacMenuHelper::CmdID_Quit, AppName);
392 Строка реализации — NSMenuItem* ServicesItem = [[NSMenuItem new] autorelease];
393 Строка реализации — FCocoaMenu* ServicesMenu = [[FCocoaMenu new] autorelease];
394 Строка реализации — [ServicesItem setTitle:NSLOCTEXT("MainMenu","ServicesMenu","Services").ToString().GetNSString()];
395 Строка реализации — [ServicesItem setSubmenu:ServicesMenu];
396 Строка реализации — [ServicesItem setTag:MacMenuHelper::CmdID_ServicesMenu];
397 Строка реализации — [NSApp setServicesMenu:ServicesMenu];
398 Строка реализации — [AppMenu addItem:AboutItem];
399 Строка реализации — [AppMenu addItem:[NSMenuItem separatorItem]];
400 Условие в исходнике — if (PreferencesItem)
402 Строка реализации — [AppMenu addItem:PreferencesItem];
403 Строка реализации — [AppMenu addItem:[NSMenuItem separatorItem]];
405 Строка реализации — [AppMenu addItem:ServicesItem];
406 Строка реализации — [AppMenu addItem:[NSMenuItem separatorItem]];
407 Строка реализации — [AppMenu addItem:HideItem];
408 Строка реализации — [AppMenu addItem:HideOthersItem];
409 Строка реализации — [AppMenu addItem:ShowAllItem];
410 Строка реализации — [AppMenu addItem:[NSMenuItem separatorItem]];
411 Строка реализации — [AppMenu addItem:QuitItem];
413 Условие в исходнике — if (FApp::IsGame())
415 Строка реализации — NSMenu* ViewMenu = [[FCocoaMenu new] autorelease];
416 Строка реализации — [ViewMenu setTitle:NSLOCTEXT("MainMenu","ViewMenu","View").ToString().GetNSString()];
417 Строка реализации — NSMenuItem* ViewMenuItem = [[NSMenuItem new] autorelease];
418 Строка реализации — [ViewMenuItem setSubmenu:ViewMenu];
419 Строка реализации — [[NSApp mainMenu] addItem:ViewMenuItem];
421 Строка реализации — NSMenuItem* ToggleFullscreenItem = MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().ToggleFullScreen, @selector(toggleFullScreen:), MacMenuHelper::CmdID_ToggleFullScreen);
422 Строка реализации — [ViewMenu addItem:ToggleFullscreenItem];
425 Строка реализации — NSMenu* WindowMenu = [NSApp windowsMenu];
426 Условие в исходнике — if (!WindowMenu)
428 Строка реализации — WindowMenu = [[FCocoaMenu new] autorelease];
429 Строка реализации — [WindowMenu setTitle:NSLOCTEXT("MainMenu","WindowMenu","Window").ToString().GetNSString()];
430 Строка реализации — NSMenuItem* WindowMenuItem = [[NSMenuItem new] autorelease];
431 Строка реализации — [WindowMenuItem setSubmenu:WindowMenu];
432 Строка реализации — [[NSApp mainMenu] addItem:WindowMenuItem];
433 Строка реализации — [NSApp setWindowsMenu:WindowMenu];
436 Строка реализации — NSMenuItem* MinimizeItem = MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().Minimize, @selector(miniaturize:), MacMenuHelper::CmdID_Minimize);
437 Строка реализации — NSMenuItem* ZoomItem = MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().Zoom, @selector(zoom:), MacMenuHelper::CmdID_Zoom);
438 Строка реализации — NSMenuItem* CloseItem = MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().Close, @selector(performClose:), MacMenuHelper::CmdID_Close);
439 Строка реализации — NSMenuItem* BringAllToFrontItem = MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().BringAllToFront, @selector(arrangeInFront:), MacMenuHelper::CmdID_BringAllToFront);
440 Строка реализации — [WindowMenu addItem:MinimizeItem];
441 Строка реализации — [WindowMenu addItem:ZoomItem];
442 Строка реализации — [WindowMenu addItem:CloseItem];
443 Строка реализации — [WindowMenu addItem:[NSMenuItem separatorItem]];
444 Строка реализации — [WindowMenu addItem:BringAllToFrontItem];
445 Строка реализации — [WindowMenu addItem:[NSMenuItem separatorItem]];
446 Строка реализации — }, false);
```

<a id="sym-1167690"></a>

## FSlateMacMenu::LanguageChanged

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 450 · function

```
void FSlateMacMenu::LanguageChanged()
```

AST с фрагментами · строки 450–479

```
452 Если (!MacMenuHelper::GMacPostInitStartupRequested)
455   Завершает вызов без значения
458 Объявляет — NSMenu* MainMenu = [NSApp mainMenu]; NSMenuItem* AppMenuItem = [MainMenu itemWithTitle:@"AppMenuItem"];
460 Объявляет — NSMenu* AppMenu = [AppMenuItem submenu]; NSMenuItem* AboutItem = [AppMenu itemWithTag:MacMenuHelper::CmdID_About]; NSMenuItem* PreferencesItem = [AppMenu itemWithTag:MacMenuHelper::CmdID_Preferences]; NSMenuItem* HideItem = [AppMenu itemWithTag:MacMenuHelper::CmdID_Hide]; NSMenuItem* HideOthersItem = [AppMenu itemWithTag:MacMenuHelper::CmdID_HideOthers]; NSMenuItem* ShowAllItem = [AppMenu itemWithTag:MacMenuHelper::CmdID_ShowAll]; NSMenuItem* QuitItem = [AppMenu itemWithTag:MacMenuHelper::CmdID_Quit]; NSString* AppName = MacMenuHelper::ComputeAppName();
470 Вызывает MacMenuHelper::UpdateNSMenuItemTitle(AboutItem, FMacMenuCommands::Get().About, AppName)
471 Вызывает MacMenuHelper::UpdateNSMenuItemTitle(HideItem, FMacMenuCommands::Get().Hide, AppName)
472 Вызывает MacMenuHelper::UpdateNSMenuItemTitle(HideOthersItem, FMacMenuCommands::Get().HideOthers)
473 Вызывает MacMenuHelper::UpdateNSMenuItemTitle(ShowAllItem, FMacMenuCommands::Get().ShowAll)
474 Вызывает MacMenuHelper::UpdateNSMenuItemTitle(QuitItem, FMacMenuCommands::Get().Quit, AppName)
475 Вызывает MacMenuHelper::UpdateNSMenuItemTitle(PreferencesItem, FMacMenuCommands::Get().Preferences)
477 Объявляет — NSMenuItem* Services = [AppMenu itemWithTag:MacMenuHelper::CmdID_ServicesMenu]; [Services setTitle:NSLOCTEXT("MainMenu","ServicesMenu","Services").ToString().GetNSString()];
```

<a id="sym-1167691"></a>

## FSlateMacMenu::UpdateApplicationMenu

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 481 · function

```
void FSlateMacMenu::UpdateApplicationMenu(bool bMacApplicationModalMode)
```

Текст тела в диапазоне Ctags · строки 481–521

```
483 Строка реализации — MacMenuHelper::ConditionalDelayPostStartup();
485 Строка реализации — NSMenu* MainMenu = [NSApp mainMenu];
486 Строка реализации — NSMenuItem* AppMenuItem = [MainMenu itemWithTitle:@"AppMenuItem"];
487 Строка реализации — NSMenu* AppMenu = [AppMenuItem submenu];
489 Строка реализации — NSMenuItem* AboutItem = [AppMenu itemWithTag:MacMenuHelper::CmdID_About];
490 Строка реализации — NSMenuItem* PreferencesItem = GIsEditor ? [AppMenu itemWithTag:MacMenuHelper::CmdID_Preferences] : nil;
491 Строка реализации — NSMenuItem* HideItem = [AppMenu itemWithTag:MacMenuHelper::CmdID_Hide];
492 Строка реализации — NSMenuItem* HideOthersItem = [AppMenu itemWithTag:MacMenuHelper::CmdID_HideOthers];
493 Строка реализации — NSMenuItem* ShowAllItem = [AppMenu itemWithTag:MacMenuHelper::CmdID_ShowAll];
494 Строка реализации — NSMenuItem* QuitItem = [AppMenu itemWithTag:MacMenuHelper::CmdID_Quit];
496 Условие в исходнике — if(!bMacApplicationModalMode)
498 Строка реализации — SEL ShowAboutSelector = [[NSApp delegate] respondsToSelector:@selector(showAboutWindow:)] ? @selector(showAboutWindow:) : @selector(orderFrontStandardAboutPanel:);
499 Строка реализации — [AboutItem setAction:ShowAboutSelector];
501 Строка реализации — [PreferencesItem setAction:@selector(showPreferencesWindow:)];
502 Строка реализации — [HideItem setAction:@selector(hide:)];
503 Строка реализации — [HideOthersItem setAction:@selector(hideOtherApplications:)];
504 Строка реализации — [ShowAllItem setAction:@selector(unhideAllApplications:)];
505 Строка реализации — SEL RequestQuitSelector = [[NSApp delegate] respondsToSelector:@selector(requestQuit:)] ? @selector(requestQuit:) : @selector(terminate:);
506 Строка реализации — [QuitItem setAction:RequestQuitSelector];
508 Альтернативная ветвь — else
510 Цикл — for (NSMenuItem* Item in [AppMenu itemArray])
512 Условие в исходнике — if(![Item hasSubmenu])
514 Строка реализации — [Item setAction:nil];
519 Строка реализации — [AppMenu update];
520 Строка реализации — [MainMenu update];
```

<a id="sym-1167692"></a>

## FSlateMacMenu::UpdateWindowMenu

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 523 · function

```
void FSlateMacMenu::UpdateWindowMenu(bool bMacApplicationModalMode)
```

Текст тела в диапазоне Ctags · строки 523–552

```
525 Строка реализации — NSMenu* WindowMenu = [NSApp windowsMenu];
527 Строка реализации — NSMenuItem* MinimizeItem = [WindowMenu itemWithTag:MacMenuHelper::CmdID_Minimize];
528 Строка реализации — NSMenuItem* ZoomItem = [WindowMenu itemWithTag:MacMenuHelper::CmdID_Zoom];
529 Строка реализации — NSMenuItem* CloseItem = [WindowMenu itemWithTag:MacMenuHelper::CmdID_Close];
530 Строка реализации — NSMenuItem* BringAllToFrontItem = [WindowMenu itemWithTag:MacMenuHelper::CmdID_BringAllToFront];
532 Условие в исходнике — if(!bMacApplicationModalMode)
534 Строка реализации — [MinimizeItem setAction:@selector(miniaturize:)];
535 Строка реализации — [ZoomItem setAction:@selector(zoom:)];
536 Строка реализации — [CloseItem setAction:@selector(performClose:)];
537 Строка реализации — [BringAllToFrontItem setAction:@selector(arrangeInFront:)];
539 Альтернативная ветвь — else
541 Цикл — for (NSMenuItem* Item in [WindowMenu itemArray])
543 Условие в исходнике — if(![Item hasSubmenu])
545 Строка реализации — [Item setAction:nil];
550 Строка реализации — [WindowMenu update];
551 Строка реализации — [[NSApp mainMenu] update];
```

<a id="sym-1167693"></a>

## FSlateMacMenu::UpdateWithMultiBox

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 554 · function

```
void FSlateMacMenu::UpdateWithMultiBox(const TSharedPtr<FMultiBox> MultiBox)
```

AST с фрагментами · строки 554–631

```
556 Вызывает MacMenuHelper::ConditionalDelayPostStartup()
559 Операция — struct FSafeMultiBoxPass { TSharedPtr<FMultiBox> MultiBox; }
563 Объявляет — FSafeMultiBoxPass* SafeMultiBoxPtr = new FSafeMultiBoxPass;
564 Записывает в SafeMultiBoxPtr->MultiBox значение MultiBox
566 Объявляет — FScopeLock CachedMenuStateLock(&GCachedMenuStateCS);
567 Вызывает GCachedMenuState.Reset()
569 Вызывает MainThreadCall(^{ int32 NumItems = [[NSApp mainMenu] numberOfItems]; FText WindowLabel = NSLOCTEXT("MainMenu", "WindowMenu", "Window"); for (int32 Index = NumItems - 1; Index > 0; Index--) { [[NSApp mainMenu] removeItemAtIndex:Index]; } if( SafeMultiBoxPtr->MultiBox.IsValid() ) { const TArray<TSharedRef<const FMultiBlock> >& MenuBlocks = SafeMultiBoxPtr->MultiBox->GetBlocks(); for (int32 Index = 0; Index < MenuBlocks.Num(); Index++) { TSharedRef<const FMenuEntryBlock> Block = StaticCastSharedRef<const FMenuEntryBlock>(MenuBlocks[Index]); FMacMenu* Menu = [[[FMacMenu alloc] initWithMenuEntryBlock:Block] autorelease]; NSString* Title = FSlateMacMenu::GetMenuItemTitle(Block); [Menu setTitle:Title]; NSMenuItem* MenuItem = [[NSMenuItem new] autorelease]; [MenuItem setTitle:Title]; [[NSApp mainMenu] addItem:MenuItem]; [MenuItem setSubmenu:Menu]; const bool bIsWindowMenu = (WindowLabel.ToString().Compare(FString(Title)) == 0); if (bIsWindowMenu) { [NSApp setWindowsMenu:nil]; [Menu removeAllItems]; NSMenuItem* MinimizeItem = MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().Minimize, @selector(miniaturize:), MacMenuHelper::CmdID_Minimize); NSMenuItem* ZoomItem = MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().Zoom, @selector(zoom:), MacMenuHelper::CmdID_Zoom); NSMenuItem* CloseItem = MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().Close, @selector(performClose:), MacMenuHelper::CmdID_Close); NSMenuItem* BringAllToFrontItem = MacMenuHelper::CreateNSMenuItemForCommand(FMacMenuCommands::Get().BringAllToFront, @selector(arrangeInFront:), MacMenuHelper::CmdID_BringAllToFront); [Menu addItem:MinimizeItem]; [Menu addItem:ZoomItem]; [Menu addItem:CloseItem]; [Menu addItem:[NSMenuItem separatorItem]]; [Menu addItem:BringAllToFrontItem]; [Menu addItem:[NSMenuItem separatorItem]]; [NSApp setWindowsMenu:Menu]; [Menu addItem:[NSMenuItem separatorItem]]; } } } delete SafeMultiBoxPtr; FPlatformApplicationMisc::bChachedMacMenuStateNeedsUpdate = true; }, false)
623 Вызывает GameThreadCall(^{ FScopeLock MacMenuEntryBlockLock(&GMacMenuEntryBlockCS); for(auto& Block : GMacMenuEntryBlockDeletionQueue) { Block.Reset(); } GMacMenuEntryBlockDeletionQueue.Empty(); }, false)
```

<a id="sym-1167694"></a>

## FSlateMacMenu::UpdateMenu

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 633 · function

```
void FSlateMacMenu::UpdateMenu(FMacMenu * Menu)
```

AST с фрагментами · строки 633–754

```
635 Вызывает MainThreadCall(^{ FScopeLock CachedMenuStateLock(&GCachedMenuStateCS); FText WindowLabel = NSLOCTEXT("MainMenu", "WindowMenu", "Window"); const bool bIsWindowMenu = (WindowLabel.ToString().Compare(FString([Menu title])) == 0); int32 ItemIndexOffset = 0; if (bIsWindowMenu) { int32 SeparatorIndex = 0; for (NSMenuItem* Item in [Menu itemArray]) { SeparatorIndex += [Item isSeparatorItem] ? 1 : 0; ItemIndexOffset++; if (SeparatorIndex == 3) { break; } } } TSharedPtr<TArray<FMacMenuItemState>> MenuState = GCachedMenuState.FindRef(Menu); if(MenuState.IsValid()) { int32 ItemIndexAdjust = 0; for (int32 Index = 0; Index < MenuState->Num(); Index++) { FMacMenuItemState& MenuItemState = (*MenuState)[Index]; const int32 ItemIndex = (bIsWindowMenu ? Index + ItemIndexOffset : Index) - ItemIndexAdjust; NSMenuItem* MenuItem = [Menu numberOfItems] > ItemIndex ? [Menu itemAtIndex:ItemIndex] : nil; if (MenuItemState.Type == EMultiBlockType::MenuEntry) { if (MenuItem && (![MenuItem isKindOfClass:[FMacMenuItem class]] || (MenuItemState.IsSubMenu && [MenuItem submenu] == nil) || (!MenuItemState.IsSubMenu && [MenuItem submenu] != nil))) { [Menu removeItem:MenuItem]; MenuItem = nil; } if (!MenuItem) { MenuItem = [[[FMacMenuItem alloc] initWithMenuEntryBlock:MenuItemState.Block] autorelease]; if (MenuItemState.IsSubMenu) { FMacMenu* SubMenu = [[[FMacMenu alloc] initWithMenuEntryBlock:MenuItemState.Block] autorelease]; [MenuItem setSubmenu:SubMenu]; } if ([Menu numberOfItems] > ItemIndex) { [Menu insertItem:MenuItem atIndex:ItemIndex]; } else { [Menu addItem:MenuItem]; } } [MenuItem setTitle:MenuItemState.Title]; [MenuItem setKeyEquivalent:MenuItemState.KeyEquivalent]; [MenuItem setKeyEquivalentModifierMask:MenuItemState.KeyModifiers]; if (bIsWindowMenu) { NSImage* MenuImage = MenuItemState.Icon; if(MenuImage) { [MenuItem setImage:MenuImage]; } } else { [MenuItem setImage:nil]; } [MenuItem setTarget:MenuItem]; if(!MenuItemState.IsSubMenu) { if(MenuItemState.IsEnabled) { [MenuItem setAction:@selector(performAction)]; } else { [MenuItem setAction:nil]; } } if (!MenuItemState.IsSubMenu) { [MenuItem setState:MenuItemState.State]; } } else if (MenuItemState.Type == EMultiBlockType::Separator) { if (MenuItem && ![MenuItem isSeparatorItem]) { [Menu removeItem:MenuItem]; } else if (!MenuItem) { if ([Menu numberOfItems] > ItemIndex) { [Menu insertItem:[NSMenuItem separatorItem] atIndex:ItemIndex]; } else { [Menu addItem:[NSMenuItem separatorItem]]; } } } else { // If it's a type we skip, update ItemIndexAdjust so we can properly calculate item's index in NSMenu ItemIndexAdjust++; } } } })
```

<a id="sym-1167695"></a>

## FSlateMacMenu::UpdateCachedState

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 756 · function

```
void FSlateMacMenu::UpdateCachedState()
```

AST с фрагментами · строки 756–904

```
758 Объявляет — bool bShouldUpdate = false;
762 Если (!GIsSlowTask)
764   Вызывает MacApplication->GetWindowsArrayMutex().Lock()
765   Объявляет — const TArray<TSharedRef<FMacWindow>>&AllWindows = MacApplication->GetAllWindows();
766   Перебор — for (auto Window : AllWindows)
768     Если (Window->IsRegularWindow() && Window->IsVisible())
770       Записывает в bShouldUpdate значение true
771       Выходит из ближайшего цикла или switch — break;
774   Вызывает MacApplication->GetWindowsArrayMutex().Unlock()
778 Если (GIsEditor && FSlateApplication::IsInitialized())
780   Объявляет — TSharedPtr<SViewport> ViewPort = FSlateApplication::Get().GetGameViewport();
781   Если (ViewPort.IsValid())
783     Если (ViewPort->HasKeyboardFocus())
785       Записывает в bShouldUpdate значение false
790 Если (bShouldUpdate)
792   Объявляет — TMap<TSharedPtr<const FMenuEntryBlock>, TSharedRef<SWidget>> InvalidMenuEntryBlocks;
796   Объявляет — FScopeLock CachedMenuStateLock(&GCachedMenuStateCS);
799   Вызывает InvalidMenuEntryBlocks.Reserve(GCachedMenuState.Num())
801   Цикл — for (TMap<FMacMenu*, TSharedPtr<TArray<FMacMenuItemState>>>::TIterator It(GCachedMenuState); It; ++It)
803     Объявляет — FMacMenu* Menu = It.Key();
805     Если (!Menu.MultiBox.IsValid())
807       Объявляет — TSharedPtr<const FMenuEntryBlock> MenuEntryBlock = Menu.MenuEntryBlock.Pin();
808       Если (MenuEntryBlock.IsValid())
810         Вызывает InvalidMenuEntryBlocks.Add(MenuEntryBlock, SNullWidget::NullWidget)
818   Перебор — for(TPair<TSharedPtr<const FMenuEntryBlock>, TSharedRef<SWidget>>& It : InvalidMenuEntryBlocks)
820     Объявляет — TSharedPtr<const FMenuEntryBlock> MenuEntryBlock = It.Key;
821     Объявляет — TSharedRef<SWidget> Widget = SNullWidget::NullWidget;
823     Если (MenuEntryBlock->MenuBuilder.IsBound())
825       Записывает в Widget значение MenuEntryBlock->MenuBuilder.Execute()
827     Иначе
829       Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
830       Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, MenuEntryBlock->GetActionList(), MenuEntryBlock->Extender);
833       Вызывает MenuEntryBlock->EntryBuilder.ExecuteIfBound(MenuBuilder)
837       Объявляет — const int32 MaxHeight = INT_MAX;
838       Записывает в Widget значение MenuBuilder.MakeWidget(/*InMakeMultiBoxBuilderOverride=*/ nullptr, MaxHeight)
841     Записывает в It.Value значение Widget
846   Объявляет — FScopeLock CachedMenuStateLock(&GCachedMenuStateCS);
848   Цикл — for (TMap<FMacMenu*, TSharedPtr<TArray<FMacMenuItemState>>>::TIterator It(GCachedMenuState); It; ++It)
850     Объявляет — FMacMenu* Menu = It.Key();
851     Объявляет — TSharedRef<SWidget> Widget = SNullWidget::NullWidget;
853     Если (!Menu.MultiBox.IsValid())
855       Объявляет — TSharedPtr<const FMenuEntryBlock> MenuEntryBlock = Menu.MenuEntryBlock.Pin();
856       Объявляет — TSharedRef<SWidget>* Value = InvalidMenuEntryBlocks.Find(MenuEntryBlock);
857       Если (Value!= nullptr)
859         Записывает в Widget значение *Value
860         Если (Widget->GetType() == FName("SMultiBoxWidget"))
862           Записывает в Menu.MultiBox значение TSharedPtr<const FMultiBox>(StaticCastSharedRef<SMultiBoxWidget>(Widget)->GetMultiBox())
864         Иначе
866           Объявляет — const FName ActionName = MenuEntryBlock->GetAction().IsValid() ? MenuEntryBlock->GetAction()->GetCommandName() : NAME_None;
867           Вызывает UE_LOGF(LogMac, Warning, "Unsupported type of menu widget in FSlateMacMenu::UpdateCachedState(): %ls, %ls, %ls", *Widget->GetType().ToString(), *MenuEntryBlock->GetExtensionHook().ToString(), *ActionName.ToString())
873     Если (Menu.MultiBox.IsValid())
875       Объявляет — TSharedPtr<TArray<FMacMenuItemState>> MenuState = It.Value();
876       Объявляет — const TArray<TSharedRef<const FMultiBlock>>& MenuBlocks = Menu.MultiBox.Pin()->GetBlocks();
877       Вызывает MenuState->AddDefaulted(FMath::Max(0, MenuBlocks.Num() - MenuState->Num()))
879       Цикл — for (int32 Index = 0; Index < MenuBlocks.Num(); Index++)
881         Объявляет — FMacMenuItemState& ItemState = (*MenuState)[Index];
882         Записывает в ItemState.Type значение MenuBlocks[Index]->GetType()
884         Если (ItemState.Type == EMultiBlockType::MenuEntry)
886           Объявляет — TSharedRef<const FMenuEntryBlock> Block = StaticCastSharedRef<const FMenuEntryBlock>(MenuBlocks[Index]);
887           Записывает в ItemState.Block значение Block
888           Обновляет ItemState.Title операцией = [FSlateMacMenu::GetMenuItemTitle с (Block) retain
889           Обновляет ItemState.KeyEquivalent операцией = [MacMenuHelper::GetMenuItemKeyEquivalent с (Block, &ItemState.KeyModifiers)
890           Если (!ItemState.Icon)
892             Операция — SCOPED_AUTORELEASE_POOL
893             Обновляет ItemState.Icon операцией = [FSlateMacMenu::GetMenuItemIcon с (Block) retain
895           Записывает в ItemState.IsSubMenu значение Block->bIsSubMenu
896           Записывает в ItemState.IsEnabled значение FSlateMacMenu::IsMenuItemEnabled(Block)
897           Записывает в ItemState.State значение ItemState.IsSubMenu ? 0 : FSlateMacMenu::GetMenuItemState(Block)
```

<a id="sym-1167696"></a>

## FSlateMacMenu::ExecuteMenuItemAction

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 906 · function

```
void FSlateMacMenu::ExecuteMenuItemAction(const TSharedRef<const class FMenuEntryBlock> & Block)
```

AST с фрагментами · строки 906–929

```
908 Объявляет — TSharedPtr< const class FMenuEntryBlock>* MenuBlock = new TSharedPtr< const class FMenuEntryBlock>(Block);
909 Если (!FPlatformApplicationMisc::bMacApplicationModalMode)
911   Вызывает GameThreadCall(^{ TSharedPtr< const FUICommandList > ActionList = (*MenuBlock)->GetActionList(); if (ActionList.IsValid() && (*MenuBlock)->GetAction().IsValid()) { ActionList->ExecuteAction((*MenuBlock)->GetAction().ToSharedRef()); } else { // There is no action list or action associated with this block via a UI command. Execute any direct action we have (*MenuBlock)->GetDirectActions().Execute(); } delete MenuBlock; }, false)
925 Иначе
927   Операция — delete MenuBlock
```

<a id="sym-1167697"></a>

## FindTextBlockWidget

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 931 · function

```
const TSharedRef<SWidget> FindTextBlockWidget(TSharedRef<SWidget> Content)
```

AST · строки 931–950

```
933 Если (Content->GetType() == FName("STextBlock"))
935   Возвращает Content
938 Объявляет — FChildren* Children = Content->GetChildren();
939 Объявляет — int32 NumChildren = Children->Num();
941 Цикл — for (int32 Index=0; Index < NumChildren; ++Index)
943   Объявляет — const TSharedRef<SWidget> Found = FindTextBlockWidget(Children->GetChildAt(Index));
944   Если (Found != SNullWidget::NullWidget)
946     Возвращает Found
949 Возвращает SNullWidget::NullWidget
```

<a id="sym-1167698"></a>

## FSlateMacMenu::GetMenuItemTitle

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 952 · function

```
NSString * FSlateMacMenu::GetMenuItemTitle(const TSharedRef<const FMenuEntryBlock> & Block)
```

AST · строки 952–973

```
954 Объявляет — TAttribute<FText> Label;
955 Если (!Block->LabelOverride.IsBound() && Block->LabelOverride.Get().IsEmpty() && Block->GetAction().IsValid())
957   Записывает в Label значение Block->GetAction()->GetLabel()
959 Иначе
959   Если (!Block->LabelOverride.Get().IsEmpty())
961     Записывает в Label значение Block->LabelOverride
963   Иначе
963     Если (Block->EntryWidget.IsValid())
965       Объявляет — const TSharedRef<SWidget>& TextBlockWidget = FindTextBlockWidget(Block->EntryWidget.ToSharedRef());
966       Если (TextBlockWidget != SNullWidget::NullWidget)
968         Записывает в Label значение StaticCastSharedRef<STextBlock>(TextBlockWidget)->GetText()
972 Возвращает Label.Get().ToString().GetNSString()
```

<a id="sym-1167699"></a>

## FSlateMacMenu::GetMenuItemIcon

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 975 · function

```
NSImage * FSlateMacMenu::GetMenuItemIcon(const TSharedRef<const FMenuEntryBlock> & Block)
```

AST с фрагментами · строки 975–1001

```
977 Объявляет — NSImage* MenuImage = nil;
978 Объявляет — FSlateIcon Icon;
979 Если (Block->IconOverride.IsSet())
981   Записывает в Icon значение Block->IconOverride
983 Иначе
983   Если (Block->GetAction().IsValid() && Block->GetAction()->GetIcon().IsSet())
985     Записывает в Icon значение Block->GetAction()->GetIcon()
987 Если (Icon.IsSet())
989   Если (Icon.GetIcon())
991     Объявляет — FSlateBrush const* IconBrush = Icon.GetIcon();
992     Объявляет — FName ResourceName = IconBrush->GetResourceName();
993     Обновляет MenuImage операцией = [[[NSImage alloc] initWithContentsOfFile:ResourceName.ToString().GetNSString()] с autorelease
994     Если (MenuImage)
996       Фрагмент с неоднозначным синтаксисом — [MenuImage setSize:NSMakeSize(
996       Операция — 16.0f, 16.0f
1000 Возвращает MenuImage
```

<a id="sym-1167700"></a>

## FSlateMacMenu::IsMenuItemEnabled

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 1003 · function

```
bool FSlateMacMenu::IsMenuItemEnabled(const TSharedRef<const class FMenuEntryBlock> & Block)
```

AST · строки 1003–1026

```
1005 Объявляет — TSharedPtr<const FUICommandList> ActionList = Block->GetActionList();
1006 Объявляет — TSharedPtr<const FUICommandInfo> Action = Block->GetAction();
1007 Объявляет — const FUIAction& DirectActions = Block->GetDirectActions();
1009 Объявляет — bool bEnabled = true;
1010 Если (ActionList.IsValid() && Action.IsValid())
1012   Записывает в bEnabled значение ActionList->CanExecuteAction(Action.ToSharedRef())
1014 Иначе
1017   Записывает в bEnabled значение DirectActions.CanExecute()
1020 Если (FPlatformApplicationMisc::bMacApplicationModalMode)
1022   Записывает в bEnabled значение false
1025 Возвращает bEnabled
```

<a id="sym-1167701"></a>

## FSlateMacMenu::GetMenuItemState

Source/Runtime/Apple/MacMenu/Private/MacMenu.cpp, строка 1028 · function

```
int32 FSlateMacMenu::GetMenuItemState(const TSharedRef<const class FMenuEntryBlock> & Block)
```

AST · строки 1028–1055

```
1030 Объявляет — TSharedPtr<const FUICommandList> ActionList = Block->GetActionList();
1031 Объявляет — TSharedPtr<const FUICommandInfo> Action = Block->GetAction();
1032 Объявляет — const FUIAction& DirectActions = Block->GetDirectActions();
1034 Объявляет — ECheckBoxState CheckState = ECheckBoxState::Unchecked;
1035 Если (ActionList.IsValid() && Action.IsValid())
1037   Записывает в CheckState значение ActionList->GetCheckState(Action.ToSharedRef())
1039 Иначе
1042   Записывает в CheckState значение DirectActions.GetCheckState()
1045 Выбор ветви — switch(CheckState)
1047   Ветка ECheckBoxState::Checked
1048     Возвращает NSControlStateValueOn
1049   Ветка ECheckBoxState::Undetermined
1050     Возвращает NSControlStateValueMixed
1051   Ветка default
1052     Выходит из ближайшего цикла или switch — break;
1054 Возвращает NSControlStateValueOff
```

<a id="sym-1167702"></a>

## FSlateMacMenu::PostInitStartup

Source/Runtime/Apple/MacMenu/Private/MacMenu.h, строка 17 · prototype

```
void FSlateMacMenu::PostInitStartup()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167689)

<a id="sym-1167703"></a>

## FSlateMacMenu::CleanupOnShutdown

Source/Runtime/Apple/MacMenu/Private/MacMenu.h, строка 18 · prototype

```
void FSlateMacMenu::CleanupOnShutdown()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167688)

<a id="sym-1167704"></a>

## FSlateMacMenu::UpdateWithMultiBox

Source/Runtime/Apple/MacMenu/Private/MacMenu.h, строка 19 · prototype

```
void FSlateMacMenu::UpdateWithMultiBox(const TSharedPtr<FMultiBox> MultiBox)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167693)

<a id="sym-1167705"></a>

## FSlateMacMenu::UpdateMenu

Source/Runtime/Apple/MacMenu/Private/MacMenu.h, строка 20 · prototype

```
void FSlateMacMenu::UpdateMenu(FMacMenu * Menu)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167694)

<a id="sym-1167706"></a>

## FSlateMacMenu::UpdateCachedState

Source/Runtime/Apple/MacMenu/Private/MacMenu.h, строка 21 · prototype

```
void FSlateMacMenu::UpdateCachedState()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167695)

<a id="sym-1167707"></a>

## FSlateMacMenu::ExecuteMenuItemAction

Source/Runtime/Apple/MacMenu/Private/MacMenu.h, строка 22 · prototype

```
void FSlateMacMenu::ExecuteMenuItemAction(const TSharedRef<const FMenuEntryBlock> & Block)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167696)

<a id="sym-1167708"></a>

## FSlateMacMenu::UpdateApplicationMenu

Source/Runtime/Apple/MacMenu/Private/MacMenu.h, строка 23 · prototype

```
void FSlateMacMenu::UpdateApplicationMenu(bool bMacApplicationModalMode)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167691)

<a id="sym-1167709"></a>

## FSlateMacMenu::UpdateWindowMenu

Source/Runtime/Apple/MacMenu/Private/MacMenu.h, строка 24 · prototype

```
void FSlateMacMenu::UpdateWindowMenu(bool bMacApplicationModalMode)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167692)

<a id="sym-1167710"></a>

## FSlateMacMenu::LanguageChanged

Source/Runtime/Apple/MacMenu/Private/MacMenu.h, строка 25 · prototype

```
void FSlateMacMenu::LanguageChanged()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167690)

<a id="sym-1167711"></a>

## FSlateMacMenu::GetMenuItemTitle

Source/Runtime/Apple/MacMenu/Private/MacMenu.h, строка 29 · prototype

```
NSString * FSlateMacMenu::GetMenuItemTitle(const TSharedRef<const FMenuEntryBlock> & Block)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167698)

<a id="sym-1167712"></a>

## FSlateMacMenu::GetMenuItemIcon

Source/Runtime/Apple/MacMenu/Private/MacMenu.h, строка 30 · prototype

```
NSImage * FSlateMacMenu::GetMenuItemIcon(const TSharedRef<const FMenuEntryBlock> & Block)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167699)

<a id="sym-1167713"></a>

## FSlateMacMenu::IsMenuItemEnabled

Source/Runtime/Apple/MacMenu/Private/MacMenu.h, строка 31 · prototype

```
bool FSlateMacMenu::IsMenuItemEnabled(const TSharedRef<const FMenuEntryBlock> & Block)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167700)

<a id="sym-1167714"></a>

## FSlateMacMenu::GetMenuItemState

Source/Runtime/Apple/MacMenu/Private/MacMenu.h, строка 32 · prototype

```
int32 FSlateMacMenu::GetMenuItemState(const TSharedRef<const FMenuEntryBlock> & Block)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167701)

<a id="sym-1167715"></a>

## CreateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 31 · function

```
IRDescriptorTableEntry CreateDescriptor(MTL::SamplerState * SamplerState)
```

AST · строки 31–36

```
33 Объявляет — IRDescriptorTableEntry DescriptorData{};
34 Вызывает IRDescriptorTableSetSampler(&DescriptorData, SamplerState, 0.0f)
35 Возвращает DescriptorData
```

<a id="sym-1167716"></a>

## CreateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 38 · function

```
IRDescriptorTableEntry CreateDescriptor(MTL::Texture * Texture)
```

AST · строки 38–43

```
40 Объявляет — IRDescriptorTableEntry DescriptorData{};
41 Вызывает IRDescriptorTableSetTexture(&DescriptorData, Texture, 0.0f, 0u)
42 Возвращает DescriptorData
```

<a id="sym-1167717"></a>

## CreateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 45 · function

```
IRDescriptorTableEntry CreateDescriptor(FMetalBuffer * Buffer,const uint32_t ExtraOffset=0)
```

AST · строки 45–50

```
47 Объявляет — IRDescriptorTableEntry DescriptorData{};
48 Вызывает IRDescriptorTableSetBuffer(&DescriptorData, Buffer->GetGPUAddress() + ExtraOffset, Buffer->GetLength())
49 Возвращает DescriptorData
```

<a id="sym-1167718"></a>

## CreateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 52 · function

```
IRDescriptorTableEntry CreateDescriptor(const FMetalResourceViewBase::FBufferView & View)
```

AST · строки 52–57

```
54 Объявляет — IRDescriptorTableEntry DescriptorData{};
55 Вызывает IRDescriptorTableSetBuffer(&DescriptorData, View.Buffer->GetGPUAddress() + View.Offset, View.Size)
56 Возвращает DescriptorData
```

<a id="sym-1167719"></a>

## CreateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 59 · function

```
IRDescriptorTableEntry CreateDescriptor(const FMetalResourceViewBase::FTextureBufferBacked & View)
```

AST · строки 59–82

```
61 Объявляет — IRDescriptorTableEntry DescriptorData{};
63 Объявляет — IRBufferView BufferView;
64 Записывает в BufferView.buffer значение View.Buffer->GetMTLBuffer()
65 Записывает в BufferView.bufferOffset значение View.Buffer->GetOffset() + View.Offset
66 Записывает в BufferView.bufferSize значение View.Size
67 Записывает в BufferView.typedBuffer значение true
68 Записывает в BufferView.textureBufferView значение View.Texture.get()
70 Объявляет — uint32 Stride = GPixelFormats[View.Format].BlockBytes;
71 Объявляет — uint32 FirstElement = View.Offset / Stride;
72 Объявляет — uint32 NumElement = View.Size / Stride;
74 Объявляет — uint64 BufferVA = View.Buffer->GetGPUAddress() + View.Offset;
75 Объявляет — uint64_t ExtraElement = (BufferVA % 16) / Stride;
77 Записывает в BufferView.textureViewOffsetInElements значение ExtraElement
79 Вызывает IRDescriptorTableSetBufferView(&DescriptorData, &BufferView)
81 Возвращает DescriptorData
```

<a id="sym-1167720"></a>

## CreateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 85 · function

```
IRDescriptorTableEntry CreateDescriptor(FMetalAccelerationStructure * AccelerationStructure)
```

AST · строки 85–95

```
87 Объявляет — IRDescriptorTableEntry DescriptorData{};
90 Если (AccelerationStructure->GetIndirectArgumentBuffer())
92   Вызывает IRDescriptorTableSetAccelerationStructure(&DescriptorData, AccelerationStructure->GetIndirectArgumentBuffer()->GetGPUAddress())
94 Возвращает DescriptorData
```

<a id="sym-1167721"></a>

## CreateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 98 · function

```
IRDescriptorTableEntry CreateDescriptor(FMetalResourceViewBase * Resource)
```

AST · строки 98–116

```
100 Выбор ветви — switch (Resource->GetMetalType())
102   Ветка FMetalResourceViewBase::EMetalType::TextureView
103     Возвращает CreateDescriptor(Resource->GetTextureView().get())
104   Ветка FMetalResourceViewBase::EMetalType::BufferView
105     Возвращает CreateDescriptor(Resource->GetBufferView())
106   Ветка FMetalResourceViewBase::EMetalType::TextureBufferBacked
107     Возвращает CreateDescriptor(Resource->GetTextureBufferBacked())
108   Ветка препроцессора — #if METAL_RHI_RAYTRACING
109     Ветка FMetalResourceViewBase::EMetalType::AccelerationStructure
110       Возвращает CreateDescriptor(Resource->GetAccelerationStructure())
112   Ветка default
113     Вызывает checkNoEntry()
114     Возвращает IRDescriptorTableEntry{}
115 Операция — ;
```

<a id="sym-1167722"></a>

## FMetalDescriptorHeap::FMetalDescriptorHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 118 · function

```
FMetalDescriptorHeap::FMetalDescriptorHeap(FMetalDevice & MetalDevice,ERHIDescriptorTypeMask InTypeMask)
```

AST · строки 118–122

```
119 Инициализирует — : Device(MetalDevice) , TypeMask(InTypeMask)
121 Пустое тело функции.
```

<a id="sym-1167723"></a>

## FMetalDescriptorHeap::~FMetalDescriptorHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 124 · function

```
FMetalDescriptorHeap::~FMetalDescriptorHeap()
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-1167724"></a>

## FMetalDescriptorHeap::Init

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 128 · function

```
void FMetalDescriptorHeap::Init(FRHICommandListBase & RHICmdList,int32 HeapSize)
```

AST · строки 128–138

```
130 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("ResourceHeap"), HeapSize, 1) .AddUsage(EBufferUsageFlags::Dynamic | EBufferUsageFlags::KeepCPUAccessible | EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::StructuredBuffer) .DetermineInitialState();
135 Записывает в ResourceHeap значение new FMetalRHIBuffer(RHICmdList, Device, CreateDesc, nullptr)
137 Записывает в Manager значение new FRHIHeapDescriptorAllocator(TypeMask, HeapSize / sizeof(IRDescriptorTableEntry), {})
```

<a id="sym-1167725"></a>

## FMetalDescriptorHeap::AllocateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 140 · function

```
FRHIDescriptorHandle FMetalDescriptorHeap::AllocateDescriptor(ERHIDescriptorType DescriptorType)
```

AST · строки 140–153

```
142 Объявляет — FRHIDescriptorHandle Handle = Manager->Allocate(DescriptorType);
146 Объявляет — const bool bIsSamplerHeap = (TypeMask == ERHIDescriptorTypeMask::Sampler);
147 Вызывает checkf(Handle.IsValid(), TEXT("Metal bindless %s descriptor heap exhausted (capacity %u). Increase Metal.Bindless.%s."), bIsSamplerHeap ? TEXT("sampler") : TEXT("resource"), Manager->GetCapacity(), bIsSamplerHeap ? TEXT("SamplerDescriptorHeapCount") : TEXT("ResourceDescriptorHeapCount"))
152 Возвращает Handle
```

<a id="sym-1167726"></a>

## FMetalDescriptorHeap::AllocateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 155 · function

```
FRHIDescriptorHandle FMetalDescriptorHeap::AllocateDescriptor(ERHIDescriptorType DescriptorType,IRDescriptorTableEntry DescriptorData)
```

AST · строки 155–160

```
157 Объявляет — FRHIDescriptorHandle Handle = AllocateDescriptor(DescriptorType);
158 Вызывает UpdateDescriptorImmediately(Handle, DescriptorData)
159 Возвращает Handle
```

<a id="sym-1167727"></a>

## FMetalDescriptorHeap::FreeDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 162 · function

```
void FMetalDescriptorHeap::FreeDescriptor(FRHIDescriptorHandle DescriptorHandle)
```

AST · строки 162–168

```
164 Вызывает FMetalDynamicRHI::Get().DeferredDelete([this, DescriptorHandle]() { Manager->Free(DescriptorHandle); })
```

<a id="sym-1167728"></a>

## FMetalDescriptorHeap::FreeDescriptor::__anon38f347720102

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 165 · function

```
FMetalDescriptorHeap::FreeDescriptor::__anon38f347720102()
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [this, DescriptorHandle]
166 Вызывает Manager->Free(DescriptorHandle)
```

<a id="sym-1167729"></a>

## FMetalDescriptorHeap::UpdateDescriptorImmediately

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 170 · function

```
void FMetalDescriptorHeap::UpdateDescriptorImmediately(FRHIDescriptorHandle DescriptorHandle,IRDescriptorTableEntry DescriptorData)
```

AST · строки 170–176

```
172 Вызывает checkf(DescriptorHandle.IsValid(), TEXT("Attemping to update invalid descriptor handle!"))
174 Объявляет — uint32 DescriptorIndex = DescriptorHandle.GetIndex();
175 Записывает в GetDescriptorMemory()[DescriptorIndex] значение DescriptorData
```

<a id="sym-1167730"></a>

## FMetalDescriptorHeap::BindToEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 178 · function

```
void FMetalDescriptorHeap::BindToEncoder(FMetalCommandEncoder * Encoder,MTL::FunctionType FunctionType,uint32 BindIndex)
```

AST · строки 178–188

```
180 Объявляет — FRHIDescriptorAllocatorRange AllocatedRange(0, 0);
181 Если (Manager && Manager->GetAllocatedRange(AllocatedRange))
183   Объявляет — uint32 DescriptorCount = AllocatedRange.Last;
184   Объявляет — const uint64 HeapSize = DescriptorCount * sizeof(IRDescriptorTableEntry);
186   Вызывает Encoder->SetShaderBuffer(FunctionType, ResourceHeap->GetCurrentBuffer(), 0, HeapSize, BindIndex, MTL::ResourceUsageRead)
```

<a id="sym-1167731"></a>

## FMetalBindlessDescriptorManager::FMetalBindlessDescriptorManager

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 190 · function

```
FMetalBindlessDescriptorManager::FMetalBindlessDescriptorManager(FMetalDevice & MetalDevice)
```

AST · строки 190–195

```
191 Инициализирует — : Device(MetalDevice) , StandardResources(Device, ERHIDescriptorTypeMask::Standard) , SamplerResources(Device, ERHIDescriptorTypeMask::Sampler)
194 Пустое тело функции.
```

<a id="sym-1167732"></a>

## FMetalBindlessDescriptorManager::~FMetalBindlessDescriptorManager

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 197 · function

```
FMetalBindlessDescriptorManager::~FMetalBindlessDescriptorManager()
```

AST · строки 197–199

```
198 Пустое тело функции.
```

<a id="sym-1167733"></a>

## FMetalBindlessDescriptorManager::Init

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 201 · function

```
void FMetalBindlessDescriptorManager::Init()
```

AST · строки 201–213

```
203 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
205 Вызывает StandardResources.Init(RHICmdList, GBindlessResourceDescriptorHeapCount * sizeof(IRDescriptorTableEntry))
206 Вызывает SamplerResources.Init(RHICmdList, GBindlessSamplerDescriptorHeapCount * sizeof(IRDescriptorTableEntry))
209 Вызывает GRHIGlobals.DescriptorTypeGroups.Emplace(StandardResources.GetTypeMask())
210 Вызывает GRHIGlobals.DescriptorTypeGroups.Emplace(SamplerResources.GetTypeMask())
212 Записывает в bIsSupported значение true
```

<a id="sym-1167734"></a>

## FMetalBindlessDescriptorManager::AllocateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 215 · function

```
FRHIDescriptorHandle FMetalBindlessDescriptorManager::AllocateDescriptor(ERHIDescriptorType DescriptorType)
```

AST · строки 215–228

```
217 Если (StandardResources.HandlesAllocation(DescriptorType))
219   Возвращает StandardResources.AllocateDescriptor(DescriptorType)
222 Если (SamplerResources.HandlesAllocation(DescriptorType))
224   Возвращает SamplerResources.AllocateDescriptor(DescriptorType)
227 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1167735"></a>

## FMetalBindlessDescriptorManager::AllocateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 230 · function

```
FRHIDescriptorHandle FMetalBindlessDescriptorManager::AllocateDescriptor(ERHIDescriptorType DescriptorType,MTL::Texture * Texture)
```

AST · строки 230–234

```
232 Объявляет — IRDescriptorTableEntry Descriptor = CreateDescriptor(Texture);
233 Возвращает StandardResources.AllocateDescriptor(DescriptorType, Descriptor)
```

<a id="sym-1167736"></a>

## FMetalBindlessDescriptorManager::AllocateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 236 · function

```
FRHIDescriptorHandle FMetalBindlessDescriptorManager::AllocateDescriptor(ERHIDescriptorType DescriptorType,FMetalBuffer * Buffer,const uint32_t ExtraOffset)
```

AST · строки 236–240

```
238 Объявляет — IRDescriptorTableEntry Descriptor = CreateDescriptor(Buffer, ExtraOffset);
239 Возвращает StandardResources.AllocateDescriptor(DescriptorType, Descriptor)
```

<a id="sym-1167737"></a>

## FMetalBindlessDescriptorManager::AllocateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 242 · function

```
FRHIDescriptorHandle FMetalBindlessDescriptorManager::AllocateDescriptor(MTL::SamplerState * SamplerState)
```

AST · строки 242–246

```
244 Объявляет — IRDescriptorTableEntry Descriptor = CreateDescriptor(SamplerState);
245 Возвращает SamplerResources.AllocateDescriptor(ERHIDescriptorType::Sampler, Descriptor)
```

<a id="sym-1167738"></a>

## FMetalBindlessDescriptorManager::FreeDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 248 · function

```
void FMetalBindlessDescriptorManager::FreeDescriptor(FRHIDescriptorHandle DescriptorHandle)
```

AST · строки 248–266

```
250 Вызывает check(DescriptorHandle.IsValid())
252 Объявляет — const ERHIDescriptorType DescriptorType = DescriptorHandle.GetType();
254 Если (StandardResources.HandlesAllocation(DescriptorType))
256   Вызывает StandardResources.FreeDescriptor(DescriptorHandle)
258 Иначе
258   Если (SamplerResources.HandlesAllocation(DescriptorType))
260     Вызывает SamplerResources.FreeDescriptor(DescriptorHandle)
262   Иначе
264     Вызывает checkNoEntry()
```

<a id="sym-1167739"></a>

## FMetalBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 269 · function

```
void FMetalBindlessDescriptorManager::UpdateDescriptor(FRHICommandListBase & RHICmdList,FRHIDescriptorHandle DescriptorHandle,IRDescriptorTableEntry Descriptor,EMetalDescriptorUpdateType InUpdateType)
```

AST · строки 269–290

```
271 Объявляет — const EMetalDescriptorUpdateType UpdateType = !GIsRHIInitialized ? EMetalDescriptorUpdateType::Immediate : InUpdateType;
273 Вызывает RHICmdList.EnqueueLambda([this, UpdateType, Descriptor, DescriptorHandle](FRHICommandListBase& RHICmdList) { if (UpdateType == EMetalDescriptorUpdateType::Immediate) { StandardResources.UpdateDescriptorImmediately(DescriptorHandle, Descriptor); } else { FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList); Context.EnqueueDescriptorUpdate(DescriptorHandle, Descriptor); } })
286 Если (RHICmdList.IsTopOfPipe())
288   Вызывает RHICmdList.RHIThreadFence(true)
```

<a id="sym-1167740"></a>

## FMetalBindlessDescriptorManager::UpdateDescriptor::__anon38f347720202

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 274 · function

```
FMetalBindlessDescriptorManager::UpdateDescriptor::__anon38f347720202(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 274–284

```
273 Захват лямбды — [this, UpdateType, Descriptor, DescriptorHandle]
275 Если (UpdateType == EMetalDescriptorUpdateType::Immediate)
277   Вызывает StandardResources.UpdateDescriptorImmediately(DescriptorHandle, Descriptor)
279 Иначе
281   Объявляет — FMetalRHICommandContext& Context = FMetalRHICommandContext::Get(RHICmdList);
282   Вызывает Context.EnqueueDescriptorUpdate(DescriptorHandle, Descriptor)
```

<a id="sym-1167741"></a>

## FMetalBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 292 · function

```
void FMetalBindlessDescriptorManager::UpdateDescriptor(FRHICommandListBase & RHICmdList,FRHIDescriptorHandle DescriptorHandle,MTL::Texture * Texture,EMetalDescriptorUpdateType UpdateType)
```

AST · строки 292–296

```
294 Объявляет — IRDescriptorTableEntry Descriptor = CreateDescriptor(Texture);
295 Вызывает UpdateDescriptor(RHICmdList, DescriptorHandle, Descriptor, UpdateType)
```

<a id="sym-1167742"></a>

## FMetalBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 298 · function

```
void FMetalBindlessDescriptorManager::UpdateDescriptor(FRHICommandListBase & RHICmdList,FRHIDescriptorHandle DescriptorHandle,FMetalBuffer * Buffer,EMetalDescriptorUpdateType UpdateType)
```

AST · строки 298–302

```
300 Объявляет — IRDescriptorTableEntry Descriptor = CreateDescriptor(Buffer);
301 Вызывает UpdateDescriptor(RHICmdList, DescriptorHandle, Descriptor, UpdateType)
```

<a id="sym-1167743"></a>

## FMetalBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 304 · function

```
void FMetalBindlessDescriptorManager::UpdateDescriptor(FMetalRHICommandContext * Context,FRHIDescriptorHandle DescriptorHandle,FMetalResourceViewBase * Resource,EMetalDescriptorUpdateType UpdateType)
```

AST · строки 304–317

```
306 Объявляет — IRDescriptorTableEntry Descriptor = CreateDescriptor(Resource);
308 Если (Context && UpdateType != EMetalDescriptorUpdateType::Immediate)
310   Вызывает check(GIsRHIInitialized)
311   Вызывает Context->EnqueueDescriptorUpdate(DescriptorHandle, Descriptor)
313 Иначе
315   Вызывает StandardResources.UpdateDescriptorImmediately(DescriptorHandle, Descriptor)
```

<a id="sym-1167744"></a>

## FMetalBindlessDescriptorManager::FlushPendingDescriptorUpdates

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 319 · function

```
void FMetalBindlessDescriptorManager::FlushPendingDescriptorUpdates(FMetalRHICommandContext & Context,const FMetalPendingDescriptorUpdates & PendingDescriptorUpdates)
```

AST · строки 319–386

```
321 Объявляет — const uint32_t NumDescriptors = PendingDescriptorUpdates.Num();
323 Если (!NumDescriptors)
325   Завершает вызов без значения
328 Объявляет — FMetalDescriptorHeap* Heap = new FMetalDescriptorHeap(Device, ERHIDescriptorTypeMask::Standard);
330 Объявляет — TRHICommandList_RecursiveHazardous<FMetalRHICommandContext> RHICmdList(&Context);
331 Вызывает Heap->Init(RHICmdList, 256)
333 Объявляет — TShaderMapRef<FUpdateDescriptorHandleCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
334 Объявляет — FRHIComputeShader* ShaderRHI = ComputeShader.GetComputeShader();
336 Объявляет — FMetalTempAllocator* Allocator = Device.GetUniformAllocator();
339 Объявляет — FMetalBufferPtr DescriptorEntriesBuffer = Allocator->Allocate(NumDescriptors * sizeof(IRDescriptorTableEntry));
340 Вызывает FMemory::Memcpy(DescriptorEntriesBuffer->Contents(), PendingDescriptorUpdates.Descriptors.GetData(), NumDescriptors * sizeof(IRDescriptorTableEntry))
342 Объявляет — FMetalBufferPtr DescriptorIndiciesBuffer = Allocator->Allocate(NumDescriptors * sizeof(uint32));
343 Вызывает FMemory::Memcpy(DescriptorIndiciesBuffer->Contents(), PendingDescriptorUpdates.Indices.GetData(), NumDescriptors * sizeof(uint32))
346 Объявляет — FRHIDescriptorHandle DescriptorEntriesHandle = Heap->AllocateDescriptor(ERHIDescriptorType::BufferSRV, CreateDescriptor(DescriptorEntriesBuffer.Get()));
347 Объявляет — FRHIDescriptorHandle DescriptorIndicesHandle = Heap->AllocateDescriptor(ERHIDescriptorType::BufferSRV, CreateDescriptor(DescriptorIndiciesBuffer.Get()));
349 Объявляет — FMetalRHIBuffer* DestBuffer = StandardResources.GetHeap();
350 Объявляет — FRHIDescriptorHandle DestBufferHandle = Heap->AllocateDescriptor(ERHIDescriptorType::BufferUAV, CreateDescriptor(DestBuffer->GetCurrentBuffer().Get()));
353 Объявляет — uint32* UBDataPtr = reinterpret_cast<uint32*>(FMemory::Malloc(4 * sizeof(uint32)));
355 Записывает в UBDataPtr[0] значение NumDescriptors
356 Записывает в UBDataPtr[1] значение DescriptorIndicesHandle.GetIndex()
357 Записывает в UBDataPtr[2] значение DescriptorEntriesHandle.GetIndex()
358 Записывает в UBDataPtr[3] значение DestBufferHandle.GetIndex()
360 Вызывает Context.GetStateCache().SetComputeShader((FMetalComputeShader*)ShaderRHI)
362 Объявляет — FMetalRHIBuffer* Dest = StandardResources.GetHeap();
364 Вызывает Context.GetStateCache().CacheOrSkipResourceResidencyUpdate(DescriptorEntriesBuffer->GetMTLBuffer(), EMetalShaderStages::Compute, true, true)
365 Вызывает Context.GetStateCache().CacheOrSkipResourceResidencyUpdate(DescriptorIndiciesBuffer->GetMTLBuffer(), EMetalShaderStages::Compute, true, true)
366 Вызывает Context.GetStateCache().CacheOrSkipResourceResidencyUpdate(Dest->GetCurrentBuffer()->GetMTLBuffer(), EMetalShaderStages::Compute, false, true)
368 Вызывает Context.GetStateCache().SetOverriddenDescriptorHeap(Heap)
370 Объявляет — FMetalBufferPtr NullBuffer;
371 Вызывает Context.GetStateCache().IRBindPackedUniforms(EMetalShaderStages::Compute, 0, (const uint8*)UBDataPtr, 16, NullBuffer)
372 Вызывает Context.GetStateCache().GetShaderParameters(EMetalShaderStages::Compute).MarkAllDirty()
374 Вызывает Context.RHIDispatchComputeShader(1, 1, 1)
377 Вызывает Context.InsertComputeMemoryBarrier()
379 Вызывает Context.GetStateCache().SetOverriddenDescriptorHeap(nullptr)
381 Вызывает FMetalDynamicRHI::Get().DeferredDelete([DescriptorEntriesBuffer, DescriptorIndiciesBuffer, Heap, UBDataPtr]() { delete Heap; FMemory::Free(UBDataPtr); })
```

<a id="sym-1167745"></a>

## FMetalBindlessDescriptorManager::FlushPendingDescriptorUpdates::__anon38f347720302

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 382 · function

```
FMetalBindlessDescriptorManager::FlushPendingDescriptorUpdates::__anon38f347720302()
```

Лямбда AST · строки 382–385

```
381 Захват лямбды — [DescriptorEntriesBuffer, DescriptorIndiciesBuffer, Heap, UBDataPtr]
383 Операция — delete Heap
384 Вызывает FMemory::Free(UBDataPtr)
```

<a id="sym-1167746"></a>

## FMetalBindlessDescriptorManager::BindDescriptorHeapsToEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.cpp, строка 388 · function

```
void FMetalBindlessDescriptorManager::BindDescriptorHeapsToEncoder(FMetalCommandEncoder * Encoder,MTL::FunctionType FunctionType,EMetalShaderStages Frequency)
```

AST · строки 388–392

```
390 Вызывает StandardResources.BindToEncoder(Encoder, FunctionType, kIRStandardHeapBindPoint)
391 Вызывает SamplerResources.BindToEncoder(Encoder, FunctionType, kIRSamplerHeapBindPoint)
```

<a id="sym-1167747"></a>

## FMetalPendingDescriptorUpdates::Num

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 29 · function

```
int32 FMetalPendingDescriptorUpdates::Num() const
```

Возвращает результат Indices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Indices.Num()
```

<a id="sym-1167748"></a>

## FMetalPendingDescriptorUpdates::Add

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 34 · function

```
void FMetalPendingDescriptorUpdates::Add(FRHIDescriptorHandle InHandle,const IRDescriptorTableEntry & InDescriptor)
```

AST · строки 34–41

```
36 Если (ensure(InHandle.IsValid()))
38   Вызывает Indices.Emplace(InHandle.GetIndex())
39   Вызывает Descriptors.Emplace(InDescriptor)
```

<a id="sym-1167749"></a>

## FMetalPendingDescriptorUpdates::Empty

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 43 · function

```
void FMetalPendingDescriptorUpdates::Empty()
```

AST · строки 43–47

```
45 Вызывает Indices.Empty()
46 Вызывает Descriptors.Empty()
```

<a id="sym-1167750"></a>

## FMetalDescriptorHeap::FMetalDescriptorHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 52 · prototype

```
FMetalDescriptorHeap::FMetalDescriptorHeap(FMetalDevice & MetalDevice,ERHIDescriptorTypeMask InTypeMask)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167722)

<a id="sym-1167751"></a>

## FMetalDescriptorHeap::~FMetalDescriptorHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 53 · prototype

```
FMetalDescriptorHeap::~FMetalDescriptorHeap()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167723)

<a id="sym-1167752"></a>

## FMetalDescriptorHeap::Init

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 55 · prototype

```
void FMetalDescriptorHeap::Init(FRHICommandListBase & RHICmdList,int32 HeapSize)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167724)

<a id="sym-1167753"></a>

## FMetalDescriptorHeap::AllocateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 57 · prototype

```
FRHIDescriptorHandle FMetalDescriptorHeap::AllocateDescriptor(ERHIDescriptorType DescriptorType)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167725)

<a id="sym-1167754"></a>

## FMetalDescriptorHeap::AllocateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 58 · prototype

```
FRHIDescriptorHandle FMetalDescriptorHeap::AllocateDescriptor(ERHIDescriptorType DescriptorType,IRDescriptorTableEntry DescriptorData)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167726)

<a id="sym-1167755"></a>

## FMetalDescriptorHeap::FreeDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 59 · prototype

```
void FMetalDescriptorHeap::FreeDescriptor(FRHIDescriptorHandle DescriptorHandle)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167727)

<a id="sym-1167756"></a>

## FMetalDescriptorHeap::UpdateDescriptorImmediately

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 61 · prototype

```
void FMetalDescriptorHeap::UpdateDescriptorImmediately(FRHIDescriptorHandle DescriptorHandle,IRDescriptorTableEntry DescriptorData)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167729)

<a id="sym-1167757"></a>

## FMetalDescriptorHeap::BindToEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 62 · prototype

```
void FMetalDescriptorHeap::BindToEncoder(FMetalCommandEncoder * Encoder,MTL::FunctionType FunctionType,uint32 BindIndex)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167730)

<a id="sym-1167758"></a>

## FMetalDescriptorHeap::GetTypeMask

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 64 · function

```
ERHIDescriptorTypeMask FMetalDescriptorHeap::GetTypeMask() const
```

AST · строки 64–67

```
66 Возвращает TypeMask
```

<a id="sym-1167759"></a>

## FMetalDescriptorHeap::HandlesAllocation

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 69 · function

```
bool FMetalDescriptorHeap::HandlesAllocation(ERHIDescriptorType InType) const
```

AST · строки 69–72

```
71 Возвращает EnumHasAnyFlags(GetTypeMask(), RHIDescriptorTypeMaskFromType(InType))
```

<a id="sym-1167760"></a>

## FMetalDescriptorHeap::GetHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 74 · function

```
FMetalRHIBuffer * FMetalDescriptorHeap::GetHeap() const
```

Возвращает результат ResourceHeap.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает ResourceHeap.GetReference()
```

<a id="sym-1167761"></a>

## FMetalDescriptorHeap::GetDescriptorMemory

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 80 · function

```
IRDescriptorTableEntry * FMetalDescriptorHeap::GetDescriptorMemory()
```

AST · строки 80–84

```
82 Вызывает checkSlow(ResourceHeap != nullptr)
83 Возвращает reinterpret_cast<IRDescriptorTableEntry*>(ResourceHeap->GetCurrentBuffer()->Contents())
```

<a id="sym-1167762"></a>

## FMetalBindlessDescriptorManager::FMetalBindlessDescriptorManager

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 97 · prototype

```
FMetalBindlessDescriptorManager::FMetalBindlessDescriptorManager(FMetalDevice & MetalDevice)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167731)

<a id="sym-1167763"></a>

## FMetalBindlessDescriptorManager::~FMetalBindlessDescriptorManager

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 98 · prototype

```
FMetalBindlessDescriptorManager::~FMetalBindlessDescriptorManager()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167732)

<a id="sym-1167764"></a>

## FMetalBindlessDescriptorManager::Init

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 100 · prototype

```
void FMetalBindlessDescriptorManager::Init()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167733)

<a id="sym-1167765"></a>

## FMetalBindlessDescriptorManager::AllocateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 102 · prototype

```
FRHIDescriptorHandle FMetalBindlessDescriptorManager::AllocateDescriptor(ERHIDescriptorType DescriptorType)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167734)

<a id="sym-1167766"></a>

## FMetalBindlessDescriptorManager::AllocateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 103 · prototype

```
FRHIDescriptorHandle FMetalBindlessDescriptorManager::AllocateDescriptor(ERHIDescriptorType DescriptorType,MTL::Texture * Texture)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167735)

<a id="sym-1167767"></a>

## FMetalBindlessDescriptorManager::AllocateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 104 · prototype

```
FRHIDescriptorHandle FMetalBindlessDescriptorManager::AllocateDescriptor(ERHIDescriptorType DescriptorType,FMetalBuffer * Buffer,const uint32_t ExtraOffset=0)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167736)

<a id="sym-1167768"></a>

## FMetalBindlessDescriptorManager::AllocateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 105 · prototype

```
FRHIDescriptorHandle FMetalBindlessDescriptorManager::AllocateDescriptor(MTL::SamplerState * SamplerState)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167737)

<a id="sym-1167769"></a>

## FMetalBindlessDescriptorManager::FreeDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 107 · prototype

```
void FMetalBindlessDescriptorManager::FreeDescriptor(FRHIDescriptorHandle DescriptorHandle)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167738)

<a id="sym-1167770"></a>

## FMetalBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 109 · prototype

```
void FMetalBindlessDescriptorManager::UpdateDescriptor(FRHICommandListBase & RHICmdList,FRHIDescriptorHandle DescriptorHandle,IRDescriptorTableEntry Descriptor,EMetalDescriptorUpdateType UpdateType)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167739)

<a id="sym-1167771"></a>

## FMetalBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 110 · prototype

```
void FMetalBindlessDescriptorManager::UpdateDescriptor(FRHICommandListBase & RHICmdList,FRHIDescriptorHandle DescriptorHandle,MTL::Texture * Texture,EMetalDescriptorUpdateType UpdateType)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167741)

<a id="sym-1167772"></a>

## FMetalBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 111 · prototype

```
void FMetalBindlessDescriptorManager::UpdateDescriptor(FRHICommandListBase & RHICmdList,FRHIDescriptorHandle DescriptorHandle,FMetalBuffer * Buffer,EMetalDescriptorUpdateType UpdateType)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167742)

<a id="sym-1167773"></a>

## FMetalBindlessDescriptorManager::UpdateDescriptor

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 112 · prototype

```
void FMetalBindlessDescriptorManager::UpdateDescriptor(FMetalRHICommandContext * Context,FRHIDescriptorHandle DescriptorHandle,FMetalResourceViewBase * Resource,EMetalDescriptorUpdateType UpdateType)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167743)

<a id="sym-1167774"></a>

## FMetalBindlessDescriptorManager::FlushPendingDescriptorUpdates

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 114 · prototype

```
void FMetalBindlessDescriptorManager::FlushPendingDescriptorUpdates(FMetalRHICommandContext & Context,const FMetalPendingDescriptorUpdates & PendingDescriptorUpdates)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167744)

<a id="sym-1167775"></a>

## FMetalBindlessDescriptorManager::BindDescriptorHeapsToEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 115 · prototype

```
void FMetalBindlessDescriptorManager::BindDescriptorHeapsToEncoder(FMetalCommandEncoder * Encoder,MTL::FunctionType FunctionType,EMetalShaderStages Frequency)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167746)

<a id="sym-1167776"></a>

## FMetalBindlessDescriptorManager::GetStandardResourceHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 117 · function

```
FMetalRHIBuffer * FMetalBindlessDescriptorManager::GetStandardResourceHeap()
```

AST · строки 117–121

```
119 Вызывает check(StandardResources.GetHeap())
120 Возвращает StandardResources.GetHeap()
```

<a id="sym-1167777"></a>

## FMetalBindlessDescriptorManager::GetSamplerResourceHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 123 · function

```
FMetalRHIBuffer * FMetalBindlessDescriptorManager::GetSamplerResourceHeap()
```

AST · строки 123–127

```
125 Вызывает check(SamplerResources.GetHeap())
126 Возвращает SamplerResources.GetHeap()
```

<a id="sym-1167778"></a>

## FMetalBindlessDescriptorManager::IsSupported

Source/Runtime/Apple/MetalRHI/Private/MetalBindlessDescriptors.h, строка 129 · function

```
bool FMetalBindlessDescriptorManager::IsSupported() const
```

AST · строки 129–132

```
131 Возвращает bIsSupported
```

<a id="sym-1167779"></a>

## FMetalBuffer::~FMetalBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 51 · function

```
FMetalBuffer::~FMetalBuffer()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Release()
```

<a id="sym-1167780"></a>

## FMetalBuffer::FMetalBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 56 · function

```
FMetalBuffer::FMetalBuffer(MTL::Buffer * Handle,FreePolicy InFreePolicy)
```

AST · строки 56–67

```
57 Инициализирует — : Buffer(Handle) , Allocator(nullptr) , SubRange(0, Handle->length()) , OnFreePolicy(InFreePolicy)
62 Если (OnFreePolicy == FreePolicy::Owner)
64   Вызывает INC_MEMORY_STAT_BY(STAT_MetalDeviceBufferMemory, GetLength())
65   Вызывает MetalLLM::LogAllocBufferNative(Buffer)
```

<a id="sym-1167781"></a>

## FMetalBuffer::FMetalBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 69 · function

```
FMetalBuffer::FMetalBuffer(MTL::Buffer * Handle,NS::Range Range,IMetalBufferAllocator * InAllocator)
```

AST · строки 69–75

```
70 Инициализирует — : Buffer(Handle) , Allocator(InAllocator) , SubRange(Range) , OnFreePolicy(FreePolicy::BufferAllocator)
74 Пустое тело функции.
```

<a id="sym-1167782"></a>

## FMetalBuffer::Release

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 77 · function

```
void FMetalBuffer::Release()
```

AST · строки 77–98

```
79 Вызывает check(!GIsRHIInitialized || (OnFreePolicy != FreePolicy::Owner || bMarkedDeleted))
81 Если (OnFreePolicy == FreePolicy::BufferAllocator)
83   Вызывает check(Allocator)
84   Вызывает Allocator->ReleaseBuffer(this)
85   Записывает в Allocator значение nullptr
87 Иначе
87   Если (OnFreePolicy == FreePolicy::Owner)
89     Вызывает MetalLLM::LogFreeBufferNative(Buffer)
91     Вызывает DEC_MEMORY_STAT_BY(STAT_MetalDeviceBufferMemory, GetLength())
92     Если (GMetalResourcePurgeOnDelete)
94       Вызывает Buffer->setPurgeableState(MTL::PurgeableStateEmpty)
96     Вызывает Buffer->release()
```

<a id="sym-1167783"></a>

## FMetalSubBufferHeap::FMetalSubBufferHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 100 · function

```
FMetalSubBufferHeap::FMetalSubBufferHeap(FMetalDevice & MetalDevice,NS::UInteger Size,NS::UInteger Alignment,MTL::ResourceOptions Options,FCriticalSection & InPoolMutex)
```

AST · строки 100–143

```
101 Инициализирует — : Device(MetalDevice) , PoolMutex(InPoolMutex) , OutstandingAllocs(0) , MinAlign(Alignment) , UsedSize(0)
107 Записывает в Options значение (MTL::ResourceOptions)FMetalCommandQueue::GetCompatibleResourceOptions(Options)
108 Объявляет — static bool bSupportsHeaps = Device.SupportsFeature(EMetalFeaturesHeaps);
109 Объявляет — NS::UInteger FullSize = Align(Size, Alignment);
111 Объявляет — MTL::StorageMode Storage = (MTL::StorageMode)((Options & MTL::ResourceStorageModeMask) >> MTL::ResourceStorageModeShift);
112 Ветка препроцессора — #if PLATFORM_MAC
113   Вызывает check(Storage != MTL::StorageModeManaged /* Managed memory cannot be safely suballocated! When you overwrite existing data the GPU buffer is immediately disposed of! */)
116 Если (bSupportsHeaps && Storage == MTL::StorageModePrivate)
118   Объявляет — MTL::HeapDescriptor* Desc = MTL::HeapDescriptor::alloc()->init();
119   Вызывает check(Desc)
121   Вызывает Desc->setSize(FullSize)
122   Вызывает Desc->setStorageMode(Storage)
123   Записывает в ParentHeap значение NS::TransferPtr(Device.GetDevice()->newHeap(Desc))
124   Вызывает Desc->release()
125   Вызывает check(ParentHeap)
126   Ветка препроцессора — #if STATS || ENABLE_LOW_LEVEL_MEM_TRACKER
127     Вызывает MetalLLM::LogAllocHeap(ParentHeap.get())
130 Иначе
132   Записывает в ParentBuffer значение Device.GetDevice()->newBuffer(FullSize, Options)
133   Вызывает check(ParentBuffer)
134   Вызывает check(ParentBuffer->length() >= FullSize)
135   Ветка препроцессора — #if STATS || ENABLE_LOW_LEVEL_MEM_TRACKER
136     Вызывает MetalLLM::LogAllocBufferNative(ParentBuffer)
138   Вызывает FreeRanges.Add(NS::Range(0, FullSize))
140 Вызывает INC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, FullSize)
141 Вызывает INC_MEMORY_STAT_BY(STAT_MetalHeapBufferUnusedMemory, FullSize)
```

<a id="sym-1167784"></a>

## FMetalSubBufferHeap::~FMetalSubBufferHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 145 · function

```
FMetalSubBufferHeap::~FMetalSubBufferHeap()
```

AST · строки 145–169

```
147 Если (ParentHeap)
149   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, ParentHeap->size())
150   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalHeapBufferUnusedMemory, ParentHeap->size())
152 Иначе
154   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, ParentBuffer->length())
155   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalHeapBufferUnusedMemory, ParentBuffer->length())
158 Если (ParentBuffer)
160   Вызывает MetalLLM::LogFreeBufferNative(ParentBuffer)
162   Если (GMetalResourcePurgeOnDelete)
164     Вызывает ParentBuffer->setPurgeableState(MTL::PurgeableStateEmpty)
166   Вызывает ParentBuffer->release()
167   Записывает в ParentBuffer значение nullptr
```

<a id="sym-1167785"></a>

## FMetalSubBufferHeap::SetOwner

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 171 · function

```
void FMetalSubBufferHeap::SetOwner(NS::Range const & Range,FMetalRHIBuffer * Owner,bool bIsSwap)
```

AST · строки 171–185

```
173 Вызывает check(Owner == nullptr)
174 Объявляет — FScopeLock Lock(&PoolMutex);
175 Цикл — for (uint32 i = 0; i < AllocRanges.Num(); i++)
177   Если (AllocRanges[i].Range.location == Range.location)
179     Вызывает check(AllocRanges[i].Range.length == Range.length)
180     Вызывает check(AllocRanges[i].Owner == nullptr || Owner == nullptr || bIsSwap)
181     Записывает в AllocRanges[i].Owner значение Owner
182     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1167786"></a>

## FMetalSubBufferHeap::FreeRange

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 187 · function

```
void FMetalSubBufferHeap::FreeRange(NS::Range const & Range)
```

AST · строки 187–272

```
190 Объявляет — FScopeLock Lock(&PoolMutex);
191 Цикл — for (uint32 i = 0; i < AllocRanges.Num(); i++)
193   Если (AllocRanges[i].Range.location == Range.location)
195     Вызывает check(AllocRanges[i].Range.length == Range.length)
196     Вызывает AllocRanges.RemoveAt(i)
197     Выходит из ближайшего цикла или switch — break;
201 Если (ParentHeap)
203   Вызывает INC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, Range.length)
204   Вызывает INC_MEMORY_STAT_BY(STAT_MetalHeapBufferUnusedMemory, Range.length)
205   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalHeapBufferMemory, Range.length)
207 Иначе
209   Ветка препроцессора — #if METAL_DEBUG_OPTIONS
210     Если (GIsRHIInitialized)
212       Вызывает assert(Range.location < ParentBuffer->length())
213       Вызывает assert(Range.length && (Range.location + Range.Length) <= ParentBuffer->length())
215       Вызывает Device.ValidateIsInactiveBuffer(ParentBuffer, Range)
219   Объявляет — FScopeLock Lock(&PoolMutex);
221   Объявляет — NS::Range CompactRange = Range;
222   Цикл — for (uint32 i = 0; i < FreeRanges.Num(); )
224     Если (FreeRanges[i].location == (CompactRange.location + CompactRange.length))
226       Объявляет — NS::Range PrevRange = FreeRanges[i];
227       Вызывает FreeRanges.RemoveAt(i)
229       Обновляет CompactRange.length операцией += с PrevRange.length
231     Иначе
231       Если (CompactRange.location == (FreeRanges[i].location + FreeRanges[i].length))
233         Объявляет — NS::Range PrevRange = FreeRanges[i];
234         Вызывает FreeRanges.RemoveAt(i)
236         Записывает в CompactRange.location значение PrevRange.location
237         Обновляет CompactRange.length операцией += с PrevRange.length
239       Иначе
241         Операция — i++
245   Объявляет — uint32 i = 0;
246   Цикл — for (; i < FreeRanges.Num(); i++)
248     Если (FreeRanges[i].length >= CompactRange.length)
250       Выходит из ближайшего цикла или switch — break;
253   Вызывает FreeRanges.Insert(CompactRange, i)
255   Обновляет UsedSize операцией -= с Range.length
257   Вызывает INC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, Range.length)
258   Вызывает INC_MEMORY_STAT_BY(STAT_MetalHeapBufferUnusedMemory, Range.length)
259   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalHeapBufferMemory, Range.length)
261   Ветка препроцессора — #if METAL_DEBUG_OPTIONS
262     Объявляет — uint64 LostSize = GetSize() - UsedSize;
263     Перебор — for (NS::Range const& FreeRange : FreeRanges)
265       Обновляет LostSize операцией -= с FreeRange.length
267     Вызывает check(LostSize == 0)
271 Вызывает FPlatformAtomics::InterlockedDecrement(&OutstandingAllocs)
```

<a id="sym-1167787"></a>

## FMetalSubBufferHeap::ReleaseBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 274 · function

```
void FMetalSubBufferHeap::ReleaseBuffer(FMetalBuffer * Buffer)
```

AST · строки 274–285

```
276 Если (ParentHeap)
278   Если (GMetalResourcePurgeOnDelete)
280     Вызывает Buffer->GetMTLBuffer()->setPurgeableState(MTL::PurgeableStateEmpty)
282   Вызывает Buffer->GetMTLBuffer()->release()
284 Вызывает FreeRange(Buffer->GetRange())
```

<a id="sym-1167788"></a>

## FMetalSubBufferHeap::GetLabel

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 287 · function

```
NS::String * FMetalSubBufferHeap::GetLabel() const
```

AST · строки 287–297

```
289 Если (ParentHeap)
291   Возвращает ParentHeap->label()
293 Иначе
295   Возвращает ParentBuffer->label()
```

<a id="sym-1167789"></a>

## FMetalSubBufferHeap::GetDevice

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 299 · function

```
MTL::Device * FMetalSubBufferHeap::GetDevice() const
```

AST · строки 299–309

```
301 Если (ParentHeap)
303   Возвращает ParentHeap->device()
305 Иначе
307   Возвращает ParentBuffer->device()
```

<a id="sym-1167790"></a>

## FMetalSubBufferHeap::GetStorageMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 311 · function

```
MTL::StorageMode FMetalSubBufferHeap::GetStorageMode() const
```

AST · строки 311–321

```
313 Если (ParentHeap)
315   Возвращает ParentHeap->storageMode()
317 Иначе
319   Возвращает ParentBuffer->storageMode()
```

<a id="sym-1167791"></a>

## FMetalSubBufferHeap::GetCpuCacheMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 323 · function

```
MTL::CPUCacheMode FMetalSubBufferHeap::GetCpuCacheMode() const
```

AST · строки 323–333

```
325 Если (ParentHeap)
327   Возвращает ParentHeap->cpuCacheMode()
329 Иначе
331   Возвращает ParentBuffer->cpuCacheMode()
```

<a id="sym-1167792"></a>

## FMetalSubBufferHeap::GetSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 335 · function

```
NS::UInteger FMetalSubBufferHeap::GetSize() const
```

AST · строки 335–345

```
337 Если (ParentHeap)
339   Возвращает ParentHeap->size()
341 Иначе
343   Возвращает ParentBuffer->length()
```

<a id="sym-1167793"></a>

## FMetalSubBufferHeap::GetUsedSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 347 · function

```
NS::UInteger FMetalSubBufferHeap::GetUsedSize() const
```

AST · строки 347–357

```
349 Если (ParentHeap)
351   Возвращает ParentHeap->usedSize()
353 Иначе
355   Возвращает UsedSize
```

<a id="sym-1167794"></a>

## FMetalSubBufferHeap::NumCurrentAllocations

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 359 · function

```
int64 FMetalSubBufferHeap::NumCurrentAllocations() const
```

AST · строки 359–362

```
361 Возвращает OutstandingAllocs
```

<a id="sym-1167795"></a>

## FMetalSubBufferHeap::SetLabel

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 364 · function

```
void FMetalSubBufferHeap::SetLabel(const NS::String * label)
```

AST · строки 364–374

```
366 Если (ParentHeap)
368   Вызывает ParentHeap->setLabel(label)
370 Иначе
372   Вызывает ParentBuffer->setLabel(label)
```

<a id="sym-1167796"></a>

## FMetalSubBufferHeap::MaxAvailableSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 376 · function

```
NS::UInteger FMetalSubBufferHeap::MaxAvailableSize() const
```

AST · строки 376–393

```
378 Если (ParentHeap)
380   Возвращает ParentHeap->maxAvailableSize(MinAlign)
382 Иначе
384   Если (UsedSize < GetSize())
386     Возвращает FreeRanges.Last().length
388   Иначе
390     Возвращает 0
```

<a id="sym-1167797"></a>

## FMetalSubBufferHeap::CanAllocateSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 395 · function

```
bool FMetalSubBufferHeap::CanAllocateSize(NS::UInteger Size) const
```

AST · строки 395–410

```
397 Если (ParentHeap)
399   Объявляет — NS::UInteger Storage = (NS::UInteger(GetStorageMode()) << MTL::ResourceStorageModeShift);
400   Объявляет — NS::UInteger Cache = (NS::UInteger(GetCpuCacheMode()) << MTL::ResourceCpuCacheModeShift);
401   Объявляет — MTL::ResourceOptions Opt = MTL::ResourceOptions(Storage | Cache);
403   Объявляет — NS::UInteger Align = ParentHeap->device()->heapBufferSizeAndAlign(Size, Opt).align;
404   Возвращает Size <= ParentHeap->maxAvailableSize(Align)
406 Иначе
408   Возвращает Size <= MaxAvailableSize()
```

<a id="sym-1167798"></a>

## FMetalSubBufferHeap::NewBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 412 · function

```
FMetalBufferPtr FMetalSubBufferHeap::NewBuffer(NS::UInteger length)
```

AST · строки 412–480

```
414 Объявляет — NS::UInteger Size = Align(length, MinAlign);
415 Объявляет — FMetalBufferPtr Result = nullptr;
417 Если (ParentHeap)
419   Объявляет — NS::UInteger Storage = (NS::UInteger(GetStorageMode()) << MTL::ResourceStorageModeShift);
420   Объявляет — NS::UInteger Cache = (NS::UInteger(GetCpuCacheMode()) << MTL::ResourceCpuCacheModeShift);
421   Объявляет — MTL::ResourceOptions Opt = MTL::ResourceOptions(Storage | Cache);
423   Записывает в Result значение FMetalBufferPtr(new FMetalBuffer(ParentHeap->newBuffer(Size, Opt), NS::Range(0, Size), this))
424   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, Result->GetLength())
425   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalHeapBufferUnusedMemory, Result->GetLength())
426   Вызывает INC_MEMORY_STAT_BY(STAT_MetalHeapBufferMemory, Result->GetLength())
428 Иначе
430   Вызывает check(ParentBuffer)
432   Объявляет — FScopeLock Lock(&PoolMutex);
433   Если (MaxAvailableSize() >= Size)
435     Цикл — for (uint32 i = 0; i < FreeRanges.Num(); i++)
437       Если (FreeRanges[i].length >= Size)
439         Объявляет — NS::Range Range = FreeRanges[i];
440         Вызывает FreeRanges.RemoveAt(i)
442         Обновляет UsedSize операцией += с Range.length
444         Вызывает DEC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, Range.length)
445         Вызывает DEC_MEMORY_STAT_BY(STAT_MetalHeapBufferUnusedMemory, Range.length)
446         Вызывает INC_MEMORY_STAT_BY(STAT_MetalHeapBufferMemory, Range.length)
448         Если (Range.length > Size)
450           Объявляет — NS::Range Split = NS::Range(Range.location + Size, Range.length - Size);
451           Вызывает FPlatformAtomics::InterlockedIncrement(&OutstandingAllocs)
452           Вызывает FreeRange(Split)
454           Записывает в Range.length значение Size
457         Ветка препроцессора — #if METAL_DEBUG_OPTIONS
458           Объявляет — uint64 LostSize = GetSize() - UsedSize;
459           Перебор — for (NS::Range const& FreeRange : FreeRanges)
461             Обновляет LostSize операцией -= с FreeRange.length
463           Вызывает check(LostSize == 0)
465         Записывает в Result значение FMetalBufferPtr(new FMetalBuffer(ParentBuffer, Range, this))
466         Объявляет — Allocation Alloc;
467         Записывает в Alloc.Range значение Range
468         Записывает в Alloc.Resource значение Result->GetMTLBuffer()
469         Записывает в Alloc.Owner значение nullptr
470         Вызывает AllocRanges.Add(Alloc)
472         Выходит из ближайшего цикла или switch — break;
477 Вызывает FPlatformAtomics::InterlockedIncrement(&OutstandingAllocs)
478 Вызывает check(Result)
479 Возвращает Result
```

<a id="sym-1167799"></a>

## FMetalSubBufferHeap::SetPurgeableState

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 482 · function

```
MTL::PurgeableState FMetalSubBufferHeap::SetPurgeableState(MTL::PurgeableState state)
```

AST · строки 482–492

```
484 Если (ParentHeap)
486   Возвращает ParentHeap->setPurgeableState(state)
488 Иначе
490   Возвращает ParentBuffer->setPurgeableState(state)
```

<a id="sym-1167800"></a>

## FMetalSubBufferLinear::FMetalSubBufferLinear

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 496 · function

```
FMetalSubBufferLinear::FMetalSubBufferLinear(FMetalDevice & MetalDevice,NS::UInteger Size,NS::UInteger Alignment,MTL::ResourceOptions Options,FCriticalSection & InPoolMutex)
```

AST · строки 496–520

```
497 Инициализирует — : Device(MetalDevice) , PoolMutex(InPoolMutex) , MinAlign(Alignment) , WriteHead(0) , UsedSize(0) , FreedSize(0)
504 Записывает в Options значение (MTL::ResourceOptions)FMetalCommandQueue::GetCompatibleResourceOptions(Options)
505 Объявляет — NS::UInteger FullSize = Align(Size, Alignment);
507 Объявляет — MTL::StorageMode Storage = (MTL::StorageMode)((Options & MTL::ResourceStorageModeMask) >> MTL::ResourceStorageModeShift);
509 Записывает в ParentBuffer значение Device.GetDevice()->newBuffer(FullSize, Options)
511 Вызывает check(ParentBuffer)
512 Вызывает check(ParentBuffer->length() >= FullSize)
514 Ветка препроцессора — #if STATS || ENABLE_LOW_LEVEL_MEM_TRACKER
515   Вызывает MetalLLM::LogAllocBufferNative(ParentBuffer)
518 Вызывает INC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, FullSize)
519 Вызывает INC_MEMORY_STAT_BY(STAT_MetalLinearBufferUnusedMemory, FullSize)
```

<a id="sym-1167801"></a>

## FMetalSubBufferLinear::~FMetalSubBufferLinear

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 522 · function

```
FMetalSubBufferLinear::~FMetalSubBufferLinear()
```

AST · строки 522–538

```
524 Вызывает DEC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, ParentBuffer->length())
525 Вызывает DEC_MEMORY_STAT_BY(STAT_MetalLinearBufferUnusedMemory, ParentBuffer->length())
527 Если (ParentBuffer)
529   Вызывает MetalLLM::LogFreeBufferNative(ParentBuffer)
531   Если (GMetalResourcePurgeOnDelete)
533     Вызывает ParentBuffer->setPurgeableState(MTL::PurgeableStateEmpty)
535   Вызывает ParentBuffer->release()
536   Записывает в ParentBuffer значение nullptr
```

<a id="sym-1167802"></a>

## FMetalSubBufferLinear::FreeRange

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 540 · function

```
void FMetalSubBufferLinear::FreeRange(NS::Range const & Range)
```

AST · строки 540–565

```
542 Ветка препроцессора — #if METAL_DEBUG_OPTIONS
543   Если (GIsRHIInitialized)
545     Вызывает assert(Range.location < ParentBuffer->length())
546     Вызывает assert(Range.length && (Range.location + Range.length) <= ParentBuffer->length())
548     Вызывает Device.ValidateIsInactiveBuffer(ParentBuffer, Range)
552 Объявляет — FScopeLock Lock(&PoolMutex);
554 Обновляет FreedSize операцией += с Range.length
555 Вызывает INC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, Range.length)
556 Вызывает INC_MEMORY_STAT_BY(STAT_MetalLinearBufferUnusedMemory, Range.length)
557 Вызывает DEC_MEMORY_STAT_BY(STAT_MetalLinearBufferMemory, Range.length)
558 Если (FreedSize == UsedSize)
560   Записывает в UsedSize значение 0
561   Записывает в FreedSize значение 0
562   Записывает в WriteHead значение 0
```

<a id="sym-1167803"></a>

## FMetalSubBufferLinear::ReleaseBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 567 · function

```
void FMetalSubBufferLinear::ReleaseBuffer(FMetalBuffer * Buffer)
```

AST · строки 567–570

```
569 Вызывает FreeRange(Buffer->GetRange())
```

<a id="sym-1167804"></a>

## FMetalSubBufferLinear::GetLabel

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 572 · function

```
NS::String * FMetalSubBufferLinear::GetLabel() const
```

Возвращает результат ParentBuffer->label без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает ParentBuffer->label()
```

<a id="sym-1167805"></a>

## FMetalSubBufferLinear::GetDevice

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 577 · function

```
MTL::Device * FMetalSubBufferLinear::GetDevice() const
```

Возвращает результат ParentBuffer->device без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–580

```
579 Возвращает ParentBuffer->device()
```

<a id="sym-1167806"></a>

## FMetalSubBufferLinear::GetStorageMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 582 · function

```
MTL::StorageMode FMetalSubBufferLinear::GetStorageMode() const
```

Возвращает результат ParentBuffer->storageMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает ParentBuffer->storageMode()
```

<a id="sym-1167807"></a>

## FMetalSubBufferLinear::GetCpuCacheMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 587 · function

```
MTL::CPUCacheMode FMetalSubBufferLinear::GetCpuCacheMode() const
```

Возвращает результат ParentBuffer->cpuCacheMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–590

```
589 Возвращает ParentBuffer->cpuCacheMode()
```

<a id="sym-1167808"></a>

## FMetalSubBufferLinear::GetSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 592 · function

```
NS::UInteger FMetalSubBufferLinear::GetSize() const
```

Возвращает результат ParentBuffer->length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–595

```
594 Возвращает ParentBuffer->length()
```

<a id="sym-1167809"></a>

## FMetalSubBufferLinear::GetUsedSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 597 · function

```
NS::UInteger FMetalSubBufferLinear::GetUsedSize() const
```

AST · строки 597–600

```
599 Возвращает UsedSize
```

<a id="sym-1167810"></a>

## FMetalSubBufferLinear::SetLabel

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 602 · function

```
void FMetalSubBufferLinear::SetLabel(const NS::String * label)
```

Передаёт управление ParentBuffer->setLabel с аргументами label. Сам вызов записан как отдельная инструкция.

AST · строки 602–605

```
604 Вызывает ParentBuffer->setLabel(label)
```

<a id="sym-1167811"></a>

## FMetalSubBufferLinear::CanAllocateSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 607 · function

```
bool FMetalSubBufferLinear::CanAllocateSize(NS::UInteger Size) const
```

AST · строки 607–619

```
609 Если (WriteHead < GetSize())
611   Объявляет — NS::UInteger Alignment = FMath::Max(NS::UInteger(MinAlign), NS::UInteger(Size & ~(Size - 1llu)));
612   Объявляет — NS::UInteger NewWriteHead = Align(WriteHead, Alignment);
613   Возвращает (GetSize() - NewWriteHead) > Size
615 Иначе
617   Возвращает 0
```

<a id="sym-1167812"></a>

## FMetalSubBufferLinear::NewBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 621 · function

```
FMetalBufferPtr FMetalSubBufferLinear::NewBuffer(NS::UInteger length)
```

AST · строки 621–645

```
623 Объявляет — FScopeLock Lock(&PoolMutex);
624 Объявляет — NS::UInteger Alignment = FMath::Max(NS::UInteger(MinAlign), NS::UInteger(length & ~(length - 1llu)));
625 Объявляет — NS::UInteger Size = Align(length, Alignment);
626 Объявляет — NS::UInteger NewWriteHead = Align(WriteHead, Alignment);
628 Объявляет — FMetalBufferPtr Result = nullptr;
629 Если ((GetSize() - NewWriteHead) > Size)
631   Объявляет — NS::Range Range(NewWriteHead, Size);
632   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, Range.length)
633   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalLinearBufferUnusedMemory, Range.length)
634   Вызывает INC_MEMORY_STAT_BY(STAT_MetalLinearBufferMemory, Range.length)
636   Вызывает assert(Range.Location < ParentBuffer->getLength())
637   Вызывает assert(Range.Length && (Range.Location + Range.length) <= ParentBuffer->getLength())
639   Записывает в Result значение FMetalBufferPtr(new FMetalBuffer(ParentBuffer, Range, this))
640   Обновляет UsedSize операцией += с Size
641   Записывает в WriteHead значение NewWriteHead + Size
644 Возвращает Result
```

<a id="sym-1167813"></a>

## FMetalSubBufferLinear::SetPurgeableState

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 647 · function

```
MTL::PurgeableState FMetalSubBufferLinear::SetPurgeableState(MTL::PurgeableState state)
```

Возвращает результат ParentBuffer->setPurgeableState с аргументами state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–650

```
649 Возвращает ParentBuffer->setPurgeableState(state)
```

<a id="sym-1167814"></a>

## FMetalSubBufferMagazine::FMetalSubBufferMagazine

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 654 · function

```
FMetalSubBufferMagazine::FMetalSubBufferMagazine(FMetalDevice & MetalDevice,NS::UInteger Size,NS::UInteger ChunkSize,MTL::ResourceOptions Options)
```

AST · строки 654–705

```
655 Инициализирует — : Device(MetalDevice) , MinAlign(ChunkSize) , BlockSize(ChunkSize) , OutstandingAllocs(0) , UsedSize(0)
661 Записывает в Options значение (MTL::ResourceOptions)FMetalCommandQueue::GetCompatibleResourceOptions(Options)
662 Объявляет — static bool bSupportsHeaps = Device.SupportsFeature(EMetalFeaturesHeaps);
663 Объявляет — MTL::StorageMode Storage = (MTL::StorageMode)((Options & MTL::ResourceStorageModeMask) >> MTL::ResourceStorageModeShift);
664 Если (PLATFORM_IOS && bSupportsHeaps && Storage == MTL::StorageModePrivate)
666   Записывает в MinAlign значение Device.GetDevice()->heapBufferSizeAndAlign(BlockSize, Options).align
669 Объявляет — NS::UInteger FullSize = Align(Size, MinAlign);
671 Ветка препроцессора — #if PLATFORM_MAC
672   Вызывает check(Storage != MTL::StorageModeManaged /* Managed memory cannot be safely suballocated! When you overwrite existing data the GPU buffer is immediately disposed of! */)
675 Если (bSupportsHeaps && Storage == MTL::StorageModePrivate)
677   Объявляет — MTL::HeapDescriptor* Desc = MTL::HeapDescriptor::alloc()->init();
678   Вызывает check(Desc)
680   Вызывает Desc->setSize(FullSize)
681   Вызывает Desc->setStorageMode(Storage)
682   Записывает в ParentHeap значение NS::TransferPtr(Device.GetDevice()->newHeap(Desc))
683   Вызывает Desc->release()
684   Вызывает check(ParentHeap)
686   Ветка препроцессора — #if STATS || ENABLE_LOW_LEVEL_MEM_TRACKER
687     Вызывает MetalLLM::LogAllocHeap(ParentHeap.get())
690 Иначе
692   Записывает в ParentBuffer значение Device.GetDevice()->newBuffer(FullSize, Options)
693   Вызывает check(ParentBuffer)
694   Вызывает check(ParentBuffer->length() >= FullSize)
696   Ветка препроцессора — #if STATS || ENABLE_LOW_LEVEL_MEM_TRACKER
697     Вызывает MetalLLM::LogAllocBufferNative(ParentBuffer)
700   Вызывает INC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, FullSize)
701   Вызывает INC_MEMORY_STAT_BY(STAT_MetalMagazineBufferUnusedMemory, FullSize)
702   Объявляет — uint32 BlockCount = FullSize / ChunkSize;
703   Вызывает Blocks.AddZeroed(BlockCount)
```

<a id="sym-1167815"></a>

## FMetalSubBufferMagazine::~FMetalSubBufferMagazine

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 707 · function

```
FMetalSubBufferMagazine::~FMetalSubBufferMagazine()
```

AST · строки 707–731

```
709 Если (ParentHeap)
711   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, ParentHeap->size())
712   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalMagazineBufferUnusedMemory, ParentHeap->size())
714 Иначе
716   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, ParentBuffer->length())
717   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalMagazineBufferUnusedMemory, ParentBuffer->length())
719   Если (ParentBuffer)
721     Вызывает MetalLLM::LogFreeBufferNative(ParentBuffer)
723     Если (GMetalResourcePurgeOnDelete)
725       Вызывает ParentBuffer->setPurgeableState(MTL::PurgeableStateEmpty)
727     Вызывает ParentBuffer->release()
728     Записывает в ParentBuffer значение nullptr
```

<a id="sym-1167816"></a>

## FMetalSubBufferMagazine::FreeRange

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 733 · function

```
void FMetalSubBufferMagazine::FreeRange(NS::Range const & Range)
```

AST · строки 733–759

```
735 Вызывает FPlatformAtomics::InterlockedDecrement(&OutstandingAllocs)
736 Если (ParentHeap)
738   Вызывает INC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, Range.length)
739   Вызывает INC_MEMORY_STAT_BY(STAT_MetalMagazineBufferUnusedMemory, Range.length)
740   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalMagazineBufferMemory, Range.length)
742 Иначе
744   Ветка препроцессора — #if METAL_DEBUG_OPTIONS
745     Если (GIsRHIInitialized)
747       Вызывает Device.ValidateIsInactiveBuffer(ParentBuffer, Range)
751   Объявляет — uint32 BlockIndex = Range.location / Range.length;
752   Вызывает FPlatformAtomics::AtomicStore(&Blocks[BlockIndex], 0)
753   Вызывает FPlatformAtomics::InterlockedAdd(&UsedSize, -((int64)Range.length))
755   Вызывает INC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, Range.length)
756   Вызывает INC_MEMORY_STAT_BY(STAT_MetalMagazineBufferUnusedMemory, Range.length)
757   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalMagazineBufferMemory, Range.length)
```

<a id="sym-1167817"></a>

## FMetalSubBufferMagazine::ReleaseBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 761 · function

```
void FMetalSubBufferMagazine::ReleaseBuffer(FMetalBuffer * Buffer)
```

AST · строки 761–772

```
763 Если (ParentHeap)
765   Если (GMetalResourcePurgeOnDelete)
767     Вызывает Buffer->GetMTLBuffer()->setPurgeableState(MTL::PurgeableStateEmpty)
769   Вызывает Buffer->GetMTLBuffer()->release()
771 Вызывает FreeRange(Buffer->GetRange())
```

<a id="sym-1167818"></a>

## FMetalSubBufferMagazine::GetLabel

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 774 · function

```
NS::String * FMetalSubBufferMagazine::GetLabel() const
```

AST · строки 774–784

```
776 Если (ParentHeap)
778   Возвращает ParentHeap->label()
780 Иначе
782   Возвращает ParentBuffer->label()
```

<a id="sym-1167819"></a>

## FMetalSubBufferMagazine::GetDevice

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 786 · function

```
MTL::Device * FMetalSubBufferMagazine::GetDevice() const
```

AST · строки 786–796

```
788 Если (ParentHeap)
790   Возвращает ParentHeap->device()
792 Иначе
794   Возвращает ParentBuffer->device()
```

<a id="sym-1167820"></a>

## FMetalSubBufferMagazine::GetStorageMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 798 · function

```
MTL::StorageMode FMetalSubBufferMagazine::GetStorageMode() const
```

AST · строки 798–808

```
800 Если (ParentHeap)
802   Возвращает ParentHeap->storageMode()
804 Иначе
806   Возвращает ParentBuffer->storageMode()
```

<a id="sym-1167821"></a>

## FMetalSubBufferMagazine::GetCpuCacheMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 810 · function

```
MTL::CPUCacheMode FMetalSubBufferMagazine::GetCpuCacheMode() const
```

AST · строки 810–820

```
812 Если (ParentHeap)
814   Возвращает ParentHeap->cpuCacheMode()
816 Иначе
818   Возвращает ParentBuffer->cpuCacheMode()
```

<a id="sym-1167822"></a>

## FMetalSubBufferMagazine::GetSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 822 · function

```
NS::UInteger FMetalSubBufferMagazine::GetSize() const
```

AST · строки 822–832

```
824 Если (ParentHeap)
826   Возвращает ParentHeap->size()
828 Иначе
830   Возвращает ParentBuffer->length()
```

<a id="sym-1167823"></a>

## FMetalSubBufferMagazine::GetUsedSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 834 · function

```
NS::UInteger FMetalSubBufferMagazine::GetUsedSize() const
```

AST · строки 834–844

```
836 Если (ParentHeap)
838   Возвращает ParentHeap->usedSize()
840 Иначе
842   Возвращает (NS::UInteger)FPlatformAtomics::AtomicRead(&UsedSize)
```

<a id="sym-1167824"></a>

## FMetalSubBufferMagazine::GetFreeSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 846 · function

```
NS::UInteger FMetalSubBufferMagazine::GetFreeSize() const
```

AST · строки 846–856

```
848 Если (ParentHeap)
850   Возвращает ParentHeap->maxAvailableSize(MinAlign)
852 Иначе
854   Возвращает GetSize() - GetUsedSize()
```

<a id="sym-1167825"></a>

## FMetalSubBufferMagazine::NumCurrentAllocations

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 858 · function

```
int64 FMetalSubBufferMagazine::NumCurrentAllocations() const
```

AST · строки 858–861

```
860 Возвращает OutstandingAllocs
```

<a id="sym-1167826"></a>

## FMetalSubBufferMagazine::CanAllocateSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 863 · function

```
bool FMetalSubBufferMagazine::CanAllocateSize(NS::UInteger Size) const
```

AST · строки 863–866

```
865 Возвращает GetFreeSize() >= Size
```

<a id="sym-1167827"></a>

## FMetalSubBufferMagazine::SetLabel

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 868 · function

```
void FMetalSubBufferMagazine::SetLabel(const NS::String * label)
```

AST · строки 868–878

```
870 Если (ParentHeap)
872   Вызывает ParentHeap->setLabel(label)
874 Иначе
876   Вызывает ParentBuffer->setLabel(label)
```

<a id="sym-1167828"></a>

## FMetalSubBufferMagazine::NewBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 880 · function

```
FMetalBufferPtr FMetalSubBufferMagazine::NewBuffer()
```

AST · строки 880–919

```
882 Объявляет — NS::UInteger Size = BlockSize;
883 Объявляет — FMetalBufferPtr Result = nullptr;
885 Если (ParentHeap)
887   Объявляет — NS::UInteger Storage = (NS::UInteger(GetStorageMode()) << MTL::ResourceStorageModeShift);
888   Объявляет — NS::UInteger Cache = (NS::UInteger(GetCpuCacheMode()) << MTL::ResourceCpuCacheModeShift);
889   Объявляет — MTL::ResourceOptions Opt = MTL::ResourceOptions(Storage | Cache);
891   Записывает в Result значение FMetalBufferPtr(new FMetalBuffer(ParentHeap->newBuffer(Size, Opt), NS::Range(0, Size), this))
892   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, Result->GetLength())
893   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalMagazineBufferUnusedMemory, Result->GetLength())
894   Вызывает INC_MEMORY_STAT_BY(STAT_MetalMagazineBufferMemory, Result->GetLength())
896 Иначе
898   Вызывает check(ParentBuffer)
900   Цикл — for (uint32 i = 0; i < Blocks.Num(); i++)
902     Если (FPlatformAtomics::InterlockedCompareExchange(&Blocks[i], 1, 0) == 0)
904       Объявляет — NS::Range Range(i * BlockSize, BlockSize);
905       Вызывает FPlatformAtomics::InterlockedAdd(&UsedSize, ((int64)Range.length))
906       Вызывает DEC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, Range.length)
907       Вызывает DEC_MEMORY_STAT_BY(STAT_MetalMagazineBufferUnusedMemory, Range.length)
908       Вызывает INC_MEMORY_STAT_BY(STAT_MetalMagazineBufferMemory, Range.length)
910       Записывает в Result значение FMetalBufferPtr(new FMetalBuffer(ParentBuffer, Range, this))
911       Выходит из ближайшего цикла или switch — break;
916 Вызывает FPlatformAtomics::InterlockedIncrement(&OutstandingAllocs)
917 Вызывает check(Result)
918 Возвращает Result
```

<a id="sym-1167829"></a>

## FMetalSubBufferMagazine::SetPurgeableState

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 921 · function

```
MTL::PurgeableState FMetalSubBufferMagazine::SetPurgeableState(MTL::PurgeableState state)
```

AST · строки 921–931

```
923 Если (ParentHeap)
925   Возвращает ParentHeap->setPurgeableState(state)
927 Иначе
929   Возвращает ParentBuffer->setPurgeableState(state)
```

<a id="sym-1167830"></a>

## FMetalRingBufferRef::FMetalRingBufferRef

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 933 · function

```
FMetalRingBufferRef::FMetalRingBufferRef(FMetalDevice & InDevice,FMetalBufferPtr Buf)
```

AST · строки 933–940

```
934 Инициализирует — : Device(InDevice) , Buffer(Buf) , LastRead(Buffer->GetLength())
938 Операция — MTL_SCOPED_AUTORELEASE_POOL
939 Вызывает Buffer->GetMTLBuffer()->setLabel(NS::String::string("Ring Buffer", NS::UTF8StringEncoding))
```

<a id="sym-1167831"></a>

## FMetalRingBufferRef::~FMetalRingBufferRef

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 942 · function

```
FMetalRingBufferRef::~FMetalRingBufferRef()
```

AST · строки 942–945

```
944 Вызывает FMetalDynamicRHI::Get().DeferredDelete(Buffer)
```

<a id="sym-1167832"></a>

## FMetalSubBufferRing::FMetalSubBufferRing

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 947 · function

```
FMetalSubBufferRing::FMetalSubBufferRing(FMetalDevice & MetalDevice,NS::UInteger Size,NS::UInteger Alignment,MTL::ResourceOptions InOptions)
```

AST · строки 947–975

```
948 Инициализирует — : Device(MetalDevice) , LastFrameChange(0) , InitialSize(Align(Size, Alignment)) , MinAlign(Alignment) , CommitHead(0) , SubmitHead(0) , WriteHead(0) , BufferSize(0) , Options(InOptions) , Storage((MTL::StorageMode)((Options & MTL::ResourceStorageModeMask) >> MTL::ResourceStorageModeShift))
959 Объявляет — static bool bSupportsHeaps = Device.SupportsFeature(EMetalFeaturesHeaps);
962 Если (bSupportsHeaps)
964   Записывает в Storage значение MTL::StorageModeShared
965   Записывает в Options значение (Options & ~MTL::ResourceStorageModeMask) | (MTL::ResourceStorageModeShared << MTL::ResourceStorageModeShift)
967 Иначе
969   Записывает в Options значение (MTL::ResourceOptions)FMetalCommandQueue::GetCompatibleResourceOptions(Options)
971 Ветка препроцессора — #if !defined(WITH_IOS_SIMULATOR) || !WITH_IOS_SIMULATOR
972   Вызывает check(Storage != MTL::StorageModePrivate /* Private memory requires command-buffers and encoders to properly marshal! */)
974 Вызывает FMemory::Memzero(FrameSize)
```

<a id="sym-1167833"></a>

## FMetalSubBufferRing::~FMetalSubBufferRing

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 976 · function

```
FMetalSubBufferRing::~FMetalSubBufferRing()
```

AST · строки 976–978

```
977 Пустое тело функции.
```

<a id="sym-1167834"></a>

## FMetalSubBufferRing::GetDevice

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 980 · function

```
MTL::Device * FMetalSubBufferRing::GetDevice() const
```

AST · строки 980–983

```
982 Возвращает RingBufferRef->GetMTLBuffer() ? RingBufferRef->GetMTLBuffer()->device() : nullptr
```

<a id="sym-1167835"></a>

## FMetalSubBufferRing::GetStorageMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 985 · function

```
MTL::StorageMode FMetalSubBufferRing::GetStorageMode() const
```

AST · строки 985–988

```
987 Возвращает RingBufferRef->GetMTLBuffer() ? RingBufferRef->GetMTLBuffer()->storageMode() : Storage
```

<a id="sym-1167836"></a>

## FMetalSubBufferRing::GetCpuCacheMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 990 · function

```
MTL::CPUCacheMode FMetalSubBufferRing::GetCpuCacheMode() const
```

AST · строки 990–993

```
992 Возвращает RingBufferRef->GetMTLBuffer() ? RingBufferRef->GetMTLBuffer()->cpuCacheMode() : ((MTL::CPUCacheMode)((Options & MTL::ResourceCpuCacheModeMask) >> MTL::ResourceCpuCacheModeShift))
```

<a id="sym-1167837"></a>

## FMetalSubBufferRing::GetSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 995 · function

```
NS::UInteger FMetalSubBufferRing::GetSize() const
```

AST · строки 995–998

```
997 Возвращает RingBufferRef->GetMTLBuffer() ? RingBufferRef->GetBuffer()->GetLength() : InitialSize
```

<a id="sym-1167838"></a>

## FMetalSubBufferRing::NewBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1000 · function

```
FMetalBufferPtr FMetalSubBufferRing::NewBuffer(NS::UInteger Size,uint32 Alignment)
```

AST с фрагментами · строки 1000–1073

```
1002 Если (Alignment == 0)
1004   Записывает в Alignment значение MinAlign
1006 Иначе
1008   Записывает в Alignment значение Align(Alignment, MinAlign)
1011 Объявляет — NS::UInteger FullSize = Align(Size, Alignment);
1014 Если (!RingBufferRef.IsValid())
1016   Записывает в RingBufferRef значение MakeShared<FMetalRingBufferRef, ESPMode::ThreadSafe>(Device, Device.GetResourceHeap().CreateBuffer(InitialSize, MinAlign, BUF_Dynamic, Options, true))
1017   Записывает в BufferSize значение InitialSize
1020 Если (RingBufferRef->LastRead <= WriteHead)
1022   Если (WriteHead + FullSize <= RingBufferRef->GetBuffer()->GetLength())
1024     Объявляет — FMetalBufferPtr NewBuffer = FMetalBufferPtr(new FMetalBuffer(RingBufferRef->GetMTLBuffer(), NS::Range(WriteHead, FullSize), this));
1026     Вызывает FMemory::Memset(((uint8*)NewBuffer->Contents()), 0x0, FullSize)
1028     Обновляет WriteHead операцией += с FullSize
1029     Возвращает NewBuffer
1031   Ветка препроцессора — #if PLATFORM_MAC
1032     Объявляет — else if (Storage == MTL::StorageModeManaged)
1034     Вызывает Submit()
1035     Записывает в RingBufferRef значение MakeShared<FMetalRingBufferRef, ESPMode::ThreadSafe>(Device, Device.GetResourceHeap().CreateBuffer(BufferSize, MinAlign, BUF_Dynamic, Options, true))
1036     Записывает в WriteHead значение 0
1037     Записывает в CommitHead значение 0
1038     Записывает в SubmitHead значение 0
1041   Операция — else { WriteHead = 0
```

<a id="sym-1167839"></a>

## FMetalSubBufferRing::Shrink

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1075 · function

```
void FMetalSubBufferRing::Shrink()
```

AST · строки 1075–1104

```
1077 Если (RingBufferRef.IsValid())
1079   Объявляет — NS::UInteger FrameMax = 0;
1080   Цикл — for (uint32 i = 0; i < UE_ARRAY_COUNT(FrameSize); i++)
1082     Записывает в FrameMax значение FMath::Max(FrameMax, FrameSize[i])
1085   Объявляет — NS::UInteger NecessarySize = FMath::Max(FrameMax, InitialSize);
1086   Объявляет — NS::UInteger ThreeQuarterSize = Align((BufferSize / 4) * 3, MinAlign);
1088   Если ((GFrameNumberRenderThread - LastFrameChange) >= 120 && NecessarySize < ThreeQuarterSize && NecessarySize < BufferSize)
1090     Вызывает Submit()
1092     Вызывает UE_LOGF(LogMetal, Verbose, "Shrinking RingBuffer from %u to %u as max. usage is %u at frame %d]", (uint32)RingBufferRef->GetBuffer()->GetLength(), (uint32)ThreeQuarterSize, (uint32)FrameMax, GFrameNumberRenderThread)
1094     Записывает в RingBufferRef значение MakeShared<FMetalRingBufferRef, ESPMode::ThreadSafe>(Device, Device.GetResourceHeap().CreateBuffer(ThreeQuarterSize, MinAlign, BUF_Dynamic, Options, true))
1095     Записывает в BufferSize значение ThreeQuarterSize
1096     Записывает в WriteHead значение 0
1097     Записывает в CommitHead значение 0
1098     Записывает в SubmitHead значение 0
1099     Записывает в LastFrameChange значение GFrameNumberRenderThread
1102   Записывает в FrameSize[GFrameNumberRenderThread % UE_ARRAY_COUNT(FrameSize)] значение 0
```

<a id="sym-1167840"></a>

## FMetalSubBufferRing::Submit

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1106 · function

```
void FMetalSubBufferRing::Submit()
```

AST · строки 1106–1121

```
1108 Если (RingBufferRef.IsValid() && WriteHead != SubmitHead)
1110   Ветка препроцессора — #if PLATFORM_MAC
1111     Если (Storage == MTL::StorageModeManaged)
1113       Вызывает check(SubmitHead < WriteHead)
1114       Объявляет — NS::Range ModifiedRange(SubmitHead, Align(WriteHead - SubmitHead, MinAlign));
1115       Вызывает RingBufferRef->GetMTLBuffer()->didModifyRange(ModifiedRange)
1119   Записывает в SubmitHead значение WriteHead
```

<a id="sym-1167841"></a>

## FMetalSubBufferRing::Commit

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1123 · function

```
void FMetalSubBufferRing::Commit(FMetalCommandBuffer * CmdBuf)
```

AST · строки 1123–1176

```
1125 Если (RingBufferRef.IsValid() && WriteHead != CommitHead)
1127   Ветка препроцессора — #if PLATFORM_MAC
1128     Вызывает check(Storage != MTL::StorageModeManaged || CommitHead < WriteHead)
1130   Вызывает Submit()
1132   Объявляет — NS::UInteger BytesWritten = 0;
1133   Если (CommitHead <= WriteHead)
1135     Записывает в BytesWritten значение WriteHead - CommitHead
1137   Иначе
1139     Объявляет — NS::UInteger TrailLen = GetSize() - CommitHead;
1140     Записывает в BytesWritten значение TrailLen + WriteHead
1143   Обновляет FrameSize[GFrameNumberRenderThread % UE_ARRAY_COUNT(FrameSize)] операцией += с Align(BytesWritten, MinAlign)
1145   Объявляет — TSharedPtr<FMetalRingBufferRef, ESPMode::ThreadSafe> CmdBufferRingBuffer = RingBufferRef;
1146   Вызывает FPlatformMisc::MemoryBarrier()
1148   Объявляет — NS::UInteger CommitOffset = CommitHead;
1149   Объявляет — NS::UInteger WriteOffset = WriteHead;
1151   Записывает в CommitHead значение WriteHead
1153   Объявляет — TArray<NS::Range> Ranges = MoveTemp(AllocatedRanges);
1155   Объявляет — MTL::HandlerFunction Handler = [CmdBufferRingBuffer, CommitOffset, WriteOffset, Ranges](MTL::CommandBuffer* InBuffer) { #if METAL_DEBUG_OPTIONS if (GMetalBufferScribble && CommitOffset != WriteOffset) { if (CommitOffset < WriteOffset) { FMemory::Memset(((uint8*)CmdBufferRingBuffer->GetBuffer()->Contents()) + CommitOffset, 0xCD, WriteOffset - CommitOffset); } else { uint32 TrailLen = CmdBufferRingBuffer->GetBuffer()->GetLength() - CommitOffset; FMemory::Memset(((uint8*)CmdBufferRingBuffer->GetBuffer()->Contents()) + CommitOffset, 0xCD, TrailLen); FMemory::Memset(((uint8*)CmdBufferRingBuffer->GetBuffer()->Contents()), 0xCD, WriteOffset); } } #endif CmdBufferRingBuffer->SetLastRead(WriteOffset); };
1174   Вызывает CmdBuf->GetMTLCmdBuffer()->addCompletedHandler(Handler)
```

<a id="sym-1167842"></a>

## FMetalSubBufferRing::Commit::__anon45b040860102

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1156 · function

```
FMetalSubBufferRing::Commit::__anon45b040860102(MTL::CommandBuffer* InBuffer)
```

Лямбда AST · строки 1156–1173

```
1155 Захват лямбды — [CmdBufferRingBuffer, CommitOffset, WriteOffset, Ranges]
1157 Ветка препроцессора — #if METAL_DEBUG_OPTIONS
1158   Если (GMetalBufferScribble && CommitOffset != WriteOffset)
1160     Если (CommitOffset < WriteOffset)
1162       Вызывает FMemory::Memset(((uint8*)CmdBufferRingBuffer->GetBuffer()->Contents()) + CommitOffset, 0xCD, WriteOffset - CommitOffset)
1164     Иначе
1166       Объявляет — uint32 TrailLen = CmdBufferRingBuffer->GetBuffer()->GetLength() - CommitOffset;
1167       Вызывает FMemory::Memset(((uint8*)CmdBufferRingBuffer->GetBuffer()->Contents()) + CommitOffset, 0xCD, TrailLen)
1168       Вызывает FMemory::Memset(((uint8*)CmdBufferRingBuffer->GetBuffer()->Contents()), 0xCD, WriteOffset)
1172 Вызывает CmdBufferRingBuffer->SetLastRead(WriteOffset)
```

<a id="sym-1167843"></a>

## FMetalBufferPoolPolicyData::GetPoolBucketIndex

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1178 · function

```
uint32 FMetalBufferPoolPolicyData::GetPoolBucketIndex(CreationArguments Args)
```

AST · строки 1178–1204

```
1180 Объявляет — uint32 Size = Args.Size;
1182 Объявляет — unsigned long Lower = 0;
1183 Объявляет — unsigned long Upper = NumPoolBucketSizes;
1184 Объявляет — unsigned long Middle;
1186 Тело цикла — do
1188   Записывает в Middle значение ( Upper + Lower ) >> 1
1189   Если ( Size <= BucketSizes[Middle-1] )
1191     Записывает в Upper значение Middle
1193   Иначе
1195     Записывает в Lower значение Middle
1186 Условие продолжения — ( Upper - Lower > 1 )
1200 Вызывает check( Size <= BucketSizes[Lower] )
1201 Вызывает check( (Lower == 0 ) || ( Size > BucketSizes[Lower-1] ) )
1203 Возвращает (int32)Args.Storage * NumPoolBucketSizes + Lower
```

<a id="sym-1167844"></a>

## FMetalBufferPoolPolicyData::GetPoolBucketSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1206 · function

```
uint32 FMetalBufferPoolPolicyData::GetPoolBucketSize(uint32 Bucket)
```

AST · строки 1206–1211

```
1208 Вызывает check(Bucket < NumPoolBuckets)
1209 Объявляет — uint32 Index = Bucket % NumPoolBucketSizes;
1210 Возвращает BucketSizes[Index]
```

<a id="sym-1167845"></a>

## FMetalBufferPoolPolicyData::CreateResource

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1215 · function

```
MTL::Buffer * FMetalBufferPoolPolicyData::CreateResource(FRHICommandListBase &,CreationArguments Args)
```

AST · строки 1215–1235

```
1217 Вызывает check(Args.Device)
1218 Объявляет — uint32 BufferSize = GetPoolBucketSize(GetPoolBucketIndex(Args));
1220 Объявляет — NS::UInteger CpuCacheMode = (NS::UInteger)Args.CpuCacheMode << MTL::ResourceCpuCacheModeShift;
1221 Объявляет — NS::UInteger StorageMode = (NS::UInteger)Args.Storage << MTL::ResourceStorageModeShift;
1222 Объявляет — MTL::ResourceOptions ResourceOptions = FMetalCommandQueue::GetCompatibleResourceOptions(MTL::ResourceOptions(CpuCacheMode | StorageMode | MTL::ResourceHazardTrackingModeUntracked));
1224 Объявляет — MTL::Buffer* NewBuf = Args.Device->GetDevice()->newBuffer(BufferSize, ResourceOptions);
1226 Вызывает check(!CreationArgumentMap.Contains(NewBuf))
1227 Вызывает CreationArgumentMap.Add(NewBuf, Args)
1229 Ветка препроцессора — #if STATS || ENABLE_LOW_LEVEL_MEM_TRACKER
1230   Вызывает MetalLLM::LogAllocBufferNative(NewBuf)
1232 Вызывает INC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, NewBuf->length())
1233 Вызывает INC_MEMORY_STAT_BY(STAT_MetalPooledBufferUnusedMemory, NewBuf->length())
1234 Возвращает NewBuf
```

<a id="sym-1167846"></a>

## FMetalBufferPoolPolicyData::GetCreationArguments

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1237 · function

```
FMetalBufferPoolPolicyData::CreationArguments FMetalBufferPoolPolicyData::GetCreationArguments(MTL::Buffer * Resource)
```

AST · строки 1237–1241

```
1239 Объявляет — FMetalBufferPoolPolicyData::CreationArguments& Args = CreationArgumentMap.FindChecked(Resource);
1240 Возвращает Args
```

<a id="sym-1167847"></a>

## FMetalBufferPoolPolicyData::FreeResource

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1243 · function

```
void FMetalBufferPoolPolicyData::FreeResource(MTL::Buffer * Resource)
```

AST · строки 1243–1256

```
1245 Вызывает DEC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, Resource->length())
1246 Вызывает DEC_MEMORY_STAT_BY(STAT_MetalPooledBufferUnusedMemory, Resource->length())
1248 Вызывает CreationArgumentMap.Remove(Resource)
1250 Вызывает MetalLLM::LogFreeBufferNative(Resource)
1251 Если (GMetalResourcePurgeOnDelete)
1253   Вызывает Resource->setPurgeableState(MTL::PurgeableStateEmpty)
1255 Вызывает Resource->release()
```

<a id="sym-1167848"></a>

## FMetalTexturePool::FMetalTexturePool

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1258 · function

```
FMetalTexturePool::FMetalTexturePool(FCriticalSection & InPoolMutex)
```

AST · строки 1258–1261

```
1259 Инициализирует — : PoolMutex(InPoolMutex)
1260 Пустое тело функции.
```

<a id="sym-1167849"></a>

## FMetalTexturePool::~FMetalTexturePool

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1263 · function

```
FMetalTexturePool::~FMetalTexturePool()
```

AST · строки 1263–1265

```
1264 Пустое тело функции.
```

<a id="sym-1167850"></a>

## FMetalTexturePool::CreateTexture

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1267 · function

```
MTLTexturePtr FMetalTexturePool::CreateTexture(FMetalDevice & Device,MTL::TextureDescriptor * Desc)
```

AST · строки 1267–1305

```
1269 Объявляет — FMetalTexturePool::Descriptor Descriptor;
1270 Записывает в Descriptor.textureType значение (NS::UInteger)Desc->textureType()
1271 Записывает в Descriptor.pixelFormat значение (NS::UInteger)Desc->pixelFormat()
1272 Записывает в Descriptor.width значение Desc->width()
1273 Записывает в Descriptor.height значение Desc->height()
1274 Записывает в Descriptor.depth значение Desc->depth()
1275 Записывает в Descriptor.mipmapLevelCount значение Desc->mipmapLevelCount()
1276 Записывает в Descriptor.sampleCount значение Desc->sampleCount()
1277 Записывает в Descriptor.arrayLength значение Desc->arrayLength()
1278 Записывает в Descriptor.resourceOptions значение Desc->resourceOptions()
1279 Записывает в Descriptor.usage значение Desc->usage()
1281 Вызывает check(Descriptor.usage != MTL::TextureUsageUnknown)
1283 Записывает в Descriptor.freedFrame значение 0
1285 Объявляет — FScopeLock Lock(&PoolMutex);
1286 Объявляет — MTLTexturePtr* Tex = Pool.Find(Descriptor);
1287 Объявляет — MTLTexturePtr Texture;
1288 Если (Tex)
1290   Записывает в Texture значение *Tex
1291   Вызывает Pool.Remove(Descriptor)
1292   Если (GMetalResourcePurgeInPool)
1294     Вызывает Texture->setPurgeableState(MTL::PurgeableStateNonVolatile)
1297 Иначе
1299   Записывает в Texture значение NS::TransferPtr(Device.GetDevice()->newTexture(Desc))
1300   Ветка препроцессора — #if STATS || ENABLE_LOW_LEVEL_MEM_TRACKER
1301     Вызывает MetalLLM::LogAllocTexture(Texture.get())
1304 Возвращает Texture
```

<a id="sym-1167851"></a>

## FMetalTexturePool::ReleaseTexture

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1307 · function

```
void FMetalTexturePool::ReleaseTexture(MTLTexturePtr Texture)
```

AST · строки 1307–1341

```
1309 Объявляет — FMetalTexturePool::Descriptor Descriptor;
1310 Записывает в Descriptor.textureType значение (NS::UInteger)Texture->textureType()
1311 Записывает в Descriptor.pixelFormat значение (NS::UInteger)Texture->pixelFormat()
1312 Записывает в Descriptor.width значение Texture->width()
1313 Записывает в Descriptor.height значение Texture->height()
1314 Записывает в Descriptor.depth значение Texture->depth()
1315 Записывает в Descriptor.mipmapLevelCount значение Texture->mipmapLevelCount()
1316 Записывает в Descriptor.sampleCount значение Texture->sampleCount()
1317 Записывает в Descriptor.arrayLength значение Texture->arrayLength()
1318 Записывает в Descriptor.resourceOptions значение ((NS::UInteger)Texture->storageMode() << MTL::ResourceStorageModeShift) | ((NS::UInteger)Texture->cpuCacheMode() << MTL::ResourceCpuCacheModeShift)
1319 Записывает в Descriptor.usage значение Texture->usage()
1320 Записывает в Descriptor.freedFrame значение GFrameNumberRenderThread
1322 Если (GMetalResourcePurgeInPool && Texture->setPurgeableState(MTL::PurgeableStateKeepCurrent) == MTL::PurgeableStateNonVolatile)
1324   Вызывает Texture->setPurgeableState(MTL::PurgeableStateVolatile)
1327 Объявляет — FScopeLock Lock(&PoolMutex);
1329 Если (Pool.Find(Descriptor))
1331   Вызывает MetalLLM::LogFreeTexture(Texture.get())
1332   Если (GMetalResourcePurgeOnDelete)
1334     Вызывает Texture->setPurgeableState(MTL::PurgeableStateEmpty)
1337 Иначе
1339   Вызывает Pool.Add(Descriptor, Texture)
```

<a id="sym-1167852"></a>

## FMetalTexturePool::Drain

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1343 · function

```
void FMetalTexturePool::Drain(bool const bForce)
```

AST · строки 1343–1364

```
1345 Цикл — for (auto It = Pool.CreateIterator(); It; ++It)
1347   Если (bForce || (GFrameNumberRenderThread - It->Key.freedFrame) >= CullAfterNumFrames)
1349     Вызывает MetalLLM::LogFreeTexture(It->Value.get())
1350     Если (GMetalResourcePurgeOnDelete)
1352       Вызывает It->Value->setPurgeableState(MTL::PurgeableStateEmpty)
1354     Вызывает It.RemoveCurrent()
1356   Иначе
1358     Если (GMetalResourcePurgeInPool && (GFrameNumberRenderThread - It->Key.freedFrame) >= PurgeAfterNumFrames)
1360       Вызывает It->Value->setPurgeableState(MTL::PurgeableStateEmpty)
```

<a id="sym-1167853"></a>

## FMetalResourceHeap::FMetalResourceHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1366 · function

```
FMetalResourceHeap::FMetalResourceHeap(FMetalDevice & MetalDevice)
```

AST · строки 1366–1372

```
1367 Инициализирует — : Device(MetalDevice) , Queue(nullptr) , TexturePool(Mutex) , TargetPool(Mutex)
1371 Пустое тело функции.
```

<a id="sym-1167854"></a>

## FMetalResourceHeap::~FMetalResourceHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1374 · function

```
FMetalResourceHeap::~FMetalResourceHeap()
```

Передаёт управление Compact с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 1374–1377

```
1376 Вызывает Compact(true)
```

<a id="sym-1167855"></a>

## FMetalResourceHeap::Init

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1379 · function

```
void FMetalResourceHeap::Init(FMetalCommandQueue & InQueue)
```

AST · строки 1379–1382

```
1381 Записывает в Queue значение &InQueue
```

<a id="sym-1167856"></a>

## FMetalResourceHeap::GetMagazineIndex

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1384 · function

```
uint32 FMetalResourceHeap::GetMagazineIndex(uint32 Size)
```

AST · строки 1384–1408

```
1386 Объявляет — unsigned long Lower = 0;
1387 Объявляет — unsigned long Upper = NumMagazineSizes;
1388 Объявляет — unsigned long Middle;
1390 Тело цикла — do
1392   Записывает в Middle значение ( Upper + Lower ) >> 1
1393   Если ( Size <= MagazineSizes[Middle-1] )
1395     Записывает в Upper значение Middle
1397   Иначе
1399     Записывает в Lower значение Middle
1390 Условие продолжения — ( Upper - Lower > 1 )
1404 Вызывает check( Size <= MagazineSizes[Lower] )
1405 Вызывает check( (Lower == 0 ) || ( Size > MagazineSizes[Lower-1] ) )
1407 Возвращает Lower
```

<a id="sym-1167857"></a>

## FMetalResourceHeap::GetHeapIndex

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1410 · function

```
uint32 FMetalResourceHeap::GetHeapIndex(uint32 Size)
```

AST · строки 1410–1434

```
1412 Объявляет — unsigned long Lower = 0;
1413 Объявляет — unsigned long Upper = NumHeapSizes;
1414 Объявляет — unsigned long Middle;
1416 Тело цикла — do
1418   Записывает в Middle значение ( Upper + Lower ) >> 1
1419   Если ( Size <= HeapSizes[Middle-1] )
1421     Записывает в Upper значение Middle
1423   Иначе
1425     Записывает в Lower значение Middle
1416 Условие продолжения — ( Upper - Lower > 1 )
1430 Вызывает check( Size <= HeapSizes[Lower] )
1431 Вызывает check( (Lower == 0 ) || ( Size > HeapSizes[Lower-1] ) )
1433 Возвращает Lower
```

<a id="sym-1167858"></a>

## FMetalResourceHeap::TextureSizeToIndex

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1436 · function

```
FMetalResourceHeap::TextureHeapSize FMetalResourceHeap::TextureSizeToIndex(uint32 Size)
```

AST · строки 1436–1460

```
1438 Объявляет — unsigned long Lower = 0;
1439 Объявляет — unsigned long Upper = NumTextureHeapSizes;
1440 Объявляет — unsigned long Middle;
1442 Тело цикла — do
1444   Записывает в Middle значение ( Upper + Lower ) >> 1
1445   Если ( Size <= (HeapTextureHeapSizes[Middle-1] / MinTexturesPerHeap) )
1447     Записывает в Upper значение Middle
1449   Иначе
1451     Записывает в Lower значение Middle
1442 Условие продолжения — ( Upper - Lower > 1 )
1456 Вызывает check( Size <= (HeapTextureHeapSizes[Lower] / MinTexturesPerHeap) )
1457 Вызывает check( (Lower == 0 ) || ( Size > (HeapTextureHeapSizes[Lower-1] / MinTexturesPerHeap) ) )
1459 Возвращает (TextureHeapSize)Lower
```

<a id="sym-1167859"></a>

## FMetalResourceHeap::GetTextureHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1462 · function

```
MTLHeapPtr FMetalResourceHeap::GetTextureHeap(MTL::TextureDescriptor * Desc,MTL::SizeAndAlign Size)
```

AST · строки 1462–1512

```
1464 Объявляет — MTLHeapPtr Result;
1466 Объявляет — static bool bTextureHeaps = FParse::Param(FCommandLine::Get(),TEXT("metaltextureheaps"));
1467 Если (Device.SupportsFeature(EMetalFeaturesHeaps) && bTextureHeaps && Size.size <= HeapTextureHeapSizes[MaxTextureSize])
1469   Объявляет — FMetalResourceHeap::TextureHeapSize HeapIndex = TextureSizeToIndex(Size.size);
1471   Объявляет — EMetalHeapTextureUsage UsageIndex = EMetalHeapTextureUsageNum;
1472   Объявляет — MTL::StorageMode StorageMode = Desc->storageMode();
1473   Объявляет — MTL::CPUCacheMode CPUMode = Desc->cpuCacheMode();
1474   Если ((Desc->usage() & MTL::TextureUsageRenderTarget) && StorageMode == MTL::StorageModePrivate && CPUMode == MTL::CPUCacheModeDefaultCache)
1476     Записывает в UsageIndex значение PLATFORM_MAC ? EMetalHeapTextureUsageNum : EMetalHeapTextureUsageRenderTarget
1478   Иначе
1478     Если (StorageMode == MTL::StorageModePrivate && CPUMode == MTL::CPUCacheModeWriteCombined)
1480       Записывает в UsageIndex значение EMetalHeapTextureUsageResource
1483   Если (UsageIndex < EMetalHeapTextureUsageNum)
1485     Перебор — for (MTLHeapPtr & Heap : TextureHeaps[UsageIndex][HeapIndex])
1487       Если (Heap->maxAvailableSize(Size.align) >= Size.size)
1489         Записывает в Result значение Heap
1490         Выходит из ближайшего цикла или switch — break;
1493     Если (!Result)
1495       Объявляет — MTL::HeapDescriptor* HeapDesc = MTL::HeapDescriptor::alloc()->init();
1496       Вызывает check(HeapDesc)
1498       Вызывает HeapDesc->setSize(HeapTextureHeapSizes[HeapIndex])
1499       Вызывает HeapDesc->setStorageMode(Desc->storageMode())
1500       Вызывает HeapDesc->setCpuCacheMode(Desc->cpuCacheMode())
1501       Записывает в Result значение NS::TransferPtr(Device.GetDevice()->newHeap(HeapDesc))
1502       Вызывает HeapDesc->release()
1503       Ветка препроцессора — #if STATS || ENABLE_LOW_LEVEL_MEM_TRACKER
1504         Вызывает MetalLLM::LogAllocHeap(Result.get())
1506       Вызывает TextureHeaps[UsageIndex][HeapIndex].Add(Result)
1508     Вызывает check(Result)
1511 Возвращает Result
```

<a id="sym-1167860"></a>

## FMetalResourceHeap::SplitBlock

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1514 · function

```
TDoubleLinkedList<FMetalResourceHeap::MemoryBlock>::TIterator FMetalResourceHeap::SplitBlock(TDoubleLinkedList<FMetalResourceHeap::MemoryBlock> & List,TDoubleLinkedList<FMetalResourceHeap::MemoryBlock>::TIterator BlockIt,const uint64 Offset,const uint32 Size)
```

AST · строки 1514–1561

```
1516 Объявляет — MemoryBlock& Block = *BlockIt;
1517 Вызывает check(Size < Block.Size && Block.Resource == nil)
1518 Вызывает check(Offset >= Block.Offset)
1520 Если (Offset > Block.Offset)
1522   Объявляет — uint64 PreBlockSize = Offset - Block.Offset;
1524   Объявляет — MemoryBlock PreBlock;
1525   Записывает в PreBlock.Heap значение Block.Heap
1526   Записывает в PreBlock.Offset значение Block.Offset
1527   Записывает в PreBlock.Size значение PreBlockSize
1528   Записывает в PreBlock.Resource значение nil
1529   Записывает в PreBlock.Options значение MTL::ResourceOptions(0)
1532   Обновляет Block.Offset операцией += с PreBlockSize
1533   Обновляет Block.Size операцией -= с PreBlockSize
1535   Вызывает List.InsertNode(PreBlock, BlockIt.GetNode())
1537 Вызывает check(Block.Size >= Size)
1540 Объявляет — TDoubleLinkedList<FMetalResourceHeap::MemoryBlock>::TIterator MidBlockIt = BlockIt;
1541 Если (Block.Size > Size)
1543   Объявляет — MemoryBlock PostBlock;
1544   Записывает в PostBlock.Heap значение Block.Heap
1545   Записывает в PostBlock.Offset значение Block.Offset + Size
1546   Записывает в PostBlock.Size значение Block.Size - Size
1547   Записывает в PostBlock.Resource значение nil
1548   Записывает в PostBlock.Options значение MTL::ResourceOptions(0)
1551   Записывает в Block.Size значение Size
1554   Вызывает List.InsertNode(PostBlock, BlockIt.GetNode())
1555   Операция — BlockIt++
1557 Вызывает check(Block.Size == Size)
1560 Возвращает MidBlockIt
```

<a id="sym-1167861"></a>

## FMetalResourceHeap::MergeBlocks

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1563 · function

```
TDoubleLinkedList<FMetalResourceHeap::MemoryBlock>::TIterator FMetalResourceHeap::MergeBlocks(TDoubleLinkedList<FMetalResourceHeap::MemoryBlock> & List,TDoubleLinkedList<FMetalResourceHeap::MemoryBlock>::TIterator BlockItA,TDoubleLinkedList<FMetalResourceHeap::MemoryBlock>::TIterator BlockItB)
```

AST · строки 1563–1577

```
1567 Объявляет — MemoryBlock& BlockA = *BlockItA;
1568 Объявляет — MemoryBlock& BlockB = *BlockItB;
1571 Обновляет BlockA.Size операцией += с BlockB.Size
1574 Вызывает List.RemoveNode(BlockItB.GetNode())
1576 Возвращает BlockItA
```

<a id="sym-1167862"></a>

## FMetalResourceHeap::FreeBlock

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1586 · function

```
void FMetalResourceHeap::FreeBlock(const uint32 ResourceAllocationHandle)
```

AST · строки 1586–1682

```
1588 Объявляет — FScopeLock ScopeLock(&FreeListCS);
1590 Объявляет — auto BlockIt = InUseResources[ResourceAllocationHandle];
1591 Объявляет — MemoryBlock& AllocatedBlock = *BlockIt;
1592 Вызывает check(AllocatedBlock.Resource != nullptr)
1594 Записывает в AllocatedBlock.Resource значение nullptr
1596 Объявляет — FScopeLock InUseFreeListScopeLock(&InUseResourcesCS);
1597 Вызывает InUseResourcesFreeList.Enqueue(ResourceAllocationHandle)
1600 Объявляет — auto& FreeList = FreeLists[AllocatedBlock.Options];
1601 Объявляет — auto& UsedList = UsedLists[AllocatedBlock.Options];
1604 Объявляет — TDoubleLinkedList<FMetalResourceHeap::MemoryBlock>::TIterator NextBlockIt(FreeList->GetHead());
1605 Цикл с условием — while (NextBlockIt && ((*NextBlockIt).Heap != AllocatedBlock.Heap || (*NextBlockIt).Offset < AllocatedBlock.Offset + AllocatedBlock.Size))
1608   Операция — NextBlockIt++
1612 Вызывает UsedList->RemoveNode(BlockIt.GetNode(), false)
1613 Вызывает FreeList->InsertNode(BlockIt.GetNode(), NextBlockIt ? NextBlockIt.GetNode() : nullptr)
1615 Вызывает INC_MEMORY_STAT_BY(STAT_MetalHeapBufferUnusedMemory, (*BlockIt).Size)
1618 Если (NextBlockIt)
1620   Записывает в BlockIt значение NextBlockIt
1621   Если (BlockIt.GetNode() == nullptr)
1623     Записывает в BlockIt значение TDoubleLinkedList<FMetalResourceHeap::MemoryBlock>::TIterator(FreeList->GetHead())
1625   Иначе
1627     Операция — BlockIt--
1629   Вызывает check((*BlockIt).Offset == AllocatedBlock.Offset)
1633   Объявляет — auto PrevBlockIt = BlockIt;
1634   Операция — PrevBlockIt--
1635   Цикл с условием — while (BlockIt && PrevBlockIt && (*BlockIt).Heap == (*PrevBlockIt).Heap && (*BlockIt).Offset == (*PrevBlockIt).Offset + (*PrevBlockIt).Size)
1640     Записывает в BlockIt значение PrevBlockIt
1641     Операция — PrevBlockIt--
1647   Объявляет — auto NextIt = BlockIt;
1648   Операция — NextIt++
1650   Цикл с условием — while (NextIt)
1652     Объявляет — MemoryBlock& BlockA = *BlockIt;
1653     Объявляет — MemoryBlock& BlockB = *NextIt;
1655     Если (BlockA.Heap == BlockB.Heap && (BlockA.Offset + BlockA.Size) == BlockB.Offset)
1658       Записывает в BlockIt значение MergeBlocks(*FreeList, BlockIt, NextIt)
1662       Записывает в NextIt значение BlockIt
1663       Операция — NextIt++
1665     Иначе
1667       Выходит из ближайшего цикла или switch — break;
1674 Объявляет — MemoryBlock& CurrentBlock = *BlockIt;
1676 Если (CurrentBlock.Size == CurrentBlock.Heap->size())
1678   Вызывает FMetalDynamicRHI::Get().DeferredDelete([HeapPtr = CurrentBlock.Heap](){})
1679   Записывает в CurrentBlock.Heap значение nullptr
1680   Вызывает FreeList->RemoveNode(BlockIt.GetNode(), false)
```

<a id="sym-1167863"></a>

## FMetalResourceHeap::FreeBlock::__anon45b040860202

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1678 · function

```
FMetalResourceHeap::FreeBlock::__anon45b040860202()
```

Лямбда AST · строки 1678–1678

```
1678 Захват лямбды — [HeapPtr = CurrentBlock.Heap]
1678 Пустое тело функции.
```

<a id="sym-1167864"></a>

## FMetalResourceHeap::FindOrAllocateBlock

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1684 · function

```
TDoubleLinkedList<FMetalResourceHeap::MemoryBlock>::TIterator FMetalResourceHeap::FindOrAllocateBlock(uint32 Size,uint32 Alignment,MTL::ResourceOptions Options)
```

AST · строки 1684–1764

```
1686 Объявляет — FScopeLock ScopeLock(&FreeListCS);
1688 Объявляет — TDoubleLinkedList<FMetalResourceHeap::MemoryBlock>** FreeListIt = FreeLists.Find(Options);
1689 Если (!FreeListIt)
1691   Вызывает FreeLists.Add(Options, new TDoubleLinkedList<FMetalResourceHeap::MemoryBlock>())
1692   Вызывает UsedLists.Add(Options, new TDoubleLinkedList<FMetalResourceHeap::MemoryBlock>())
1695 Объявляет — auto& FreeList = FreeLists[Options];
1696 Объявляет — auto& UsedList = UsedLists[Options];
1699 Если (!FreeList->IsEmpty())
1701   Цикл — for (TDoubleLinkedList<FMetalResourceHeap::MemoryBlock>::TIterator It(FreeList->GetHead()); It; ++It)
1703     Объявляет — FMetalResourceHeap::MemoryBlock& Block = *It;
1704     Вызывает check(Block.Resource == nil)
1706     Объявляет — uint64 AlignedOffset = Align(Block.Offset, Alignment);
1707     Объявляет — uint64 WastedSpace = AlignedOffset - Block.Offset;
1709     Если (Block.Size >= (Size + WastedSpace))
1712       Если (Block.Size > Size)
1714         Объявляет — auto MidIt = SplitBlock(*FreeList, It, AlignedOffset, Size);
1715         Записывает в It значение MidIt
1719       Вызывает FreeList->RemoveNode(It.GetNode(), false)
1720       Вызывает UsedList->AddHead(It.GetNode())
1722       Вызывает DEC_MEMORY_STAT_BY(STAT_MetalHeapBufferUnusedMemory, (*It).Size)
1724       Возвращает It
1730 Объявляет — uint64 NewBlockSize = FMath::Max(Size, METALHEAP_DEFAULT_BLOCKSIZE);
1732 Объявляет — MTL::StorageMode StorageMode = (MTL::StorageMode)(((NS::UInteger)Options & MTL::ResourceStorageModeMask) >> MTL::ResourceStorageModeShift);
1733 Объявляет — MTL::CPUCacheMode CpuMode = (MTL::CPUCacheMode)(((NS::UInteger)Options & MTL::ResourceCpuCacheModeMask) >> MTL::ResourceCpuCacheModeShift);
1735 Объявляет — MTL::HeapDescriptor* HeapDesc = MTL::HeapDescriptor::alloc()->init();
1736 Вызывает check(HeapDesc)
1737 Вызывает HeapDesc->setSize(NewBlockSize)
1738 Вызывает HeapDesc->setStorageMode(StorageMode)
1739 Вызывает HeapDesc->setCpuCacheMode(CpuMode)
1740 Вызывает HeapDesc->setType(MTL::HeapTypePlacement)
1741 Вызывает HeapDesc->setHazardTrackingMode(MTL::HazardTrackingModeTracked)
1743 Объявляет — MTLHeapPtr BlockHeap = NS::TransferPtr(Device.GetDevice()->newHeap(HeapDesc));
1744 Вызывает HeapDesc->release()
1746 Объявляет — MemoryBlock NewBlock;
1747 Записывает в NewBlock.Heap значение BlockHeap
1748 Записывает в NewBlock.Offset значение 0
1749 Записывает в NewBlock.Size значение BlockHeap->size()
1750 Записывает в NewBlock.Resource значение nullptr
1751 Записывает в NewBlock.Options значение Options
1753 Вызывает FreeList->AddTail(NewBlock)
1755 Ветка препроцессора — #if STATS || ENABLE_LOW_LEVEL_MEM_TRACKER
1756   Вызывает MetalLLM::LogAllocHeap(BlockHeap.get())
1758 Вызывает INC_MEMORY_STAT_BY(STAT_MetalHeapBufferMemory, NewBlockSize)
1759 Вызывает INC_MEMORY_STAT_BY(STAT_MetalHeapBufferUnusedMemory, NewBlockSize)
1762 Возвращает FindOrAllocateBlock(Size, Alignment, Options)
```

<a id="sym-1167865"></a>

## FMetalResourceHeap::CreateBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1766 · function

```
FMetalBufferPtr FMetalResourceHeap::CreateBuffer(uint32 Size,uint32 Alignment,EBufferUsageFlags Flags,MTL::ResourceOptions Options,bool bForceUnique)
```

AST · строки 1766–1960

```
1768 Объявляет — static bool bSupportsHeaps = Device.SupportsFeature(EMetalFeaturesHeaps);
1769 Если (bSupportsHeaps)
1771   Объявляет — MTL::SizeAndAlign BufferSizeAndAlign = Device.GetDevice()->heapBufferSizeAndAlign(Size, Options);
1772   Записывает в Alignment значение FMath::Max((uint32)BufferSizeAndAlign.align, Alignment)
1774   Объявляет — uint32 BlockSize = Align(Size, Alignment);
1775   Объявляет — auto BlockIt = FindOrAllocateBlock(BlockSize, Alignment, Options);
1776   Объявляет — MemoryBlock& Block = *BlockIt;
1778   Вызывает check(Block.Resource == nil && Block.Size == BlockSize)
1779   Записывает в Block.Options значение Options
1781   Объявляет — FScopeLock ScopeLock(&InUseResourcesCS);
1783   Объявляет — uint32 HeapAllocationHandle = UINT32_MAX;
1785   Если (!InUseResourcesFreeList.IsEmpty())
1787     Вызывает InUseResourcesFreeList.Dequeue(HeapAllocationHandle)
1788     Записывает в InUseResources[HeapAllocationHandle] значение BlockIt
1790   Иначе
1792     Записывает в HeapAllocationHandle значение InUseResources.Add(BlockIt)
1796   Объявляет — FMetalBufferPtr Buffer = FMetalBufferPtr(new FMetalBuffer(Block.Heap->newBuffer(Size, Options, Block.Offset), NS::Range(0, Size), this));
1797   Вызывает check(Buffer->GetMTLBuffer() && Buffer->GetMTLBuffer())
1798   Вызывает AllocationHandlesLUT.Add(Buffer->GetMTLBuffer(), HeapAllocationHandle)
1800   Записывает в Block.Resource значение Buffer->GetMTLBuffer()
1802   Возвращает Buffer
1805 Объявляет — static bool bSupportsBufferSubAllocation = Device.SupportsFeature(EMetalFeaturesBufferSubAllocation);
1806 Обновляет bForceUnique операцией |= с (!bSupportsBufferSubAllocation && !bSupportsHeaps)
1808 Объявляет — uint32 Usage = EnumHasAnyFlags(Flags, BUF_Static) ? UsageStatic : UsageDynamic;
1810 Объявляет — FMetalBufferPtr Buffer = nullptr;
1811 Объявляет — uint32 BlockSize = Align(Size, Alignment);
1812 Объявляет — MTL::StorageMode StorageMode = (MTL::StorageMode)(((NS::UInteger)Options & MTL::ResourceStorageModeMask) >> MTL::ResourceStorageModeShift);
1813 Объявляет — MTL::CPUCacheMode CpuMode = (MTL::CPUCacheMode)(((NS::UInteger)Options & MTL::ResourceCpuCacheModeMask) >> MTL::ResourceCpuCacheModeShift);
1816 Вызывает check(CpuMode == MTL::CPUCacheModeDefaultCache)
1818 Вызывает check(GMetalMaxBucketSize <= 32 * 1024 * 1024)
1819 Если (BlockSize <= GMetalMaxBucketSize)
1821   Выбор ветви — switch (StorageMode)
1823     Ветка препроцессора — #if PLATFORM_MAC
1824       Ветка MTL::StorageModeManaged
1827         Вызывает check(Alignment == 256 || Alignment == 1024)
1828         Объявляет — FScopeLock Lock(&Mutex);
1831         Если (!bForceUnique && BlockSize <= HeapSizes[NumHeapSizes - 1])
1833           Объявляет — FMetalSubBufferLinear* Found = nullptr;
1834           Перебор — for (FMetalSubBufferLinear* Heap : ManagedSubHeaps)
1836             Если (Heap->CanAllocateSize(BlockSize))
1838               Записывает в Found значение Heap
1839               Выходит из ближайшего цикла или switch — break;
1842           Если (!Found)
1844             Записывает в Found значение new FMetalSubBufferLinear(Device, HeapAllocSizes[NumHeapSizes - 1], BufferOffsetAlignment, MTL::ResourceOptions((NS::UInteger)Options & (MTL::ResourceStorageModeMask|MTL::ResourceHazardTrackingModeMask)), Mutex)
1845             Вызывает ManagedSubHeaps.Add(Found)
1847           Вызывает check(Found)
1849           Возвращает Found->NewBuffer(BlockSize)
1851         Иначе
1853           Объявляет — MTL::Buffer* MTLBuffer = ManagedBuffers.CreatePooledResource(FRHICommandListExecutor::GetImmediateCommandList(), FMetalPooledBufferArgs(&Device, BlockSize, Flags, StorageMode, CpuMode));
1854           Записывает в Buffer значение FMetalBufferPtr(new FMetalBuffer(MTLBuffer, NS::Range(0, MTLBuffer->length()), this))
1856           Если (GMetalResourcePurgeInPool)
1858             Вызывает Buffer->GetMTLBuffer()->setPurgeableState(MTL::PurgeableStateNonVolatile)
1860           Вызывает DEC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, Buffer->GetLength())
1861           Вызывает DEC_MEMORY_STAT_BY(STAT_MetalPooledBufferUnusedMemory, Buffer->GetLength())
1862           Вызывает INC_MEMORY_STAT_BY(STAT_MetalPooledBufferMemory, Buffer->GetLength())
1864         Выходит из ближайшего цикла или switch — break;
1867     Ветка MTL::StorageModePrivate
1868     Ветка MTL::StorageModeShared
1870       Объявляет — AllocTypes Storage = StorageMode != MTL::StorageModePrivate ? AllocShared : AllocPrivate;
1871       Вызывает check(Alignment == 16 || Alignment == 64 || Alignment == 256 || Alignment == 1024)
1873       Объявляет — static bool bSupportsPrivateBufferSubAllocation = Device.SupportsFeature(EMetalFeaturesPrivateBufferSubAllocation);
1874       Если (!bForceUnique && BlockSize <= MagazineSizes[NumMagazineSizes - 1] && (Storage == AllocShared || bSupportsPrivateBufferSubAllocation))
1876         Объявляет — FScopeLock Lock(&Mutex);
1878         Объявляет — uint32 i = GetMagazineIndex(BlockSize);
1879         Объявляет — TArray<FMetalSubBufferMagazine*>& Heaps = SmallBuffers[Usage][Storage][i];
1881         Объявляет — FMetalSubBufferMagazine* Found = nullptr;
1882         Перебор — for (FMetalSubBufferMagazine* Heap : Heaps)
1884           Если (Heap->CanAllocateSize(BlockSize))
1886             Записывает в Found значение Heap
1887             Выходит из ближайшего цикла или switch — break;
1891         Если (!Found)
1893           Записывает в Found значение new FMetalSubBufferMagazine(Device, MagazineAllocSizes[i], MagazineSizes[i], MTL::ResourceOptions((NS::UInteger)Options & (MTL::ResourceStorageModeMask|MTL::ResourceHazardTrackingModeMask)))
1894           Вызывает SmallBuffers[Usage][Storage][i].Add(Found)
1896         Вызывает check(Found)
1898         Записывает в Buffer значение Found->NewBuffer()
1899         Вызывает check(Buffer)
1901       Иначе
1901         Если (!bForceUnique && BlockSize <= HeapSizes[NumHeapSizes - 1] && (Storage == AllocShared || bSupportsPrivateBufferSubAllocation))
1903           Объявляет — FScopeLock Lock(&Mutex);
1905           Объявляет — uint32 i = GetHeapIndex(BlockSize);
1906           Объявляет — TArray<FMetalSubBufferHeap*>& Heaps = BufferHeaps[Usage][Storage][i];
1908           Объявляет — FMetalSubBufferHeap* Found = nullptr;
1909           Перебор — for (FMetalSubBufferHeap* Heap : Heaps)
1911             Если (Heap->CanAllocateSize(BlockSize))
1913               Записывает в Found значение Heap
1914               Выходит из ближайшего цикла или switch — break;
1918           Если (!Found)
1920             Объявляет — uint32 MinAlign = PLATFORM_MAC ? 1024 : 64;
1921             Записывает в Found значение new FMetalSubBufferHeap(Device, HeapAllocSizes[i], MinAlign, MTL::ResourceOptions((NS::UInteger)Options & (MTL::ResourceStorageModeMask|MTL::ResourceHazardTrackingModeMask)), Mutex)
1922             Вызывает BufferHeaps[Usage][Storage][i].Add(Found)
1924           Вызывает check(Found)
1926           Записывает в Buffer значение Found->NewBuffer(BlockSize)
1927           Вызывает check(Buffer)
1929         Иначе
1931           Объявляет — FScopeLock Lock(&Mutex);
1932           Объявляет — MTL::Buffer* MTLBuffer = Buffers[Storage].CreatePooledResource(FRHICommandListExecutor::GetImmediateCommandList(), FMetalPooledBufferArgs(&Device, BlockSize, Flags, StorageMode, CpuMode));
1933           Записывает в Buffer значение FMetalBufferPtr(new FMetalBuffer(MTLBuffer, NS::Range(0, MTLBuffer->length()), this))
1935           Если (GMetalResourcePurgeInPool)
1937             Вызывает Buffer->GetMTLBuffer()->setPurgeableState(MTL::PurgeableStateNonVolatile)
1939           Вызывает DEC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, Buffer->GetLength())
1940           Вызывает DEC_MEMORY_STAT_BY(STAT_MetalPooledBufferUnusedMemory, Buffer->GetLength())
1941           Вызывает INC_MEMORY_STAT_BY(STAT_MetalPooledBufferMemory, Buffer->GetLength())
1943       Выходит из ближайшего цикла или switch — break;
1945     Ветка default
1947       Вызывает check(false)
1948       Выходит из ближайшего цикла или switch — break;
1952 Иначе
1954   Записывает в Buffer значение FMetalBufferPtr(new FMetalBuffer(Device.GetDevice()->newBuffer(BlockSize, Options), FMetalBuffer::FreePolicy::Owner))
1957 Вызывает METAL_DEBUG_OPTION(Device.ValidateIsInactiveBuffer(Buffer->GetMTLBuffer(), Buffer->GetRange()))
1958 Вызывает METAL_FATAL_ASSERT(Buffer, TEXT("Failed to create buffer of size %u and resource options %u"), Size, (uint32)Options)
1959 Возвращает Buffer
```

<a id="sym-1167866"></a>

## FMetalResourceHeap::ReleaseBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 1962 · function

```
void FMetalResourceHeap::ReleaseBuffer(FMetalBuffer * Buffer)
```

AST · строки 1962–2017

```
1964 Объявляет — MTL::Buffer* MTLBuffer = Buffer->GetMTLBuffer();
1965 Объявляет — MTL::StorageMode StorageMode = MTLBuffer->storageMode();
1967 Объявляет — FScopeLock ScopeLock(&InUseResourcesCS);
1969 Объявляет — auto It = AllocationHandlesLUT.Find(MTLBuffer);
1970 Если (It && *It != UINT32_MAX)
1972   Вызывает FreeBlock(*It)
1973   Вызывает AllocationHandlesLUT.Remove(MTLBuffer)
1975   Объявляет — static bool bSupportsHeaps = Device.SupportsFeature(EMetalFeaturesHeaps);
1976   Если (GMetalResourcePurgeOnDelete && !bSupportsHeaps)
1978     Вызывает MTLBuffer->setPurgeableState(MTL::PurgeableStateEmpty)
1980   Вызывает MTLBuffer->release()
1982 Иначе
1984   Объявляет — FScopeLock Lock(&Mutex);
1986   Вызывает INC_MEMORY_STAT_BY(STAT_MetalBufferUnusedMemory, Buffer->GetLength())
1987   Вызывает INC_MEMORY_STAT_BY(STAT_MetalPooledBufferUnusedMemory, Buffer->GetLength())
1988   Вызывает DEC_MEMORY_STAT_BY(STAT_MetalPooledBufferMemory, Buffer->GetLength())
1990   Если (GMetalResourcePurgeInPool)
1992     Вызывает MTLBuffer->setPurgeableState(MTL::PurgeableStateVolatile)
1995   Выбор ветви — switch (StorageMode)
1997     Ветка препроцессора — #if PLATFORM_MAC
1998       Ветка MTL::StorageModeManaged
2000         Вызывает ManagedBuffers.ReleasePooledResource(Buffer->GetMTLBuffer())
2001         Выходит из ближайшего цикла или switch — break;
2004     Ветка MTL::StorageModePrivate
2005     Ветка MTL::StorageModeShared
2007       Вызывает Buffers[(NS::UInteger)StorageMode].ReleasePooledResource(Buffer->GetMTLBuffer())
2008       Выходит из ближайшего цикла или switch — break;
2010     Ветка default
2012       Вызывает check(false)
2013       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1167867"></a>

## FMetalResourceHeap::CreateTexture

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 2019 · function

```
MTLTexturePtr FMetalResourceHeap::CreateTexture(MTL::TextureDescriptor * Desc,FMetalSurface * Surface)
```

AST · строки 2019–2079

```
2021 Вызывает LLM_SCOPE_METAL(ELLMTagMetal::Textures)
2022 Вызывает LLM_PLATFORM_SCOPE_METAL(ELLMTagMetal::Textures)
2024 Объявляет — static bool bSupportsHeaps = Device.SupportsFeature(EMetalFeaturesHeaps);
2025 Если (bSupportsHeaps)
2027   Объявляет — MTL::SizeAndAlign SizeAndAlign = Device.GetDevice()->heapTextureSizeAndAlign(Desc);
2028   Объявляет — uint32 Size = SizeAndAlign.size;
2029   Объявляет — uint32 Alignment = SizeAndAlign.align;
2030   Объявляет — uint32 BlockSize = Align(Size, Alignment);
2031   Объявляет — auto BlockIt = FindOrAllocateBlock(BlockSize, Alignment, Desc->resourceOptions());
2032   Объявляет — MemoryBlock& Block = *BlockIt;
2034   Вызывает check(Block.Resource == nil && Block.Size == BlockSize)
2035   Записывает в Block.Options значение Desc->resourceOptions()
2037   Объявляет — FScopeLock ScopeLock(&InUseResourcesCS);
2039   Объявляет — uint32 HeapAllocationHandle = UINT32_MAX;
2041   Если (!InUseResourcesFreeList.IsEmpty())
2043     Вызывает InUseResourcesFreeList.Dequeue(HeapAllocationHandle)
2044     Записывает в InUseResources[HeapAllocationHandle] значение BlockIt
2046   Иначе
2048     Записывает в HeapAllocationHandle значение InUseResources.Add(BlockIt)
2051   Вызывает check(HeapAllocationHandle != UINT32_MAX)
2053   Объявляет — MTLTexturePtr Texture = NS::TransferPtr(Block.Heap->newTexture(Desc,Block.Offset));
2054   Вызывает AllocationHandlesLUT.Add(Texture.get(), HeapAllocationHandle)
2056   Записывает в Block.Resource значение Texture.get()
2058   Возвращает Texture
2061 Объявляет — MTL::SizeAndAlign Res = Device.GetDevice()->heapTextureSizeAndAlign(Desc);
2062 Объявляет — MTLHeapPtr Heap = GetTextureHeap(Desc, Res);
2063 Если (Heap)
2065   Объявляет — MTLTexturePtr Texture = NS::TransferPtr(Heap->newTexture(Desc));
2066   Ветка препроцессора — #if STATS || ENABLE_LOW_LEVEL_MEM_TRACKER
2067     Вызывает MetalLLM::LogAllocTexture(Texture.get())
2069   Возвращает Texture
2071 Иначе
2071   Если (Desc->usage() & MTL::TextureUsageRenderTarget)
2073     Возвращает TargetPool.CreateTexture(Device, Desc)
2075   Иначе
2077     Возвращает TexturePool.CreateTexture(Device, Desc)
```

<a id="sym-1167868"></a>

## FMetalResourceHeap::ReleaseTexture

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 2081 · function

```
void FMetalResourceHeap::ReleaseTexture(FMetalSurface * Surface,MTLTexturePtr Texture)
```

AST · строки 2081–2102

```
2083 Объявляет — FScopeLock ScopeLock(&InUseResourcesCS);
2085 Если (Texture && !Texture->buffer() && !Texture->parentTexture())
2087   Объявляет — auto It = AllocationHandlesLUT.Find(Texture.get());
2088   Если (It && *It != UINT32_MAX)
2090     Вызывает FreeBlock(*It)
2091     Вызывает AllocationHandlesLUT.Remove(Texture.get())
2093   Иначе
2093     Если (Texture->usage() & MTL::TextureUsageRenderTarget)
2095       Вызывает TargetPool.ReleaseTexture(Texture)
2097     Иначе
2099       Вызывает TexturePool.ReleaseTexture(Texture)
```

<a id="sym-1167869"></a>

## FMetalResourceHeap::CreateAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 2105 · function

```
FMetalAccelerationStructure * FMetalResourceHeap::CreateAccelerationStructure(uint32 Size)
```

AST · строки 2105–2154

```
2107 Вызывает LLM_SCOPE_METAL(ELLMTagMetal::AccelerationStructures)
2108 Вызывает LLM_PLATFORM_SCOPE_METAL(ELLMTagMetal::AccelerationStructures)
2110 Объявляет — static bool bSupportsHeaps = Device.SupportsFeature(EMetalFeaturesHeaps);
2111 Вызывает check(bSupportsHeaps)
2113 Объявляет — MTLAccelerationStructurePtr AccelerationStructure;
2116 Объявляет — FScopeLock ScopeLock(&InUseResourcesCS);
2118 Объявляет — MTL::SizeAndAlign SizeAndAlign = Device.GetDevice()->heapAccelerationStructureSizeAndAlign(Size);
2119 Объявляет — uint32 ASStructSize = SizeAndAlign.size;
2120 Объявляет — uint32 ASStructAlignment = SizeAndAlign.align;
2122 Объявляет — uint32_t ResourceOptions = MTL::ResourceStorageModePrivate | MTL::ResourceHazardTrackingModeTracked;
2124 Объявляет — auto BlockIt = FindOrAllocateBlock(ASStructSize, ASStructAlignment, ResourceOptions);
2125 Объявляет — MemoryBlock& Block = *BlockIt;
2127 Вызывает check(Block.Resource == nil && Block.Size == ASStructSize)
2129 Объявляет — uint32 HeapAllocationHandle = UINT32_MAX;
2131 Если (!InUseResourcesFreeList.IsEmpty())
2133   Вызывает InUseResourcesFreeList.Dequeue(HeapAllocationHandle)
2134   Записывает в InUseResources[HeapAllocationHandle] значение BlockIt
2136 Иначе
2138   Записывает в HeapAllocationHandle значение InUseResources.Add(BlockIt)
2141 Вызывает check(HeapAllocationHandle != UINT32_MAX)
2143 Записывает в AccelerationStructure значение NS::TransferPtr(Block.Heap->newAccelerationStructure(ASStructSize, Block.Offset))
2145 Вызывает AllocationHandlesLUT.Add(AccelerationStructure.get(), HeapAllocationHandle)
2147 Записывает в Block.Resource значение AccelerationStructure.get()
2148 Записывает в Block.Options значение ResourceOptions
2151 Объявляет — FMetalAccelerationStructure* AS = new FMetalAccelerationStructure(AccelerationStructure, Size);
2153 Возвращает AS
```

<a id="sym-1167870"></a>

## FMetalResourceHeap::ReleaseAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 2156 · function

```
void FMetalResourceHeap::ReleaseAccelerationStructure(FMetalAccelerationStructure * AccelerationStructure)
```

AST · строки 2156–2176

```
2158 Если (AccelerationStructure)
2160   Объявляет — FScopeLock ScopeLock(&InUseResourcesCS);
2162   Объявляет — MTLAccelerationStructurePtr AS = AccelerationStructure->GetAccelerationStructure();
2163   Если (AS)
2165     Объявляет — auto It = AllocationHandlesLUT.Find(AS.get());
2166     Если (It && *It != UINT32_MAX)
2168       Вызывает FreeBlock(*It)
2169       Вызывает AllocationHandlesLUT.Remove(AS.get())
2173   Операция — delete AccelerationStructure
2174   Записывает в AccelerationStructure значение nullptr
```

<a id="sym-1167871"></a>

## FMetalResourceHeap::Compact

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 2179 · function

```
void FMetalResourceHeap::Compact(bool const bForce)
```

AST · строки 2179–2240

```
2181 Объявляет — FScopeLock Lock(&Mutex);
2182 Цикл — for (uint32 u = 0; u < NumUsageTypes; u++)
2184   Цикл — for (uint32 t = 0; t < NumAllocTypes; t++)
2186     Цикл — for (uint32 i = 0; i < NumMagazineSizes; i++)
2188       Цикл — for (auto It = SmallBuffers[u][t][i].CreateIterator(); It; ++It)
2190         Объявляет — FMetalSubBufferMagazine* Data = *It;
2191         Если (Data->NumCurrentAllocations() == 0 || bForce)
2193           Вызывает It.RemoveCurrent()
2194           Вызывает FMetalDynamicRHI::Get().DeferredDelete([Data](){ delete Data; })
2201     Объявляет — uint32 BytesCompacted = 0;
2202     Объявляет — uint32 const BytesToCompact = GMetalHeapBufferBytesToCompact;
2204     Цикл — for (uint32 i = 0; i < NumHeapSizes; i++)
2206       Цикл — for (auto It = BufferHeaps[u][t][i].CreateIterator(); It; ++It)
2208         Объявляет — FMetalSubBufferHeap* Data = *It;
2209         Если (Data->NumCurrentAllocations() == 0 || bForce)
2211           Вызывает It.RemoveCurrent()
2212           Вызывает FMetalDynamicRHI::Get().DeferredDelete([Data](){ delete Data; })
2221 Цикл — for(uint32 AllocTypeIndex = 0;AllocTypeIndex < NumAllocTypes;++AllocTypeIndex)
2223   Вызывает Buffers[AllocTypeIndex].DrainPool(bForce)
2226 Ветка препроцессора — #if PLATFORM_MAC
2227   Вызывает ManagedBuffers.DrainPool(bForce)
2228   Цикл — for (auto It = ManagedSubHeaps.CreateIterator(); It; ++It)
2230     Объявляет — FMetalSubBufferLinear* Data = *It;
2231     Если (Data->GetUsedSize() == 0 || bForce)
2233       Вызывает It.RemoveCurrent()
2234       Операция — delete Data
2238 Вызывает TexturePool.Drain(bForce)
2239 Вызывает TargetPool.Drain(bForce)
```

<a id="sym-1167872"></a>

## FMetalResourceHeap::Compact::__anon45b040860302

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 2194 · function

```
FMetalResourceHeap::Compact::__anon45b040860302()
```

Лямбда AST · строки 2194–2196

```
2194 Захват лямбды — [Data]
2195 Операция — delete Data
```

<a id="sym-1167873"></a>

## FMetalResourceHeap::Compact::__anon45b040860402

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 2212 · function

```
FMetalResourceHeap::Compact::__anon45b040860402()
```

Лямбда AST · строки 2212–2214

```
2212 Захват лямбды — [Data]
2213 Операция — delete Data
```

<a id="sym-1167874"></a>

## FMetalBufferPool::~FMetalBufferPool

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.cpp, строка 2265 · function

```
FMetalBufferPool::~FMetalBufferPool()
```

AST · строки 2265–2267

```
2266 Пустое тело функции.
```

<a id="sym-1167875"></a>

## FMetalPooledBufferArgs::FMetalPooledBufferArgs

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 18 · function

```
FMetalPooledBufferArgs::FMetalPooledBufferArgs()
```

AST · строки 18–18

```
18 Инициализирует — : Device(nullptr), Size(0), Flags(BUF_None), Storage(MTL::StorageModeShared), CpuCacheMode(MTL::CPUCacheModeDefaultCache)
18 Пустое тело функции.
```

<a id="sym-1167876"></a>

## FMetalPooledBufferArgs::FMetalPooledBufferArgs

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 20 · function

```
FMetalPooledBufferArgs::FMetalPooledBufferArgs(FMetalDevice * InDevice,uint32 InSize,EBufferUsageFlags InFlags,MTL::StorageMode InStorage,MTL::CPUCacheMode InCpuCacheMode=MTL::CPUCacheModeDefaultCache)
```

AST · строки 20–27

```
21 Инициализирует — : Device(InDevice) , Size(InSize) , Flags(InFlags) , Storage(InStorage) , CpuCacheMode(InCpuCacheMode)
26 Пустое тело функции.
```

<a id="sym-1167877"></a>

## IMetalBufferAllocator::ReleaseBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 39 · prototype

```
void IMetalBufferAllocator::ReleaseBuffer(FMetalBuffer * Buffer)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1167878"></a>

## FMetalSubBufferHeap::FMetalSubBufferHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 47 · prototype

```
FMetalSubBufferHeap::FMetalSubBufferHeap(FMetalDevice & MetalDevice,NS::UInteger Size,NS::UInteger Alignment,MTL::ResourceOptions,FCriticalSection & PoolMutex)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167783)

<a id="sym-1167879"></a>

## FMetalSubBufferHeap::~FMetalSubBufferHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 48 · prototype

```
FMetalSubBufferHeap::~FMetalSubBufferHeap()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167784)

<a id="sym-1167880"></a>

## FMetalSubBufferHeap::GetLabel

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 50 · prototype

```
NS::String * FMetalSubBufferHeap::GetLabel() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167788)

<a id="sym-1167881"></a>

## FMetalSubBufferHeap::GetDevice

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 51 · prototype

```
MTL::Device * FMetalSubBufferHeap::GetDevice() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167789)

<a id="sym-1167882"></a>

## FMetalSubBufferHeap::GetStorageMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 52 · prototype

```
MTL::StorageMode FMetalSubBufferHeap::GetStorageMode() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167790)

<a id="sym-1167883"></a>

## FMetalSubBufferHeap::GetCpuCacheMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 53 · prototype

```
MTL::CPUCacheMode FMetalSubBufferHeap::GetCpuCacheMode() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167791)

<a id="sym-1167884"></a>

## FMetalSubBufferHeap::GetSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 54 · prototype

```
NS::UInteger FMetalSubBufferHeap::GetSize() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167792)

<a id="sym-1167885"></a>

## FMetalSubBufferHeap::GetUsedSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 55 · prototype

```
NS::UInteger FMetalSubBufferHeap::GetUsedSize() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167793)

<a id="sym-1167886"></a>

## FMetalSubBufferHeap::MaxAvailableSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 56 · prototype

```
NS::UInteger FMetalSubBufferHeap::MaxAvailableSize() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167796)

<a id="sym-1167887"></a>

## FMetalSubBufferHeap::NumCurrentAllocations

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 57 · prototype

```
int64 FMetalSubBufferHeap::NumCurrentAllocations() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167794)

<a id="sym-1167888"></a>

## FMetalSubBufferHeap::CanAllocateSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 58 · prototype

```
bool FMetalSubBufferHeap::CanAllocateSize(NS::UInteger Size) const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167797)

<a id="sym-1167889"></a>

## FMetalSubBufferHeap::SetLabel

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 60 · prototype

```
void FMetalSubBufferHeap::SetLabel(const NS::String * label)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167795)

<a id="sym-1167890"></a>

## FMetalSubBufferHeap::NewBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 62 · prototype

```
FMetalBufferPtr FMetalSubBufferHeap::NewBuffer(NS::UInteger length)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167798)

<a id="sym-1167891"></a>

## FMetalSubBufferHeap::SetPurgeableState

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 63 · prototype

```
MTL::PurgeableState FMetalSubBufferHeap::SetPurgeableState(MTL::PurgeableState state)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167799)

<a id="sym-1167892"></a>

## FMetalSubBufferHeap::FreeRange

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 64 · prototype

```
void FMetalSubBufferHeap::FreeRange(NS::Range const & Range)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167786)

<a id="sym-1167893"></a>

## FMetalSubBufferHeap::ReleaseBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 66 · prototype

```
void FMetalSubBufferHeap::ReleaseBuffer(FMetalBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167787)

<a id="sym-1167894"></a>

## FMetalSubBufferHeap::SetOwner

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 68 · prototype

```
void FMetalSubBufferHeap::SetOwner(NS::Range const & Range,FMetalRHIBuffer * Owner,bool bIsSwap)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167785)

<a id="sym-1167895"></a>

## FMetalSubBufferHeap::Allocation::Allocation

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 73 · function

```
FMetalSubBufferHeap::Allocation::Allocation()
```

AST · строки 73–73

```
73 Инициализирует — : Range(0,0)
73 Пустое тело функции.
```

<a id="sym-1167896"></a>

## FMetalSubBufferLinear::FMetalSubBufferLinear

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 94 · prototype

```
FMetalSubBufferLinear::FMetalSubBufferLinear(FMetalDevice & MetalDevice,NS::UInteger Size,NS::UInteger Alignment,MTL::ResourceOptions,FCriticalSection & PoolMutex)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167800)

<a id="sym-1167897"></a>

## FMetalSubBufferLinear::~FMetalSubBufferLinear

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 95 · prototype

```
FMetalSubBufferLinear::~FMetalSubBufferLinear()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167801)

<a id="sym-1167898"></a>

## FMetalSubBufferLinear::GetLabel

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 97 · prototype

```
NS::String * FMetalSubBufferLinear::GetLabel() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167804)

<a id="sym-1167899"></a>

## FMetalSubBufferLinear::GetDevice

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 98 · prototype

```
MTL::Device * FMetalSubBufferLinear::GetDevice() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167805)

<a id="sym-1167900"></a>

## FMetalSubBufferLinear::GetStorageMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 99 · prototype

```
MTL::StorageMode FMetalSubBufferLinear::GetStorageMode() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167806)

<a id="sym-1167901"></a>

## FMetalSubBufferLinear::GetCpuCacheMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 100 · prototype

```
MTL::CPUCacheMode FMetalSubBufferLinear::GetCpuCacheMode() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167807)

<a id="sym-1167902"></a>

## FMetalSubBufferLinear::GetSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 101 · prototype

```
NS::UInteger FMetalSubBufferLinear::GetSize() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167808)

<a id="sym-1167903"></a>

## FMetalSubBufferLinear::GetUsedSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 102 · prototype

```
NS::UInteger FMetalSubBufferLinear::GetUsedSize() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167809)

<a id="sym-1167904"></a>

## FMetalSubBufferLinear::CanAllocateSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 103 · prototype

```
bool FMetalSubBufferLinear::CanAllocateSize(NS::UInteger Size) const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167811)

<a id="sym-1167905"></a>

## FMetalSubBufferLinear::SetLabel

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 105 · prototype

```
void FMetalSubBufferLinear::SetLabel(const NS::String * label)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167810)

<a id="sym-1167906"></a>

## FMetalSubBufferLinear::NewBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 107 · prototype

```
FMetalBufferPtr FMetalSubBufferLinear::NewBuffer(NS::UInteger length)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167812)

<a id="sym-1167907"></a>

## FMetalSubBufferLinear::SetPurgeableState

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 108 · prototype

```
MTL::PurgeableState FMetalSubBufferLinear::SetPurgeableState(MTL::PurgeableState state)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167813)

<a id="sym-1167908"></a>

## FMetalSubBufferLinear::FreeRange

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 109 · prototype

```
void FMetalSubBufferLinear::FreeRange(NS::Range const & Range)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167802)

<a id="sym-1167909"></a>

## FMetalSubBufferLinear::ReleaseBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 111 · prototype

```
void FMetalSubBufferLinear::ReleaseBuffer(FMetalBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167803)

<a id="sym-1167910"></a>

## FMetalSubBufferMagazine::FMetalSubBufferMagazine

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 126 · prototype

```
FMetalSubBufferMagazine::FMetalSubBufferMagazine(FMetalDevice & MetalDevice,NS::UInteger Size,NS::UInteger ChunkSize,MTL::ResourceOptions)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167814)

<a id="sym-1167911"></a>

## FMetalSubBufferMagazine::~FMetalSubBufferMagazine

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 127 · prototype

```
FMetalSubBufferMagazine::~FMetalSubBufferMagazine()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167815)

<a id="sym-1167912"></a>

## FMetalSubBufferMagazine::GetLabel

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 129 · prototype

```
NS::String * FMetalSubBufferMagazine::GetLabel() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167818)

<a id="sym-1167913"></a>

## FMetalSubBufferMagazine::GetDevice

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 130 · prototype

```
MTL::Device * FMetalSubBufferMagazine::GetDevice() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167819)

<a id="sym-1167914"></a>

## FMetalSubBufferMagazine::GetStorageMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 131 · prototype

```
MTL::StorageMode FMetalSubBufferMagazine::GetStorageMode() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167820)

<a id="sym-1167915"></a>

## FMetalSubBufferMagazine::GetCpuCacheMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 132 · prototype

```
MTL::CPUCacheMode FMetalSubBufferMagazine::GetCpuCacheMode() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167821)

<a id="sym-1167916"></a>

## FMetalSubBufferMagazine::GetSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 133 · prototype

```
NS::UInteger FMetalSubBufferMagazine::GetSize() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167822)

<a id="sym-1167917"></a>

## FMetalSubBufferMagazine::GetUsedSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 134 · prototype

```
NS::UInteger FMetalSubBufferMagazine::GetUsedSize() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167823)

<a id="sym-1167918"></a>

## FMetalSubBufferMagazine::GetFreeSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 135 · prototype

```
NS::UInteger FMetalSubBufferMagazine::GetFreeSize() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167824)

<a id="sym-1167919"></a>

## FMetalSubBufferMagazine::NumCurrentAllocations

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 136 · prototype

```
int64 FMetalSubBufferMagazine::NumCurrentAllocations() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167825)

<a id="sym-1167920"></a>

## FMetalSubBufferMagazine::CanAllocateSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 137 · prototype

```
bool FMetalSubBufferMagazine::CanAllocateSize(NS::UInteger Size) const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167826)

<a id="sym-1167921"></a>

## FMetalSubBufferMagazine::SetLabel

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 139 · prototype

```
void FMetalSubBufferMagazine::SetLabel(const NS::String * label)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167827)

<a id="sym-1167922"></a>

## FMetalSubBufferMagazine::FreeRange

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 140 · prototype

```
void FMetalSubBufferMagazine::FreeRange(NS::Range const & Range)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167816)

<a id="sym-1167923"></a>

## FMetalSubBufferMagazine::ReleaseBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 142 · prototype

```
void FMetalSubBufferMagazine::ReleaseBuffer(FMetalBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167817)

<a id="sym-1167924"></a>

## FMetalSubBufferMagazine::NewBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 144 · prototype

```
FMetalBufferPtr FMetalSubBufferMagazine::NewBuffer()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167828)

<a id="sym-1167925"></a>

## FMetalSubBufferMagazine::SetPurgeableState

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 145 · prototype

```
MTL::PurgeableState FMetalSubBufferMagazine::SetPurgeableState(MTL::PurgeableState state)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167829)

<a id="sym-1167926"></a>

## FMetalRingBufferRef::FMetalRingBufferRef

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 160 · prototype

```
FMetalRingBufferRef::FMetalRingBufferRef(FMetalDevice & InDevice,FMetalBufferPtr Buf)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167830)

<a id="sym-1167927"></a>

## FMetalRingBufferRef::~FMetalRingBufferRef

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 161 · prototype

```
FMetalRingBufferRef::~FMetalRingBufferRef()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167831)

<a id="sym-1167928"></a>

## FMetalRingBufferRef::SetLastRead

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 163 · function

```
void FMetalRingBufferRef::SetLastRead(uint64 Read)
```

AST · строки 163–163

```
163 Вызывает FPlatformAtomics::InterlockedExchange((int64*)&LastRead, Read)
```

<a id="sym-1167929"></a>

## FMetalRingBufferRef::GetBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 165 · function

```
FMetalBufferPtr FMetalRingBufferRef::GetBuffer()
```

AST · строки 165–168

```
167 Возвращает Buffer
```

<a id="sym-1167930"></a>

## FMetalRingBufferRef::GetMTLBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 170 · function

```
MTL::Buffer * FMetalRingBufferRef::GetMTLBuffer()
```

AST · строки 170–173

```
172 Возвращает Buffer ? Buffer->GetMTLBuffer() : nullptr
```

<a id="sym-1167931"></a>

## FMetalSubBufferRing::FMetalSubBufferRing

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 186 · prototype

```
FMetalSubBufferRing::FMetalSubBufferRing(FMetalDevice & MetalDevice,NS::UInteger Size,NS::UInteger Alignment,MTL::ResourceOptions Options)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167832)

<a id="sym-1167932"></a>

## FMetalSubBufferRing::~FMetalSubBufferRing

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 187 · prototype

```
FMetalSubBufferRing::~FMetalSubBufferRing()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167833)

<a id="sym-1167933"></a>

## FMetalSubBufferRing::GetDevice

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 189 · prototype

```
MTL::Device * FMetalSubBufferRing::GetDevice() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167834)

<a id="sym-1167934"></a>

## FMetalSubBufferRing::GetStorageMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 190 · prototype

```
MTL::StorageMode FMetalSubBufferRing::GetStorageMode() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167835)

<a id="sym-1167935"></a>

## FMetalSubBufferRing::GetCpuCacheMode

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 191 · prototype

```
MTL::CPUCacheMode FMetalSubBufferRing::GetCpuCacheMode() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167836)

<a id="sym-1167936"></a>

## FMetalSubBufferRing::GetSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 192 · prototype

```
NS::UInteger FMetalSubBufferRing::GetSize() const
```

[Разбор связанной реализации](symbols-1168.md#sym-1167837)

<a id="sym-1167937"></a>

## FMetalSubBufferRing::NewBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 194 · prototype

```
FMetalBufferPtr FMetalSubBufferRing::NewBuffer(NS::UInteger Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167838)

<a id="sym-1167938"></a>

## FMetalSubBufferRing::ReleaseBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 195 · function

```
void FMetalSubBufferRing::ReleaseBuffer(FMetalBuffer * Buffer)
```

Границы Ctags · строки 195–196

```
196 Пустое тело функции.
```

<a id="sym-1167939"></a>

## FMetalSubBufferRing::Shrink

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 199 · prototype

```
void FMetalSubBufferRing::Shrink()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167839)

Комментарий исходника

```
Tries to shrink the ring-buffer back toward its initial size, but not smaller.
```

<a id="sym-1167940"></a>

## FMetalSubBufferRing::Commit

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 202 · prototype

```
void FMetalSubBufferRing::Commit(FMetalCommandBuffer * CmdBuffer)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167841)

Комментарий исходника

```
Commits a completion handler to the cmd-buffer to release the processed range
```

<a id="sym-1167941"></a>

## FMetalSubBufferRing::Submit

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 206 · prototype

```
void FMetalSubBufferRing::Submit()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167840)

Комментарий исходника

```
Submits all outstanding writes to the GPU, coalescing the updates into a single contiguous range.
```

<a id="sym-1167942"></a>

## FMetalBufferPoolPolicyData::GetPoolBucketIndex

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 269 · prototype

```
uint32 FMetalBufferPoolPolicyData::GetPoolBucketIndex(CreationArguments Args)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167843)

Комментарий исходника

```
Get the pool bucket index from the size
@param Size the number of bytes for the resource
@returns The bucket index.
```

<a id="sym-1167943"></a>

## FMetalBufferPoolPolicyData::GetPoolBucketSize

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 275 · prototype

```
uint32 FMetalBufferPoolPolicyData::GetPoolBucketSize(uint32 Bucket)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167844)

Комментарий исходника

```
Get the pool bucket size from the index
@param Bucket the bucket index
@returns The bucket size.
```

<a id="sym-1167944"></a>

## FMetalBufferPoolPolicyData::CreateResource

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 281 · prototype

```
MTL::Buffer * FMetalBufferPoolPolicyData::CreateResource(FRHICommandListBase & RHICmdList,CreationArguments Args)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167845)

Комментарий исходника

```
Creates the resource
@param Args The buffer size in bytes.
@returns A suitably sized buffer or NULL on failure.
```

<a id="sym-1167945"></a>

## FMetalBufferPoolPolicyData::GetCreationArguments

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 287 · prototype

```
CreationArguments FMetalBufferPoolPolicyData::GetCreationArguments(MTL::Buffer * Resource)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167846)

Комментарий исходника

```
Gets the arguments used to create resource
@param Resource The buffer to get data for.
@returns The arguments used to create the buffer.
```

<a id="sym-1167946"></a>

## FMetalBufferPoolPolicyData::FreeResource

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 292 · prototype

```
void FMetalBufferPoolPolicyData::FreeResource(MTL::Buffer * Resource)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167847)

Комментарий исходника

```
Frees the resource
@param Resource The buffer to prepare for release from the pool permanently.
```

<a id="sym-1167947"></a>

## FMetalBufferPool::~FMetalBufferPool

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 305 · prototype

```
FMetalBufferPool::~FMetalBufferPool()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167874)

Комментарий исходника

```
Destructor
```

<a id="sym-1167948"></a>

## FMetalTexturePool::GetTypeHash

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 318 · function

```
uint32 FMetalTexturePool::GetTypeHash(Descriptor const & Other)
```

AST · строки 318–331

```
320 Объявляет — uint32 Hash = GetTypeHash((uint64)Other.textureType);
321 Записывает в Hash значение HashCombine(Hash, GetTypeHash((uint64)Other.pixelFormat))
322 Записывает в Hash значение HashCombine(Hash, GetTypeHash((uint64)Other.usage))
323 Записывает в Hash значение HashCombine(Hash, GetTypeHash((uint64)Other.width))
324 Записывает в Hash значение HashCombine(Hash, GetTypeHash((uint64)Other.height))
325 Записывает в Hash значение HashCombine(Hash, GetTypeHash((uint64)Other.depth))
326 Записывает в Hash значение HashCombine(Hash, GetTypeHash((uint64)Other.mipmapLevelCount))
327 Записывает в Hash значение HashCombine(Hash, GetTypeHash((uint64)Other.sampleCount))
328 Записывает в Hash значение HashCombine(Hash, GetTypeHash((uint64)Other.arrayLength))
329 Записывает в Hash значение HashCombine(Hash, GetTypeHash((uint64)Other.resourceOptions))
330 Возвращает Hash
```

<a id="sym-1167949"></a>

## FMetalTexturePool::Descriptor::operator <

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 333 · function

```
bool FMetalTexturePool::Descriptor::operator <(Descriptor const & Other) const
```

AST · строки 333–349

```
335 Если (this != &Other)
337   Возвращает (textureType < Other.textureType || pixelFormat < Other.pixelFormat || width < Other.width || height < Other.height || depth < Other.depth || mipmapLevelCount < Other.mipmapLevelCount || sampleCount < Other.sampleCount || arrayLength < Other.arrayLength || resourceOptions < Other.resourceOptions || usage < Other.usage)
348 Возвращает false
```

<a id="sym-1167950"></a>

## FMetalTexturePool::Descriptor::operator ==

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 351 · function

```
bool FMetalTexturePool::Descriptor::operator ==(Descriptor const & Other) const
```

AST · строки 351–367

```
353 Если (this != &Other)
355   Возвращает (textureType == Other.textureType && pixelFormat == Other.pixelFormat && width == Other.width && height == Other.height && depth == Other.depth && mipmapLevelCount == Other.mipmapLevelCount && sampleCount == Other.sampleCount && arrayLength == Other.arrayLength && resourceOptions == Other.resourceOptions && usage == Other.usage)
366 Возвращает true
```

<a id="sym-1167951"></a>

## FMetalTexturePool::FMetalTexturePool

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 382 · prototype

```
FMetalTexturePool::FMetalTexturePool(FCriticalSection & PoolMutex)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167848)

<a id="sym-1167952"></a>

## FMetalTexturePool::~FMetalTexturePool

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 383 · prototype

```
FMetalTexturePool::~FMetalTexturePool()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167849)

<a id="sym-1167953"></a>

## FMetalTexturePool::CreateTexture

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 385 · prototype

```
MTLTexturePtr FMetalTexturePool::CreateTexture(FMetalDevice & Device,MTL::TextureDescriptor * Desc)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167850)

<a id="sym-1167954"></a>

## FMetalTexturePool::ReleaseTexture

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 386 · prototype

```
void FMetalTexturePool::ReleaseTexture(MTLTexturePtr Texture)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167851)

<a id="sym-1167955"></a>

## FMetalTexturePool::Drain

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 388 · prototype

```
void FMetalTexturePool::Drain(bool const bForce)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167852)

<a id="sym-1167956"></a>

## FMetalResourceHeap::FMetalResourceHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 460 · prototype

```
FMetalResourceHeap::FMetalResourceHeap(FMetalDevice & MetalDevice)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167853)

<a id="sym-1167957"></a>

## FMetalResourceHeap::~FMetalResourceHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 461 · prototype

```
FMetalResourceHeap::~FMetalResourceHeap()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167854)

<a id="sym-1167958"></a>

## FMetalResourceHeap::Init

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 463 · prototype

```
void FMetalResourceHeap::Init(FMetalCommandQueue & Queue)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167855)

<a id="sym-1167959"></a>

## FMetalResourceHeap::CreateBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 465 · prototype

```
FMetalBufferPtr FMetalResourceHeap::CreateBuffer(uint32 Size,uint32 Alignment,EBufferUsageFlags Flags,MTL::ResourceOptions Options,bool bForceUnique=false)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167865)

<a id="sym-1167960"></a>

## FMetalResourceHeap::CreateTexture

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 466 · prototype

```
MTLTexturePtr FMetalResourceHeap::CreateTexture(MTL::TextureDescriptor * Desc,FMetalSurface * Surface)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167867)

<a id="sym-1167961"></a>

## FMetalResourceHeap::ReleaseBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 468 · prototype

```
void FMetalResourceHeap::ReleaseBuffer(FMetalBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167866)

<a id="sym-1167962"></a>

## FMetalResourceHeap::ReleaseTexture

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 469 · prototype

```
void FMetalResourceHeap::ReleaseTexture(FMetalSurface * Surface,MTLTexturePtr Texture)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167868)

<a id="sym-1167963"></a>

## FMetalResourceHeap::CreateAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 472 · prototype

```
FMetalAccelerationStructure * FMetalResourceHeap::CreateAccelerationStructure(uint32 Size)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167869)

<a id="sym-1167964"></a>

## FMetalResourceHeap::ReleaseAccelerationStructure

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 473 · prototype

```
void FMetalResourceHeap::ReleaseAccelerationStructure(FMetalAccelerationStructure * AccelerationStructure)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167870)

<a id="sym-1167965"></a>

## FMetalResourceHeap::Compact

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 476 · prototype

```
void FMetalResourceHeap::Compact(bool const bForce)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167871)

<a id="sym-1167966"></a>

## FMetalResourceHeap::GetMagazineIndex

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 479 · prototype

```
uint32 FMetalResourceHeap::GetMagazineIndex(uint32 Size)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167856)

<a id="sym-1167967"></a>

## FMetalResourceHeap::GetHeapIndex

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 480 · prototype

```
uint32 FMetalResourceHeap::GetHeapIndex(uint32 Size)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167857)

<a id="sym-1167968"></a>

## FMetalResourceHeap::TextureSizeToIndex

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 481 · prototype

```
TextureHeapSize FMetalResourceHeap::TextureSizeToIndex(uint32 Size)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167858)

<a id="sym-1167969"></a>

## FMetalResourceHeap::GetTextureHeap

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 483 · prototype

```
MTLHeapPtr FMetalResourceHeap::GetTextureHeap(MTL::TextureDescriptor * Desc,MTL::SizeAndAlign Size)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167859)

<a id="sym-1167970"></a>

## FMetalResourceHeap::MergeBlocks

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 539 · prototype

```
FMetalListIterator FMetalResourceHeap::MergeBlocks(TDoubleLinkedList<FMetalResourceHeap::MemoryBlock> & List,FMetalListIterator BlockItA,FMetalListIterator BlockItB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1167971"></a>

## FMetalResourceHeap::FreeBlock

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 540 · prototype

```
void FMetalResourceHeap::FreeBlock(const uint32 ResourceAllocationHandle)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167862)

<a id="sym-1167972"></a>

## FMetalResourceHeap::FindOrAllocateBlock

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 541 · prototype

```
FMetalListIterator FMetalResourceHeap::FindOrAllocateBlock(uint32 Size,uint32 Alignment,MTL::ResourceOptions Options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1167973"></a>

## FMetalResourceHeap::SplitBlock

Source/Runtime/Apple/MetalRHI/Private/MetalBuffer.h, строка 542 · prototype

```
FMetalListIterator FMetalResourceHeap::SplitBlock(TDoubleLinkedList<FMetalResourceHeap::MemoryBlock> & List,FMetalListIterator BlockIt,const uint64 Offset,const uint32 Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1167974"></a>

## FMetalCaptureManager::FMetalCaptureManager

Source/Runtime/Apple/MetalRHI/Private/MetalCaptureManager.cpp, строка 9 · function

```
FMetalCaptureManager::FMetalCaptureManager(MTL::Device * InDevice,FMetalCommandQueue & InQueue)
```

AST · строки 9–40

```
10 Инициализирует — : Device(InDevice) , Queue(InQueue)
13 Записывает в GMetalSupportsCaptureManager значение true
15 Объявляет — MTL::CaptureManager* Manager = MTL::CaptureManager::sharedCaptureManager();
16 Вызывает Manager->setDefaultCaptureScope(Manager->newCaptureScope(Device))
17 Вызывает Manager->defaultCaptureScope()->setLabel(NS::String::string("1 Frame", NS::UTF8StringEncoding))
19 Объявляет — FMetalCaptureScope DefaultScope;
20 Записывает в DefaultScope.MTLScope значение Manager->defaultCaptureScope()
21 Записывает в DefaultScope.Type значение EMetalCaptureTypePresent
22 Записывает в DefaultScope.StepCount значение 1
23 Записывает в DefaultScope.LastTrigger значение 0
24 Вызывает ActiveScopes.Add(DefaultScope)
25 Вызывает DefaultScope.MTLScope->beginScope()
27 Объявляет — uint32 PresentStepCounts[] = {2, 5, 10, 15, 30, 60, 90, 120};
28 Цикл — for (uint32 i = 0; i < (sizeof(PresentStepCounts) / sizeof(uint32)); i++)
30   Объявляет — FMetalCaptureScope Scope;
31   Записывает в Scope.MTLScope значение Manager->newCaptureScope(Device)
32   Объявляет — FString Label = FString::Printf(TEXT("%u Frames"), PresentStepCounts[i]);
33   Вызывает Scope.MTLScope->setLabel(FStringToNSString(Label))
34   Записывает в Scope.Type значение EMetalCaptureTypePresent
35   Записывает в Scope.StepCount значение PresentStepCounts[i]
36   Записывает в Scope.LastTrigger значение 0
37   Вызывает ActiveScopes.Add(Scope)
38   Вызывает Scope.MTLScope->beginScope()
```

<a id="sym-1167975"></a>

## FMetalCaptureManager::~FMetalCaptureManager

Source/Runtime/Apple/MetalRHI/Private/MetalCaptureManager.cpp, строка 42 · function

```
FMetalCaptureManager::~FMetalCaptureManager()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1167976"></a>

## FMetalCaptureManager::PresentFrame

Source/Runtime/Apple/MetalRHI/Private/MetalCaptureManager.cpp, строка 46 · function

```
void FMetalCaptureManager::PresentFrame(uint32 FrameNumber)
```

AST · строки 46–74

```
48 Если (GMetalSupportsCaptureManager)
50   Перебор — for (FMetalCaptureScope& Scope : ActiveScopes)
52     Объявляет — uint32 Diff = 0;
53     Если (FrameNumber > Scope.LastTrigger)
55       Записывает в Diff значение FrameNumber - Scope.LastTrigger
57     Иначе
59       Записывает в Diff значение (UINT32_MAX - Scope.LastTrigger) + FrameNumber
62     Если (Diff >= Scope.StepCount)
64       Вызывает Scope.MTLScope->endScope()
65       Вызывает Scope.MTLScope->beginScope()
66       Записывает в Scope.LastTrigger значение FrameNumber
70 Иначе
72   Вызывает Queue.InsertDebugCaptureBoundary()
```

<a id="sym-1167977"></a>

## FMetalCaptureManager::BeginCapture

Source/Runtime/Apple/MetalRHI/Private/MetalCaptureManager.cpp, строка 76 · function

```
void FMetalCaptureManager::BeginCapture(void)
```

AST · строки 76–82

```
78 Если (GMetalSupportsCaptureManager)
80   Вызывает MTL::CaptureManager::sharedCaptureManager()->startCapture(Device)
```

<a id="sym-1167978"></a>

## FMetalCaptureManager::EndCapture

Source/Runtime/Apple/MetalRHI/Private/MetalCaptureManager.cpp, строка 84 · function

```
void FMetalCaptureManager::EndCapture(void)
```

AST · строки 84–90

```
86 Если (GMetalSupportsCaptureManager)
88   Вызывает MTL::CaptureManager::sharedCaptureManager()->stopCapture()
```

<a id="sym-1167979"></a>

## FMetalCaptureManager::FMetalCaptureManager

Source/Runtime/Apple/MetalRHI/Private/MetalCaptureManager.h, строка 12 · prototype

```
FMetalCaptureManager::FMetalCaptureManager(MTL::Device * Device,FMetalCommandQueue & Queue)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167974)

<a id="sym-1167980"></a>

## FMetalCaptureManager::~FMetalCaptureManager

Source/Runtime/Apple/MetalRHI/Private/MetalCaptureManager.h, строка 13 · prototype

```
FMetalCaptureManager::~FMetalCaptureManager()
```

[Разбор связанной реализации](symbols-1168.md#sym-1167975)

<a id="sym-1167981"></a>

## FMetalCaptureManager::PresentFrame

Source/Runtime/Apple/MetalRHI/Private/MetalCaptureManager.h, строка 16 · prototype

```
void FMetalCaptureManager::PresentFrame(uint32 FrameNumber)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167976)

Комментарий исходника

```
Called by the MetalRHI code to trigger the provided capture scopes visible in Xcode.
```

<a id="sym-1167982"></a>

## FMetalCaptureManager::BeginCapture

Source/Runtime/Apple/MetalRHI/Private/MetalCaptureManager.h, строка 20 · prototype

```
void FMetalCaptureManager::BeginCapture(void)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167977)

Комментарий исходника

```
Programmatic captures without an Xcode capture scope.
Use them to instrument the code manually to debug issues.
```

<a id="sym-1167983"></a>

## FMetalCaptureManager::EndCapture

Source/Runtime/Apple/MetalRHI/Private/MetalCaptureManager.h, строка 21 · prototype

```
void FMetalCaptureManager::EndCapture(void)
```

[Разбор связанной реализации](symbols-1168.md#sym-1167978)

<a id="sym-1167984"></a>

## FMetalCommandBuffer::FMetalCommandBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandBuffer.h, строка 15 · function

```
FMetalCommandBuffer::FMetalCommandBuffer(MTL::CommandBuffer * InCommandBuffer,FMetalCommandQueue & Queue)
```

AST · строки 15–20

```
16 Инициализирует — : EventStream(Queue.GetProfilerQueue())
18 Записывает в CommandBuffer значение InCommandBuffer
19 Вызывает CommandBuffer->retain()
```

<a id="sym-1167985"></a>

## FMetalCommandBuffer::~FMetalCommandBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandBuffer.h, строка 22 · function

```
FMetalCommandBuffer::~FMetalCommandBuffer()
```

Передаёт управление CommandBuffer->release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает CommandBuffer->release()
```

<a id="sym-1167986"></a>

## FMetalCommandBuffer::GetMTLCmdBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandBuffer.h, строка 27 · function

```
MTL::CommandBuffer * & FMetalCommandBuffer::GetMTLCmdBuffer()
```

Границы Ctags · строки 27–27

```
27 Возвращает CommandBuffer
```

<a id="sym-1167987"></a>

## FMetalCommandBuffer::BeginBreadcrumb

Source/Runtime/Apple/MetalRHI/Private/MetalCommandBuffer.h, строка 30 · function

```
void FMetalCommandBuffer::BeginBreadcrumb(FMetalBreadcrumbInstance * Instance)
```

AST · строки 30–37

```
32 Объявляет — FMetalBreadcrumbTrackerObject TrackerObject;
33 Записывает в TrackerObject.Type значение EMetalBreadcrumbTrackerType::Begin
34 Записывает в TrackerObject.CmdBuffer значение this
35 Записывает в TrackerObject.Instance значение Instance
36 Вызывает BreadcrumbTrackerStream.Add(TrackerObject)
```

<a id="sym-1167988"></a>

## FMetalCommandBuffer::EndBreadcrumb

Source/Runtime/Apple/MetalRHI/Private/MetalCommandBuffer.h, строка 39 · function

```
void FMetalCommandBuffer::EndBreadcrumb(FMetalBreadcrumbInstance * Instance)
```

AST · строки 39–46

```
41 Объявляет — FMetalBreadcrumbTrackerObject TrackerObject;
42 Записывает в TrackerObject.Type значение EMetalBreadcrumbTrackerType::End
43 Записывает в TrackerObject.CmdBuffer значение this
44 Записывает в TrackerObject.Instance значение Instance
45 Вызывает BreadcrumbTrackerStream.Add(TrackerObject)
```

<a id="sym-1167989"></a>

## FMetalCommandBuffer::AddCounterSample

Source/Runtime/Apple/MetalRHI/Private/MetalCommandBuffer.h, строка 49 · function

```
void FMetalCommandBuffer::AddCounterSample(FMetalCounterSamplePtr CounterSample)
```

AST · строки 49–65

```
51 Если (!CounterSample)
53   Завершает вызов без значения
56 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
57   Объявляет — FMetalBreadcrumbTrackerObject TrackerObject;
58   Записывает в TrackerObject.Type значение EMetalBreadcrumbTrackerType::Encode
59   Записывает в TrackerObject.CmdBuffer значение this
60   Записывает в TrackerObject.CounterSample значение CounterSample
61   Вызывает BreadcrumbTrackerStream.Add(TrackerObject)
64 Вызывает CounterSamples.Add(CounterSample)
```

<a id="sym-1167990"></a>

## FMetalCommandBuffer::SetBeginWorkTimestamp

Source/Runtime/Apple/MetalRHI/Private/MetalCommandBuffer.h, строка 67 · function

```
void FMetalCommandBuffer::SetBeginWorkTimestamp(uint64_t * Timestamp)
```

Выполняет присваивание BeginWorkTimestamp из Timestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в BeginWorkTimestamp значение Timestamp
```

<a id="sym-1167991"></a>

## FMetalCommandBuffer::SetEndWorkTimestamp

Source/Runtime/Apple/MetalRHI/Private/MetalCommandBuffer.h, строка 72 · function

```
void FMetalCommandBuffer::SetEndWorkTimestamp(uint64_t * Timestamp)
```

Выполняет присваивание EndWorkTimestamp из Timestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в EndWorkTimestamp значение Timestamp
```

<a id="sym-1167992"></a>

## FMetalCommandBuffer::EmplaceProfilerEvent

Source/Runtime/Apple/MetalRHI/Private/MetalCommandBuffer.h, строка 78 · function

```
TEventType & FMetalCommandBuffer::EmplaceProfilerEvent(TArgs &&...Args)
```

Границы Ctags · строки 78–90

```
80 Объявляет — TEventType& Data = EventStream.Emplace<TEventType>(Forward<TArgs>(Args)...);
82 Если (std::is_same_v<UE::RHI::GPUProfiler::FEvent::FBeginWork, TEventType>)
85   Вызывает BeginEvents.Add(&Data)
89 Возвращает Data
```

<a id="sym-1167993"></a>

## FMetalCommandBuffer::FlushProfilerEvents

Source/Runtime/Apple/MetalRHI/Private/MetalCommandBuffer.h, строка 92 · function

```
void FMetalCommandBuffer::FlushProfilerEvents(UE::RHI::GPUProfiler::FEventStream & Destination,uint64 CPUTimestamp)
```

AST · строки 92–100

```
94 Перебор — for (UE::RHI::GPUProfiler::FEvent::FBeginWork* BeginEvent : BeginEvents)
96   Записывает в BeginEvent->CPUTimestamp значение CPUTimestamp
98 Вызывает BeginEvents.Reset()
99 Вызывает Destination.Append(MoveTemp(EventStream))
```

<a id="sym-1167994"></a>

## FMetalCommandData::ToString

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 34 · function

```
FString FMetalCommandData::ToString() const
```

AST · строки 34–65

```
36 Объявляет — FString Result;
37 Если ((uint32)CommandType < (uint32)FMetalCommandData::Type::Num)
39   Записывает в Result значение GMetalCommandDataTypeName[(uint32)CommandType]
40   Выбор ветви — switch(CommandType)
42     Ветка FMetalCommandData::Type::DrawPrimitive
43       Обновляет Result операцией += с FString::Printf(TEXT(" BaseInstance: %u InstanceCount: %u VertexCount: %u VertexStart: %u"), Draw.baseInstance, Draw.instanceCount, Draw.vertexCount, Draw.vertexStart)
44       Выходит из ближайшего цикла или switch — break;
45     Ветка FMetalCommandData::Type::DrawPrimitiveIndexed
46       Обновляет Result операцией += с FString::Printf(TEXT(" BaseInstance: %u BaseVertex: %u IndexCount: %u IndexStart: %u InstanceCount: %u"), DrawIndexed.baseInstance, DrawIndexed.baseVertex, DrawIndexed.indexCount, DrawIndexed.indexStart, DrawIndexed.instanceCount)
47       Выходит из ближайшего цикла или switch — break;
48     Ветка FMetalCommandData::Type::DrawPrimitivePatch
49       Обновляет Result операцией += с FString::Printf(TEXT(" BaseInstance: %u InstanceCount: %u PatchCount: %u PatchStart: %u"), DrawPatch.baseInstance, DrawPatch.instanceCount, DrawPatch.patchCount, DrawPatch.patchStart)
50       Выходит из ближайшего цикла или switch — break;
51     Ветка FMetalCommandData::Type::Dispatch
52       Обновляет Result операцией += с FString::Printf(TEXT(" X: %u Y: %u Z: %u"), (uint32)Dispatch.threadgroupsPerGrid[0], (uint32)Dispatch.threadgroupsPerGrid[1], (uint32)Dispatch.threadgroupsPerGrid[2])
53       Выходит из ближайшего цикла или switch — break;
54     Ветка FMetalCommandData::Type::DispatchIndirect
55       Обновляет Result операцией += с FString::Printf(TEXT(" Buffer: %p Offset: %u"), (void*)DispatchIndirect.ArgumentBuffer, (uint32)DispatchIndirect.ArgumentOffset)
56       Выходит из ближайшего цикла или switch — break;
57     Ветка FMetalCommandData::Type::DrawPrimitiveIndirect
58     Ветка FMetalCommandData::Type::DrawPrimitiveIndexedIndirect
59     Ветка FMetalCommandData::Type::Num
60     Ветка default
61       Выходит из ближайшего цикла или switch — break;
64 Возвращает Result
```

<a id="sym-1167995"></a>

## FMetalCommandEncoder::FMetalCommandEncoder

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 69 · function

```
FMetalCommandEncoder::FMetalCommandEncoder(FMetalDevice & MetalDevice,FMetalCommandQueue & CommandQueue)
```

AST · строки 69–98

```
70 Инициализирует — : Device(MetalDevice) , CommandQueue(CommandQueue) , RingBuffer(Device, EncoderRingBufferSize, BufferOffsetAlignment, FMetalCommandQueue::GetCompatibleResourceOptions((MTL::ResourceOptions)(MTL::ResourceHazardTrackingModeUntracked | BUFFER_RESOURCE_STORAGE_MANAGED))) , RenderPassDesc(nullptr) , EncoderFence(nullptr) , EncoderNum(0) , CmdBufIndex(0)
78 Цикл — for (uint32 Frequency = 0; Frequency < uint32(MTL::FunctionTypeObject)+1; Frequency++)
80   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].ReferencedResources)
81   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Bytes)
82   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Offsets)
83   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Lengths)
84   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Usage)
85   Записывает в ShaderBuffers[Frequency].SideTable значение new FMetalBufferData
86   Записывает в ShaderBuffers[Frequency].SideTable->Data значение (uint8*)(&ShaderBuffers[Frequency].Lengths[0])
87   Записывает в ShaderBuffers[Frequency].SideTable->Len значение sizeof(ShaderBuffers[Frequency].Lengths)
89   Записывает в ShaderBuffers[Frequency].Bound значение 0
92 Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; i++)
94   Записывает в ColorStoreActions[i] значение MTL::StoreActionUnknown
96 Записывает в DepthStoreAction значение MTL::StoreActionUnknown
97 Записывает в StencilStoreAction значение MTL::StoreActionUnknown
```

<a id="sym-1167996"></a>

## FMetalCommandEncoder::Release

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 100 · function

```
void FMetalCommandEncoder::Release(void)
```

AST · строки 100–133

```
102 Вызывает check(!IsRenderCommandEncoderActive())
103 Вызывает check(!IsComputeCommandEncoderActive())
104 Вызывает check(!IsBlitCommandEncoderActive())
105 Ветка препроцессора — #if METAL_RHI_RAYTRACING
106   Вызывает check(!IsAccelerationStructureCommandEncoderActive())
109 Записывает в RenderPassDesc значение nullptr
111 Перебор — for(NS::String* Str : DebugGroups)
113   Вызывает Str->release()
115 Вызывает DebugGroups.Empty()
117 Цикл — for (uint32 Frequency = 0; Frequency < uint32(MTL::FunctionTypeObject)+1; Frequency++)
119   Цикл — for (uint32 i = 0; i < ML_MaxBuffers; i++)
121     Записывает в ShaderBuffers[Frequency].Buffers[i] значение nullptr
123   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Bytes)
124   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].ReferencedResources)
125   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Offsets)
126   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Lengths)
127   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Usage)
128   Записывает в ShaderBuffers[Frequency].SideTable->Data значение nullptr
129   Операция — delete ShaderBuffers[Frequency].SideTable
130   Записывает в ShaderBuffers[Frequency].SideTable значение nullptr
131   Записывает в ShaderBuffers[Frequency].Bound значение 0
```

<a id="sym-1167997"></a>

## FMetalCommandEncoder::Reset

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 135 · function

```
void FMetalCommandEncoder::Reset(void)
```

AST с фрагментами · строки 135–181

```
137 Вызывает check(IsRenderCommandEncoderActive() == false && IsComputeCommandEncoderActive() == false && IsBlitCommandEncoderActive() == false #if METAL_RHI_RAYTRACING && IsAccelerationStructureCommandEncoderActive() == false #endif // METAL_RHI_RAYTRACING )
145 Записывает в RenderPassDesc значение nullptr
148 Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; i++)
150   Записывает в ColorStoreActions[i] значение MTL::StoreActionUnknown
152 Записывает в DepthStoreAction значение MTL::StoreActionUnknown
153 Записывает в StencilStoreAction значение MTL::StoreActionUnknown
156 Цикл — for (uint32 Frequency = 0; Frequency < uint32(MTL::FunctionTypeObject)+1; Frequency++)
158   Цикл — for (uint32 i = 0; i < ML_MaxBuffers; i++)
160     Записывает в ShaderBuffers[Frequency].Buffers[i] значение nullptr
162   Ветка препроцессора — #if METAL_RHI_RAYTRACING
163     Цикл — for (uint32 i = 0; i < ML_MaxBuffers; i++)
165       Записывает в ShaderBuffers[Frequency].AccelerationStructure[i] значение nullptr
168   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Bytes)
169   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].ReferencedResources)
170   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Offsets)
171   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Lengths)
172   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Usage)
173   Записывает в ShaderBuffers[Frequency].Bound значение 0
176 Перебор — for(NS::String* Str : DebugGroups)
178   Вызывает Str->release()
180 Вызывает DebugGroups.Empty()
```

<a id="sym-1167998"></a>

## FMetalCommandEncoder::ResetLive

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 183 · function

```
void FMetalCommandEncoder::ResetLive(void)
```

AST · строки 183–224

```
185 Цикл — for (uint32 Frequency = 0; Frequency < uint32(MTL::FunctionTypeObject)+1; Frequency++)
187   Цикл — for (uint32 i = 0; i < ML_MaxBuffers; i++)
189     Записывает в ShaderBuffers[Frequency].Buffers[i] значение nullptr
191   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].ReferencedResources)
192   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Bytes)
193   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Offsets)
194   Вызывает FMemory::Memzero(ShaderBuffers[Frequency].Lengths)
195   Записывает в ShaderBuffers[Frequency].Bound значение 0
198 Если (IsRenderCommandEncoderActive())
200   Цикл — for (uint32 i = 0; i < ML_MaxBuffers; i++)
202     Вызывает RenderCommandEncoder->setVertexBuffer(nullptr, 0, i)
203     Вызывает RenderCommandEncoder->setFragmentBuffer(nullptr, 0, i)
206   Цикл — for (uint32 i = 0; i < ML_MaxTextures; i++)
208     Вызывает RenderCommandEncoder->setVertexTexture(nullptr, i)
209     Вызывает RenderCommandEncoder->setFragmentTexture(nullptr, i)
212 Иначе
212   Если (IsComputeCommandEncoderActive())
214     Цикл — for (uint32 i = 0; i < ML_MaxBuffers; i++)
216       Вызывает ComputeCommandEncoder->setBuffer(nullptr, 0, i)
219     Цикл — for (uint32 i = 0; i < ML_MaxTextures; i++)
221       Вызывает ComputeCommandEncoder->setTexture(nullptr, i)
```

<a id="sym-1167999"></a>

## FMetalCommandEncoder::StartCommandBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 228 · function

```
void FMetalCommandEncoder::StartCommandBuffer(void)
```

AST с фрагментами · строки 228–249

```
230 Вызывает check(!CommandBuffer || EncoderNum == 0)
231 Вызывает check(IsRenderCommandEncoderActive() == false && IsComputeCommandEncoderActive() == false && IsBlitCommandEncoderActive() == false #if METAL_RHI_RAYTRACING && IsAccelerationStructureCommandEncoderActive() == false #endif // METAL_RHI_RAYTRACING )
239 Если (!CommandBuffer)
241   Операция — CmdBufIndex++
242   Записывает в CommandBuffer значение CommandQueue.CreateCommandBuffer()
244   Если (DebugGroups.Num())
246     Вызывает CommandBuffer->GetMTLCmdBuffer()->setLabel(DebugGroups.Last())
```

<a id="sym-1168000"></a>

## FMetalCommandEncoder::EndCommandBuffer

Source/Runtime/Apple/MetalRHI/Private/MetalCommandEncoder.cpp, строка 251 · function

```
void FMetalCommandEncoder::EndCommandBuffer(FMetalRHICommandContext * Context)
```

AST с фрагментами · строки 251–293

```
253 Операция — MTL_SCOPED_AUTORELEASE_POOL
255 Вызывает check(CommandBuffer)
256 Вызывает check(IsRenderCommandEncoderActive() == false && IsComputeCommandEncoderActive() == false && IsBlitCommandEncoderActive() == false #if METAL_RHI_RAYTRACING && IsAccelerationStructureCommandEncoderActive() == false #endif // METAL_RHI_RAYTRACING )
264 Если (CommandBuffer->GetMTLCmdBuffer()->label() == nullptr && DebugGroups.Num() > 0)
266   Вызывает CommandBuffer->GetMTLCmdBuffer()->setLabel(DebugGroups.Last())
269 Вызывает RingBuffer.Commit(CommandBuffer)
271 Ветка препроцессора — #if METAL_DEBUG_OPTIONS
272   Если (Device.GetRuntimeDebuggingLevel() >= EMetalDebugLevelValidation)
274     Перебор — for (FMetalBufferPtr Buffer : ActiveBuffers)
276       Вызывает Device.AddActiveBuffer(Buffer->GetMTLBuffer(), Buffer->GetRange())
279     Объявляет — TSet<FMetalBufferPtr> NewActiveBuffers = MoveTemp(ActiveBuffers);
281     Вызывает Context->GetContextSyncPoint()->OnCompletionCallback([&InDevice = Device, NewActiveBuffers]() { for (FMetalBufferPtr Buffer : NewActiveBuffers) { InDevice.RemoveActiveBuffer(Buffer->GetMTLBuffer(), Buffer->GetRange()); } })
291 Записывает в CommandBuffer значение nullptr
292 Записывает в EncoderNum значение 0
```

