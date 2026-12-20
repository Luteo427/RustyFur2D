# Записи 1586001–1587000

[По модулям](README.md) · [Предыдущий том](symbols-1586.md) · [Следующий том](symbols-1588.md)

<a id="sym-1586001"></a>

## UTextBlock::UTextBlock

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 21 · function

```
UTextBlock::UTextBlock(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 21–44

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в bIsVariable значение false
25 Записывает в bWrapWithInvalidationPanel значение false
26 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ShadowOffset = FVector2D(1.0f, 1.0f);
28 Записывает в ColorAndOpacity значение FLinearColor::White
29 Записывает в ShadowColorAndOpacity значение FLinearColor::Transparent
30 Записывает в TextTransformPolicy значение ETextTransformPolicy::None
31 Записывает в TextOverflowPolicy значение ETextOverflowPolicy::Clip
33 Если (!IsRunningDedicatedServer())
35   Объявляет — static ConstructorHelpers::FObjectFinder<UFont> RobotoFontObj(*UWidget::GetDefaultFontName());
36   Записывает в Font значение FSlateFontInfo(RobotoFontObj.Object, 24, FName("Bold"))
38 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
40 Ветка препроцессора — #if WITH_EDITORONLY_DATA
41   Записывает в AccessibleBehavior значение ESlateAccessibleBehavior::Auto
42   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-1586002"></a>

## UTextBlock::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 46 · function

```
void UTextBlock::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 46–51

```
48 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
50 Вызывает MyTextBlock.Reset()
```

<a id="sym-1586003"></a>

## UTextBlock::GetColorAndOpacity

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 54 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSlateColor UTextBlock::GetColorAndOpacity() const
```

AST · строки 54–64

```
56 Если (ColorAndOpacityDelegate.IsBound() && !IsDesignTime())
58   Возвращает ColorAndOpacityDelegate.Execute()
60 Иначе
62   Возвращает ColorAndOpacity
```

<a id="sym-1586004"></a>

## UTextBlock::SetColorAndOpacity

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 66 · function

```
void UTextBlock::SetColorAndOpacity(FSlateColor InColorAndOpacity)
```

AST · строки 66–73

```
68 Записывает в ColorAndOpacity значение InColorAndOpacity
69 Если ( MyTextBlock.IsValid() )
71   Вызывает MyTextBlock->SetColorAndOpacity( InColorAndOpacity )
```

<a id="sym-1586005"></a>

## UTextBlock::SetOpacity

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 75 · function

```
void UTextBlock::SetOpacity(float InOpacity)
```

AST · строки 75–81

```
77 Объявляет — FLinearColor CurrentColor = ColorAndOpacity.GetSpecifiedColor();
78 Записывает в CurrentColor.A значение InOpacity
80 Вызывает SetColorAndOpacity(FSlateColor(CurrentColor))
```

<a id="sym-1586006"></a>

## UTextBlock::GetShadowColorAndOpacity

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 83 · function

```
FLinearColor UTextBlock::GetShadowColorAndOpacity() const
```

AST · строки 83–93

```
85 Если (ShadowColorAndOpacityDelegate.IsBound() && !IsDesignTime())
87   Возвращает ShadowColorAndOpacityDelegate.Execute()
89 Иначе
91   Возвращает ShadowColorAndOpacity
```

<a id="sym-1586007"></a>

## UTextBlock::SetShadowColorAndOpacity

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 95 · function

```
void UTextBlock::SetShadowColorAndOpacity(FLinearColor InShadowColorAndOpacity)
```

AST · строки 95–102

```
97 Записывает в ShadowColorAndOpacity значение InShadowColorAndOpacity
98 Если ( MyTextBlock.IsValid() )
100   Вызывает MyTextBlock->SetShadowColorAndOpacity(InShadowColorAndOpacity)
```

<a id="sym-1586008"></a>

## UTextBlock::GetShadowOffset

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 104 · function

```
FVector2D UTextBlock::GetShadowOffset() const
```

AST · строки 104–107

```
106 Возвращает ShadowOffset
```

<a id="sym-1586009"></a>

## UTextBlock::SetShadowOffset

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 109 · function

```
void UTextBlock::SetShadowOffset(FVector2D InShadowOffset)
```

AST · строки 109–116

```
111 Записывает в ShadowOffset значение InShadowOffset
112 Если ( MyTextBlock.IsValid() )
114   Вызывает MyTextBlock->SetShadowOffset(ShadowOffset)
```

<a id="sym-1586010"></a>

## UTextBlock::GetFont

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 118 · function

```
const FSlateFontInfo & UTextBlock::GetFont() const
```

Границы Ctags · строки 118–121

```
120 Возвращает Font
```

<a id="sym-1586011"></a>

## UTextBlock::SetFont

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 123 · function

```
void UTextBlock::SetFont(FSlateFontInfo InFontInfo)
```

AST · строки 123–131

```
125 Записывает в Font значение InFontInfo
126 Если (MyTextBlock.IsValid())
128   Вызывает MyTextBlock->SetFont(Font)
130 Вызывает OnFontChanged()
```

<a id="sym-1586012"></a>

## UTextBlock::GetStrikeBrush

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 133 · function

```
const FSlateBrush & UTextBlock::GetStrikeBrush() const
```

Границы Ctags · строки 133–136

```
135 Возвращает StrikeBrush
```

<a id="sym-1586013"></a>

## UTextBlock::SetStrikeBrush

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 138 · function

```
void UTextBlock::SetStrikeBrush(FSlateBrush InStrikeBrush)
```

AST · строки 138–145

```
140 Записывает в StrikeBrush значение InStrikeBrush
141 Если (MyTextBlock.IsValid())
143   Вызывает MyTextBlock->SetStrikeBrush(&StrikeBrush)
```

<a id="sym-1586014"></a>

## UTextBlock::OnShapedTextOptionsChanged

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 147 · function

```
void UTextBlock::OnShapedTextOptionsChanged(FShapedTextOptions InShapedTextOptions)
```

AST · строки 147–154

```
149 Вызывает Super::OnShapedTextOptionsChanged(InShapedTextOptions)
150 Если (MyTextBlock.IsValid())
152   Вызывает InShapedTextOptions.SynchronizeShapedTextProperties(*MyTextBlock)
```

<a id="sym-1586015"></a>

## UTextBlock::OnJustificationChanged

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 156 · function

```
void UTextBlock::OnJustificationChanged(ETextJustify::Type InJustification)
```

AST · строки 156–163

```
158 Вызывает Super::OnJustificationChanged(InJustification)
159 Если (MyTextBlock.IsValid())
161   Вызывает MyTextBlock->SetJustification(InJustification)
```

<a id="sym-1586016"></a>

## UTextBlock::OnWrappingPolicyChanged

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 165 · function

```
void UTextBlock::OnWrappingPolicyChanged(ETextWrappingPolicy InWrappingPolicy)
```

AST · строки 165–172

```
167 Вызывает Super::OnWrappingPolicyChanged(InWrappingPolicy)
168 Если (MyTextBlock.IsValid())
170   Вызывает MyTextBlock->SetWrappingPolicy(InWrappingPolicy)
```

<a id="sym-1586017"></a>

## UTextBlock::OnAutoWrapTextChanged

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 174 · function

```
void UTextBlock::OnAutoWrapTextChanged(bool InAutoWrapText)
```

AST · строки 174–181

```
176 Вызывает Super::OnAutoWrapTextChanged(InAutoWrapText)
177 Если (MyTextBlock.IsValid())
179   Вызывает MyTextBlock->SetAutoWrapText(InAutoWrapText)
```

<a id="sym-1586018"></a>

## UTextBlock::OnWrapTextAtChanged

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 183 · function

```
void UTextBlock::OnWrapTextAtChanged(float InWrapTextAt)
```

AST · строки 183–190

```
185 Вызывает Super::OnWrapTextAtChanged(InWrapTextAt)
186 Если (MyTextBlock.IsValid())
188   Вызывает MyTextBlock->SetWrapTextAt(InWrapTextAt)
```

<a id="sym-1586019"></a>

## UTextBlock::OnLineHeightPercentageChanged

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 192 · function

```
void UTextBlock::OnLineHeightPercentageChanged(float InLineHeightPercentage)
```

AST · строки 192–199

```
194 Вызывает Super::OnLineHeightPercentageChanged(InLineHeightPercentage)
195 Если (MyTextBlock.IsValid())
197   Вызывает MyTextBlock->SetLineHeightPercentage(InLineHeightPercentage)
```

<a id="sym-1586020"></a>

## UTextBlock::OnApplyLineHeightToBottomLineChanged

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 201 · function

```
void UTextBlock::OnApplyLineHeightToBottomLineChanged(bool InApplyLineHeightToBottomLine)
```

AST · строки 201–208

```
203 Вызывает Super::OnApplyLineHeightToBottomLineChanged(InApplyLineHeightToBottomLine)
204 Если (MyTextBlock.IsValid())
206   Вызывает MyTextBlock->SetApplyLineHeightToBottomLine(InApplyLineHeightToBottomLine)
```

<a id="sym-1586021"></a>

## UTextBlock::OnMarginChanged

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 210 · function

```
void UTextBlock::OnMarginChanged(const FMargin & InMargin)
```

AST · строки 210–217

```
212 Вызывает Super::OnMarginChanged(InMargin)
213 Если (MyTextBlock.IsValid())
215   Вызывает MyTextBlock->SetMargin(InMargin)
```

<a id="sym-1586022"></a>

## UTextBlock::GetMinDesiredWidth

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 219 · function

```
float UTextBlock::GetMinDesiredWidth() const
```

AST · строки 219–222

```
221 Возвращает MinDesiredWidth
```

<a id="sym-1586023"></a>

## UTextBlock::SetMinDesiredWidth

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 224 · function

```
void UTextBlock::SetMinDesiredWidth(float InMinDesiredWidth)
```

AST · строки 224–231

```
226 Записывает в MinDesiredWidth значение InMinDesiredWidth
227 Если (MyTextBlock.IsValid())
229   Вызывает MyTextBlock->SetMinDesiredWidth(MinDesiredWidth)
```

<a id="sym-1586024"></a>

## UTextBlock::SetAutoWrapText

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 233 · function

```
void UTextBlock::SetAutoWrapText(bool InAutoWrapText)
```

AST · строки 233–240

```
235 Записывает в AutoWrapText значение InAutoWrapText
236 Если (MyTextBlock.IsValid())
238   Вызывает MyTextBlock->SetAutoWrapText(InAutoWrapText)
```

<a id="sym-1586025"></a>

## UTextBlock::GetTextTransformPolicy

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 242 · function

```
ETextTransformPolicy UTextBlock::GetTextTransformPolicy() const
```

AST · строки 242–245

```
244 Возвращает TextTransformPolicy
```

<a id="sym-1586026"></a>

## UTextBlock::SetTextTransformPolicy

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 247 · function

```
void UTextBlock::SetTextTransformPolicy(ETextTransformPolicy InTransformPolicy)
```

AST · строки 247–254

```
249 Записывает в TextTransformPolicy значение InTransformPolicy
250 Если (MyTextBlock.IsValid())
252   Вызывает MyTextBlock->SetTransformPolicy(TextTransformPolicy)
```

<a id="sym-1586027"></a>

## UTextBlock::GetTextOverflowPolicy

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 256 · function

```
ETextOverflowPolicy UTextBlock::GetTextOverflowPolicy() const
```

AST · строки 256–259

```
258 Возвращает TextOverflowPolicy
```

<a id="sym-1586028"></a>

## UTextBlock::SetTextOverflowPolicy

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 261 · function

```
void UTextBlock::SetTextOverflowPolicy(ETextOverflowPolicy InOverflowPolicy)
```

AST · строки 261–265

```
263 Записывает в TextOverflowPolicy значение InOverflowPolicy
264 Вызывает SynchronizeProperties()
```

<a id="sym-1586029"></a>

## UTextBlock::SetFontMaterial

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 267 · function

```
void UTextBlock::SetFontMaterial(UMaterialInterface * InMaterial)
```

AST · строки 267–271

```
269 Записывает в Font.FontMaterial значение InMaterial
270 Вызывает SetFont(Font)
```

<a id="sym-1586030"></a>

## UTextBlock::SetFontOutlineMaterial

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 273 · function

```
void UTextBlock::SetFontOutlineMaterial(UMaterialInterface * InMaterial)
```

AST · строки 273–277

```
275 Записывает в Font.OutlineSettings.OutlineMaterial значение InMaterial
276 Вызывает SetFont(Font)
```

<a id="sym-1586031"></a>

## UTextBlock::SetFontSize

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 279 · function

```
void UTextBlock::SetFontSize(float DisplayFontSize)
```

AST · строки 279–289

```
282 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>();
283 Если (UISettings)
286   Записывает в Font.Size значение UISettings->ConvertFontSizeFromDisplayToNative(DisplayFontSize)
287   Вызывает SetFont(Font)
```

<a id="sym-1586032"></a>

## UTextBlock::GetFontSize

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 291 · function

```
float UTextBlock::GetFontSize() const
```

AST · строки 291–299

```
293 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>();
294 Если (UISettings)
296   Возвращает UISettings->ConvertFontSizeFromNativeToDisplay(Font.Size)
298 Возвращает 0.0f
```

<a id="sym-1586033"></a>

## UTextBlock::GetDynamicFontMaterial

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 301 · function

```
UMaterialInstanceDynamic * UTextBlock::GetDynamicFontMaterial()
```

AST · строки 301–321

```
303 Если (Font.FontMaterial)
305   Объявляет — UMaterialInterface* Material = CastChecked<UMaterialInterface>(Font.FontMaterial);
307   Объявляет — UMaterialInstanceDynamic* DynamicMaterial = Cast<UMaterialInstanceDynamic>(Material);
309   Если (!DynamicMaterial)
311     Записывает в DynamicMaterial значение UMaterialInstanceDynamic::Create(Material, this)
312     Записывает в Font.FontMaterial значение DynamicMaterial
314     Вызывает SetFont(Font)
317   Возвращает DynamicMaterial
320 Возвращает nullptr
```

<a id="sym-1586034"></a>

## UTextBlock::GetDynamicOutlineMaterial

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 323 · function

```
UMaterialInstanceDynamic * UTextBlock::GetDynamicOutlineMaterial()
```

AST · строки 323–343

```
325 Если (Font.OutlineSettings.OutlineMaterial)
327   Объявляет — UMaterialInterface* Material = CastChecked<UMaterialInterface>(Font.OutlineSettings.OutlineMaterial);
329   Объявляет — UMaterialInstanceDynamic* DynamicMaterial = Cast<UMaterialInstanceDynamic>(Material);
331   Если (!DynamicMaterial)
333     Записывает в DynamicMaterial значение UMaterialInstanceDynamic::Create(Material, this)
334     Записывает в Font.OutlineSettings.OutlineMaterial значение DynamicMaterial
336     Вызывает SetFont(Font)
339   Возвращает DynamicMaterial
342 Возвращает nullptr
```

<a id="sym-1586035"></a>

## UTextBlock::RebuildWidget

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 347 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedRef<SWidget> UTextBlock::RebuildWidget()
```

AST · строки 347–388

```
349 Если (bWrapWithInvalidationPanel && !IsDesignTime())
351   Объявляет — TSharedPtr<SWidget> RetWidget = SNew(SInvalidationPanel) [ SAssignNew(MyTextBlock, STextBlock) .SimpleTextMode(bSimpleTextMode) .OnAllFontFacesFinishLoading(OnAllFontFacesFinishLoading.IsBound() ? BIND_UOBJECT_DELEGATE(FSimpleDelegate, SlateHandleAllFontFacesFinishLoading) : FSimpleDelegate()) ];
357   Возвращает RetWidget.ToSharedRef()
359 Иначе
361   Записывает в MyTextBlock значение SNew(STextBlock) .SimpleTextMode(bSimpleTextMode) .OnAllFontFacesFinishLoading(OnAllFontFacesFinishLoading.IsBound() ? BIND_UOBJECT_DELEGATE(FSimpleDelegate, SlateHandleAllFontFacesFinishLoading) : FSimpleDelegate())
386   Возвращает MyTextBlock.ToSharedRef()
```

<a id="sym-1586036"></a>

## UTextBlock::GetTextWarningImageVisibility

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 391 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EVisibility UTextBlock::GetTextWarningImageVisibility() const
```

AST · строки 391–394

```
393 Возвращает Text.IsCultureInvariant() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1586037"></a>

## UTextBlock::GetAccessibleWidget

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 397 · function

```
TSharedPtr<SWidget> UTextBlock::GetAccessibleWidget() const
```

AST · строки 397–400

```
399 Возвращает MyTextBlock
```

<a id="sym-1586038"></a>

## UTextBlock::OnBindingChanged

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 403 · function

```
void UTextBlock::OnBindingChanged(const FName & Property)
```

AST · строки 403–429

```
405 Вызывает Super::OnBindingChanged(Property)
407 Если ( MyTextBlock.IsValid() )
409   Объявляет — static const FName TextProperty("TextDelegate");
410   Объявляет — static const FName ColorAndOpacityProperty("ColorAndOpacityDelegate");
411   Объявляет — static const FName ShadowColorAndOpacityProperty("ShadowColorAndOpacityDelegate");
413   Если ( Property == TextProperty )
415     Объявляет — TAttribute<FText> TextBinding = GetDisplayText();
416     Вызывает MyTextBlock->SetText(TextBinding)
418   Иначе
418     Если ( Property == ColorAndOpacityProperty )
420       Объявляет — TAttribute<FSlateColor> ColorAndOpacityBinding = PROPERTY_BINDING(FSlateColor, ColorAndOpacity);
421       Вызывает MyTextBlock->SetColorAndOpacity(ColorAndOpacityBinding)
423     Иначе
423       Если ( Property == ShadowColorAndOpacityProperty )
425         Объявляет — TAttribute<FLinearColor> ShadowColorAndOpacityBinding = PROPERTY_BINDING(FLinearColor, ShadowColorAndOpacity);
426         Вызывает MyTextBlock->SetShadowColorAndOpacity(ShadowColorAndOpacityBinding)
```

<a id="sym-1586039"></a>

## UTextBlock::SynchronizeProperties

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 431 · function

```
void UTextBlock::SynchronizeProperties()
```

AST · строки 431–453

```
433 Вызывает Super::SynchronizeProperties()
435 Объявляет — TAttribute<FText> TextBinding = GetDisplayText();
436 Объявляет — TAttribute<FSlateColor> ColorAndOpacityBinding = PROPERTY_BINDING(FSlateColor, ColorAndOpacity);
437 Объявляет — TAttribute<FLinearColor> ShadowColorAndOpacityBinding = PROPERTY_BINDING(FLinearColor, ShadowColorAndOpacity);
439 Если ( MyTextBlock.IsValid() )
441   Вызывает MyTextBlock->SetText( TextBinding )
442   Вызывает MyTextBlock->SetFont( Font )
443   Вызывает MyTextBlock->SetStrikeBrush( &StrikeBrush )
444   Вызывает MyTextBlock->SetColorAndOpacity( ColorAndOpacityBinding )
445   Вызывает MyTextBlock->SetShadowOffset( ShadowOffset )
446   Вызывает MyTextBlock->SetShadowColorAndOpacity( ShadowColorAndOpacityBinding )
447   Вызывает MyTextBlock->SetMinDesiredWidth( MinDesiredWidth )
448   Вызывает MyTextBlock->SetTransformPolicy( TextTransformPolicy )
449   Вызывает MyTextBlock->SetOverflowPolicy(TextOverflowPolicy)
451   Вызывает Super::SynchronizeTextLayoutProperties( *MyTextBlock )
```

<a id="sym-1586040"></a>

## UTextBlock::GetText

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 457 · function

```
FText UTextBlock::GetText() const
```

AST · строки 457–465

```
459 Если (MyTextBlock.IsValid())
461   Возвращает MyTextBlock->GetText()
464 Возвращает Text
```

<a id="sym-1586041"></a>

## UTextBlock::SetText

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 469 · function

```
void UTextBlock::SetText(FText InText)
```

AST · строки 469–478

```
471 Записывает в Text значение InText
472 Вызывает TextDelegate.Unbind()
473 Если ( MyTextBlock.IsValid() )
475   Вызывает MyTextBlock->SetText(GetDisplayText())
477 Вызывает OnTextChanged()
```

<a id="sym-1586042"></a>

## UTextBlock::GetDisplayText

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 480 · function

```
TAttribute<FText> UTextBlock::GetDisplayText()
```

Возвращает результат PROPERTY_BINDING с аргументами FText, Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает PROPERTY_BINDING(FText, Text)
```

<a id="sym-1586043"></a>

## UTextBlock::GetLabelMetadata

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 488 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FString UTextBlock::GetLabelMetadata() const
```

AST · строки 488–495

```
490 Объявляет — const int32 MaxSampleLength = 15;
492 Объявляет — FString TextStr = GetText().ToString().Replace(TEXT("\n"), TEXT(" "));
493 Записывает в TextStr значение TextStr.Len() <= MaxSampleLength ? TextStr : TextStr.Left(MaxSampleLength - 2) + TEXT("..")
494 Возвращает TEXT(" \"") + TextStr + TEXT("\"")
```

<a id="sym-1586044"></a>

## UTextBlock::HandleTextCommitted

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 497 · function

```
void UTextBlock::HandleTextCommitted(const FText & InText,ETextCommit::Type CommitteType)
```

AST · строки 497–502

```
498 Пустое тело функции.
```

<a id="sym-1586045"></a>

## UTextBlock::GetPaletteCategory

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 504 · function

```
const FText UTextBlock::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Common", "Common". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает LOCTEXT("Common", "Common")
```

<a id="sym-1586046"></a>

## UTextBlock::OnCreationFromPalette

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 509 · function

```
void UTextBlock::OnCreationFromPalette()
```

AST · строки 509–512

```
511 Вызывает SetText(LOCTEXT("TextBlockDefaultValue", "Text Block"))
```

<a id="sym-1586047"></a>

## UTextBlock::CanEditChange

Source/Runtime/UMG/Private/Components/TextBlock.cpp, строка 514 · function

```
bool UTextBlock::CanEditChange(const FProperty * InProperty) const
```

AST с фрагментами · строки 514–536

```
516 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
534 Возвращает Super::CanEditChange(InProperty)
535 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586048"></a>

## FShapedTextOptions::FShapedTextOptions

Source/Runtime/UMG/Private/Components/TextWidgetTypes.cpp, строка 9 · function

```
FShapedTextOptions::FShapedTextOptions()
```

AST · строки 9–16

```
11 Записывает в bOverride_TextShapingMethod значение false
12 Записывает в TextShapingMethod значение ETextShapingMethod::Auto
14 Записывает в bOverride_TextFlowDirection значение false
15 Записывает в TextFlowDirection значение ETextFlowDirection::Auto
```

<a id="sym-1586049"></a>

## UTextLayoutWidget::UTextLayoutWidget

Source/Runtime/UMG/Private/Components/TextWidgetTypes.cpp, строка 18 · function

```
UTextLayoutWidget::UTextLayoutWidget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–29

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в Justification значение ETextJustify::Left
22 Записывает в AutoWrapText значение false
23 Записывает в WrapTextAt значение 0.0f
24 Записывает в WrappingPolicy значение ETextWrappingPolicy::DefaultWrapping
25 Записывает в Margin значение FMargin(0.0f)
26 Записывает в LineHeightPercentage значение 1.0f
27 Записывает в ApplyLineHeightToBottomLine значение true
28 Записывает в FontFacesLoadingPaintPolicy значение EFontFacesLoadingPaintPolicy::DoNotPaint
```

<a id="sym-1586050"></a>

## UTextLayoutWidget::SetJustification

Source/Runtime/UMG/Private/Components/TextWidgetTypes.cpp, строка 31 · function

```
void UTextLayoutWidget::SetJustification(ETextJustify::Type InJustification)
```

AST · строки 31–38

```
33 Если (Justification != InJustification)
35   Записывает в Justification значение InJustification
36   Вызывает OnJustificationChanged(InJustification)
```

<a id="sym-1586051"></a>

## UTextLayoutWidget::SetShapedTextOptions

Source/Runtime/UMG/Private/Components/TextWidgetTypes.cpp, строка 40 · function

```
void UTextLayoutWidget::SetShapedTextOptions(FShapedTextOptions InShapedTextOptions)
```

AST · строки 40–47

```
42 Если (ShapedTextOptions != InShapedTextOptions)
44   Записывает в ShapedTextOptions значение InShapedTextOptions
45   Вызывает OnShapedTextOptionsChanged(InShapedTextOptions)
```

<a id="sym-1586052"></a>

## UTextLayoutWidget::SetWrappingPolicy

Source/Runtime/UMG/Private/Components/TextWidgetTypes.cpp, строка 49 · function

```
void UTextLayoutWidget::SetWrappingPolicy(ETextWrappingPolicy InWrappingPolicy)
```

AST · строки 49–56

```
51 Если (WrappingPolicy != InWrappingPolicy)
53   Записывает в WrappingPolicy значение InWrappingPolicy
54   Вызывает OnWrappingPolicyChanged(InWrappingPolicy)
```

<a id="sym-1586053"></a>

## UTextLayoutWidget::SetAutoWrapText

Source/Runtime/UMG/Private/Components/TextWidgetTypes.cpp, строка 58 · function

```
void UTextLayoutWidget::SetAutoWrapText(bool InAutoWrapText)
```

AST · строки 58–65

```
60 Если (AutoWrapText != InAutoWrapText)
62   Записывает в AutoWrapText значение InAutoWrapText
63   Вызывает OnAutoWrapTextChanged(InAutoWrapText)
```

<a id="sym-1586054"></a>

## UTextLayoutWidget::SetWrapTextAt

Source/Runtime/UMG/Private/Components/TextWidgetTypes.cpp, строка 67 · function

```
void UTextLayoutWidget::SetWrapTextAt(float InWrapTextAt)
```

AST · строки 67–74

```
69 Если (WrapTextAt != InWrapTextAt)
71   Записывает в WrapTextAt значение InWrapTextAt
72   Вызывает OnWrapTextAtChanged(InWrapTextAt)
```

<a id="sym-1586055"></a>

## UTextLayoutWidget::SetLineHeightPercentage

Source/Runtime/UMG/Private/Components/TextWidgetTypes.cpp, строка 76 · function

```
void UTextLayoutWidget::SetLineHeightPercentage(float InLineHeightPercentage)
```

AST · строки 76–83

```
78 Если (LineHeightPercentage != InLineHeightPercentage)
80   Записывает в LineHeightPercentage значение InLineHeightPercentage
81   Вызывает OnLineHeightPercentageChanged(InLineHeightPercentage)
```

<a id="sym-1586056"></a>

## UTextLayoutWidget::SetApplyLineHeightToBottomLine

Source/Runtime/UMG/Private/Components/TextWidgetTypes.cpp, строка 85 · function

```
void UTextLayoutWidget::SetApplyLineHeightToBottomLine(bool InApplyLineHeightToBottomLine)
```

AST · строки 85–92

```
87 Если (ApplyLineHeightToBottomLine != InApplyLineHeightToBottomLine)
89   Записывает в ApplyLineHeightToBottomLine значение InApplyLineHeightToBottomLine
90   Вызывает OnApplyLineHeightToBottomLineChanged(InApplyLineHeightToBottomLine)
```

<a id="sym-1586057"></a>

## UTextLayoutWidget::SetFontFacesLoadingPaintPolicy

Source/Runtime/UMG/Private/Components/TextWidgetTypes.cpp, строка 94 · function

```
void UTextLayoutWidget::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

AST · строки 94–101

```
96 Если (FontFacesLoadingPaintPolicy != InFontFacesLoadingPaintPolicy)
98   Записывает в FontFacesLoadingPaintPolicy значение InFontFacesLoadingPaintPolicy
99   Вызывает OnFontFacesLoadingPaintPolicyChange(InFontFacesLoadingPaintPolicy)
```

<a id="sym-1586058"></a>

## UTextLayoutWidget::SetMargin

Source/Runtime/UMG/Private/Components/TextWidgetTypes.cpp, строка 103 · function

```
void UTextLayoutWidget::SetMargin(const FMargin & InMargin)
```

AST · строки 103–110

```
105 Если (Margin != InMargin)
107   Записывает в Margin значение InMargin
108   Вызывает OnMarginChanged(Margin)
```

<a id="sym-1586059"></a>

## UThrobber::UThrobber

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 17 · function

```
UThrobber::UThrobber(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 17–36

```
18 Инициализирует — : Super(ObjectInitializer)
20 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NumberOfPieces = 3;
23 Записывает в bAnimateVertically значение true
24 Записывает в bAnimateHorizontally значение true
25 Записывает в bAnimateOpacity значение true
27 Записывает в Image значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetThrobberBrush()
29 Ветка препроцессора — #if WITH_EDITOR
30   Если (IsEditorWidget())
32     Записывает в Image значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetThrobberBrush()
35 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586060"></a>

## UThrobber::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 38 · function

```
void UThrobber::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 38–43

```
40 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
42 Вызывает MyThrobber.Reset()
```

<a id="sym-1586061"></a>

## UThrobber::RebuildWidget

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 45 · function

```
TSharedRef<SWidget> UThrobber::RebuildWidget()
```

AST с фрагментами · строки 45–54

```
47 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyThrobber = SNew(SThrobber) .PieceImage(&Image) .NumPieces(FMath::Clamp(NumberOfPieces, 1, 25)) .Animate(GetAnimation());
52 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return MyThrobber.ToSharedRef();
```

<a id="sym-1586062"></a>

## UThrobber::SynchronizeProperties

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 56 · function

```
void UThrobber::SynchronizeProperties()
```

AST с фрагментами · строки 56–71

```
58 Вызывает Super::SynchronizeProperties()
60 Если (!MyThrobber.IsValid())
62   Завершает вызов без значения
65 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyThrobber->SetPieceImage(&Image);
67 Вызывает MyThrobber->InvalidatePieceImage()
68 Вызывает MyThrobber->SetNumPieces(FMath::Clamp(NumberOfPieces, 1, 25))
69 Вызывает MyThrobber->SetAnimate(GetAnimation())
70 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586063"></a>

## UThrobber::GetAnimation

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 74 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS SThrobber::EAnimation UThrobber::GetAnimation() const
```

AST · строки 74–81

```
76 Объявляет — const int32 AnimationParams = (bAnimateVertically ? SThrobber::Vertical : 0) | (bAnimateHorizontally ? SThrobber::Horizontal : 0) | (bAnimateOpacity ? SThrobber::Opacity : 0);
80 Возвращает static_cast<SThrobber::EAnimation>(AnimationParams)
```

<a id="sym-1586064"></a>

## UThrobber::SetNumberOfPieces

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 83 · function

```
void UThrobber::SetNumberOfPieces(int32 InNumberOfPieces)
```

AST · строки 83–96

```
85 Объявляет — int32 NewNumberOfPieces = FMath::Clamp(InNumberOfPieces, 1, 25);
86 Если (NewNumberOfPieces != InNumberOfPieces)
88   Вызывает UE_LOGF(LogSlate, Warning, "The number of Pieces was clamped between 1 and 25")
91 Записывает в NumberOfPieces значение NewNumberOfPieces
92 Если (MyThrobber.IsValid())
94   Вызывает MyThrobber->SetNumPieces(NumberOfPieces)
```

<a id="sym-1586065"></a>

## UThrobber::GetNumberOfPieces

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 98 · function

```
int32 UThrobber::GetNumberOfPieces() const
```

AST · строки 98–101

```
100 Возвращает NumberOfPieces
```

<a id="sym-1586066"></a>

## UThrobber::SetAnimateHorizontally

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 103 · function

```
void UThrobber::SetAnimateHorizontally(bool bInAnimateHorizontally)
```

AST · строки 103–110

```
105 Записывает в bAnimateHorizontally значение bInAnimateHorizontally
106 Если (MyThrobber.IsValid())
108   Вызывает MyThrobber->SetAnimate(GetAnimation())
```

<a id="sym-1586067"></a>

## UThrobber::IsAnimateHorizontally

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 112 · function

```
bool UThrobber::IsAnimateHorizontally() const
```

AST · строки 112–115

```
114 Возвращает bAnimateHorizontally
```

<a id="sym-1586068"></a>

## UThrobber::SetAnimateVertically

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 117 · function

```
void UThrobber::SetAnimateVertically(bool bInAnimateVertically)
```

AST · строки 117–124

```
119 Записывает в bAnimateVertically значение bInAnimateVertically
120 Если (MyThrobber.IsValid())
122   Вызывает MyThrobber->SetAnimate(GetAnimation())
```

<a id="sym-1586069"></a>

## UThrobber::IsAnimateVertically

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 126 · function

```
bool UThrobber::IsAnimateVertically() const
```

AST · строки 126–129

```
128 Возвращает bAnimateVertically
```

<a id="sym-1586070"></a>

## UThrobber::SetAnimateOpacity

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 131 · function

```
void UThrobber::SetAnimateOpacity(bool bInAnimateOpacity)
```

AST · строки 131–138

```
133 Записывает в bAnimateOpacity значение bInAnimateOpacity
134 Если (MyThrobber.IsValid())
136   Вызывает MyThrobber->SetAnimate(GetAnimation())
```

<a id="sym-1586071"></a>

## UThrobber::IsAnimateOpacity

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 140 · function

```
bool UThrobber::IsAnimateOpacity() const
```

AST · строки 140–143

```
142 Возвращает bAnimateOpacity
```

<a id="sym-1586072"></a>

## UThrobber::SetImage

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 145 · function

```
void UThrobber::SetImage(const FSlateBrush & Brush)
```

AST · строки 145–152

```
147 Записывает в Image значение Brush
148 Если (MyThrobber.IsValid())
150   Вызывает MyThrobber->InvalidatePieceImage()
```

<a id="sym-1586073"></a>

## UThrobber::GetImage

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 154 · function

```
const FSlateBrush & UThrobber::GetImage() const
```

Границы Ctags · строки 154–157

```
156 Возвращает Image
```

<a id="sym-1586074"></a>

## UThrobber::GetPaletteCategory

Source/Runtime/UMG/Private/Components/Throbber.cpp, строка 162 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FText UThrobber::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Primitive", "Primitive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает LOCTEXT("Primitive", "Primitive")
```

<a id="sym-1586075"></a>

## UTileView::UTileView

Source/Runtime/UMG/Private/Components/TileView.cpp, строка 10 · function

```
UTileView::UTileView(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bIsVariable значение true
```

<a id="sym-1586076"></a>

## UTileView::RebuildListWidget

Source/Runtime/UMG/Private/Components/TileView.cpp, строка 16 · function

```
TSharedRef<STableViewBase> UTileView::RebuildListWidget()
```

AST · строки 16–19

```
18 Возвращает ConstructTileView<STileView>()
```

<a id="sym-1586077"></a>

## UTileView::GetDesiredEntryPadding

Source/Runtime/UMG/Private/Components/TileView.cpp, строка 21 · function

```
FMargin UTileView::GetDesiredEntryPadding(UObject * Item) const
```

AST · строки 21–24

```
23 Возвращает FMargin(GetHorizontalEntrySpacing() * 0.5f, GetVerticalEntrySpacing() * 0.5f)
```

<a id="sym-1586078"></a>

## UTileView::GetTotalEntryHeight

Source/Runtime/UMG/Private/Components/TileView.cpp, строка 26 · function

```
float UTileView::GetTotalEntryHeight() const
```

AST · строки 26–36

```
28 Если (IsAligned() && !bEntrySizeIncludesEntrySpacing)
30   Возвращает EntryHeight + GetVerticalEntrySpacing()
32 Иначе
34   Возвращает EntryHeight + GetVerticalEntrySpacing() * 0.5f
```

<a id="sym-1586079"></a>

## UTileView::GetTotalEntryWidth

Source/Runtime/UMG/Private/Components/TileView.cpp, строка 38 · function

```
float UTileView::GetTotalEntryWidth() const
```

AST · строки 38–48

```
40 Если (IsAligned() && !bEntrySizeIncludesEntrySpacing)
42   Возвращает EntryWidth + GetHorizontalEntrySpacing()
44 Иначе
46   Возвращает EntryWidth + GetHorizontalEntrySpacing() * 0.5f
```

<a id="sym-1586080"></a>

## UTileView::SetEntryHeight

Source/Runtime/UMG/Private/Components/TileView.cpp, строка 50 · function

```
void UTileView::SetEntryHeight(float NewHeight)
```

AST · строки 50–57

```
52 Записывает в EntryHeight значение NewHeight
53 Если (MyTileView.IsValid())
55   Вызывает MyTileView->SetItemHeight(GetTotalEntryHeight())
```

<a id="sym-1586081"></a>

## UTileView::SetEntryWidth

Source/Runtime/UMG/Private/Components/TileView.cpp, строка 59 · function

```
void UTileView::SetEntryWidth(float NewWidth)
```

AST · строки 59–66

```
61 Записывает в EntryWidth значение NewWidth
62 Если (MyTileView.IsValid())
64   Вызывает MyTileView->SetItemWidth(GetTotalEntryWidth())
```

<a id="sym-1586082"></a>

## UTileView::IsAligned

Source/Runtime/UMG/Private/Components/TileView.cpp, строка 68 · function

```
bool UTileView::IsAligned() const
```

AST · строки 68–73

```
70 Возвращает TileAlignment == EListItemAlignment::LeftAligned || TileAlignment == EListItemAlignment::RightAligned || TileAlignment == EListItemAlignment::CenterAligned
```

<a id="sym-1586083"></a>

## UTileView::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/TileView.cpp, строка 75 · function

```
void UTileView::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 75–80

```
77 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
79 Вызывает MyTileView.Reset()
```

<a id="sym-1586084"></a>

## UTreeView::UTreeView

Source/Runtime/UMG/Private/Components/TreeView.cpp, строка 12 · function

```
UTreeView::UTreeView(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–23

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetTreeViewStyle()
17 Ветка препроцессора — #if WITH_EDITOR
18   Если (IsEditorWidget())
20     Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetTreeViewStyle()
```

<a id="sym-1586085"></a>

## UTreeView::RebuildListWidget

Source/Runtime/UMG/Private/Components/TreeView.cpp, строка 25 · function

```
TSharedRef<STableViewBase> UTreeView::RebuildListWidget()
```

AST · строки 25–28

```
27 Возвращает ConstructTreeView<STreeView>()
```

<a id="sym-1586086"></a>

## UTreeView::OnItemExpansionChangedInternal

Source/Runtime/UMG/Private/Components/TreeView.cpp, строка 30 · function

```
void UTreeView::OnItemExpansionChangedInternal(UObject * Item,bool bIsExpanded)
```

Передаёт управление BP_OnItemExpansionChanged.Broadcast с аргументами Item, bIsExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает BP_OnItemExpansionChanged.Broadcast(Item, bIsExpanded)
```

<a id="sym-1586087"></a>

## UTreeView::OnGetChildrenInternal

Source/Runtime/UMG/Private/Components/TreeView.cpp, строка 35 · function

```
void UTreeView::OnGetChildrenInternal(UObject * Item,TArray<UObject * > & OutChildren) const
```

AST с фрагментами · строки 35–51

```
37 Ветка препроцессора — #if WITH_EDITORONLY_DATA
39   Если (!IsDesignTime())
39     Операция — 
42 Если (OnGetItemChildren.IsBound())
44   Вызывает OnGetItemChildren.Execute(Item, OutChildren)
46 Иначе
46   Если (BP_OnGetItemChildren.IsBound())
48     Вызывает BP_OnGetItemChildren.Execute(Item, OutChildren)
```

<a id="sym-1586088"></a>

## UTreeView::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/TreeView.cpp, строка 53 · function

```
void UTreeView::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 53–58

```
55 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
57 Вызывает MyTreeView.Reset()
```

<a id="sym-1586089"></a>

## UTreeView::SetItemExpansion

Source/Runtime/UMG/Private/Components/TreeView.cpp, строка 60 · function

```
void UTreeView::SetItemExpansion(UObject * Item,bool bExpandItem)
```

AST · строки 60–66

```
62 Если (MyTreeView.IsValid())
64   Вызывает MyTreeView->SetItemExpansion(Item, bExpandItem)
```

<a id="sym-1586090"></a>

## UTreeView::ExpandAll

Source/Runtime/UMG/Private/Components/TreeView.cpp, строка 68 · function

```
void UTreeView::ExpandAll()
```

AST · строки 68–78

```
70 Если (MyTreeView.IsValid())
73   Перебор — for (UObject* ListItem : GetListItems())
75     Вызывает MyTreeView->SetItemExpansion(ListItem, true)
```

<a id="sym-1586091"></a>

## UTreeView::CollapseAll

Source/Runtime/UMG/Private/Components/TreeView.cpp, строка 80 · function

```
void UTreeView::CollapseAll()
```

AST · строки 80–86

```
82 Если (MyTreeView.IsValid())
84   Вызывает MyTreeView->ClearExpandedItems()
```

<a id="sym-1586092"></a>

## UTreeView::OnItemClickedInternal

Source/Runtime/UMG/Private/Components/TreeView.cpp, строка 88 · function

```
void UTreeView::OnItemClickedInternal(UObject * ListItem)
```

AST · строки 88–102

```
91 Если (ensure(MyTreeView.IsValid()))
94   Объявляет — TSharedPtr<ITableRow> RowWidget = MyTreeView->WidgetFromItem(ListItem);
95   Если (ensure(RowWidget.IsValid()) && RowWidget->DoesItemHaveChildren() > 0)
97     Объявляет — const bool bNewExpansionState = !MyTreeView->IsItemExpanded(ListItem);
98     Вызывает MyTreeView->SetItemExpansion(ListItem, bNewExpansionState)
101 Вызывает Super::OnItemClickedInternal(ListItem)
```

<a id="sym-1586093"></a>

## UUniformGridPanel::UUniformGridPanel

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 15 · function

```
UUniformGridPanel::UUniformGridPanel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–20

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в bIsVariable значение false
19 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-1586094"></a>

## UUniformGridPanel::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 22 · function

```
void UUniformGridPanel::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 22–27

```
24 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
26 Вызывает MyUniformGridPanel.Reset()
```

<a id="sym-1586095"></a>

## UUniformGridPanel::GetSlotClass

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 29 · function

```
UClass * UUniformGridPanel::GetSlotClass() const
```

Возвращает результат UUniformGridSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает UUniformGridSlot::StaticClass()
```

<a id="sym-1586096"></a>

## UUniformGridPanel::OnSlotAdded

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 34 · function

```
void UUniformGridPanel::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 34–41

```
37 Если ( MyUniformGridPanel.IsValid() )
39   Вызывает CastChecked<UUniformGridSlot>(InSlot)->BuildSlot(MyUniformGridPanel.ToSharedRef())
```

<a id="sym-1586097"></a>

## UUniformGridPanel::OnSlotRemoved

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 43 · function

```
void UUniformGridPanel::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 43–54

```
46 Если ( MyUniformGridPanel.IsValid() && InSlot->Content)
48   Объявляет — TSharedPtr<SWidget> Widget = InSlot->Content->GetCachedWidget();
49   Если ( Widget.IsValid() )
51     Вызывает MyUniformGridPanel->RemoveSlot(Widget.ToSharedRef())
```

<a id="sym-1586098"></a>

## UUniformGridPanel::RebuildWidget

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 56 · function

```
TSharedRef<SWidget> UUniformGridPanel::RebuildWidget()
```

AST · строки 56–70

```
58 Записывает в MyUniformGridPanel значение SNew(SUniformGridPanel)
60 Перебор — for ( UPanelSlot* PanelSlot : Slots )
62   Если ( UUniformGridSlot* TypedSlot = Cast<UUniformGridSlot>(PanelSlot) )
64     Записывает в TypedSlot->Parent значение this
65     Вызывает TypedSlot->BuildSlot(MyUniformGridPanel.ToSharedRef())
69 Возвращает MyUniformGridPanel.ToSharedRef()
```

<a id="sym-1586099"></a>

## UUniformGridPanel::AddChildToUniformGrid

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 72 · function

```
UUniformGridSlot * UUniformGridPanel::AddChildToUniformGrid(UWidget * Content,int32 InRow,int32 InColumn)
```

AST · строки 72–83

```
74 Объявляет — UUniformGridSlot* GridSlot = Cast<UUniformGridSlot>(Super::AddChild(Content));
76 Если (GridSlot != nullptr)
78   Вызывает GridSlot->SetRow(InRow)
79   Вызывает GridSlot->SetColumn(InColumn)
82 Возвращает GridSlot
```

<a id="sym-1586100"></a>

## UUniformGridPanel::GetSlotPadding

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 86 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMargin UUniformGridPanel::GetSlotPadding() const
```

AST · строки 86–89

```
88 Возвращает SlotPadding
```

<a id="sym-1586101"></a>

## UUniformGridPanel::SetSlotPadding

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 91 · function

```
void UUniformGridPanel::SetSlotPadding(FMargin InSlotPadding)
```

AST · строки 91–98

```
93 Записывает в SlotPadding значение InSlotPadding
94 Если ( MyUniformGridPanel.IsValid() )
96   Вызывает MyUniformGridPanel->SetSlotPadding(InSlotPadding)
```

<a id="sym-1586102"></a>

## UUniformGridPanel::GetMinDesiredSlotWidth

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 100 · function

```
float UUniformGridPanel::GetMinDesiredSlotWidth() const
```

AST · строки 100–103

```
102 Возвращает MinDesiredSlotWidth
```

<a id="sym-1586103"></a>

## UUniformGridPanel::SetMinDesiredSlotWidth

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 105 · function

```
void UUniformGridPanel::SetMinDesiredSlotWidth(float InMinDesiredSlotWidth)
```

AST · строки 105–112

```
107 Записывает в MinDesiredSlotWidth значение InMinDesiredSlotWidth
108 Если ( MyUniformGridPanel.IsValid() )
110   Вызывает MyUniformGridPanel->SetMinDesiredSlotWidth(InMinDesiredSlotWidth)
```

<a id="sym-1586104"></a>

## UUniformGridPanel::GetMinDesiredSlotHeight

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 114 · function

```
float UUniformGridPanel::GetMinDesiredSlotHeight() const
```

AST · строки 114–117

```
116 Возвращает MinDesiredSlotHeight
```

<a id="sym-1586105"></a>

## UUniformGridPanel::SetMinDesiredSlotHeight

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 119 · function

```
void UUniformGridPanel::SetMinDesiredSlotHeight(float InMinDesiredSlotHeight)
```

AST · строки 119–126

```
121 Записывает в MinDesiredSlotHeight значение InMinDesiredSlotHeight
122 Если ( MyUniformGridPanel.IsValid() )
124   Вызывает MyUniformGridPanel->SetMinDesiredSlotHeight(InMinDesiredSlotHeight)
```

<a id="sym-1586106"></a>

## UUniformGridPanel::SynchronizeProperties

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 128 · function

```
void UUniformGridPanel::SynchronizeProperties()
```

AST · строки 128–140

```
130 Вызывает Super::SynchronizeProperties()
132 Если (!MyUniformGridPanel.IsValid())
134   Завершает вызов без значения
137 Вызывает MyUniformGridPanel->SetSlotPadding(SlotPadding)
138 Вызывает MyUniformGridPanel->SetMinDesiredSlotWidth(MinDesiredSlotWidth)
139 Вызывает MyUniformGridPanel->SetMinDesiredSlotHeight(MinDesiredSlotHeight)
```

<a id="sym-1586107"></a>

## UUniformGridPanel::GetPaletteCategory

Source/Runtime/UMG/Private/Components/UniformGridPanel.cpp, строка 145 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FText UUniformGridPanel::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Panel", "Panel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает LOCTEXT("Panel", "Panel")
```

<a id="sym-1586108"></a>

## UUniformGridSlot::UUniformGridSlot

Source/Runtime/UMG/Private/Components/UniformGridSlot.cpp, строка 11 · function

```
UUniformGridSlot::UUniformGridSlot(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 11–19

```
12 Инициализирует — : Super(ObjectInitializer) , Slot(nullptr)
15 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS HorizontalAlignment = HAlign_Left;
17 Записывает в VerticalAlignment значение VAlign_Top
18 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586109"></a>

## UUniformGridSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/UniformGridSlot.cpp, строка 21 · function

```
void UUniformGridSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 21–26

```
23 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
25 Записывает в Slot значение nullptr
```

<a id="sym-1586110"></a>

## UUniformGridSlot::BuildSlot

Source/Runtime/UMG/Private/Components/UniformGridSlot.cpp, строка 28 · function

```
void UUniformGridSlot::BuildSlot(TSharedRef<SUniformGridPanel> GridPanel)
```

AST с фрагментами · строки 28–39

```
30 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GridPanel->AddSlot(Column, Row) .Expose(Slot) .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) [ Content == nullptr ? SNullWidget::NullWidget : Content->TakeWidget() ];
38 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586111"></a>

## UUniformGridSlot::GetRow

Source/Runtime/UMG/Private/Components/UniformGridSlot.cpp, строка 42 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS int32 UUniformGridSlot::GetRow() const
```

AST · строки 42–45

```
44 Возвращает Row
```

<a id="sym-1586112"></a>

## UUniformGridSlot::SetRow

Source/Runtime/UMG/Private/Components/UniformGridSlot.cpp, строка 47 · function

```
void UUniformGridSlot::SetRow(int32 InRow)
```

AST · строки 47–54

```
49 Записывает в Row значение InRow
50 Если ( Slot )
52   Вызывает Slot->SetRow(InRow)
```

<a id="sym-1586113"></a>

## UUniformGridSlot::GetColumn

Source/Runtime/UMG/Private/Components/UniformGridSlot.cpp, строка 56 · function

```
int32 UUniformGridSlot::GetColumn() const
```

AST · строки 56–59

```
58 Возвращает Column
```

<a id="sym-1586114"></a>

## UUniformGridSlot::SetColumn

Source/Runtime/UMG/Private/Components/UniformGridSlot.cpp, строка 61 · function

```
void UUniformGridSlot::SetColumn(int32 InColumn)
```

AST · строки 61–68

```
63 Записывает в Column значение InColumn
64 Если ( Slot )
66   Вызывает Slot->SetColumn(InColumn)
```

<a id="sym-1586115"></a>

## UUniformGridSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/UniformGridSlot.cpp, строка 70 · function

```
EHorizontalAlignment UUniformGridSlot::GetHorizontalAlignment() const
```

AST · строки 70–73

```
72 Возвращает HorizontalAlignment
```

<a id="sym-1586116"></a>

## UUniformGridSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/UniformGridSlot.cpp, строка 75 · function

```
void UUniformGridSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 75–82

```
77 Записывает в HorizontalAlignment значение InHorizontalAlignment
78 Если ( Slot )
80   Вызывает Slot->SetHorizontalAlignment(InHorizontalAlignment)
```

<a id="sym-1586117"></a>

## UUniformGridSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/UniformGridSlot.cpp, строка 84 · function

```
EVerticalAlignment UUniformGridSlot::GetVerticalAlignment() const
```

AST · строки 84–87

```
86 Возвращает VerticalAlignment
```

<a id="sym-1586118"></a>

## UUniformGridSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/UniformGridSlot.cpp, строка 89 · function

```
void UUniformGridSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 89–96

```
91 Записывает в VerticalAlignment значение InVerticalAlignment
92 Если ( Slot )
94   Вызывает Slot->SetVerticalAlignment(InVerticalAlignment)
```

<a id="sym-1586119"></a>

## UUniformGridSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/UniformGridSlot.cpp, строка 99 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UUniformGridSlot::SynchronizeProperties()
```

AST с фрагментами · строки 99–107

```
101 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetRow(Row);
103 Вызывает SetColumn(Column)
104 Вызывает SetHorizontalAlignment(HorizontalAlignment)
105 Вызывает SetVerticalAlignment(VerticalAlignment)
106 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586120"></a>

## UUniformGridSlot::NudgeByDesigner

Source/Runtime/UMG/Private/Components/UniformGridSlot.cpp, строка 111 · function

```
bool UUniformGridSlot::NudgeByDesigner(const FVector2D & NudgeDirection,const TOptional<int32> & GridSnapSize)
```

AST · строки 111–128

```
113 Объявляет — const FVector2D ClampedDirection = NudgeDirection.ClampAxes(-1.0f, 1.0f);
114 Объявляет — const int32 NewColumn = GetColumn() + FMath::TruncToInt32(ClampedDirection.X);
115 Объявляет — const int32 NewRow = GetRow() + FMath::TruncToInt32(ClampedDirection.Y);
117 Если (NewColumn < 0 || NewRow < 0 || (NewColumn == GetColumn() && NewRow == GetRow()))
119   Возвращает false
122 Вызывает Modify()
124 Вызывает SetRow(NewRow)
125 Вызывает SetColumn(NewColumn)
127 Возвращает true
```

<a id="sym-1586121"></a>

## UUniformGridSlot::SynchronizeFromTemplate

Source/Runtime/UMG/Private/Components/UniformGridSlot.cpp, строка 130 · function

```
void UUniformGridSlot::SynchronizeFromTemplate(const UPanelSlot * const TemplateSlot)
```

AST · строки 130–135

```
132 Объявляет — const ThisClass* const TemplateUniformGridSlot = CastChecked<ThisClass>(TemplateSlot);
133 Вызывает SetRow(TemplateUniformGridSlot->GetRow())
134 Вызывает SetColumn(TemplateUniformGridSlot->GetColumn())
```

<a id="sym-1586122"></a>

## UVerticalBox::UVerticalBox

Source/Runtime/UMG/Private/Components/VerticalBox.cpp, строка 13 · function

```
UVerticalBox::UVerticalBox(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в bIsVariable значение false
17 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-1586123"></a>

## UVerticalBox::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/VerticalBox.cpp, строка 20 · function

```
void UVerticalBox::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 20–25

```
22 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
24 Вызывает MyVerticalBox.Reset()
```

<a id="sym-1586124"></a>

## UVerticalBox::GetSlotClass

Source/Runtime/UMG/Private/Components/VerticalBox.cpp, строка 27 · function

```
UClass * UVerticalBox::GetSlotClass() const
```

Возвращает результат UVerticalBoxSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UVerticalBoxSlot::StaticClass()
```

<a id="sym-1586125"></a>

## UVerticalBox::OnSlotAdded

Source/Runtime/UMG/Private/Components/VerticalBox.cpp, строка 32 · function

```
void UVerticalBox::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 32–39

```
35 Если ( MyVerticalBox.IsValid() )
37   Вызывает CastChecked<UVerticalBoxSlot>(InSlot)->BuildSlot(MyVerticalBox.ToSharedRef())
```

<a id="sym-1586126"></a>

## UVerticalBox::OnSlotRemoved

Source/Runtime/UMG/Private/Components/VerticalBox.cpp, строка 41 · function

```
void UVerticalBox::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 41–52

```
44 Если ( MyVerticalBox.IsValid() && InSlot->Content)
46   Объявляет — TSharedPtr<SWidget> Widget = InSlot->Content->GetCachedWidget();
47   Если ( Widget.IsValid() )
49     Вызывает MyVerticalBox->RemoveSlot(Widget.ToSharedRef())
```

<a id="sym-1586127"></a>

## UVerticalBox::AddChildToVerticalBox

Source/Runtime/UMG/Private/Components/VerticalBox.cpp, строка 54 · function

```
UVerticalBoxSlot * UVerticalBox::AddChildToVerticalBox(UWidget * Content)
```

AST · строки 54–57

```
56 Возвращает Cast<UVerticalBoxSlot>(Super::AddChild(Content))
```

<a id="sym-1586128"></a>

## UVerticalBox::RebuildWidget

Source/Runtime/UMG/Private/Components/VerticalBox.cpp, строка 59 · function

```
TSharedRef<SWidget> UVerticalBox::RebuildWidget()
```

AST · строки 59–73

```
61 Записывает в MyVerticalBox значение SNew(SVerticalBox)
63 Перебор — for ( UPanelSlot* PanelSlot : Slots )
65   Если ( UVerticalBoxSlot* TypedSlot = Cast<UVerticalBoxSlot>(PanelSlot) )
67     Записывает в TypedSlot->Parent значение this
68     Вызывает TypedSlot->BuildSlot(MyVerticalBox.ToSharedRef())
72 Возвращает MyVerticalBox.ToSharedRef()
```

<a id="sym-1586129"></a>

## UVerticalBox::GetPaletteCategory

Source/Runtime/UMG/Private/Components/VerticalBox.cpp, строка 77 · function

```
const FText UVerticalBox::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Panel", "Panel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает LOCTEXT("Panel", "Panel")
```

<a id="sym-1586130"></a>

## UVerticalBoxSlot::UVerticalBoxSlot

Source/Runtime/UMG/Private/Components/VerticalBoxSlot.cpp, строка 12 · function

```
UVerticalBoxSlot::UVerticalBoxSlot(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 12–21

```
13 Инициализирует — : Super(ObjectInitializer) , Slot(nullptr)
16 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS HorizontalAlignment = HAlign_Fill;
18 Записывает в VerticalAlignment значение VAlign_Fill
19 Записывает в Size значение FSlateChildSize(ESlateSizeRule::Automatic)
20 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586131"></a>

## UVerticalBoxSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/VerticalBoxSlot.cpp, строка 23 · function

```
void UVerticalBoxSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 23–28

```
25 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
27 Записывает в Slot значение nullptr
```

<a id="sym-1586132"></a>

## UVerticalBoxSlot::BuildSlot

Source/Runtime/UMG/Private/Components/VerticalBoxSlot.cpp, строка 30 · function

```
void UVerticalBoxSlot::BuildSlot(TSharedRef<SVerticalBox> VerticalBox)
```

AST с фрагментами · строки 30–43

```
32 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS VerticalBox->AddSlot() .Expose(Slot) .Padding(Padding) .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) .SizeParam(UWidget::ConvertSerializedSizeParamToRuntime(Size)) [ Content == nullptr ? SNullWidget::NullWidget : Content->TakeWidget() ];
42 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586133"></a>

## UVerticalBoxSlot::GetPadding

Source/Runtime/UMG/Private/Components/VerticalBoxSlot.cpp, строка 46 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMargin UVerticalBoxSlot::GetPadding() const
```

AST · строки 46–49

```
48 Возвращает Padding
```

<a id="sym-1586134"></a>

## UVerticalBoxSlot::SetPadding

Source/Runtime/UMG/Private/Components/VerticalBoxSlot.cpp, строка 51 · function

```
void UVerticalBoxSlot::SetPadding(FMargin InPadding)
```

AST · строки 51–58

```
53 Записывает в Padding значение InPadding
54 Если ( Slot )
56   Вызывает Slot->SetPadding(InPadding)
```

<a id="sym-1586135"></a>

## UVerticalBoxSlot::GetSize

Source/Runtime/UMG/Private/Components/VerticalBoxSlot.cpp, строка 60 · function

```
FSlateChildSize UVerticalBoxSlot::GetSize() const
```

AST · строки 60–63

```
62 Возвращает Size
```

<a id="sym-1586136"></a>

## UVerticalBoxSlot::SetSize

Source/Runtime/UMG/Private/Components/VerticalBoxSlot.cpp, строка 65 · function

```
void UVerticalBoxSlot::SetSize(FSlateChildSize InSize)
```

AST · строки 65–72

```
67 Записывает в Size значение InSize
68 Если ( Slot )
70   Вызывает Slot->SetSizeParam(UWidget::ConvertSerializedSizeParamToRuntime(InSize))
```

<a id="sym-1586137"></a>

## UVerticalBoxSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/VerticalBoxSlot.cpp, строка 74 · function

```
EHorizontalAlignment UVerticalBoxSlot::GetHorizontalAlignment() const
```

AST · строки 74–77

```
76 Возвращает HorizontalAlignment
```

<a id="sym-1586138"></a>

## UVerticalBoxSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/VerticalBoxSlot.cpp, строка 79 · function

```
void UVerticalBoxSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 79–86

```
81 Записывает в HorizontalAlignment значение InHorizontalAlignment
82 Если ( Slot )
84   Вызывает Slot->SetHorizontalAlignment(InHorizontalAlignment)
```

<a id="sym-1586139"></a>

## UVerticalBoxSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/VerticalBoxSlot.cpp, строка 88 · function

```
EVerticalAlignment UVerticalBoxSlot::GetVerticalAlignment() const
```

AST · строки 88–91

```
90 Возвращает VerticalAlignment
```

<a id="sym-1586140"></a>

## UVerticalBoxSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/VerticalBoxSlot.cpp, строка 93 · function

```
void UVerticalBoxSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 93–100

```
95 Записывает в VerticalAlignment значение InVerticalAlignment
96 Если ( Slot )
98   Вызывает Slot->SetVerticalAlignment(InVerticalAlignment)
```

<a id="sym-1586141"></a>

## UVerticalBoxSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/VerticalBoxSlot.cpp, строка 103 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UVerticalBoxSlot::SynchronizeProperties()
```

AST с фрагментами · строки 103–111

```
105 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetPadding(Padding);
107 Вызывает SetSize(Size)
108 Вызывает SetHorizontalAlignment(HorizontalAlignment)
109 Вызывает SetVerticalAlignment(VerticalAlignment)
110 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586142"></a>

## UVerticalBoxSlot::NudgeByDesigner

Source/Runtime/UMG/Private/Components/VerticalBoxSlot.cpp, строка 115 · function

```
bool UVerticalBoxSlot::NudgeByDesigner(const FVector2D & NudgeDirection,const TOptional<int32> & GridSnapSize)
```

AST · строки 115–137

```
117 Если (NudgeDirection.Y == 0)
119   Возвращает false
122 Объявляет — const FVector2D ClampedDirection = NudgeDirection.ClampAxes(-1, 1);
123 Объявляет — UVerticalBox* ParentVerticalBox = CastChecked<UVerticalBox>(Parent);
125 Объявляет — const int32 CurrentIndex = ParentVerticalBox->GetChildIndex(Content);
127 Если ((CurrentIndex == 0 && ClampedDirection.Y < 0.0f) || (CurrentIndex + 1 >= ParentVerticalBox->GetChildrenCount() && ClampedDirection.Y > 0.0f))
130   Возвращает false
133 Вызывает ParentVerticalBox->Modify()
134 Вызывает ParentVerticalBox->ShiftChild(CurrentIndex + FMath::TruncToInt32(ClampedDirection.Y), Content)
136 Возвращает true
```

<a id="sym-1586143"></a>

## UVerticalBoxSlot::SynchronizeFromTemplate

Source/Runtime/UMG/Private/Components/VerticalBoxSlot.cpp, строка 139 · function

```
void UVerticalBoxSlot::SynchronizeFromTemplate(const UPanelSlot * const TemplateSlot)
```

AST · строки 139–146

```
141 Объявляет — const ThisClass* const TemplateVerticalBoxSlot = CastChecked<ThisClass>(TemplateSlot);
142 Объявляет — const int32 CurrentIndex = TemplateVerticalBoxSlot->Parent->GetChildIndex(TemplateVerticalBoxSlot->Content);
144 Объявляет — UVerticalBox* ParentVerticalBox = CastChecked<UVerticalBox>(Parent);
145 Вызывает ParentVerticalBox->ShiftChild(CurrentIndex, Content)
```

<a id="sym-1586144"></a>

## FUMGViewportCameraTransform::FUMGViewportCameraTransform

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 28 · function

```
FUMGViewportCameraTransform::FUMGViewportCameraTransform()
```

AST · строки 28–36

```
29 Инициализирует — : TransitionStartTime(0) , ViewLocation(FVector::ZeroVector) , ViewRotation(FRotator::ZeroRotator) , DesiredLocation(FVector::ZeroVector) , LookAt(FVector::ZeroVector) , StartLocation(FVector::ZeroVector) , OrthoZoom(DEFAULT_ORTHOZOOM)
36 Пустое тело функции.
```

<a id="sym-1586145"></a>

## FUMGViewportCameraTransform::SetLocation

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 38 · function

```
void FUMGViewportCameraTransform::SetLocation(const FVector & Position)
```

AST · строки 38–42

```
40 Записывает в ViewLocation значение Position
41 Записывает в DesiredLocation значение ViewLocation
```

<a id="sym-1586146"></a>

## FUMGViewportCameraTransform::TransitionToLocation

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 44 · function

```
void FUMGViewportCameraTransform::TransitionToLocation(const FVector & InDesiredLocation,bool bInstant)
```

AST · строки 44–58

```
46 Если ( bInstant )
48   Вызывает SetLocation(InDesiredLocation)
49   Записывает в TransitionStartTime значение FSlateApplication::Get().GetCurrentTime() - FocusConstants::TransitionTime
51 Иначе
53   Записывает в DesiredLocation значение InDesiredLocation
54   Записывает в StartLocation значение ViewLocation
56   Записывает в TransitionStartTime значение FSlateApplication::Get().GetCurrentTime()
```

<a id="sym-1586147"></a>

## FUMGViewportCameraTransform::UpdateTransition

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 60 · function

```
bool FUMGViewportCameraTransform::UpdateTransition()
```

AST · строки 60–84

```
62 Объявляет — bool bIsAnimating = false;
63 Объявляет — double TransitionProgress = FMath::Clamp(( FSlateApplication::Get().GetCurrentTime() - TransitionStartTime ) / FocusConstants::TransitionTime, 0.0, 1.0);
64 Если (TransitionProgress < 1.0 || ViewLocation != DesiredLocation)
66   Объявляет — const float Offset = (float)TransitionProgress - 1.0f;
67   Объявляет — float LerpWeight = Offset * Offset * Offset + 1.0f;
69   Если (LerpWeight == 1.0f)
72     Записывает в ViewLocation значение DesiredLocation
74   Иначе
76     Записывает в ViewLocation значение FMath::Lerp(StartLocation, DesiredLocation, LerpWeight)
80   Записывает в bIsAnimating значение true
83 Возвращает bIsAnimating
```

<a id="sym-1586148"></a>

## FUMGViewportCameraTransform::ComputeOrbitMatrix

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 86 · function

```
FMatrix FUMGViewportCameraTransform::ComputeOrbitMatrix() const
```

AST · строки 86–95

```
88 Объявляет — FTransform Transform = FTransform(-LookAt) * FTransform(FRotator(0, ViewRotation.Yaw, 0)) * FTransform(FRotator(0, 0, ViewRotation.Pitch)) * FTransform(FVector(0, ( ViewLocation - LookAt ).Size(), 0));
94 Возвращает Transform.ToMatrixNoScale() * FInverseRotationMatrix(FRotator(0, 90.f, 0))
```

<a id="sym-1586149"></a>

## FUMGViewportClient::FUMGViewportClient

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 97 · function

```
FUMGViewportClient::FUMGViewportClient(FPreviewScene * InPreviewScene)
```

AST · строки 97–106

```
98 Инициализирует — : PreviewScene(InPreviewScene) , Viewport(nullptr) , EngineShowFlags(ESFIM_Game)
102 Объявляет — FSceneInterface* Scene = GetScene();
103 Вызывает ViewState.Allocate(Scene ? Scene->GetFeatureLevel() : GMaxRHIFeatureLevel)
105 Записывает в BackgroundColor значение FColor(55, 55, 55)
```

<a id="sym-1586150"></a>

## FUMGViewportClient::~FUMGViewportClient

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 108 · function

```
FUMGViewportClient::~FUMGViewportClient()
```

AST · строки 108–114

```
110 Если (PreviewScene->GetWorld())
112   Вызывает PreviewScene->GetWorld()->EndPlay(EEndPlayReason::RemovedFromWorld)
```

<a id="sym-1586151"></a>

## FUMGViewportClient::Tick

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 116 · function

```
void FUMGViewportClient::Tick(float InDeltaTime)
```

AST · строки 116–134

```
118 Если ( !GIntraFrameDebuggingGameThread )
121   Объявляет — UWorld* PreviewWorld = PreviewScene->GetWorld();
122   Если ( !PreviewWorld->GetBegunPlay() )
124     Цикл — for ( FActorIterator It(PreviewWorld); It; ++It )
126       Вызывает It->DispatchBeginPlay()
128     Вызывает PreviewWorld->SetBegunPlay(true)
132   Вызывает PreviewWorld->Tick(LEVELTICK_All, InDeltaTime)
```

<a id="sym-1586152"></a>

## FUMGViewportClient::Draw

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 136 · function

```
void FUMGViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 136–210

```
138 Объявляет — FViewport* ViewportBackup = Viewport;
139 Записывает в Viewport значение InViewport ? InViewport : Viewport
141 Объявляет — const bool bIsRealTime = true;
143 Объявляет — UWorld* World = GetWorld();
144 Объявляет — FGameTime Time;
145 Если ( bIsRealTime || GetScene() != World->Scene )
147   Записывает в Time значение FGameTime::GetTimeSinceAppStart()
149 Иначе
151   Записывает в Time значение World->GetTime()
155 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( Canvas->GetRenderTarget(), GetScene(), EngineShowFlags) .SetTime(Time) .SetRealtimeUpdate(bIsRealTime));
163 Объявляет — float GlobalResolutionFraction = GetDPIDerivedResolutionFraction();
166 Записывает в ViewFamily.EngineShowFlags.ScreenPercentage значение true
174 Объявляет — FSceneView* View = CalcSceneView(&ViewFamily);
176 Вызывает ViewFamily.SetScreenPercentageInterface(new FLegacyScreenPercentageDriver( ViewFamily, GlobalResolutionFraction))
179 Записывает в CachedViewProjectionMatrix значение View->ViewMatrices.GetWorldToClip()
182 Объявляет — FSlateRect SafeFrame;
183 Записывает в View->CameraConstrainedViewRect значение View->UnscaledViewRect
189 Если ( IsAspectRatioConstrained() )
192   Вызывает Canvas->Clear(FLinearColor::Black)
195 Вызывает Canvas->Clear(BackgroundColor)
198 Операция — --GFrameNumber
199 Вызывает GetRendererModule().BeginRenderingViewFamily(Canvas, &ViewFamily)
203 Если (World)
205   Объявляет — constexpr const UWorld::ELineBatcherType LineBatchersToFlush[] = { UWorld::ELineBatcherType::World, UWorld::ELineBatcherType::Foreground };
206   Вызывает World->FlushLineBatchers(LineBatchersToFlush)
209 Записывает в Viewport значение ViewportBackup
```

<a id="sym-1586153"></a>

## FUMGViewportClient::GetScene

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 212 · function

```
FSceneInterface * FUMGViewportClient::GetScene() const
```

AST · строки 212–221

```
214 Объявляет — UWorld* World = GetWorld();
215 Если ( World )
217   Возвращает World->Scene
220 Возвращает NULL
```

<a id="sym-1586154"></a>

## FUMGViewportClient::GetWorld

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 223 · function

```
UWorld * FUMGViewportClient::GetWorld() const
```

AST · строки 223–236

```
225 Объявляет — UWorld* OutWorldPtr = NULL;
227 Если ( PreviewScene )
229   Записывает в OutWorldPtr значение PreviewScene->GetWorld()
231 Если ( OutWorldPtr == NULL )
233   Записывает в OutWorldPtr значение GWorld
235 Возвращает OutWorldPtr
```

<a id="sym-1586155"></a>

## FUMGViewportClient::IsAspectRatioConstrained

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 238 · function

```
bool FUMGViewportClient::IsAspectRatioConstrained() const
```

AST · строки 238–241

```
240 Возвращает ViewInfo.bConstrainAspectRatio
```

<a id="sym-1586156"></a>

## FUMGViewportClient::SetBackgroundColor

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 243 · function

```
void FUMGViewportClient::SetBackgroundColor(FLinearColor InBackgroundColor)
```

Выполняет присваивание BackgroundColor из InBackgroundColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в BackgroundColor значение InBackgroundColor
```

<a id="sym-1586157"></a>

## FUMGViewportClient::GetBackgroundColor

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 248 · function

```
FLinearColor FUMGViewportClient::GetBackgroundColor() const
```

AST · строки 248–251

```
250 Возвращает BackgroundColor
```

<a id="sym-1586158"></a>

## FUMGViewportClient::GetOrthoUnitsPerPixel

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 253 · function

```
float FUMGViewportClient::GetOrthoUnitsPerPixel(const FViewport * InViewport) const
```

AST · строки 253–259

```
255 Объявляет — const int32 SizeX = InViewport->GetSizeXY().X;
258 Возвращает ( GetOrthoZoom() / ( SizeX * 15.f ) )/* * ComputeOrthoZoomFactor(SizeX)*/
```

<a id="sym-1586159"></a>

## FUMGViewportClient::GetViewProjectionMatrix

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 261 · function

```
FMatrix FUMGViewportClient::GetViewProjectionMatrix() const
```

AST · строки 261–264

```
263 Возвращает CachedViewProjectionMatrix
```

<a id="sym-1586160"></a>

## FUMGViewportClient::CalcSceneView

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 266 · function

```
FSceneView * FUMGViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily)
```

AST · строки 266–312

```
268 Объявляет — FSceneViewInitOptions ViewInitOptions;
270 Объявляет — const FVector& ViewLocation = GetViewLocation();
271 Объявляет — const FRotator& ViewRotation = GetViewRotation();
273 Объявляет — const FIntPoint ViewportSizeXY = Viewport->GetSizeXY();
275 Объявляет — FIntRect ViewRect = FIntRect(0, 0, ViewportSizeXY.X, ViewportSizeXY.Y);
276 Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
278 Записывает в ViewInitOptions.ViewOrigin значение ViewLocation
280 Записывает в ViewInitOptions.ViewRotationMatrix значение FInverseRotationMatrix(ViewRotation)
281 Записывает в ViewInitOptions.ViewRotationMatrix значение ViewInitOptions.ViewRotationMatrix * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
288 Объявляет — const EAspectRatioAxisConstraint AspectRatioAxisConstraint = GetDefault<ULocalPlayer>()->AspectRatioAxisConstraint;
290 Вызывает FMinimalViewInfo::CalculateProjectionMatrixGivenView(ViewInfo, AspectRatioAxisConstraint, Viewport, /*inout*/ ViewInitOptions)
292 Записывает в ViewInitOptions.ViewFamily значение ViewFamily
293 Записывает в ViewInitOptions.SceneViewStateInterface значение ViewState.GetReference()
294 Записывает в ViewInitOptions.ViewElementDrawer значение this
296 Записывает в ViewInitOptions.BackgroundColor значение GetBackgroundColor()
301 Объявляет — FSceneView* View = new FSceneView(ViewInitOptions);
303 Вызывает ViewFamily->Views.Add(View)
305 Вызывает View->StartFinalPostprocessSettings(ViewLocation)
309 Вызывает View->EndFinalPostprocessSettings(ViewInitOptions)
311 Возвращает View
```

<a id="sym-1586161"></a>

## SAutoRefreshViewport::SLATE_BEGIN_ARGS

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 319 · function

```
SAutoRefreshViewport::SLATE_BEGIN_ARGS(SAutoRefreshViewport)
```

AST · строки 319–322

```
320 Инициализирует — : _bIsEditorPreview(false)
321 Пустое тело функции.
```

<a id="sym-1586162"></a>

## SAutoRefreshViewport::SLATE_ARGUMENT

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 323 · prototype

```
SAutoRefreshViewport::SLATE_ARGUMENT(bool,bIsEditorPreview)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1586163"></a>

## SAutoRefreshViewport::Construct

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 329 · function

```
void SAutoRefreshViewport::Construct(const FArguments & InArgs)
```

AST · строки 329–344

```
331 Объявляет — SViewport::FArguments ParentArgs;
332 Вызывает ParentArgs.IgnoreTextureAlpha(false)
333 Вызывает ParentArgs.EnableBlending(false)
335 Вызывает SViewport::Construct(ParentArgs)
337 Записывает в bIsEditorPreview значение InArgs._bIsEditorPreview
339 Записывает в PreviewScene значение MakeUnique<FPreviewScene>(FPreviewScene::ConstructionValues().SetEditor(bIsEditorPreview))
342 Записывает в ViewportClient значение MakeShareable(new FUMGViewportClient(PreviewScene.Get()))
343 Записывает в Viewport значение FSceneViewport::Create(ViewportClient, SharedThis(this))
```

<a id="sym-1586164"></a>

## SAutoRefreshViewport::Tick

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 346 · function

```
void SAutoRefreshViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 346–353

```
348 Вызывает Viewport->Invalidate()
351 Вызывает Viewport->Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
352 Вызывает ViewportClient->Tick(InDeltaTime)
```

<a id="sym-1586165"></a>

## UViewport::UViewport

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 371 · function

```
UViewport::UViewport(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 371–383

```
372 Инициализирует — : Super(ObjectInitializer) , ShowFlags(ESFIM_Game)
375 Записывает в bIsVariable значение true
376 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BackgroundColor = FLinearColor::Black;
378 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ShowFlags.DisableAdvancedFeatures();
```

<a id="sym-1586166"></a>

## UViewport::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 385 · function

```
void UViewport::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 385–390

```
387 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
389 Вызывает ViewportWidget.Reset()
```

<a id="sym-1586167"></a>

## UViewport::RebuildWidget

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 392 · function

```
TSharedRef<SWidget> UViewport::RebuildWidget()
```

AST · строки 392–416

```
394 Если ( IsDesignTime() )
396   Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Viewport", "Viewport")) ]
404 Иначе
406   Записывает в ViewportWidget значение SNew(SAutoRefreshViewport) .bIsEditorPreview(bIsEditorPreview)
409   Если ( GetChildrenCount() > 0 )
411     Вызывает ViewportWidget->SetContent(GetContentSlot()->Content ? GetContentSlot()->Content->TakeWidget() : SNullWidget::NullWidget)
414   Возвращает ViewportWidget.ToSharedRef()
```

<a id="sym-1586168"></a>

## UViewport::SynchronizeProperties

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 418 · function

```
void UViewport::SynchronizeProperties()
```

AST с фрагментами · строки 418–430

```
420 Вызывает Super::SynchronizeProperties()
422 Если ( ViewportWidget.IsValid() )
424   Вызывает check(ViewportWidget->ViewportClient.IsValid())
425   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ViewportWidget->ViewportClient->SetBackgroundColor(BackgroundColor);
427   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ViewportWidget->ViewportClient->SetEngineShowFlags(ShowFlags);
```

<a id="sym-1586169"></a>

## UViewport::OnSlotAdded

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 432 · function

```
void UViewport::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 432–439

```
435 Если ( ViewportWidget.IsValid() )
437   Вызывает ViewportWidget->SetContent(InSlot->Content ? InSlot->Content->TakeWidget() : SNullWidget::NullWidget)
```

<a id="sym-1586170"></a>

## UViewport::OnSlotRemoved

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 441 · function

```
void UViewport::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 441–448

```
444 Если ( ViewportWidget.IsValid() )
446   Вызывает ViewportWidget->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1586171"></a>

## UViewport::GetViewportWorld

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 450 · function

```
UWorld * UViewport::GetViewportWorld() const
```

AST · строки 450–458

```
452 Если ( ViewportWidget.IsValid() )
454   Возвращает ViewportWidget->PreviewScene.Get()->GetWorld()
457 Возвращает NULL
```

<a id="sym-1586172"></a>

## UViewport::GetViewLocation

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 460 · function

```
FVector UViewport::GetViewLocation() const
```

AST · строки 460–468

```
462 Если ( ViewportWidget.IsValid() )
464   Возвращает ViewportWidget->ViewportClient->GetViewLocation()
467 Возвращает FVector()
```

<a id="sym-1586173"></a>

## UViewport::SetViewLocation

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 470 · function

```
void UViewport::SetViewLocation(FVector Vector)
```

AST · строки 470–476

```
472 Если ( ViewportWidget.IsValid() )
474   Вызывает ViewportWidget->ViewportClient->SetViewLocation(Vector)
```

<a id="sym-1586174"></a>

## UViewport::GetViewRotation

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 478 · function

```
FRotator UViewport::GetViewRotation() const
```

AST · строки 478–486

```
480 Если ( ViewportWidget.IsValid() )
482   Возвращает ViewportWidget->ViewportClient->GetViewRotation()
485 Возвращает FRotator()
```

<a id="sym-1586175"></a>

## UViewport::SetViewRotation

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 488 · function

```
void UViewport::SetViewRotation(FRotator Rotator)
```

AST · строки 488–494

```
490 Если ( ViewportWidget.IsValid() )
492   Вызывает ViewportWidget->ViewportClient->SetViewRotation(Rotator)
```

<a id="sym-1586176"></a>

## UViewport::Spawn

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 496 · function

```
AActor * UViewport::Spawn(TSubclassOf<AActor> ActorClass)
```

AST · строки 496–510

```
498 Если ( ViewportWidget.IsValid() )
500   Объявляет — UWorld* World = GetViewportWorld();
501   Объявляет — FActorSpawnParameters SpawnParameters;
502   Записывает в SpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
504   Возвращает World->SpawnActor<AActor>(ActorClass, FVector::ZeroVector, FRotator::ZeroRotator, SpawnParameters)
509 Возвращает NULL
```

<a id="sym-1586177"></a>

## UViewport::SetShowFlag

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 512 · function

```
void UViewport::SetShowFlag(FString InShowFlagName,bool InValue)
```

AST · строки 512–520

```
514 Если (ShowFlags.IsNameThere(*InShowFlagName, 0))
516   Объявляет — int32 FlagIndex = ShowFlags.FindIndexByName(*InShowFlagName);
517   Вызывает ShowFlags.SetSingleFlag(FlagIndex, InValue)
518   Вызывает ViewportWidget->ViewportClient->SetEngineShowFlags(ShowFlags)
```

<a id="sym-1586178"></a>

## UViewport::GetViewProjectionMatrix

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 522 · function

```
FMatrix UViewport::GetViewProjectionMatrix() const
```

AST · строки 522–531

```
524 Объявляет — FMatrix ProjectionMatrix = FMatrix::Identity;
525 Если (ViewportWidget.IsValid())
527   Вызывает check(ViewportWidget->ViewportClient.IsValid())
528   Записывает в ProjectionMatrix значение ViewportWidget->ViewportClient->GetViewProjectionMatrix()
530 Возвращает ProjectionMatrix
```

<a id="sym-1586179"></a>

## UViewport::SetEnableAdvancedFeatures

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 533 · function

```
void UViewport::SetEnableAdvancedFeatures(bool InEnableAdvancedFeatures)
```

AST · строки 533–551

```
535 Вызывает ShowFlags.DisableAdvancedFeatures()
536 Если (ViewportWidget.IsValid())
538   Вызывает check(ViewportWidget->ViewportClient.IsValid())
539   Если (InEnableAdvancedFeatures)
541     Вызывает ShowFlags.EnableAdvancedFeatures()
542     Вызывает ViewportWidget->ViewportClient->SetEngineShowFlags(ShowFlags)
544   Иначе
546     Вызывает ShowFlags.DisableAdvancedFeatures()
547     Вызывает ViewportWidget->ViewportClient->SetEngineShowFlags(ShowFlags)
```

<a id="sym-1586180"></a>

## UViewport::SetLightIntensity

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 553 · function

```
void UViewport::SetLightIntensity(float InLightIntensity)
```

AST · строки 553–556

```
555 Вызывает ViewportWidget->PreviewScene.Get()->SetLightBrightness(InLightIntensity)
```

<a id="sym-1586181"></a>

## UViewport::SetSkyIntensity

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 558 · function

```
void UViewport::SetSkyIntensity(float InLightIntensity)
```

AST · строки 558–561

```
560 Вызывает ViewportWidget->PreviewScene.Get()->SetSkyBrightness(InLightIntensity)
```

<a id="sym-1586182"></a>

## UViewport::GetBackgroundColor

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 564 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FLinearColor & UViewport::GetBackgroundColor() const
```

Границы Ctags · строки 564–567

```
566 Возвращает BackgroundColor
```

<a id="sym-1586183"></a>

## UViewport::SetBackgroundColor

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 569 · function

```
void UViewport::SetBackgroundColor(const FLinearColor & InColor)
```

AST · строки 569–577

```
571 Записывает в BackgroundColor значение InColor
572 Если (ViewportWidget.IsValid())
574   Вызывает check(ViewportWidget->ViewportClient.IsValid())
575   Вызывает ViewportWidget->ViewportClient->SetBackgroundColor(BackgroundColor)
```

<a id="sym-1586184"></a>

## UViewport::GetPaletteCategory

Source/Runtime/UMG/Private/Components/Viewport.cpp, строка 582 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FText UViewport::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Primitive", "Primitive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает LOCTEXT("Primitive", "Primitive")
```

<a id="sym-1586185"></a>

## UVisual::UVisual

Source/Runtime/UMG/Private/Components/Visual.cpp, строка 11 · function

```
UVisual::UVisual(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1586186"></a>

## UVisual::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/Visual.cpp, строка 16 · function

```
void UVisual::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1586187"></a>

## UVisual::BeginDestroy

Source/Runtime/UMG/Private/Components/Visual.cpp, строка 20 · function

```
void UVisual::BeginDestroy()
```

AST · строки 20–26

```
22 Вызывает Super::BeginDestroy()
24 Объявляет — const bool bReleaseChildren = false;
25 Вызывает ReleaseSlateResources(bReleaseChildren)
```

<a id="sym-1586188"></a>

## UVisual::NeedsLoadForServer

Source/Runtime/UMG/Private/Components/Visual.cpp, строка 28 · function

```
bool UVisual::NeedsLoadForServer() const
```

AST · строки 28–32

```
30 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>();
31 Возвращает UISettings->bLoadWidgetsOnDedicatedServer
```

<a id="sym-1586189"></a>

## FDelegateToolTip::AsWidget

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 65 · function

```
TSharedRef<class SWidget> FDelegateToolTip::AsWidget()
```

Возвращает результат GetContentWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает GetContentWidget()
```

<a id="sym-1586190"></a>

## FDelegateToolTip::GetContentWidget

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 75 · function

```
TSharedRef<SWidget> FDelegateToolTip::GetContentWidget()
```

AST · строки 75–90

```
77 Если ( CachedToolTip.IsValid() )
79   Возвращает CachedToolTip.ToSharedRef()
82 Объявляет — UWidget* Widget = ToolTipWidgetDelegate.Execute();
83 Если ( Widget )
85   Записывает в CachedToolTip значение Widget->TakeWidget()
86   Возвращает CachedToolTip.ToSharedRef()
89 Возвращает SNullWidget::NullWidget
```

<a id="sym-1586191"></a>

## FDelegateToolTip::SetContentWidget

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 97 · function

```
void FDelegateToolTip::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

Выполняет присваивание CachedToolTip из InContentWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в CachedToolTip значение InContentWidget
```

<a id="sym-1586192"></a>

## FDelegateToolTip::IsEmpty

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 107 · function

```
bool FDelegateToolTip::IsEmpty() const
```

AST · строки 107–110

```
109 Возвращает !ToolTipWidgetDelegate.IsBound()
```

<a id="sym-1586193"></a>

## FDelegateToolTip::IsInteractive

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 117 · function

```
bool FDelegateToolTip::IsInteractive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–120

```
119 Возвращает false
```

<a id="sym-1586194"></a>

## FDelegateToolTip::OnClosed

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 122 · function

```
void FDelegateToolTip::OnClosed()
```

Передаёт управление CachedToolTip.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–127

```
126 Вызывает CachedToolTip.Reset()
```

<a id="sym-1586195"></a>

## FDelegateToolTip::OnOpening

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 129 · function

```
void FDelegateToolTip::OnOpening()
```

AST · строки 129–132

```
130 Пустое тело функции.
```

<a id="sym-1586196"></a>

## __anon516028440111::GatherWidgetForLocalization

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 145 · function

```
void __anon516028440111::GatherWidgetForLocalization(const UObject * const Object,FPropertyLocalizationDataGatherer & PropertyLocalizationDataGatherer,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 145–161

```
147 Объявляет — const UWidget* const Widget = CastChecked<UWidget>(Object);
149 Объявляет — EPropertyLocalizationGathererTextFlags WidgetGatherTextFlags = GatherTextFlags;
152 Если (UObject* WidgetGenerator = Widget->WidgetGeneratedBy.Get())
154   Если (WidgetGenerator->GetOutermost() != Widget->GetOutermost())
156     Обновляет WidgetGatherTextFlags операцией |= с EPropertyLocalizationGathererTextFlags::SkipSubObjects
160 Вызывает PropertyLocalizationDataGatherer.GatherLocalizationDataFromObject(Widget, WidgetGatherTextFlags)
```

<a id="sym-1586197"></a>

## UWidget::FFieldNotificationClassDescriptor::ForEachField

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 173 · function

```
void UWidget::FFieldNotificationClassDescriptor::ForEachField(const UClass * Class,TFunctionRef<bool (::UE::FieldNotification::FFieldId FielId)> Callback) const
```

Границы Ctags · строки 173–186

```
175 Цикл — for (int32 Index = 0; Index < Max_IndexOf_; ++Index)
177   Если (!Callback(*AllFields[Index]))
179     Завершает вызов без значения
182 Если (const UBlueprintGeneratedClass* BPClass = Cast<const UBlueprintGeneratedClass>(Class))
184   Вызывает BPClass->ForEachFieldNotify(Callback, true)
```

<a id="sym-1586198"></a>

## UE_FIELD_NOTIFICATION_IMPLEMENT_CLASS_DESCRIPTOR_ThreeFields

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 187 · prototype

```
UE_FIELD_NOTIFICATION_IMPLEMENT_CLASS_DESCRIPTOR_ThreeFields(UWidget,ToolTipText,Visibility,bIsEnabled)
```

[Одноимённые определения макроса](macros.md#macro-1942)

<a id="sym-1586199"></a>

## UWidget::UWidget

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 190 · function

```
UWidget::UWidget(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 190–225

```
191 Инициализирует — : Super(ObjectInitializer)
193 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bIsEnabled = true;
195 Записывает в bIsVariable значение true
196 Записывает в bIsManagedByGameViewportSubsystem значение false
197 Ветка препроцессора — #if WITH_EDITOR
198   Записывает в DesignerFlags значение static_cast<uint8>(EWidgetDesignFlags::None)
200 Записывает в Visibility значение ESlateVisibility::Visible
201 Записывает в RenderOpacity значение 1.0f
202 Записывает в RenderTransformPivot значение FVector2D(0.5f, 0.5f)
203 Записывает в Cursor значение EMouseCursor::Default
204 Записывает в PixelSnapping значение EWidgetPixelSnapping::Inherit
206 Ветка препроцессора — #if WITH_EDITORONLY_DATA
207   Записывает в bOverrideAccessibleDefaults значение false
208   Записывает в AccessibleBehavior значение ESlateAccessibleBehavior::NotAccessible
209   Записывает в AccessibleSummaryBehavior значение ESlateAccessibleBehavior::Auto
210   Записывает в bCanChildrenBeAccessible значение true
212 Записывает в AccessibleWidgetData значение nullptr
214 Записывает в bShouldBroadcastState значение true
215 Записывает в bWidgetStateInitialized значение false
216 Записывает в bWrappedByComponent значение false
218 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
222 Операция — #endif
224 Вызывает INC_DWORD_STAT(STAT_SlateUTotalWidgets)
```

<a id="sym-1586200"></a>

## UWidget::GetRenderTransform

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 228 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FWidgetTransform & UWidget::GetRenderTransform() const
```

Границы Ctags · строки 228–231

```
230 Возвращает RenderTransform
```

<a id="sym-1586201"></a>

## UWidget::SetRenderTransform

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 233 · function

```
void UWidget::SetRenderTransform(FWidgetTransform Transform)
```

AST · строки 233–237

```
235 Записывает в RenderTransform значение Transform
236 Вызывает UpdateRenderTransform()
```

<a id="sym-1586202"></a>

## UWidget::SetRenderScale

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 239 · function

```
void UWidget::SetRenderScale(FVector2D Scale)
```

AST · строки 239–243

```
241 Записывает в RenderTransform.Scale значение Scale
242 Вызывает UpdateRenderTransform()
```

<a id="sym-1586203"></a>

## UWidget::SetRenderShear

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 245 · function

```
void UWidget::SetRenderShear(FVector2D Shear)
```

AST · строки 245–249

```
247 Записывает в RenderTransform.Shear значение Shear
248 Вызывает UpdateRenderTransform()
```

<a id="sym-1586204"></a>

## UWidget::SetRenderTransformAngle

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 251 · function

```
void UWidget::SetRenderTransformAngle(float Angle)
```

AST · строки 251–255

```
253 Записывает в RenderTransform.Angle значение Angle
254 Вызывает UpdateRenderTransform()
```

<a id="sym-1586205"></a>

## UWidget::GetRenderTransformAngle

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 257 · function

```
float UWidget::GetRenderTransformAngle() const
```

AST · строки 257–260

```
259 Возвращает RenderTransform.Angle
```

<a id="sym-1586206"></a>

## UWidget::SetRenderTranslation

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 262 · function

```
void UWidget::SetRenderTranslation(FVector2D Translation)
```

AST · строки 262–266

```
264 Записывает в RenderTransform.Translation значение Translation
265 Вызывает UpdateRenderTransform()
```

<a id="sym-1586207"></a>

## UWidget::UpdateRenderTransform

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 268 · function

```
void UWidget::UpdateRenderTransform()
```

AST · строки 268–282

```
270 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
271 Если (SafeWidget.IsValid())
273   Если (RenderTransform.IsIdentity())
275     Вызывает SafeWidget->SetRenderTransform(TOptional<FSlateRenderTransform>())
277   Иначе
279     Вызывает SafeWidget->SetRenderTransform(RenderTransform.ToSlateRenderTransform())
```

<a id="sym-1586208"></a>

## UWidget::GetRenderTransformPivot

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 284 · function

```
FVector2D UWidget::GetRenderTransformPivot() const
```

AST · строки 284–287

```
286 Возвращает RenderTransformPivot
```

<a id="sym-1586209"></a>

## UWidget::SetRenderTransformPivot

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 289 · function

```
void UWidget::SetRenderTransformPivot(FVector2D Pivot)
```

AST · строки 289–298

```
291 Записывает в RenderTransformPivot значение Pivot
293 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
294 Если (SafeWidget.IsValid())
296   Вызывает SafeWidget->SetRenderTransformPivot(Pivot)
```

<a id="sym-1586210"></a>

## UWidget::GetFlowDirectionPreference

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 300 · function

```
EFlowDirectionPreference UWidget::GetFlowDirectionPreference() const
```

AST · строки 300–303

```
302 Возвращает FlowDirectionPreference
```

<a id="sym-1586211"></a>

## UWidget::SetFlowDirectionPreference

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 305 · function

```
void UWidget::SetFlowDirectionPreference(EFlowDirectionPreference FlowDirection)
```

AST · строки 305–313

```
307 Записывает в FlowDirectionPreference значение FlowDirection
309 Если (TSharedPtr<SWidget> SafeWidget = GetCachedWidget())
311   Вызывает SafeWidget->SetFlowDirectionPreference(FlowDirectionPreference)
```

<a id="sym-1586212"></a>

## UWidget::GetIsEnabled

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 315 · function

```
bool UWidget::GetIsEnabled() const
```

AST · строки 315–319

```
317 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
318 Возвращает SafeWidget.IsValid() ? SafeWidget->IsEnabled() : bIsEnabled
```

<a id="sym-1586213"></a>

## UWidget::SetIsEnabled

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 321 · function

```
void UWidget::SetIsEnabled(bool bInIsEnabled)
```

AST · строки 321–342

```
323 Объявляет — bool bValueChanged = false;
324 Если (bIsEnabled != bInIsEnabled)
326   Записывает в bIsEnabled значение bInIsEnabled
327   Записывает в bValueChanged значение true
330 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
331 Если (SafeWidget.IsValid())
333   Вызывает SafeWidget->SetEnabled(bInIsEnabled)
336 Если (bValueChanged)
338   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::bIsEnabled)
340   Вызывает BroadcastBinaryPostStateChange(UWidgetDisabledStateRegistration::Bit, !bIsEnabled)
```

<a id="sym-1586214"></a>

## UWidget::IsInViewport

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 344 · function

```
bool UWidget::IsInViewport() const
```

AST · строки 344–354

```
346 Если (bIsManagedByGameViewportSubsystem)
348   Если (UGameViewportSubsystem* Subsystem = UGameViewportSubsystem::Get())
350     Возвращает Subsystem->IsWidgetAdded(this)
353 Возвращает false
```

<a id="sym-1586215"></a>

## UWidget::GetCursor

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 356 · function

```
EMouseCursor::Type UWidget::GetCursor() const
```

AST · строки 356–359

```
358 Возвращает Cursor
```

<a id="sym-1586216"></a>

## UWidget::SetCursor

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 361 · function

```
void UWidget::SetCursor(EMouseCursor::Type InCursor)
```

AST · строки 361–371

```
363 Записывает в bOverride_Cursor значение true
364 Записывает в Cursor значение InCursor
366 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
367 Если ( SafeWidget.IsValid() )
369   Вызывает SafeWidget->SetCursor(Cursor)
```

<a id="sym-1586217"></a>

## UWidget::ResetCursor

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 373 · function

```
void UWidget::ResetCursor()
```

AST · строки 373–382

```
375 Записывает в bOverride_Cursor значение false
377 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
378 Если ( SafeWidget.IsValid() )
380   Вызывает SafeWidget->SetCursor(TOptional<EMouseCursor::Type>())
```

<a id="sym-1586218"></a>

## UWidget::IsRendered

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 384 · function

```
bool UWidget::IsRendered() const
```

AST · строки 384–393

```
386 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
387 Если ( SafeWidget.IsValid() )
389   Возвращает SafeWidget->GetVisibility().IsVisible() && SafeWidget->GetRenderOpacity() > 0.0f
392 Возвращает false
```

<a id="sym-1586219"></a>

## UWidget::IsVisible

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 395 · function

```
bool UWidget::IsVisible() const
```

AST · строки 395–404

```
397 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
398 Если ( SafeWidget.IsValid() )
400   Возвращает SafeWidget->GetVisibility().IsVisible()
403 Возвращает false
```

<a id="sym-1586220"></a>

## UWidget::GetVisibility

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 406 · function

```
ESlateVisibility UWidget::GetVisibility() const
```

AST · строки 406–415

```
408 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
409 Если (SafeWidget.IsValid())
411   Возвращает UWidget::ConvertRuntimeToSerializedVisibility(SafeWidget->GetVisibility())
414 Возвращает Visibility
```

<a id="sym-1586221"></a>

## UWidget::SetVisibility

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 417 · function

```
void UWidget::SetVisibility(ESlateVisibility InVisibility)
```

Передаёт управление SetVisibilityInternal с аргументами InVisibility. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает SetVisibilityInternal(InVisibility)
```

<a id="sym-1586222"></a>

## UWidget::SetVisibilityInternal

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 422 · function

```
void UWidget::SetVisibilityInternal(ESlateVisibility InVisibility)
```

AST · строки 422–441

```
424 Объявляет — const bool bVisibilityChanged = Visibility != InVisibility;
425 Если (bVisibilityChanged)
427   Записывает в Visibility значение InVisibility
430 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
431 Если (SafeWidget.IsValid())
433   Объявляет — EVisibility SlateVisibility = UWidget::ConvertSerializedVisibilityToRuntime(InVisibility);
434   Вызывает SafeWidget->SetVisibility(SlateVisibility)
437 Если (bVisibilityChanged)
439   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Visibility)
```

<a id="sym-1586223"></a>

## UWidget::GetRenderOpacity

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 443 · function

```
float UWidget::GetRenderOpacity() const
```

AST · строки 443–452

```
445 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
446 Если (SafeWidget.IsValid())
448   Возвращает SafeWidget->GetRenderOpacity()
451 Возвращает RenderOpacity
```

<a id="sym-1586224"></a>

## UWidget::SetRenderOpacity

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 454 · function

```
void UWidget::SetRenderOpacity(float InRenderOpacity)
```

AST · строки 454–463

```
456 Записывает в RenderOpacity значение InRenderOpacity
458 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
459 Если (SafeWidget.IsValid())
461   Вызывает SafeWidget->SetRenderOpacity(InRenderOpacity)
```

<a id="sym-1586225"></a>

## UWidget::GetClipping

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 465 · function

```
EWidgetClipping UWidget::GetClipping() const
```

AST · строки 465–474

```
467 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
468 Если (SafeWidget.IsValid())
470   Возвращает SafeWidget->GetClipping()
473 Возвращает Clipping
```

<a id="sym-1586226"></a>

## UWidget::SetClipping

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 476 · function

```
void UWidget::SetClipping(EWidgetClipping InClipping)
```

AST · строки 476–485

```
478 Записывает в Clipping значение InClipping
480 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
481 Если (SafeWidget.IsValid())
483   Вызывает SafeWidget->SetClipping(InClipping)
```

<a id="sym-1586227"></a>

## UWidget::GetPixelSnapping

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 488 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS EWidgetPixelSnapping UWidget::GetPixelSnapping() const
```

AST · строки 488–497

```
490 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
491 Если (SafeWidget.IsValid())
493   Возвращает SafeWidget->GetPixelSnapping()
496 Возвращает PixelSnapping
```

<a id="sym-1586228"></a>

## UWidget::SetPixelSnapping

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 499 · function

```
void UWidget::SetPixelSnapping(EWidgetPixelSnapping InPixelSnappingMethod)
```

AST · строки 499–508

```
501 Записывает в PixelSnapping значение InPixelSnappingMethod
503 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
504 Если (SafeWidget.IsValid())
506   Вызывает SafeWidget->SetPixelSnapping(InPixelSnappingMethod)
```

<a id="sym-1586229"></a>

## UWidget::ForceVolatile

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 510 · function

```
void UWidget::ForceVolatile(bool bForce)
```

AST · строки 510–518

```
512 Записывает в bIsVolatile значение bForce
513 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
514 Если ( SafeWidget.IsValid() )
516   Вызывает SafeWidget->ForceVolatile(bForce)
```

<a id="sym-1586230"></a>

## UWidget::GetToolTipText

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 521 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FText UWidget::GetToolTipText() const
```

AST · строки 521–524

```
523 Возвращает ToolTipText
```

<a id="sym-1586231"></a>

## UWidget::SetToolTipText

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 526 · function

```
void UWidget::SetToolTipText(const FText & InToolTipText)
```

AST · строки 526–536

```
528 Записывает в ToolTipText значение InToolTipText
529 Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::ToolTipText)
531 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
532 Если (SafeWidget.IsValid())
534   Вызывает SafeWidget->SetToolTipText(InToolTipText)
```

<a id="sym-1586232"></a>

## UWidget::GetToolTip

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 538 · function

```
UWidget * UWidget::GetToolTip() const
```

AST · строки 538–541

```
540 Возвращает ToolTipWidget
```

<a id="sym-1586233"></a>

## UWidget::SetToolTip

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 543 · function

```
void UWidget::SetToolTip(UWidget * InToolTipWidget)
```

AST · строки 543–566

```
545 Записывает в ToolTipWidget значение InToolTipWidget
547 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
548 Если ( SafeWidget.IsValid() )
550   Если ( ToolTipWidget )
552     Объявляет — TSharedRef<SToolTip> ToolTip = SNew(SToolTip) .TextMargin(FMargin(0)) .BorderImage(nullptr) [ ToolTipWidget->TakeWidget() ];
559     Вызывает SafeWidget->SetToolTip(ToolTip)
561   Иначе
563     Вызывает SafeWidget->SetToolTip(TSharedPtr<IToolTip>())
```

<a id="sym-1586234"></a>

## UWidget::IsHovered

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 569 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UWidget::IsHovered() const
```

AST · строки 569–573

```
571 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
572 Возвращает SafeWidget.IsValid() && SafeWidget->IsHovered()
```

<a id="sym-1586235"></a>

## UWidget::HasKeyboardFocus

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 575 · function

```
bool UWidget::HasKeyboardFocus() const
```

AST · строки 575–579

```
577 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
578 Возвращает SafeWidget.IsValid() && SafeWidget->HasKeyboardFocus()
```

<a id="sym-1586236"></a>

## UWidget::SupportsKeyboardFocus

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 581 · function

```
bool UWidget::SupportsKeyboardFocus() const
```

AST · строки 581–585

```
583 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
584 Возвращает SafeWidget.IsValid() && SafeWidget->SupportsKeyboardFocus()
```

<a id="sym-1586237"></a>

## UWidget::HasMouseCapture

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 587 · function

```
bool UWidget::HasMouseCapture() const
```

AST · строки 587–591

```
589 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
590 Возвращает SafeWidget.IsValid() && SafeWidget->HasMouseCapture()
```

<a id="sym-1586238"></a>

## UWidget::HasMouseCaptureByUser

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 593 · function

```
bool UWidget::HasMouseCaptureByUser(int32 UserIndex,int32 PointerIndex) const
```

AST · строки 593–597

```
595 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
596 Возвращает SafeWidget.IsValid() && SafeWidget->HasMouseCaptureByUser(UserIndex, PointerIndex >= 0 ? PointerIndex : TOptional<int32>())
```

<a id="sym-1586239"></a>

## UWidget::SetKeyboardFocus

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 599 · function

```
void UWidget::SetKeyboardFocus()
```

AST · строки 599–622

```
601 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
602 Если (SafeWidget.IsValid())
604   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
605     Если ( !SafeWidget->SupportsKeyboardFocus() )
607       Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("ThisWidgetDoesntSupportFocus", "The widget {0} does not support focus. If this is a UserWidget, you should set bIsFocusable to true."), FText::FromString(GetNameSafe(this))))
611   Если ( !FSlateApplication::Get().SetKeyboardFocus(SafeWidget) )
613     Если ( UWorld* World = GetWorld() )
615       Если ( ULocalPlayer* LocalPlayer = World->GetFirstLocalPlayerFromController() )
617         Вызывает LocalPlayer->GetSlateOperations().SetUserFocus(SafeWidget.ToSharedRef(), EFocusCause::SetDirectly)
```

<a id="sym-1586240"></a>

## UWidget::HasUserFocus

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 624 · function

```
bool UWidget::HasUserFocus(APlayerController * PlayerController) const
```

AST · строки 624–648

```
626 Если (PlayerController == nullptr || PlayerController->Player == nullptr || !PlayerController->IsLocalPlayerController())
628   Возвращает false
631 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
632 Если ( SafeWidget.IsValid() )
634   Объявляет — FLocalPlayerContext Context(PlayerController);
636   Если ( ULocalPlayer* LocalPlayer = Context.GetLocalPlayer() )
638     Объявляет — TOptional<int32> UserIndex = FSlateApplication::Get().GetUserIndexForController(LocalPlayer->GetControllerId());
639     Если (UserIndex.IsSet())
641       Объявляет — TOptional<EFocusCause> FocusCause = SafeWidget->HasUserFocus(UserIndex.GetValue());
642       Возвращает FocusCause.IsSet()
647 Возвращает false
```

<a id="sym-1586241"></a>

## UWidget::HasAnyUserFocus

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 650 · function

```
bool UWidget::HasAnyUserFocus() const
```

AST · строки 650–660

```
652 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
653 Если ( SafeWidget.IsValid() )
655   Объявляет — TOptional<EFocusCause> FocusCause = SafeWidget->HasAnyUserFocus();
656   Возвращает FocusCause.IsSet()
659 Возвращает false
```

<a id="sym-1586242"></a>

## UWidget::HasFocusedDescendants

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 662 · function

```
bool UWidget::HasFocusedDescendants() const
```

AST · строки 662–671

```
664 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
665 Если ( SafeWidget.IsValid() )
667   Возвращает SafeWidget->HasFocusedDescendants()
670 Возвращает false
```

<a id="sym-1586243"></a>

## UWidget::HasUserFocusedDescendants

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 673 · function

```
bool UWidget::HasUserFocusedDescendants(APlayerController * PlayerController) const
```

AST · строки 673–696

```
675 Если ( PlayerController == nullptr || !PlayerController->IsLocalPlayerController() )
677   Возвращает false
680 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
681 Если ( SafeWidget.IsValid() )
683   Объявляет — FLocalPlayerContext Context(PlayerController);
685   Если ( ULocalPlayer* LocalPlayer = Context.GetLocalPlayer() )
687     Объявляет — TOptional<int32> UserIndex = FSlateApplication::Get().GetUserIndexForController(LocalPlayer->GetControllerId());
688     Если (UserIndex.IsSet())
690       Возвращает SafeWidget->HasUserFocusedDescendants(UserIndex.GetValue())
695 Возвращает false
```

<a id="sym-1586244"></a>

## UWidget::SetFocus

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 698 · function

```
void UWidget::SetFocus()
```

AST · строки 698–701

```
700 Вызывает SetUserFocus(GetOwningPlayer())
```

<a id="sym-1586245"></a>

## UWidget::SetUserFocus

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 703 · function

```
void UWidget::SetUserFocus(APlayerController * PlayerController)
```

AST · строки 703–756

```
705 Если ( PlayerController == nullptr || !PlayerController->IsLocalPlayerController() || PlayerController->Player == nullptr )
707   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
708     Вызывает FMessageLog("PIE").Error()->AddToken(FTextToken::Create(LOCTEXT("NoPlayerControllerToFocus", "The PlayerController is not a valid local player so it can't focus on ")))->AddToken(FUObjectToken::Create(this))
710   Завершает вызов без значения
713 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
714 Если ( SafeWidget.IsValid() )
716   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
717     Если ( !SafeWidget->SupportsKeyboardFocus() )
719       Объявляет — TSharedRef<FTokenizedMessage> Message = FMessageLog("PIE").Warning()->AddToken(FUObjectToken::Create(this));
720       Ветка препроцессора — #if WITH_EDITORONLY_DATA
721         Если (UObject* GeneratedBy = WidgetGeneratedBy.Get())
723           Вызывает Message->AddToken(FTextToken::Create(FText::FromString(TEXT(" in "))))->AddToken(FUObjectToken::Create(GeneratedBy))
726       Если (IsA(UUserWidget::StaticClass()))
728         Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("UserWidgetDoesntSupportFocus", " does not support focus, you should set bIsFocusable to true.")))
730       Иначе
732         Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("NonUserWidgetDoesntSupportFocus", " does not support focus.")))
738   Если ( ULocalPlayer* LocalPlayer = PlayerController->GetLocalPlayer() )
740     Объявляет — TOptional<int32> UserIndex = FSlateApplication::Get().GetUserIndexForController(LocalPlayer->GetControllerId());
741     Если (UserIndex.IsSet())
743       Объявляет — FReply& DelayedSlateOperations = LocalPlayer->GetSlateOperations();
744       Если (FSlateApplication::Get().SetUserFocus(UserIndex.GetValue(), SafeWidget))
746         Вызывает DelayedSlateOperations.CancelFocusRequest()
748       Иначе
750         Вызывает DelayedSlateOperations.SetUserFocus(SafeWidget.ToSharedRef())
```

<a id="sym-1586246"></a>

## UWidget::ForceLayoutPrepass

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 758 · function

```
void UWidget::ForceLayoutPrepass()
```

AST · строки 758–766

```
760 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
761 Если (SafeWidget.IsValid())
763   Вызывает SafeWidget->MarkPrepassAsDirty()
764   Вызывает SafeWidget->SlatePrepass(SafeWidget->GetTickSpaceGeometry().Scale)
```

<a id="sym-1586247"></a>

## UWidget::InvalidateLayoutAndVolatility

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 768 · function

```
void UWidget::InvalidateLayoutAndVolatility()
```

AST · строки 768–775

```
770 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
771 Если ( SafeWidget.IsValid() )
773   Вызывает SafeWidget->Invalidate(EInvalidateWidgetReason::LayoutAndVolatility)
```

<a id="sym-1586248"></a>

## UWidget::GetDesiredSize

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 777 · function

```
FVector2D UWidget::GetDesiredSize() const
```

AST · строки 777–786

```
779 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
780 Если (SafeWidget.IsValid())
782   Возвращает SafeWidget->GetDesiredSize()
785 Возвращает FVector2D(0, 0)
```

<a id="sym-1586249"></a>

## UWidget::SetNavigationRuleInternal

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 788 · function

```
void UWidget::SetNavigationRuleInternal(EUINavigation Direction,EUINavigationRule Rule,FName WidgetToFocus,UWidget * InWidget,FCustomWidgetNavigationDelegate InCustomDelegate)
```

AST · строки 788–823

```
790 Если (Navigation == nullptr)
792   Записывает в Navigation значение NewObject<UWidgetNavigation>(this)
795 Объявляет — FWidgetNavigationData NavigationData;
796 Записывает в NavigationData.Rule значение Rule
797 Записывает в NavigationData.WidgetToFocus значение WidgetToFocus
798 Записывает в NavigationData.Widget значение InWidget
799 Записывает в NavigationData.CustomDelegate значение InCustomDelegate
800 Выбор ветви — switch(Direction)
802   Ветка EUINavigation::Up
803     Записывает в Navigation->Up значение NavigationData
804     Выходит из ближайшего цикла или switch — break;
805   Ветка EUINavigation::Down
806     Записывает в Navigation->Down значение NavigationData
807     Выходит из ближайшего цикла или switch — break;
808   Ветка EUINavigation::Left
809     Записывает в Navigation->Left значение NavigationData
810     Выходит из ближайшего цикла или switch — break;
811   Ветка EUINavigation::Right
812     Записывает в Navigation->Right значение NavigationData
813     Выходит из ближайшего цикла или switch — break;
814   Ветка EUINavigation::Next
815     Записывает в Navigation->Next значение NavigationData
816     Выходит из ближайшего цикла или switch — break;
817   Ветка EUINavigation::Previous
818     Записывает в Navigation->Previous значение NavigationData
819     Выходит из ближайшего цикла или switch — break;
820   Ветка default
821     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1586250"></a>

## UWidget::SetNavigationRule

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 825 · function

```
void UWidget::SetNavigationRule(EUINavigation Direction,EUINavigationRule Rule,FName WidgetToFocus)
```

AST · строки 825–829

```
827 Вызывает SetNavigationRuleInternal(Direction, Rule, WidgetToFocus)
828 Вызывает BuildNavigation()
```

<a id="sym-1586251"></a>

## UWidget::SetNavigationRuleBase

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 831 · function

```
void UWidget::SetNavigationRuleBase(EUINavigation Direction,EUINavigationRule Rule)
```

AST · строки 831–842

```
833 Если (Rule == EUINavigationRule::Explicit || Rule == EUINavigationRule::Custom || Rule == EUINavigationRule::CustomBoundary)
835   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
836     Вызывает FMessageLog("PIE").Error(LOCTEXT("SetNavigationRuleBaseWrongRule", "Cannot use SetNavigationRuleBase with an Explicit or a Custom or a CustomBoundary Rule."))
838   Завершает вызов без значения
840 Вызывает SetNavigationRuleInternal(Direction, Rule)
841 Вызывает BuildNavigation()
```

<a id="sym-1586252"></a>

## UWidget::SetNavigationRuleExplicit

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 844 · function

```
void UWidget::SetNavigationRuleExplicit(EUINavigation Direction,UWidget * InWidget)
```

AST · строки 844–848

```
846 Вызывает SetNavigationRuleInternal(Direction, EUINavigationRule::Explicit, NAME_None, InWidget)
847 Вызывает BuildNavigation()
```

<a id="sym-1586253"></a>

## UWidget::SetNavigationRuleCustom

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 850 · function

```
void UWidget::SetNavigationRuleCustom(EUINavigation Direction,FCustomWidgetNavigationDelegate InCustomDelegate)
```

AST · строки 850–854

```
852 Вызывает SetNavigationRuleInternal(Direction, EUINavigationRule::Custom, NAME_None, nullptr, InCustomDelegate)
853 Вызывает BuildNavigation()
```

<a id="sym-1586254"></a>

## UWidget::SetNavigationRuleCustomBoundary

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 856 · function

```
void UWidget::SetNavigationRuleCustomBoundary(EUINavigation Direction,FCustomWidgetNavigationDelegate InCustomDelegate)
```

AST · строки 856–860

```
858 Вызывает SetNavigationRuleInternal(Direction, EUINavigationRule::CustomBoundary, NAME_None, nullptr, InCustomDelegate)
859 Вызывает BuildNavigation()
```

<a id="sym-1586255"></a>

## UWidget::SetAllNavigationRules

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 862 · function

```
void UWidget::SetAllNavigationRules(EUINavigationRule Rule,FName WidgetToFocus)
```

AST · строки 862–871

```
864 Вызывает SetNavigationRuleInternal(EUINavigation::Up, Rule, WidgetToFocus)
865 Вызывает SetNavigationRuleInternal(EUINavigation::Down, Rule, WidgetToFocus)
866 Вызывает SetNavigationRuleInternal(EUINavigation::Left, Rule, WidgetToFocus)
867 Вызывает SetNavigationRuleInternal(EUINavigation::Right, Rule, WidgetToFocus)
868 Вызывает SetNavigationRuleInternal(EUINavigation::Next, Rule, WidgetToFocus)
869 Вызывает SetNavigationRuleInternal(EUINavigation::Previous, Rule, WidgetToFocus)
870 Вызывает BuildNavigation()
```

<a id="sym-1586256"></a>

## UWidget::SetNavigationMethod

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 873 · function

```
void UWidget::SetNavigationMethod(const TInstancedStruct<FNavigationMethod> & NavigationMethod)
```

AST · строки 873–883

```
875 Если (Navigation == nullptr)
877   Записывает в Navigation значение NewObject<UWidgetNavigation>(this)
880 Записывает в Navigation->NavigationMethod значение NavigationMethod
882 Вызывает BuildNavigation()
```

<a id="sym-1586257"></a>

## UWidget::GetParent

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 885 · function

```
UPanelWidget * UWidget::GetParent() const
```

AST · строки 885–893

```
887 Если ( Slot )
889   Возвращает Slot->Parent
892 Возвращает nullptr
```

<a id="sym-1586258"></a>

## UWidget::RemoveFromParent

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 895 · function

```
void UWidget::RemoveFromParent()
```

AST · строки 895–922

```
897 Если (!HasAnyFlags(RF_BeginDestroyed))
899   Если (bIsManagedByGameViewportSubsystem)
901     Если (UGameViewportSubsystem* Subsystem = UGameViewportSubsystem::Get())
903       Вызывает Subsystem->RemoveWidget(this)
906   Иначе
906     Если (UPanelWidget* CurrentParent = GetParent())
908       Вызывает CurrentParent->RemoveChild(this)
910     Иначе
912       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
913         Если (GetCachedWidget().IsValid() && GetCachedWidget()->GetParentWidget().IsValid() && !IsDesignTime())
915           Объявляет — FText WarningMessage = FText::Format(LOCTEXT("RemoveFromParentWithNoParent", "UWidget::RemoveFromParent() called on '{0}' which has no UMG parent (if it was added directly to a native Slate widget via TakeWidget() then it must be removed explicitly rather than via RemoveFromParent())"), FText::AsCultureInvariant(GetPathName()));
917           Вызывает FMessageLog("PIE").Info(WarningMessage)
```

<a id="sym-1586259"></a>

## UWidget::GetCachedGeometry

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 924 · function

```
const FGeometry & UWidget::GetCachedGeometry() const
```

Возвращает результат GetTickSpaceGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 924–927

```
926 Возвращает GetTickSpaceGeometry()
```

<a id="sym-1586260"></a>

## UWidget::GetTickSpaceGeometry

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 929 · function

```
const FGeometry & UWidget::GetTickSpaceGeometry() const
```

Границы Ctags · строки 929–938

```
931 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
932 Если ( SafeWidget.IsValid() )
934   Возвращает SafeWidget->GetTickSpaceGeometry()
937 Возвращает SNullWidget::NullWidget->GetTickSpaceGeometry()
```

<a id="sym-1586261"></a>

## UWidget::GetPaintSpaceGeometry

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 940 · function

```
const FGeometry & UWidget::GetPaintSpaceGeometry() const
```

Границы Ctags · строки 940–949

```
942 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
943 Если (SafeWidget.IsValid())
945   Возвращает SafeWidget->GetPaintSpaceGeometry()
948 Возвращает SNullWidget::NullWidget->GetPaintSpaceGeometry()
```

<a id="sym-1586262"></a>

## UWidget::VerifySynchronizeProperties

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 952 · function

```
void UWidget::VerifySynchronizeProperties()
```

AST · строки 952–955

```
954 Вызывает ensureMsgf(bRoutedSynchronizeProperties, TEXT("%s failed to route SynchronizeProperties.  Please call Super::SynchronizeProperties() in your <className>::SynchronizeProperties() function."), *GetFullName())
```

<a id="sym-1586263"></a>

## UWidget::OnWidgetRebuilt

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 958 · function

```
void UWidget::OnWidgetRebuilt()
```

AST · строки 958–960

```
959 Пустое тело функции.
```

<a id="sym-1586264"></a>

## UWidget::TakeWidget

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 962 · function

```
TSharedRef<SWidget> UWidget::TakeWidget()
```

AST · строки 962–983

```
964 Вызывает LLM_SCOPE_BYTAG(UI_UMG)
966 Ветка препроцессора — #if WIDGET_INCLUDE_RELFECTION_METADATA
967   Объявляет — UObject* SourceAsset = GetSourceAssetOrClass();
968   Объявляет — UClass* WidgetClass = GetClass();
969   Если (SourceAsset && WidgetClass)
971     Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(SourceAsset->GetPackage(), ELLMTagSet::Assets)
972     Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(WidgetClass, ELLMTagSet::AssetClasses)
973     Вызывает UE_TRACE_METADATA_SCOPE_ASSET(SourceAsset, WidgetClass)
975     Возвращает TakeWidget_Private([](UUserWidget* Widget, TSharedRef<SWidget> Content) -> TSharedPtr<SObjectWidget> { return SNew(SObjectWidget, Widget)[Content]; })
980 Возвращает TakeWidget_Private([](UUserWidget* Widget, TSharedRef<SWidget> Content) -> TSharedPtr<SObjectWidget> { return SNew(SObjectWidget, Widget)[Content]; })
```

<a id="sym-1586265"></a>

## UWidget::TakeWidget::__anon516028440202

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 975 · function

```
TSharedPtr<SObjectWidget> UWidget::TakeWidget::__anon516028440202(UUserWidget* Widget, TSharedRef<SWidget> Content)
```

Лямбда AST · строки 975–977

```
975 Захват лямбды — []
976 Возвращает SNew(SObjectWidget, Widget)[Content]
```

<a id="sym-1586266"></a>

## UWidget::TakeWidget::__anon516028440302

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 980 · function

```
TSharedPtr<SObjectWidget> UWidget::TakeWidget::__anon516028440302(UUserWidget* Widget, TSharedRef<SWidget> Content)
```

Лямбда AST · строки 980–982

```
980 Захват лямбды — []
981 Возвращает SNew(SObjectWidget, Widget)[Content]
```

<a id="sym-1586267"></a>

## UWidget::TakeWidget_Private

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 985 · function

```
TSharedRef<SWidget> UWidget::TakeWidget_Private(ConstructMethodType ConstructMethod)
```

AST · строки 985–1100

```
987 Объявляет — bool bNewlyCreated = false;
988 Объявляет — TSharedPtr<SWidget> PublicWidget;
991 Если (!MyWidget.IsValid())
993   Записывает в PublicWidget значение RebuildWidget()
995   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
996     Вызывает ensureMsgf(PublicWidget.Get() != &SNullWidget::NullWidget.Get(), TEXT("Don't return SNullWidget from RebuildWidget, because we mutate the state of the return.  Return a SSpacer if you need to return a no-op widget."))
999   Записывает в MyWidget значение PublicWidget
1001   Записывает в bNewlyCreated значение true
1003 Иначе
1005   Записывает в PublicWidget значение MyWidget.Pin()
1009 Если (IsA(UUserWidget::StaticClass()))
1011   Объявляет — TSharedPtr<SObjectWidget> SafeGCWidget = MyGCWidget.Pin();
1014   Если (SafeGCWidget.IsValid())
1016     Вызывает ensure(bNewlyCreated == false)
1017     Записывает в PublicWidget значение SafeGCWidget
1019   Иначе
1021     Записывает в SafeGCWidget значение ConstructMethod(Cast<UUserWidget>(this), PublicWidget.ToSharedRef())
1023     Записывает в MyGCWidget значение SafeGCWidget
1024     Записывает в PublicWidget значение SafeGCWidget
1027 Если (bWrappedByComponent)
1030   Объявляет — const UWidgetTree* WidgetTree = Cast<UWidgetTree>(GetOuter());
1031   Если (const UUserWidget* UserWidget = WidgetTree ? Cast<UUserWidget>(WidgetTree->GetOuter()) : nullptr)
1033     Если (UUIComponentUserWidgetExtension* Extension = UserWidget->GetExtension<UUIComponentUserWidgetExtension>())
1035       Перебор — for (UUIComponent* Component : Extension->GetComponentsFor(this))
1037         Если (bNewlyCreated)
1039           Объявляет — TSharedRef<SWidget> SafeComponentWidget = Component->RebuildWidgetWithContent(PublicWidget.ToSharedRef());
1041           Если (SafeComponentWidget != PublicWidget)
1043             Ветка препроцессора — #if WITH_EDITOR
1044               Если (IsDesignTime())
1046                 Вызывает SafeComponentWidget->SetVisibility(EVisibility::Visible)
1049             Записывает в ComponentWrapperWidget значение SafeComponentWidget
1050             Записывает в PublicWidget значение SafeComponentWidget
1053         Иначе
1053           Если (ComponentWrapperWidget.IsValid())
1055             Записывает в PublicWidget значение ComponentWrapperWidget.Pin()
1062 Ветка препроцессора — #if WITH_EDITOR
1063   Если (IsDesignTime())
1065     Если (bNewlyCreated)
1067       Объявляет — TSharedRef<SWidget> SafeDesignWidget = RebuildDesignWidget(PublicWidget.ToSharedRef());
1068       Если (SafeDesignWidget != PublicWidget)
1070         Записывает в DesignWrapperWidget значение SafeDesignWidget
1071         Записывает в PublicWidget значение SafeDesignWidget
1074     Иначе
1074       Если (DesignWrapperWidget.IsValid())
1076         Записывает в PublicWidget значение DesignWrapperWidget.Pin()
1081 Если (bNewlyCreated)
1083   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1084     Записывает в bRoutedSynchronizeProperties значение false
1087   Ветка препроцессора — #if WIDGET_INCLUDE_RELFECTION_METADATA
1088     Объявляет — UObject* SourceAsset = GetSourceAssetOrClass();
1089     Объявляет — UClass* WidgetClass = GetClass();
1091     Вызывает PublicWidget->AddMetadata<FReflectionMetaData>(MakeShared<FReflectionMetaData>(GetFName(), WidgetClass, this, SourceAsset))
1094   Вызывает SynchronizeProperties()
1095   Вызывает VerifySynchronizeProperties()
1096   Вызывает OnWidgetRebuilt()
1099 Возвращает PublicWidget.ToSharedRef()
```

<a id="sym-1586268"></a>

## UWidget::GetCachedWidget

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1102 · function

```
TSharedPtr<SWidget> UWidget::GetCachedWidget() const
```

AST · строки 1102–1110

```
1104 Если (MyGCWidget.IsValid())
1106   Возвращает MyGCWidget.Pin()
1109 Возвращает MyWidget.Pin()
```

<a id="sym-1586269"></a>

## UWidget::GetCachedWrappedWidget

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1112 · function

```
TSharedPtr<SWidget> UWidget::GetCachedWrappedWidget() const
```

AST · строки 1112–1126

```
1114 Ветка препроцессора — #if WITH_EDITOR
1115   Если (DesignWrapperWidget.IsValid())
1117     Возвращает DesignWrapperWidget.Pin()
1121 Если (ComponentWrapperWidget.IsValid())
1123   Возвращает ComponentWrapperWidget.Pin()
1125 Возвращает GetCachedWidget()
```

<a id="sym-1586270"></a>

## UWidget::IsConstructed

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1128 · function

```
bool UWidget::IsConstructed() const
```

AST · строки 1128–1132

```
1130 Объявляет — const TSharedPtr<SWidget>& SafeWidget = GetCachedWidget();
1131 Возвращает SafeWidget.IsValid()
```

<a id="sym-1586271"></a>

## UWidget::RebuildDesignWidget

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1136 · function

```
TSharedRef<SWidget> UWidget::RebuildDesignWidget(TSharedRef<SWidget> Content)
```

AST · строки 1136–1139

```
1138 Возвращает Content
```

<a id="sym-1586272"></a>

## UWidget::CreateDesignerOutline

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1141 · function

```
TSharedRef<SWidget> UWidget::CreateDesignerOutline(TSharedRef<SWidget> Content) const
```

AST · строки 1141–1163

```
1143 Возвращает SNew(SOverlay) .Visibility(EVisibility::Visible) .AddMetaData<FInvisibleToWidgetReflectorMetaData>(FInvisibleToWidgetReflectorMetaData()) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ Content ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .AddMetaData<FInvisibleToWidgetReflectorMetaData>(FInvisibleToWidgetReflectorMetaData()) .DesiredSizeScale(FVector2D(0.0f, 0.0f)) .Visibility(HasAnyDesignerFlags(EWidgetDesignFlags::ShowOutline) ? EVisibility::HitTestInvisible : EVisibility::Collapsed) .BorderImage(FUMGStyle::Get().GetBrush("MarchingAnts")) ]
```

<a id="sym-1586273"></a>

## UWidget::GetGameInstance

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1167 · function

```
UGameInstance * UWidget::GetGameInstance() const
```

AST · строки 1167–1175

```
1169 Если (UWorld* World = GetWorld())
1171   Возвращает World->GetGameInstance()
1174 Возвращает nullptr
```

<a id="sym-1586274"></a>

## UWidget::GetOwningPlayer

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1177 · function

```
APlayerController * UWidget::GetOwningPlayer() const
```

AST · строки 1177–1185

```
1179 Объявляет — UWidgetTree* WidgetTree = Cast<UWidgetTree>(GetOuter());
1180 Если (UUserWidget* UserWidget = WidgetTree ? Cast<UUserWidget>(WidgetTree->GetOuter()) : nullptr)
1182   Возвращает UserWidget->GetOwningPlayer()
1184 Возвращает nullptr
```

<a id="sym-1586275"></a>

## UWidget::GetOwningLocalPlayer

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1187 · function

```
ULocalPlayer * UWidget::GetOwningLocalPlayer() const
```

AST · строки 1187–1195

```
1189 Объявляет — UWidgetTree* WidgetTree = Cast<UWidgetTree>(GetOuter());
1190 Если (UUserWidget* UserWidget = WidgetTree ? Cast<UUserWidget>(WidgetTree->GetOuter()) : nullptr)
1192   Возвращает UserWidget->GetOwningLocalPlayer()
1194 Возвращает nullptr
```

<a id="sym-1586276"></a>

## UWidget::SetDesignerFlags

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1201 · function

```
void UWidget::SetDesignerFlags(EWidgetDesignFlags NewFlags)
```

AST · строки 1201–1210

```
1203 Записывает в DesignerFlags значение static_cast<uint8>(GetDesignerFlags() | NewFlags)
1205 Объявляет — INamedSlotInterface* NamedSlotWidget = Cast<INamedSlotInterface>(this);
1206 Если (NamedSlotWidget)
1208   Вызывает NamedSlotWidget->SetNamedSlotDesignerFlags(NewFlags)
```

<a id="sym-1586277"></a>

## UWidget::SetDisplayLabel

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1212 · function

```
void UWidget::SetDisplayLabel(const FString & InDisplayLabel)
```

Выполняет присваивание DisplayLabel из InDisplayLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1212–1215

```
1214 Записывает в DisplayLabel значение InDisplayLabel
```

<a id="sym-1586278"></a>

## UWidget::GetCategoryName

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1217 · function

```
const FString & UWidget::GetCategoryName() const
```

Границы Ctags · строки 1217–1220

```
1219 Возвращает CategoryName
```

<a id="sym-1586279"></a>

## UWidget::SetCategoryName

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1222 · function

```
void UWidget::SetCategoryName(const FString & InValue)
```

Выполняет присваивание CategoryName из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1222–1225

```
1224 Записывает в CategoryName значение InValue
```

<a id="sym-1586280"></a>

## UWidget::IsGeneratedName

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1227 · function

```
bool UWidget::IsGeneratedName() const
```

AST · строки 1227–1252

```
1229 Если (!DisplayLabel.IsEmpty())
1231   Возвращает false
1234 Объявляет — FString Name = GetName();
1236 Если (Name == GetClass()->GetName() || Name.StartsWith(GetClass()->GetName() + TEXT("_")))
1238   Возвращает true
1240 Иначе
1240   Если (GetClass()->ClassGeneratedBy != nullptr)
1242     Объявляет — FString BaseNameForBP = GetClass()->GetName();
1243     Вызывает BaseNameForBP.RemoveFromEnd(TEXT("_C"), ESearchCase::CaseSensitive)
1245     Если (Name == BaseNameForBP || Name.StartsWith(BaseNameForBP + TEXT("_")))
1247       Возвращает true
1251 Возвращает false
```

<a id="sym-1586281"></a>

## UWidget::GetLabelMetadata

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1254 · function

```
FString UWidget::GetLabelMetadata() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1254–1257

```
1256 Возвращает TEXT("")
```

<a id="sym-1586282"></a>

## UWidget::GetLabelText

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1259 · function

```
FText UWidget::GetLabelText() const
```

Возвращает результат GetDisplayNameBase без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1259–1262

```
1261 Возвращает GetDisplayNameBase()
```

<a id="sym-1586283"></a>

## UWidget::GetLabelTextWithMetadata

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1264 · function

```
FText UWidget::GetLabelTextWithMetadata() const
```

AST · строки 1264–1277

```
1266 Объявляет — FText Label = GetDisplayNameBase();
1268 Если (!bIsVariable || !GetLabelMetadata().IsEmpty())
1270   Объявляет — FFormatNamedArguments Args;
1271   Вызывает Args.Add(TEXT("BaseName"), Label)
1272   Вызывает Args.Add(TEXT("Metadata"), FText::FromString(GetLabelMetadata()))
1273   Записывает в Label значение FText::Format(LOCTEXT("NonVariableLabelFormat", "[{BaseName}]{Metadata}"), Args)
1276 Возвращает Label
```

<a id="sym-1586284"></a>

## UWidget::GetDisplayNameBase

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1279 · function

```
FText UWidget::GetDisplayNameBase() const
```

AST · строки 1279–1290

```
1281 Объявляет — const bool bHasDisplayLabel = !DisplayLabel.IsEmpty();
1282 Если (IsGeneratedName() && !bIsVariable)
1284   Возвращает GetClass()->GetDisplayNameText()
1286 Иначе
1288   Возвращает FText::FromString(bHasDisplayLabel ? DisplayLabel : GetName())
```

<a id="sym-1586285"></a>

## UWidget::GetPaletteCategory

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1292 · function

```
const FText UWidget::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Uncategorized", "Uncategorized". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1292–1295

```
1294 Возвращает LOCTEXT("Uncategorized", "Uncategorized")
```

<a id="sym-1586286"></a>

## UWidget::CreatedFromPalette

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1297 · function

```
void UWidget::CreatedFromPalette()
```

AST · строки 1297–1307

```
1300 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>();
1301 Если (!UISettings->bAuthorizeAutomaticWidgetVariableCreation)
1303   Записывает в bIsVariable значение false
1306 Вызывает OnCreationFromPalette()
```

<a id="sym-1586287"></a>

## UWidget::GetVisibilityInDesigner

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1309 · function

```
EVisibility UWidget::GetVisibilityInDesigner() const
```

Выбирает возвращаемое выражение по условию bHiddenInDesigner. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 1309–1312

```
1311 Возвращает bHiddenInDesigner ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1586288"></a>

## UWidget::IsEditorWidget

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1314 · function

```
bool UWidget::IsEditorWidget() const
```

AST · строки 1314–1333

```
1316 Если (UWidgetTree* WidgetTree = Cast<UWidgetTree>(GetOuter()))
1319   Объявляет — bool bIsEditorWidgetPreview = WidgetTree->RootWidget && WidgetTree->RootWidget->WidgetGeneratedBy.IsValid();
1320   Объявляет — UObject* WidgetBPObject = bIsEditorWidgetPreview ? WidgetTree->RootWidget->WidgetGeneratedBy.Get() : WidgetTree->GetOuter();
1322   Если (UUserWidgetBlueprint* WidgetBP = Cast<UUserWidgetBlueprint>(WidgetBPObject))
1324     Возвращает WidgetBP->AllowEditorWidget()
1326   Иначе
1326     Если (UUserWidget* UserWidget = Cast<UUserWidget>(WidgetBPObject))
1328       Возвращает UserWidget->IsEditorUtility()
1332 Возвращает false
```

<a id="sym-1586289"></a>

## UWidget::IsVisibleInDesigner

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1335 · function

```
bool UWidget::IsVisibleInDesigner() const
```

AST · строки 1335–1354

```
1337 Если (bHiddenInDesigner)
1339   Возвращает false
1342 Объявляет — UWidget* Parent = GetParent();
1343 Цикл с условием — while (Parent != nullptr)
1345   Если (Parent->bHiddenInDesigner)
1347     Возвращает false
1350   Записывает в Parent значение Parent->GetParent()
1353 Возвращает true
```

<a id="sym-1586290"></a>

## UWidget::PostEditChangeProperty

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1356 · function

```
void UWidget::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1356–1369

```
1358 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1360 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
1361 Если (SafeWidget.IsValid())
1363   Вызывает SynchronizeProperties()
1365 Иначе
1367   Вызывает SynchronizeAccessibleData()
```

<a id="sym-1586291"></a>

## UWidget::SelectByDesigner

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1371 · function

```
void UWidget::SelectByDesigner()
```

AST · строки 1371–1381

```
1373 Вызывает OnSelectedByDesigner()
1375 Объявляет — UWidget* Parent = GetParent();
1376 Цикл с условием — while ( Parent != nullptr )
1378   Вызывает Parent->OnDescendantSelectedByDesigner(this)
1379   Записывает в Parent значение Parent->GetParent()
```

<a id="sym-1586292"></a>

## UWidget::DeselectByDesigner

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1383 · function

```
void UWidget::DeselectByDesigner()
```

AST · строки 1383–1393

```
1385 Вызывает OnDeselectedByDesigner()
1387 Объявляет — UWidget* Parent = GetParent();
1388 Цикл с условием — while ( Parent != nullptr )
1390   Вызывает Parent->OnDescendantDeselectedByDesigner(this)
1391   Записывает в Parent значение Parent->GetParent()
```

<a id="sym-1586293"></a>

## UWidget::PreSave

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1399 · function

```
void UWidget::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1399–1406

```
1401 Вызывает Super::PreSave(ObjectSaveContext)
1405 Вызывает SynchronizeAccessibleData()
```

<a id="sym-1586294"></a>

## UWidget::Modify

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1409 · function

```
bool UWidget::Modify(bool bAlwaysMarkDirty)
```

AST · строки 1409–1420

```
1411 Объявляет — bool Modified = Super::Modify(bAlwaysMarkDirty);
1413 Если ( Slot )
1415   Вызывает Slot->SetFlags(RF_Transactional)
1416   Обновляет Modified операцией |= с Slot->Modify(bAlwaysMarkDirty)
1419 Возвращает Modified
```

<a id="sym-1586295"></a>

## UWidget::IsChildOf

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1423 · function

```
bool UWidget::IsChildOf(UWidget * PossibleParent)
```

AST · строки 1423–1436

```
1425 Объявляет — UPanelWidget* Parent = GetParent();
1426 Если ( Parent == nullptr )
1428   Возвращает false
1430 Иначе
1430   Если ( Parent == PossibleParent )
1432     Возвращает true
1435 Возвращает Parent->IsChildOf(PossibleParent)
```

<a id="sym-1586296"></a>

## UWidget::RebuildWidget

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1438 · function

```
TSharedRef<SWidget> UWidget::RebuildWidget()
```

AST · строки 1438–1442

```
1440 Вызывает ensureMsgf(false, TEXT("You must implement RebuildWidget() in your child class"))
1441 Возвращает SNew(SSpacer)
```

<a id="sym-1586297"></a>

## UWidget::SynchronizeProperties

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1444 · function

```
void UWidget::SynchronizeProperties()
```

AST с фрагментами · строки 1444–1541

```
1446 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1447   Записывает в bRoutedSynchronizeProperties значение true
1451 Вызывает SynchronizeAccessibleData()
1456 Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
1457 Если ( !SafeWidget.IsValid() )
1459   Завершает вызов без значения
1462 Ветка препроцессора — #if WITH_EDITOR
1463   Объявляет — TSharedPtr<SWidget> SafeContentWidget = MyGCWidget.IsValid() ? MyGCWidget.Pin() : MyWidget.Pin();
1466 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1467 Ветка препроцессора — #if WITH_EDITOR
1469   Если ( IsDesignTime() )
1471     Вызывает SafeWidget->SetEnabled(true)
1472     Вызывает SafeWidget->SetVisibility(BIND_UOBJECT_ATTRIBUTE(EVisibility, GetVisibilityInDesigner))
1474   Фрагмент с неоднозначным синтаксисом — else
1477 Если ( bOverride_Cursor /*|| CursorDelegate.IsBound()*/ )
1479   Вызывает SafeWidget->SetCursor(Cursor)
1482 Вызывает SafeWidget->SetEnabled(BITFIELD_PROPERTY_BINDING( bIsEnabled ))
1483 Вызывает SafeWidget->SetVisibility(OPTIONAL_BINDING_CONVERT(ESlateVisibility, Visibility, EVisibility, ConvertVisibility))
1486 Ветка препроцессора — #if WITH_EDITOR
1491   Вызывает SafeContentWidget->SetClipping(Clipping)
1492   Ветка препроцессора — #else
1493     Вызывает SafeWidget->SetClipping(Clipping)
1496 Вызывает SafeWidget->SetPixelSnapping(PixelSnapping)
1497 Вызывает SafeWidget->SetFlowDirectionPreference(FlowDirectionPreference)
1499 Вызывает SafeWidget->ForceVolatile(bIsVolatile)
1501 Вызывает SafeWidget->SetRenderOpacity(RenderOpacity)
1503 Вызывает UpdateRenderTransform()
1504 Вызывает SafeWidget->SetRenderTransformPivot(RenderTransformPivot)
1506 Если ( ToolTipWidgetDelegate.IsBound() && !IsDesignTime() )
1508   Объявляет — TSharedRef<FDelegateToolTip> ToolTip = MakeShareable(new FDelegateToolTip());
1509   Записывает в ToolTip->ToolTipWidgetDelegate значение ToolTipWidgetDelegate
1510   Вызывает SafeWidget->SetToolTip(ToolTip)
1512 Иначе
1512   Если ( ToolTipWidget != nullptr )
1514     Объявляет — TSharedRef<SToolTip> ToolTip = SNew(SToolTip) .TextMargin(FMargin(0)) .BorderImage(nullptr) [ ToolTipWidget->TakeWidget() ];
1521     Вызывает SafeWidget->SetToolTip(ToolTip)
1523   Иначе
1523     Если ( !ToolTipText.IsEmpty() || ToolTipTextDelegate.IsBound() )
1525       Вызывает SafeWidget->SetToolTipText(PROPERTY_BINDING(FText, ToolTipText))
1528 Ветка препроцессора — #if WITH_ACCESSIBILITY
1529   Если (AccessibleWidgetData)
1531     Объявляет — TSharedPtr<SWidget> AccessibleWidget = GetAccessibleWidget();
1532     Если (AccessibleWidget.IsValid())
1534       Вызывает AccessibleWidget->SetAccessibleBehavior((EAccessibleBehavior)AccessibleWidgetData->AccessibleBehavior, AccessibleWidgetData->CreateAccessibleTextAttribute(), EAccessibleType::Main)
1535       Вызывает AccessibleWidget->SetAccessibleBehavior((EAccessibleBehavior)AccessibleWidgetData->AccessibleSummaryBehavior, AccessibleWidgetData->CreateAccessibleSummaryTextAttribute(), EAccessibleType::Summary)
1536       Вызывает AccessibleWidget->SetCanChildrenBeAccessible(AccessibleWidgetData->bCanChildrenBeAccessible)
1540 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586298"></a>

## UWidget::SynchronizeAccessibleData

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1544 · function

```
void UWidget::SynchronizeAccessibleData()
```

AST · строки 1544–1566

```
1546 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1547   Если (bOverrideAccessibleDefaults)
1549     Если (!AccessibleWidgetData)
1551       Записывает в AccessibleWidgetData значение NewObject<USlateAccessibleWidgetData>(this)
1553     Записывает в AccessibleWidgetData->bCanChildrenBeAccessible значение bCanChildrenBeAccessible
1554     Записывает в AccessibleWidgetData->AccessibleBehavior значение AccessibleBehavior
1555     Записывает в AccessibleWidgetData->AccessibleText значение AccessibleText
1556     Записывает в AccessibleWidgetData->AccessibleTextDelegate значение AccessibleTextDelegate
1557     Записывает в AccessibleWidgetData->AccessibleSummaryBehavior значение AccessibleSummaryBehavior
1558     Записывает в AccessibleWidgetData->AccessibleSummaryText значение AccessibleSummaryText
1559     Записывает в AccessibleWidgetData->AccessibleSummaryTextDelegate значение AccessibleSummaryTextDelegate
1561   Иначе
1561     Если (AccessibleWidgetData)
1563       Записывает в AccessibleWidgetData значение nullptr
```

<a id="sym-1586299"></a>

## UWidget::GetAccessibleWidget

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1569 · function

```
TSharedPtr<SWidget> UWidget::GetAccessibleWidget() const
```

Возвращает результат GetCachedWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1569–1572

```
1571 Возвращает GetCachedWidget()
```

<a id="sym-1586300"></a>

## UWidget::GetAccessibleText

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1575 · function

```
FText UWidget::GetAccessibleText() const
```

AST · строки 1575–1585

```
1577 Ветка препроцессора — #if WITH_ACCESSIBILITY
1578   Объявляет — TSharedPtr<SWidget> AccessibleWidget = GetAccessibleWidget();
1579   Если (AccessibleWidget.IsValid())
1581     Возвращает AccessibleWidget->GetAccessibleText()
1584 Возвращает FText::GetEmpty()
```

<a id="sym-1586301"></a>

## UWidget::GetAccessibleSummaryText

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1587 · function

```
FText UWidget::GetAccessibleSummaryText() const
```

AST · строки 1587–1597

```
1589 Ветка препроцессора — #if WITH_ACCESSIBILITY
1590   Объявляет — TSharedPtr<SWidget> AccessibleWidget = GetAccessibleWidget();
1591   Если (AccessibleWidget.IsValid())
1593     Возвращает AccessibleWidget->GetAccessibleSummary()
1596 Возвращает FText::GetEmpty()
```

<a id="sym-1586302"></a>

## UWidget::GetSourceAssetOrClass

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1599 · function

```
UObject * UWidget::GetSourceAssetOrClass() const
```

AST · строки 1599–1622

```
1601 Объявляет — UObject* SourceAsset = nullptr;
1603 Ветка препроцессора — #if WITH_EDITOR
1606   Записывает в SourceAsset значение WidgetGeneratedBy.Get()
1607   Ветка препроцессора — #else
1608     Ветка препроцессора — #if UE_HAS_WIDGET_GENERATED_BY_CLASS
1609       Записывает в SourceAsset значение WidgetGeneratedByClass.Get()
1613 Если (!SourceAsset)
1615   Если (UWidget* WidgetOuter = GetTypedOuter<UWidget>())
1617     Возвращает WidgetOuter->GetSourceAssetOrClass()
1621 Возвращает SourceAsset
```

<a id="sym-1586303"></a>

## UWidget::BuildNavigation

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1624 · function

```
void UWidget::BuildNavigation()
```

AST · строки 1624–1642

```
1626 Если ( Navigation != nullptr )
1628   Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
1630   Если ( SafeWidget.IsValid() )
1632     Объявляет — TSharedPtr<FNavigationMetaData> MetaData = SafeWidget->GetMetaData<FNavigationMetaData>();
1633     Если ( !MetaData.IsValid() )
1635       Записывает в MetaData значение MakeShared<FNavigationMetaData>()
1636       Вызывает SafeWidget->AddMetadata(MetaData.ToSharedRef())
1639     Вызывает Navigation->UpdateMetaData(MetaData.ToSharedRef())
```

<a id="sym-1586304"></a>

## UWidget::GetWorld

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1644 · function

```
UWorld * UWidget::GetWorld() const
```

AST · строки 1644–1654

```
1648 Если ( UWidgetTree* OwningTree = Cast<UWidgetTree>(GetOuter()) )
1650   Возвращает OwningTree->GetWorld()
1653 Возвращает Super::GetWorld()
```

<a id="sym-1586305"></a>

## UWidget::BeginDestroy

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1656 · function

```
void UWidget::BeginDestroy()
```

AST · строки 1656–1666

```
1658 Если (bIsManagedByGameViewportSubsystem)
1660   Если (UGameViewportSubsystem* Subsystem = UGameViewportSubsystem::Get())
1662     Вызывает Subsystem->RemoveWidget(this)
1665 Вызывает Super::BeginDestroy()
```

<a id="sym-1586306"></a>

## UWidget::FinishDestroy

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1668 · function

```
void UWidget::FinishDestroy()
```

AST · строки 1668–1672

```
1670 Вызывает Super::FinishDestroy()
1671 Вызывает DEC_DWORD_STAT(STAT_SlateUTotalWidgets)
```

<a id="sym-1586307"></a>

## UWidget::ConvertSerializedVisibilityToRuntime

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1674 · function

```
EVisibility UWidget::ConvertSerializedVisibilityToRuntime(ESlateVisibility Input)
```

AST · строки 1674–1692

```
1676 Выбор ветви — switch ( Input )
1678   Ветка ESlateVisibility::Visible
1679     Возвращает EVisibility::Visible
1680   Ветка ESlateVisibility::Collapsed
1681     Возвращает EVisibility::Collapsed
1682   Ветка ESlateVisibility::Hidden
1683     Возвращает EVisibility::Hidden
1684   Ветка ESlateVisibility::HitTestInvisible
1685     Возвращает EVisibility::HitTestInvisible
1686   Ветка ESlateVisibility::SelfHitTestInvisible
1687     Возвращает EVisibility::SelfHitTestInvisible
1688   Ветка default
1689     Вызывает check(false)
1690     Возвращает EVisibility::Visible
```

<a id="sym-1586308"></a>

## UWidget::ConvertRuntimeToSerializedVisibility

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1694 · function

```
ESlateVisibility UWidget::ConvertRuntimeToSerializedVisibility(const EVisibility & Input)
```

AST · строки 1694–1721

```
1696 Если ( Input == EVisibility::Visible )
1698   Возвращает ESlateVisibility::Visible
1700 Иначе
1700   Если ( Input == EVisibility::Collapsed )
1702     Возвращает ESlateVisibility::Collapsed
1704   Иначе
1704     Если ( Input == EVisibility::Hidden )
1706       Возвращает ESlateVisibility::Hidden
1708     Иначе
1708       Если ( Input == EVisibility::HitTestInvisible )
1710         Возвращает ESlateVisibility::HitTestInvisible
1712       Иначе
1712         Если ( Input == EVisibility::SelfHitTestInvisible )
1714           Возвращает ESlateVisibility::SelfHitTestInvisible
1716         Иначе
1718           Вызывает check(false)
1719           Возвращает ESlateVisibility::Visible
```

<a id="sym-1586309"></a>

## UWidget::ConvertSerializedSizeParamToRuntime

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1723 · function

```
FSizeParam UWidget::ConvertSerializedSizeParamToRuntime(const FSlateChildSize & Input)
```

AST · строки 1723–1733

```
1725 Выбор ветви — switch ( Input.SizeRule )
1727   Ветка default
1728   Ветка ESlateSizeRule::Automatic
1729     Возвращает FAuto()
1730   Ветка ESlateSizeRule::Fill
1731     Возвращает FStretch(Input.Value)
```

<a id="sym-1586310"></a>

## UWidget::FindChildContainingDescendant

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1735 · function

```
UWidget * UWidget::FindChildContainingDescendant(UWidget * Root,UWidget * Descendant)
```

AST · строки 1735–1757

```
1737 Если ( Root == nullptr )
1739   Возвращает nullptr
1742 Объявляет — UWidget* Parent = Descendant->GetParent();
1744 Цикл с условием — while ( Parent != nullptr )
1747   Если ( Parent == Root )
1749     Возвращает Descendant
1752   Записывает в Descendant значение Parent
1753   Записывает в Parent значение Parent->GetParent()
1756 Возвращает nullptr
```

<a id="sym-1586311"></a>

## UWidget::GetDefaultFontName

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1760 · function

```
FString UWidget::GetDefaultFontName()
```

AST · строки 1760–1766

```
1762 Объявляет — FString DefaultFontName = "/Engine/EngineFonts/Roboto";
1763 Вызывает GConfig->GetString(TEXT("SlateStyle"), TEXT("DefaultFontName"), DefaultFontName, GEngineIni)
1765 Возвращает DefaultFontName
```

<a id="sym-1586312"></a>

## UWidget::FindBinderClassForDestination

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1781 · function

```
TSubclassOf<UPropertyBinding> UWidget::FindBinderClassForDestination(FProperty * Property)
```

AST · строки 1781–1803

```
1783 Если (BinderClasses.IsEmpty())
1785   Объявляет — TArray<UClass*> PropertyBindingClasses;
1786   Вызывает GetDerivedClasses(UPropertyBinding::StaticClass(), PropertyBindingClasses)
1787   Вызывает BinderClasses.Reserve(PropertyBindingClasses.Num())
1788   Перебор — for (UClass* PropertyBindingClass : PropertyBindingClasses)
1790     Вызывает BinderClasses.Emplace(PropertyBindingClass)
1794 Перебор — for (TSubclassOf<UPropertyBinding>& BinderClass : BinderClasses)
1796   Если (BinderClass.GetDefaultObject()->IsSupportedDestination(Property))
1798     Возвращает BinderClass
1802 Возвращает nullptr
```

<a id="sym-1586313"></a>

## GenerateBinder

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1805 · function

```
UPropertyBinding * GenerateBinder(FDelegateProperty * DelegateProperty,UObject * Container,UObject * SourceObject,const FDynamicPropertyPath & BindingPath)
```

AST · строки 1805–1831

```
1807 Объявляет — FScriptDelegate* ScriptDelegate = DelegateProperty->GetPropertyValuePtr_InContainer(Container);
1808 Если ( ScriptDelegate )
1811   Объявляет — UFunction* SignatureFunction = DelegateProperty->SignatureFunction;
1812   Если ( SignatureFunction->NumParms == 1 )
1814     Если ( FProperty* ReturnProperty = SignatureFunction->GetReturnProperty() )
1816       Объявляет — TSubclassOf<UPropertyBinding> BinderClass = UWidget::FindBinderClassForDestination(ReturnProperty);
1817       Если ( BinderClass != nullptr )
1819         Объявляет — UPropertyBinding* Binder = NewObject<UPropertyBinding>(Container, BinderClass);
1820         Записывает в Binder->SourceObject значение SourceObject
1821         Записывает в Binder->SourcePath значение BindingPath
1822         Вызывает Binder->Bind(ReturnProperty, ScriptDelegate)
1824         Возвращает Binder
1830 Возвращает nullptr
```

<a id="sym-1586314"></a>

## UWidget::AddBinding

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1833 · function

```
bool UWidget::AddBinding(FDelegateProperty * DelegateProperty,UObject * SourceObject,const FDynamicPropertyPath & BindingPath)
```

AST · строки 1833–1859

```
1835 Если ( UPropertyBinding* Binder = GenerateBinder(DelegateProperty, this, SourceObject, BindingPath) )
1838   Цикл — for ( int32 BindingIndex = 0; BindingIndex < NativeBindings.Num(); BindingIndex++ )
1840     Если ( NativeBindings[BindingIndex]->DestinationProperty == DelegateProperty->GetFName() )
1842       Вызывает NativeBindings.RemoveAt(BindingIndex)
1843       Выходит из ближайшего цикла или switch — break;
1847   Вызывает NativeBindings.Add(Binder)
1850   Если ( MyWidget.IsValid() )
1852     Вызывает OnBindingChanged(DelegateProperty->GetFName())
1855   Возвращает true
1858 Возвращает false
```

<a id="sym-1586315"></a>

## UWidget::RegisterPostStateListener

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1861 · function

```
FDelegateHandle UWidget::RegisterPostStateListener(const FOnWidgetStateBroadcast::FDelegate & ListenerDelegate,bool bBroadcastCurrentState)
```

AST · строки 1861–1875

```
1863 Если (!bWidgetStateInitialized)
1865   Записывает в MyWidgetStateBitfield значение UWidgetStateSettings::Get()->GetInitialRegistrationBitfield(this)
1866   Записывает в bWidgetStateInitialized значение true
1869 Если (bBroadcastCurrentState)
1871   Вызывает ListenerDelegate.ExecuteIfBound(this, MyWidgetStateBitfield)
1874 Возвращает PostWidgetStateChanged.Add(ListenerDelegate)
```

<a id="sym-1586316"></a>

## UWidget::UnregisterPostStateListener

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1877 · function

```
void UWidget::UnregisterPostStateListener(const FDelegateHandle & ListenerDelegate)
```

Передаёт управление PostWidgetStateChanged.Remove с аргументами ListenerDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 1877–1880

```
1879 Вызывает PostWidgetStateChanged.Remove(ListenerDelegate)
```

<a id="sym-1586317"></a>

## UWidget::OnBindingChanged

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1882 · function

```
void UWidget::OnBindingChanged(const FName & Property)
```

AST · строки 1882–1885

```
1883 Пустое тело функции.
```

<a id="sym-1586318"></a>

## UWidget::BroadcastBinaryPostStateChange

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1887 · function

```
void UWidget::BroadcastBinaryPostStateChange(const FWidgetStateBitfield & StateChange,bool bInValue)
```

AST · строки 1887–1894

```
1889 Если (bShouldBroadcastState && bWidgetStateInitialized)
1891   Вызывает MyWidgetStateBitfield.SetBinaryState(StateChange, bInValue)
1892   Вызывает PostWidgetStateChanged.Broadcast(this, MyWidgetStateBitfield)
```

<a id="sym-1586319"></a>

## UWidget::BroadcastEnumPostStateChange

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1896 · function

```
void UWidget::BroadcastEnumPostStateChange(const FWidgetStateBitfield & StateChange)
```

AST · строки 1896–1898

```
1897 Пустое тело функции.
```

<a id="sym-1586320"></a>

## UE::UMG::Private::FindOrAddWidgetNotifyExtension

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1902 · function

```
UWidgetFieldNotificationExtension * UE::UMG::Private::FindOrAddWidgetNotifyExtension(UWidget * Widget)
```

AST · строки 1902–1924

```
1904 Если (UUserWidget* UserWidget = Cast<UUserWidget>(Widget))
1906   Если (UWidgetFieldNotificationExtension* Extension = UserWidget->GetExtension<UWidgetFieldNotificationExtension>())
1908     Возвращает Extension
1910   Возвращает UserWidget->AddExtension<UWidgetFieldNotificationExtension>()
1912 Иначе
1912   Если (UWidgetTree* WidgetTree = Cast<UWidgetTree>(Widget->GetOuter()))
1914     Если (UUserWidget* InnerUserWidget = Cast<UUserWidget>(WidgetTree->GetOuter()))
1916       Если (UWidgetFieldNotificationExtension* Extension = InnerUserWidget->GetExtension<UWidgetFieldNotificationExtension>())
1918         Возвращает Extension
1920       Возвращает InnerUserWidget->AddExtension<UWidgetFieldNotificationExtension>()
1923 Возвращает nullptr
```

<a id="sym-1586321"></a>

## UE::UMG::Private::FindWidgetNotifyExtension

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1925 · function

```
UWidgetFieldNotificationExtension * UE::UMG::Private::FindWidgetNotifyExtension(const UWidget * Widget)
```

AST · строки 1925–1945

```
1927 Если (const UUserWidget* UserWidget = Cast<const UUserWidget>(Widget))
1929   Если (UWidgetFieldNotificationExtension* Extension = UserWidget->GetExtension<UWidgetFieldNotificationExtension>())
1931     Возвращает Extension
1934 Иначе
1934   Если (const UWidgetTree* WidgetTree = Cast<const UWidgetTree>(Widget->GetOuter()))
1936     Если (const UUserWidget* InnerUserWidget = Cast<const UUserWidget>(WidgetTree->GetOuter()))
1938       Если (UWidgetFieldNotificationExtension* Extension = InnerUserWidget->GetExtension<UWidgetFieldNotificationExtension>())
1940         Возвращает Extension
1944 Возвращает nullptr
```

<a id="sym-1586322"></a>

## UWidget::AddFieldValueChangedDelegate

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1948 · function

```
FDelegateHandle UWidget::AddFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FFieldValueChangedDelegate InNewDelegate)
```

AST · строки 1948–1964

```
1950 Объявляет — FDelegateHandle Result;
1951 Если (InFieldId.IsValid())
1953   Если (UWidgetFieldNotificationExtension* Extension = UE::UMG::Private::FindOrAddWidgetNotifyExtension(this))
1955     Записывает в Result значение Extension->AddFieldValueChangedDelegate(this, InFieldId, MoveTemp(InNewDelegate))
1956     Если (Result.IsValid())
1958       Вызывает EnabledFieldNotifications.PadToNum(InFieldId.GetIndex() + 1, false)
1959       Записывает в EnabledFieldNotifications[InFieldId.GetIndex()] значение true
1963 Возвращает Result
```

<a id="sym-1586323"></a>

## UWidget::K2_AddFieldValueChangedDelegate

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1966 · function

```
void UWidget::K2_AddFieldValueChangedDelegate(FFieldNotificationId InFieldId,FFieldValueChangedDynamicDelegate InDelegate)
```

AST · строки 1966–1983

```
1968 Если (InFieldId.IsValid())
1970   Объявляет — const UE::FieldNotification::FFieldId FieldId = GetFieldNotificationDescriptor().GetField(GetClass(), InFieldId.FieldName);
1971   Если (ensureMsgf(FieldId.IsValid(), TEXT("The field should be compiled correctly.")))
1973     Если (UWidgetFieldNotificationExtension* Extension = UE::UMG::Private::FindOrAddWidgetNotifyExtension(this))
1975       Если (Extension->AddFieldValueChangedDelegate(this, FieldId, InDelegate).IsValid())
1977         Вызывает EnabledFieldNotifications.PadToNum(FieldId.GetIndex() + 1, false)
1978         Записывает в EnabledFieldNotifications[FieldId.GetIndex()] значение true
```

<a id="sym-1586324"></a>

## UWidget::RemoveFieldValueChangedDelegate

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1985 · function

```
bool UWidget::RemoveFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FDelegateHandle InHandle)
```

AST · строки 1985–1997

```
1987 Объявляет — bool bResult = false;
1988 Если (InFieldId.IsValid() && InHandle.IsValid() && EnabledFieldNotifications.IsValidIndex(InFieldId.GetIndex()) && EnabledFieldNotifications[InFieldId.GetIndex()])
1990   Объявляет — UWidgetFieldNotificationExtension* Extension = UE::UMG::Private::FindWidgetNotifyExtension(this);
1991   Вызывает checkf(Extension, TEXT("If the EnabledFieldNotifications is valid, then the Extension must also be valid."))
1992   Объявляет — UWidgetFieldNotificationExtension::FRemoveFromResult RemoveResult = Extension->RemoveFieldValueChangedDelegate(this, InFieldId, InHandle);
1993   Записывает в bResult значение RemoveResult.bRemoved
1994   Записывает в EnabledFieldNotifications[InFieldId.GetIndex()] значение RemoveResult.bHasOtherBoundDelegates
1996 Возвращает bResult
```

<a id="sym-1586325"></a>

## UWidget::K2_RemoveFieldValueChangedDelegate

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 1999 · function

```
void UWidget::K2_RemoveFieldValueChangedDelegate(FFieldNotificationId InFieldId,FFieldValueChangedDynamicDelegate InDelegate)
```

AST · строки 1999–2015

```
2001 Если (InFieldId.IsValid())
2003   Объявляет — const UE::FieldNotification::FFieldId FieldId = GetFieldNotificationDescriptor().GetField(GetClass(), InFieldId.FieldName);
2004   Если (ensureMsgf(FieldId.IsValid(), TEXT("The field should be compiled correctly.")))
2006     Если (EnabledFieldNotifications.IsValidIndex(FieldId.GetIndex()) && EnabledFieldNotifications[FieldId.GetIndex()])
2008       Объявляет — UWidgetFieldNotificationExtension* Extension = UE::UMG::Private::FindWidgetNotifyExtension(this);
2009       Вызывает checkf(Extension, TEXT("If the EnabledFieldNotifications is valid, then the Extension must also be valid."))
2010       Объявляет — UWidgetFieldNotificationExtension::FRemoveFromResult RemoveResult = Extension->RemoveFieldValueChangedDelegate(this, FieldId, InDelegate);
2011       Записывает в EnabledFieldNotifications[FieldId.GetIndex()] значение RemoveResult.bHasOtherBoundDelegates
```

<a id="sym-1586326"></a>

## UWidget::RemoveAllFieldValueChangedDelegates

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 2017 · function

```
int32 UWidget::RemoveAllFieldValueChangedDelegates(FDelegateUserObjectConst InUserObject)
```

AST · строки 2017–2030

```
2019 Объявляет — int32 bResult = 0;
2020 Если (InUserObject)
2022   Если (UWidgetFieldNotificationExtension* Extension = UE::UMG::Private::FindWidgetNotifyExtension(this))
2024     Объявляет — UWidgetFieldNotificationExtension::FRemoveAllResult RemoveResult = Extension->RemoveAllFieldValueChangedDelegates(this, InUserObject);
2025     Записывает в bResult значение RemoveResult.RemoveCount
2026     Записывает в EnabledFieldNotifications значение RemoveResult.HasFields
2029 Возвращает bResult
```

<a id="sym-1586327"></a>

## UWidget::RemoveAllFieldValueChangedDelegates

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 2032 · function

```
int32 UWidget::RemoveAllFieldValueChangedDelegates(UE::FieldNotification::FFieldId InFieldId,FDelegateUserObjectConst InUserObject)
```

AST · строки 2032–2045

```
2034 Объявляет — int32 bResult = 0;
2035 Если (InUserObject)
2037   Если (UWidgetFieldNotificationExtension* Extension = UE::UMG::Private::FindWidgetNotifyExtension(this))
2039     Объявляет — UWidgetFieldNotificationExtension::FRemoveAllResult RemoveResult = Extension->RemoveAllFieldValueChangedDelegates(this, InFieldId, InUserObject);
2040     Записывает в bResult значение RemoveResult.RemoveCount
2041     Записывает в EnabledFieldNotifications значение RemoveResult.HasFields
2044 Возвращает bResult
```

<a id="sym-1586328"></a>

## UWidget::BroadcastFieldValueChanged

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 2047 · function

```
void UWidget::BroadcastFieldValueChanged(UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 2047–2055

```
2049 Если (InFieldId.IsValid() && EnabledFieldNotifications.IsValidIndex(InFieldId.GetIndex()) && EnabledFieldNotifications[InFieldId.GetIndex()])
2051   Объявляет — UWidgetFieldNotificationExtension* Extension = UE::UMG::Private::FindWidgetNotifyExtension(this);
2052   Вызывает checkf(Extension, TEXT("If the EnabledFieldNotifications is valid, then the Extension must also be valid."))
2053   Вызывает Extension->BroadcastFieldValueChanged(this, InFieldId)
```

<a id="sym-1586329"></a>

## UWidget::K2_BroadcastFieldValueChanged

Source/Runtime/UMG/Private/Components/Widget.cpp, строка 2057 · function

```
void UWidget::K2_BroadcastFieldValueChanged(FFieldNotificationId InFieldId)
```

AST · строки 2057–2067

```
2059 Если (InFieldId.IsValid())
2061   Объявляет — const UE::FieldNotification::FFieldId FieldId = GetFieldNotificationDescriptor().GetField(GetClass(), InFieldId.FieldName);
2062   Если (ensureMsgf(FieldId.IsValid(), TEXT("The field should be compiled correctly.")))
2064     Вызывает BroadcastFieldValueChanged(FieldId)
```

<a id="sym-1586330"></a>

## FWorldWidgetScreenLayer::FWorldWidgetScreenLayer

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 69 · function

```
FWorldWidgetScreenLayer::FWorldWidgetScreenLayer(const FLocalPlayerContext & PlayerContext)
```

Выполняет присваивание OwningPlayer из PlayerContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в OwningPlayer значение PlayerContext
```

<a id="sym-1586331"></a>

## FWorldWidgetScreenLayer::~FWorldWidgetScreenLayer

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 74 · function

```
FWorldWidgetScreenLayer::~FWorldWidgetScreenLayer()
```

AST · строки 74–77

```
75 Пустое тело функции.
```

<a id="sym-1586332"></a>

## FWorldWidgetScreenLayer::AddComponent

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 79 · function

```
void FWorldWidgetScreenLayer::AddComponent(UWidgetComponent * Component)
```

AST · строки 79–97

```
81 Если (Component)
83   Вызывает Components.AddUnique(Component)
85   Если (TSharedPtr<SWorldWidgetScreenLayer> ScreenLayer = ScreenLayerPtr.Pin())
87     Если (UUserWidget* UserWidget = Component->GetUserWidgetObject())
89       Вызывает ScreenLayer->AddComponent(Component, UserWidget->TakeWidget())
91     Иначе
91       Если (Component->GetSlateWidget().IsValid())
93         Вызывает ScreenLayer->AddComponent(Component, Component->GetSlateWidget().ToSharedRef())
```

<a id="sym-1586333"></a>

## FWorldWidgetScreenLayer::RemoveComponent

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 99 · function

```
void FWorldWidgetScreenLayer::RemoveComponent(UWidgetComponent * Component)
```

AST · строки 99–110

```
101 Если (Component)
103   Вызывает Components.RemoveSwap(Component)
105   Если (TSharedPtr<SWorldWidgetScreenLayer> ScreenLayer = ScreenLayerPtr.Pin())
107     Вызывает ScreenLayer->RemoveComponent(Component)
```

<a id="sym-1586334"></a>

## FWorldWidgetScreenLayer::AsWidget

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 112 · function

```
TSharedRef<SWidget> FWorldWidgetScreenLayer::AsWidget()
```

AST · строки 112–139

```
114 Если (TSharedPtr<SWorldWidgetScreenLayer> ScreenLayer = ScreenLayerPtr.Pin())
116   Возвращает ScreenLayer.ToSharedRef()
119 Объявляет — TSharedRef<SWorldWidgetScreenLayer> NewScreenLayer = SNew(SWorldWidgetScreenLayer, OwningPlayer);
120 Записывает в ScreenLayerPtr значение NewScreenLayer
123 Перебор — for ( TWeakObjectPtr<UWidgetComponent>& WeakComponent : Components )
125   Если ( UWidgetComponent* Component = WeakComponent.Get() )
127     Если ( UUserWidget* UserWidget = Component->GetUserWidgetObject() )
129       Вызывает NewScreenLayer->AddComponent(Component, UserWidget->TakeWidget())
131     Иначе
131       Если (Component->GetSlateWidget().IsValid())
133         Вызывает NewScreenLayer->AddComponent(Component, Component->GetSlateWidget().ToSharedRef())
138 Возвращает NewScreenLayer
```

<a id="sym-1586335"></a>

## FWidget3DHitTester::FWidget3DHitTester

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 156 · function

```
FWidget3DHitTester::FWidget3DHitTester(UWorld * InWorld)
```

AST · строки 156–159

```
157 Инициализирует — : World( InWorld ) , CachedFrame(-1)
159 Пустое тело функции.
```

<a id="sym-1586336"></a>

## FWidget3DHitTester::GetBubblePathAndVirtualCursors

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 162 · function

```
TArray<FWidgetAndPointer> FWidget3DHitTester::GetBubblePathAndVirtualCursors(const FGeometry & InGeometry,FVector2D DesktopSpaceCoordinate,bool bIgnoreEnabledStatus) const
```

AST · строки 162–202

```
164 Вызывает SCOPE_CYCLE_COUNTER(STAT_Slate3DHitTesting)
166 Если ( World.IsValid() /*&& ensure( World->IsGameWorld() )*/ )
168   Объявляет — UWorld* SafeWorld = World.Get();
169   Если ( SafeWorld )
171     Объявляет — ULocalPlayer* const TargetPlayer = GEngine->GetLocalPlayerFromControllerId(SafeWorld, 0);
173     Если ( TargetPlayer && TargetPlayer->PlayerController )
175       Объявляет — FVector2D LocalMouseCoordinate = InGeometry.AbsoluteToLocal(DesktopSpaceCoordinate) * InGeometry.Scale;
177       Если ( UPrimitiveComponent* HitComponent = GetHitResultAtScreenPositionAndCache(TargetPlayer->PlayerController, LocalMouseCoordinate) )
179         Если ( UWidgetComponent* WidgetComponent = Cast<UWidgetComponent>(HitComponent) )
181           Если ( WidgetComponent->GetReceiveHardwareInput() )
183             Если ( WidgetComponent->GetCurrentDrawSize().X != 0 && WidgetComponent->GetCurrentDrawSize().Y != 0 )
186               Объявляет — const FVector ForwardVector = WidgetComponent->GetForwardVector();
189               Если ( FVector::DotProduct(ForwardVector, CachedHitResult.ImpactPoint - CachedHitResult.TraceStart) < 0.f )
191                 Возвращает WidgetComponent->GetHitWidgetPath(CachedHitResult.Location, bIgnoreEnabledStatus)
201 Возвращает TArray<FWidgetAndPointer>()
```

<a id="sym-1586337"></a>

## FWidget3DHitTester::ArrangeCustomHitTestChildren

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 204 · function

```
void FWidget3DHitTester::ArrangeCustomHitTestChildren(FArrangedChildren & ArrangedChildren) const
```

AST · строки 204–217

```
206 Перебор — for( TWeakObjectPtr<UWidgetComponent> Component : RegisteredComponents )
208   Объявляет — UWidgetComponent* WidgetComponent = Component.Get();
210   Если ( WidgetComponent && WidgetComponent->GetSlateWindow().IsValid() )
212     Объявляет — FGeometry WidgetGeom;
214     Вызывает ArrangedChildren.AddWidget( FArrangedWidget( WidgetComponent->GetSlateWindow().ToSharedRef(), WidgetGeom.MakeChild( WidgetComponent->GetCurrentDrawSize(), FSlateLayoutTransform() ) ) )
```

<a id="sym-1586338"></a>

## FWidget3DHitTester::TranslateMouseCoordinateForCustomHitTestChild

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 219 · function

```
TOptional<FVirtualPointerPosition> FWidget3DHitTester::TranslateMouseCoordinateForCustomHitTestChild(const SWidget & ChildWidget,const FGeometry & ViewportGeometry,const FVector2D ScreenSpaceMouseCoordinate,const FVector2D LastScreenSpaceMouseCoordinate) const
```

AST · строки 219–256

```
221 Если ( World.IsValid() && ensure(World->IsGameWorld()) )
223   Объявляет — ULocalPlayer* const TargetPlayer = GEngine->GetLocalPlayerFromControllerId(World.Get(), 0);
224   Если ( TargetPlayer && TargetPlayer->PlayerController )
226     Объявляет — FVector2D LocalMouseCoordinate = ViewportGeometry.AbsoluteToLocal(ScreenSpaceMouseCoordinate) * ViewportGeometry.Scale;
229     Перебор — for ( TWeakObjectPtr<UWidgetComponent> Component : RegisteredComponents )
231       Объявляет — UWidgetComponent* WidgetComponent = Component.Get();
233       Если ( WidgetComponent && WidgetComponent->GetSlateWindow().Get() == &ChildWidget )
235         Если ( UPrimitiveComponent* HitComponent = GetHitResultAtScreenPositionAndCache(TargetPlayer->PlayerController, LocalMouseCoordinate) )
237           Если ( WidgetComponent->GetReceiveHardwareInput() )
239             Если ( WidgetComponent->GetCurrentDrawSize().X != 0 && WidgetComponent->GetCurrentDrawSize().Y != 0 )
241               Если ( WidgetComponent == HitComponent )
243                 Объявляет — FVector2D LocalHitLocation;
244                 Вызывает WidgetComponent->GetLocalHitLocation(CachedHitResult.Location, LocalHitLocation)
245                 Возвращает FVirtualPointerPosition(LocalHitLocation, LocalHitLocation)
255 Возвращает TOptional<FVirtualPointerPosition>()
```

<a id="sym-1586339"></a>

## FWidget3DHitTester::GetHitResultAtScreenPositionAndCache

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 259 · function

```
UPrimitiveComponent * FWidget3DHitTester::GetHitResultAtScreenPositionAndCache(APlayerController * PlayerController,FVector2D ScreenPosition) const
```

AST · строки 259–282

```
261 Объявляет — UPrimitiveComponent* HitComponent = nullptr;
263 Если ( GFrameNumber != CachedFrame || CachedScreenPosition != ScreenPosition )
265   Записывает в CachedFrame значение GFrameNumber
266   Записывает в CachedScreenPosition значение ScreenPosition
268   Если ( PlayerController )
270     Если ( PlayerController->GetHitResultAtScreenPosition(ScreenPosition, ECC_Visibility, true, CachedHitResult) )
272       Возвращает CachedHitResult.Component.Get()
276 Иначе
278   Возвращает CachedHitResult.Component.Get()
281 Возвращает nullptr
```

<a id="sym-1586340"></a>

## FWidget3DHitTester::RegisterWidgetComponent

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 284 · function

```
void FWidget3DHitTester::RegisterWidgetComponent(UWidgetComponent * InComponent)
```

Передаёт управление RegisteredComponents.AddUnique с аргументами  InComponent . Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает RegisteredComponents.AddUnique( InComponent )
```

<a id="sym-1586341"></a>

## FWidget3DHitTester::UnregisterWidgetComponent

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 289 · function

```
void FWidget3DHitTester::UnregisterWidgetComponent(UWidgetComponent * InComponent)
```

Передаёт управление RegisteredComponents.RemoveSingleSwap с аргументами  InComponent . Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает RegisteredComponents.RemoveSingleSwap( InComponent )
```

<a id="sym-1586342"></a>

## FWidget3DHitTester::GetNumRegisteredComponents

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 294 · function

```
uint32 FWidget3DHitTester::GetNumRegisteredComponents() const
```

Возвращает результат RegisteredComponents.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает RegisteredComponents.Num()
```

<a id="sym-1586343"></a>

## FWidget3DHitTester::GetWorld

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 296 · function

```
UWorld * FWidget3DHitTester::GetWorld() const
```

Возвращает результат World.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–296

```
296 Возвращает World.Get()
```

<a id="sym-1586344"></a>

## FWidget3DSceneProxy::GetTypeHash

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 313 · function

```
SIZE_T FWidget3DSceneProxy::GetTypeHash() const
```

AST · строки 313–317

```
315 Объявляет — static size_t UniquePointer;
316 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1586345"></a>

## FWidget3DSceneProxy::FWidget3DSceneProxy

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 320 · function

```
FWidget3DSceneProxy::FWidget3DSceneProxy(UWidgetComponent * InComponent,ISlate3DRenderer & InRenderer)
```

AST · строки 320–337

```
321 Инициализирует — : FPrimitiveSceneProxy( InComponent ) , ArcAngle(FMath::DegreesToRadians(InComponent->GetCylinderArcAngle())) , Pivot( InComponent->GetPivot() ) , Renderer( InRenderer ) , RenderTarget( InComponent->GetRenderTarget() ) , MaterialInstance( InComponent->GetMaterialInstance() ) , BlendMode( InComponent->GetBlendMode() ) , GeometryMode(InComponent->GetGeometryMode()) , BodySetup(InComponent->GetBodySetup())
331 Записывает в bWillEverBeLit значение false
333 Если (MaterialInstance)
335   Записывает в MaterialRelevance значение MaterialInstance->GetRelevance_Concurrent(GetScene().GetShaderPlatform())
```

<a id="sym-1586346"></a>

## FWidget3DSceneProxy::GetDynamicMeshElements

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 340 · function

```
void FWidget3DSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 340–509

```
342 Ветка препроцессора — #if WITH_EDITOR
343   Объявляет — const bool bWireframe = AllowDebugViewmodes() && ViewFamily.EngineShowFlags.Wireframe;
345   Объявляет — auto WireframeMaterialInstance = new FColoredMaterialRenderProxy( GEngine->WireframeMaterial ? GEngine->WireframeMaterial->GetRenderProxy() : nullptr, FLinearColor(0, 0.5f, 1.f) );
350   Вызывает Collector.RegisterOneFrameMaterialProxy(WireframeMaterialInstance)
352   Объявляет — FMaterialRenderProxy* ParentMaterialProxy = nullptr;
353   Если ( bWireframe )
355     Записывает в ParentMaterialProxy значение WireframeMaterialInstance
357   Иначе
357     Если (MaterialInstance != nullptr)
359       Записывает в ParentMaterialProxy значение MaterialInstance->GetRenderProxy()
361   Ветка препроцессора — #else
362     Объявляет — FMaterialRenderProxy* ParentMaterialProxy = MaterialInstance ? MaterialInstance->GetRenderProxy() : nullptr;
367 Объявляет — const FMatrix& ViewportLocalToWorld = GetLocalToWorld();
369 Объявляет — FMatrix PreviousLocalToWorld;
371 Если (!GetScene().GetPreviousLocalToWorld(GetPrimitiveSceneInfo(), PreviousLocalToWorld))
373   Записывает в PreviousLocalToWorld значение GetLocalToWorld()
376 Если ( RenderTarget )
378   Объявляет — FTextureResource* TextureResource = RenderTarget->GetResource();
379   Если ( TextureResource )
381     Если (GeometryMode == EWidgetGeometryMode::Plane)
383       Объявляет — float U = -RenderTarget->SizeX * static_cast<float>(Pivot.X);
384       Объявляет — float V = -RenderTarget->SizeY * static_cast<float>(Pivot.Y);
385       Объявляет — float UL = RenderTarget->SizeX * (1.0f - static_cast<float>(Pivot.X));
386       Объявляет — float VL = RenderTarget->SizeY * (1.0f - static_cast<float>(Pivot.Y));
388       Объявляет — int32 VertexIndices[4];
390       Цикл — for ( int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++ )
392         Объявляет — FDynamicMeshBuilder MeshBuilder(Views[ViewIndex]->GetFeatureLevel());
394         Если ( VisibilityMap & ( 1 << ViewIndex ) )
396           Записывает в VertexIndices[0] значение MeshBuilder.AddVertex(-FVector3f(0, U, V ), FVector2f(0, 0), FVector3f(0, -1, 0), FVector3f(0, 0, -1), FVector3f(1, 0, 0), FColor::White)
397           Записывает в VertexIndices[1] значение MeshBuilder.AddVertex(-FVector3f(0, U, VL), FVector2f(0, 1), FVector3f(0, -1, 0), FVector3f(0, 0, -1), FVector3f(1, 0, 0), FColor::White)
398           Записывает в VertexIndices[2] значение MeshBuilder.AddVertex(-FVector3f(0, UL, VL), FVector2f(1, 1), FVector3f(0, -1, 0), FVector3f(0, 0, -1), FVector3f(1, 0, 0), FColor::White)
399           Записывает в VertexIndices[3] значение MeshBuilder.AddVertex(-FVector3f(0, UL, V), FVector2f(1, 0), FVector3f(0, -1, 0), FVector3f(0, 0, -1), FVector3f(1, 0, 0), FColor::White)
401           Вызывает MeshBuilder.AddTriangle(VertexIndices[0], VertexIndices[1], VertexIndices[2])
402           Вызывает MeshBuilder.AddTriangle(VertexIndices[0], VertexIndices[2], VertexIndices[3])
404           Объявляет — FDynamicMeshBuilderSettings Settings;
405           Записывает в Settings.bDisableBackfaceCulling значение false
406           Записывает в Settings.bReceivesDecals значение true
407           Записывает в Settings.bUseSelectionOutline значение true
408           Записывает в Settings.bIsFirstPerson значение IsFirstPerson()
409           Вызывает MeshBuilder.GetMesh(ViewportLocalToWorld, PreviousLocalToWorld, ParentMaterialProxy, SDPG_World, Settings, nullptr, ViewIndex, Collector, FHitProxyId())
413     Иначе
415       Вызывает ensure(GeometryMode == EWidgetGeometryMode::Cylinder)
417       Объявляет — const int32 NumSegments = FMath::Lerp(4, 32, ArcAngle/PI);
420       Объявляет — const double Radius = RenderTarget->SizeX / ArcAngle;
421       Объявляет — const double Apothem = Radius * FMath::Cos(0.5*ArcAngle);
422       Объявляет — const double ChordLength = 2.0f * Radius * FMath::Sin(0.5*ArcAngle);
424       Объявляет — const double PivotOffsetX = ChordLength * (0.5-Pivot.X);
425       Объявляет — const double V = -RenderTarget->SizeY * Pivot.Y;
426       Объявляет — const double VL = RenderTarget->SizeY * (1.0 - Pivot.Y);
428       Объявляет — int32 VertexIndices[4];
430       Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
432         Объявляет — FDynamicMeshBuilder MeshBuilder(Views[ViewIndex]->GetFeatureLevel());
434         Если (VisibilityMap & (1 << ViewIndex))
436           Объявляет — const double RadiansPerStep = ArcAngle / NumSegments;
438           Объявляет — FVector LastTangentX;
439           Объявляет — FVector LastTangentY;
440           Объявляет — FVector LastTangentZ;
442           Цикл — for (int32 Segment = 0; Segment < NumSegments; Segment++ )
444             Объявляет — const double Angle = -ArcAngle / 2 + Segment * RadiansPerStep;
445             Объявляет — const double NextAngle = Angle + RadiansPerStep;
448             Объявляет — const double X0 = Radius * FMath::Cos(Angle) - Apothem;
449             Объявляет — const double Y0 = Radius * FMath::Sin(Angle);
450             Объявляет — const double X1 = Radius * FMath::Cos(NextAngle) - Apothem;
451             Объявляет — const double Y1 = Radius * FMath::Sin(NextAngle);
453             Объявляет — const float U0 = static_cast<float>(Segment) / NumSegments;
454             Объявляет — const float U1 = static_cast<float>(Segment+1) / NumSegments;
456             Объявляет — const FVector Vertex0 = -FVector(X0, PivotOffsetX + Y0, V);
457             Объявляет — const FVector Vertex1 = -FVector(X0, PivotOffsetX + Y0, VL);
458             Объявляет — const FVector Vertex2 = -FVector(X1, PivotOffsetX + Y1, VL);
459             Объявляет — const FVector Vertex3 = -FVector(X1, PivotOffsetX + Y1, V);
461             Объявляет — FVector TangentX = Vertex3 - Vertex0;
462             Вызывает TangentX.Normalize()
463             Объявляет — FVector TangentY = Vertex1 - Vertex0;
464             Вызывает TangentY.Normalize()
465             Объявляет — FVector TangentZ = FVector::CrossProduct(TangentX, TangentY);
467             Если (Segment == 0)
469               Записывает в LastTangentX значение TangentX
470               Записывает в LastTangentY значение TangentY
471               Записывает в LastTangentZ значение TangentZ
474             Записывает в VertexIndices[0] значение MeshBuilder.AddVertex((FVector3f)Vertex0, FVector2f(U0, 0), (FVector3f)LastTangentX, (FVector3f)LastTangentY, (FVector3f)LastTangentZ, FColor::White)
475             Записывает в VertexIndices[1] значение MeshBuilder.AddVertex((FVector3f)Vertex1, FVector2f(U0, 1), (FVector3f)LastTangentX, (FVector3f)LastTangentY, (FVector3f)LastTangentZ, FColor::White)
476             Записывает в VertexIndices[2] значение MeshBuilder.AddVertex((FVector3f)Vertex2, FVector2f(U1, 1), (FVector3f)TangentX, (FVector3f)TangentY, (FVector3f)TangentZ, FColor::White)
477             Записывает в VertexIndices[3] значение MeshBuilder.AddVertex((FVector3f)Vertex3, FVector2f(U1, 0), (FVector3f)TangentX, (FVector3f)TangentY, (FVector3f)TangentZ, FColor::White)
479             Вызывает MeshBuilder.AddTriangle(VertexIndices[0], VertexIndices[1], VertexIndices[2])
480             Вызывает MeshBuilder.AddTriangle(VertexIndices[0], VertexIndices[2], VertexIndices[3])
482             Записывает в LastTangentX значение TangentX
483             Записывает в LastTangentY значение TangentY
484             Записывает в LastTangentZ значение TangentZ
487           Объявляет — FDynamicMeshBuilderSettings Settings;
488           Записывает в Settings.bDisableBackfaceCulling значение false
489           Записывает в Settings.bReceivesDecals значение true
490           Записывает в Settings.bUseSelectionOutline значение true
491           Записывает в Settings.bIsFirstPerson значение IsFirstPerson()
492           Вызывает MeshBuilder.GetMesh(ViewportLocalToWorld, PreviousLocalToWorld, ParentMaterialProxy, SDPG_World, Settings, nullptr, ViewIndex, Collector, FHitProxyId())
499 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
500   Цикл — for ( int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++ )
502     Если ( VisibilityMap & ( 1 << ViewIndex ) )
504       Вызывает RenderCollision(BodySetup, Collector, ViewIndex, ViewFamily.EngineShowFlags, GetBounds(), IsSelected())
505       Вызывает RenderBounds(Collector.GetPDI(ViewIndex), ViewFamily.EngineShowFlags, GetBounds(), IsSelected())
```

<a id="sym-1586347"></a>

## FWidget3DSceneProxy::RenderCollision

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 511 · function

```
void FWidget3DSceneProxy::RenderCollision(UBodySetup * InBodySetup,FMeshElementCollector & Collector,int32 ViewIndex,const FEngineShowFlags & EngineShowFlags,const FBoxSphereBounds & InBounds,bool bRenderInEditor) const
```

AST · строки 511–556

```
513 Если ( InBodySetup )
515   Объявляет — bool bDrawCollision = EngineShowFlags.Collision && IsCollisionEnabled();
517   Если ( bDrawCollision && AllowDebugViewmodes() )
520     Объявляет — const bool bDrawSimpleWireframeCollision = InBodySetup->CollisionTraceFlag != ECollisionTraceFlag::CTF_UseComplexAsSimple;
522     Если ( FMath::Abs(GetLocalToWorld().Determinant()) < SMALL_NUMBER )
528     Иначе
530       Объявляет — const bool bDrawSolid = !bDrawSimpleWireframeCollision;
531       Объявляет — const bool bProxyIsSelected = IsSelected();
533       Если ( bDrawSolid )
536         Объявляет — auto SolidMaterialInstance = new FColoredMaterialRenderProxy( GEngine->ShadedLevelColorationUnlitMaterial->GetRenderProxy(), GetWireframeColor() );
541         Вызывает Collector.RegisterOneFrameMaterialProxy(SolidMaterialInstance)
543         Объявляет — FTransform GeomTransform(GetLocalToWorld());
544         Вызывает InBodySetup->AggGeom.GetAggGeom(GeomTransform, GetWireframeColor().ToFColor(true), SolidMaterialInstance, false, true, AlwaysHasVelocity(), ViewIndex, Collector)
547       Иначе
549         Объявляет — FColor CollisionColor = FColor(157, 149, 223, 255);
550         Объявляет — FTransform GeomTransform(GetLocalToWorld());
551         Вызывает InBodySetup->AggGeom.GetAggGeom(GeomTransform, GetSelectionColor(CollisionColor, bProxyIsSelected, IsHovered()).ToFColor(true), nullptr, false, false, AlwaysHasVelocity(), ViewIndex, Collector)
```

<a id="sym-1586348"></a>

## FWidget3DSceneProxy::GetViewRelevance

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 558 · function

```
FPrimitiveViewRelevance FWidget3DSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 558–577

```
560 Объявляет — bool bVisible = true;
562 Объявляет — FPrimitiveViewRelevance Result;
564 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
566 Записывает в Result.bDrawRelevance значение IsShown(View) && bVisible && View->Family->EngineShowFlags.WidgetComponents
567 Записывает в Result.bDynamicRelevance значение true
568 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
569 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
570 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
571 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
572 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
573 Записывает в Result.bEditorPrimitiveRelevance значение false
574 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
576 Возвращает Result
```

<a id="sym-1586349"></a>

## FWidget3DSceneProxy::GetLightRelevance

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 579 · function

```
void FWidget3DSceneProxy::GetLightRelevance(const FLightSceneProxy * LightSceneProxy,bool & bDynamic,bool & bRelevant,bool & bLightMapped,bool & bShadowMapped) const
```

AST · строки 579–585

```
581 Записывает в bDynamic значение false
582 Записывает в bRelevant значение false
583 Записывает в bLightMapped значение false
584 Записывает в bShadowMapped значение false
```

<a id="sym-1586350"></a>

## FWidget3DSceneProxy::OnTransformChanged

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 587 · function

```
void FWidget3DSceneProxy::OnTransformChanged(FRHICommandListBase & RHICmdList)
```

AST · строки 587–590

```
589 Записывает в Origin значение GetLocalToWorld().GetOrigin()
```

<a id="sym-1586351"></a>

## FWidget3DSceneProxy::CanBeOccluded

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 592 · function

```
bool FWidget3DSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 592–595

```
594 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-1586352"></a>

## FWidget3DSceneProxy::GetMemoryFootprint

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 597 · function

```
uint32 FWidget3DSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 597–597

```
597 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-1586353"></a>

## FWidget3DSceneProxy::GetAllocatedSize

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 599 · function

```
SIZE_T FWidget3DSceneProxy::GetAllocatedSize(void) const
```

AST · строки 599–599

```
599 Возвращает ( FPrimitiveSceneProxy::GetAllocatedSize() )
```

<a id="sym-1586354"></a>

## UWidgetComponent::UWidgetComponent

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 619 · function

```
UWidgetComponent::UWidgetComponent(const FObjectInitializer & PCIP)
```

AST · строки 619–682

```
620 Инициализирует — : Super( PCIP ) , DrawSize( FIntPoint( 500, 500 ) ) , bManuallyRedraw(false) , bRedrawRequested(true) , RedrawTime(0.0f) , LastWidgetRenderTime(0.0) , CurrentDrawSize(FIntPoint(0, 0)) , bUseInvalidationInWorldSpace(false) , bReceiveHardwareInput(false) , bWindowFocusable(true) , WindowVisibility(EWindowVisibility::SelfHitTestInvisible) , bApplyGammaCorrection(false) , BackgroundColor( FLinearColor::Transparent ) , TintColorAndOpacity( FLinearColor::White ) , OpacityFromTexture( 1.0f ) , BlendMode( EWidgetBlendMode::Masked ) , bOverrideRenderTargetFormat( false ) , RenderTargetFormatOverride( RTF_RGBA8 ) , bIsTwoSided( false ) , TickWhenOffscreen( false ) , SharedLayerName(TEXT("WidgetComponentScreenLayer")) , LayerZOrder(-100) , GeometryMode(EWidgetGeometryMode::Plane) , CylinderArcAngle(180.0f) , TickMode(bUseAutomaticTickModeByDefault ? ETickMode::Automatic : ETickMode::Enabled) , bRenderCleared(false) , bOnWidgetVisibilityChangedRegistered(false)
648 Записывает в PrimaryComponentTick.bCanEverTick значение true
649 Записывает в bTickInEditor значение true
651 Вызывает SetRelativeRotation(FRotator::ZeroRotator)
653 Вызывает BodyInstance.SetCollisionProfileName(FName("UI"))
656 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> TranslucentMaterial_Finder( TEXT("/Engine/EngineMaterials/Widget3DPassThrough_Translucent") );
657 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> TranslucentMaterial_OneSided_Finder(TEXT("/Engine/EngineMaterials/Widget3DPassThrough_Translucent_OneSided"));
658 Записывает в TranslucentMaterial значение TranslucentMaterial_Finder.Object
659 Записывает в TranslucentMaterial_OneSided значение TranslucentMaterial_OneSided_Finder.Object
662 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> OpaqueMaterial_Finder( TEXT( "/Engine/EngineMaterials/Widget3DPassThrough_Opaque" ) );
663 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> OpaqueMaterial_OneSided_Finder(TEXT("/Engine/EngineMaterials/Widget3DPassThrough_Opaque_OneSided"));
664 Записывает в OpaqueMaterial значение OpaqueMaterial_Finder.Object
665 Записывает в OpaqueMaterial_OneSided значение OpaqueMaterial_OneSided_Finder.Object
668 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> MaskedMaterial_Finder(TEXT("/Engine/EngineMaterials/Widget3DPassThrough_Masked"));
669 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> MaskedMaterial_OneSided_Finder(TEXT("/Engine/EngineMaterials/Widget3DPassThrough_Masked_OneSided"));
670 Записывает в MaskedMaterial значение MaskedMaterial_Finder.Object
671 Записывает в MaskedMaterial_OneSided значение MaskedMaterial_OneSided_Finder.Object
673 Записывает в LastLocalHitLocation значение FVector2D::ZeroVector
675 Записывает в bUseEditorCompositing значение false
677 Записывает в Space значение EWidgetSpace::World
678 Записывает в TimingPolicy значение EWidgetTimingPolicy::RealTime
679 Записывает в Pivot значение FVector2D(0.5f, 0.5f)
681 Записывает в bAddedToScreen значение false
```

<a id="sym-1586355"></a>

## UWidgetComponent::Serialize

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 684 · function

```
void UWidgetComponent::Serialize(FArchive & Ar)
```

AST · строки 684–695

```
686 Вызывает Super::Serialize(Ar)
688 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
690 Если (Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::ChangedWidgetComponentWindowVisibilityDefault)
693   Записывает в WindowVisibility значение EWindowVisibility::Visible
```

<a id="sym-1586356"></a>

## UWidgetComponent::CanBeInCluster

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 697 · function

```
bool UWidgetComponent::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 697–700

```
699 Возвращает false
```

<a id="sym-1586357"></a>

## UWidgetComponent::PostLoad

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 702 · function

```
void UWidgetComponent::PostLoad()
```

AST · строки 702–707

```
704 Вызывает Super::PostLoad()
706 Вызывает PrecachePSOs()
```

<a id="sym-1586358"></a>

## UWidgetComponent::CollectPSOPrecacheData

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 709 · function

```
void UWidgetComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 709–746

```
711 Если (MaterialInstance)
713   Объявляет — FMaterialInterfacePSOPrecacheParams& ComponentParams = OutParams[OutParams.AddDefaulted()];
714   Записывает в ComponentParams.Priority значение EPSOPrecachePriority::High
715   Записывает в ComponentParams.MaterialInterface значение MaterialInstance
716   Записывает в ComponentParams.PSOPrecacheParams значение BasePrecachePSOParams
718   Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
720     Вызывает ComponentParams.VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(&FLocalVertexFactory::StaticType))
722   Иначе
724     Объявляет — FVertexDeclarationElementList VtxElements;
725     Вызывает VtxElements.Add(FVertexElement(0, 0, VET_Float3, 0, sizeof(FVector3f)))
726     Вызывает VtxElements.Add(FVertexElement(1, 0, VET_PackedNormal, 1, sizeof(FPackedNormal) * 2))
727     Вызывает VtxElements.Add(FVertexElement(1, sizeof(FPackedNormal), VET_PackedNormal, 2, sizeof(FPackedNormal) * 2))
728     Вызывает VtxElements.Add(FVertexElement(2, 0, VET_Color, 3, sizeof(FColor)))
729     Вызывает VtxElements.Add(FVertexElement(3, 0, VET_Float2, 4, sizeof(FVector2f)))
730     Вызывает VtxElements.Add(FVertexElement(3, 0, VET_Float2, 5, sizeof(FVector2f)))
731     Вызывает VtxElements.Add(FVertexElement(3, 0, VET_Float2, 6, sizeof(FVector2f)))
732     Вызывает VtxElements.Add(FVertexElement(3, 0, VET_Float2, 7, sizeof(FVector2f)))
733     Вызывает VtxElements.Add(FVertexElement(3, 0, VET_Float2, 15, sizeof(FVector2f)))
734     Если (IsGPUSkinPassThroughSupported(GMaxRHIShaderPlatform))
736       Вызывает VtxElements.Add(FVertexElement(4, 0, VET_Float4, 14, 0))
737       Вызывает VtxElements.Add(FVertexElement(5, 0, VET_UInt, 13, 0, true))
739     Иначе
741       Вызывает VtxElements.Add(FVertexElement(4, 0, VET_UInt, 13, 0, true))
743     Вызывает ComponentParams.VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(&FLocalVertexFactory::StaticType, VtxElements))
```

<a id="sym-1586359"></a>

## UWidgetComponent::BeginPlay

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 748 · function

```
void UWidgetComponent::BeginPlay()
```

AST · строки 748–757

```
750 Вызывает SetComponentTickEnabled(TickMode != ETickMode::Disabled)
751 Вызывает InitWidget()
752 Вызывает Super::BeginPlay()
754 Записывает в CurrentDrawSize значение DrawSize
755 Вызывает UpdateBodySetup(true)
756 Вызывает RecreatePhysicsState()
```

<a id="sym-1586360"></a>

## UWidgetComponent::EndPlay

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 759 · function

```
void UWidgetComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 759–764

```
761 Вызывает Super::EndPlay(EndPlayReason)
763 Вызывает ReleaseResources()
```

<a id="sym-1586361"></a>

## UWidgetComponent::OnLevelRemovedFromWorld

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 766 · function

```
void UWidgetComponent::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 766–775

```
771 Если (InLevel == nullptr && InWorld == GetWorld())
773   Вызывает ReleaseResources()
```

<a id="sym-1586362"></a>

## UWidgetComponent::SetMaterial

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 778 · function

```
void UWidgetComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

AST · строки 778–783

```
780 Вызывает Super::SetMaterial(ElementIndex, Material)
782 Вызывает UpdateMaterialInstance()
```

<a id="sym-1586363"></a>

## UWidgetComponent::UpdateMaterialInstance

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 785 · function

```
void UWidgetComponent::UpdateMaterialInstance()
```

AST · строки 785–808

```
788 Записывает в MaterialInstance значение nullptr
790 Если (Space == EWidgetSpace::Screen)
792   Завершает вызов без значения
795 Объявляет — UMaterialInterface* BaseMaterial = GetMaterial(0);
796 Записывает в MaterialInstance значение UMaterialInstanceDynamic::Create(BaseMaterial, this)
797 Если (MaterialInstance)
799   Вызывает MaterialInstance->AddToCluster(this)
801 Вызывает UpdateMaterialInstanceParameters()
803 Вызывает PrecachePSOs()
805 Вызывает OnMaterialInstanceUpdated.Broadcast()
807 Вызывает MarkRenderStateDirty()
```

<a id="sym-1586364"></a>

## UWidgetComponent::OnHiddenInGameChanged

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 810 · function

```
void UWidgetComponent::OnHiddenInGameChanged()
```

AST · строки 810–822

```
812 Вызывает Super::OnHiddenInGameChanged()
815 Если (bHiddenInGame == false)
817   Если (ShouldReenableComponentTickWhenWidgetBecomesVisible())
819     Вызывает SetComponentTickEnabled(true)
```

<a id="sym-1586365"></a>

## UWidgetComponent::CreateSceneProxy

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 824 · function

```
FPrimitiveSceneProxy * UWidgetComponent::CreateSceneProxy()
```

AST · строки 824–905

```
826 Если (Space == EWidgetSpace::Screen)
828   Возвращает nullptr
831 Если (WidgetRenderer && CurrentSlateWidget.IsValid())
833   Если (ISlate3DRenderer* SlateRenderer = WidgetRenderer->GetSlateRenderer())
835     Вызывает RequestRenderUpdate()
836     Записывает в LastWidgetRenderTime значение 0
838     Возвращает new FWidget3DSceneProxy(this, *SlateRenderer)
842 Ветка препроцессора — #if WITH_EDITOR
844   Операция — class FWidgetBoxProxy final : public FPrimitiveSceneProxy { public: SIZE_T GetTypeHash() const override { static size_t UniquePointer; return reinterpret_cast<size_t>(&UniquePointer); } FWidgetBoxProxy(const UWidgetComponent* InComponent) : FPrimitiveSceneProxy(InComponent) , BoxExtents(1.f, InComponent->GetCurrentDrawSize().X / 2.0f, InComponent->GetCurrentDrawSize().Y / 2.0f) { bWillEverBeLit = false; } virtual void GetDynamicMeshElements(const TArray<const FSceneView*>& Views, const FSceneViewFamily& ViewFamily, uint32 VisibilityMap, FMeshElementCollector& Collector) const override { QUICK_SCOPE_CYCLE_COUNTER(STAT_BoxSceneProxy_GetDynamicMeshElements); const FMatrix& LocalToWorld = GetLocalToWorld(); for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++) { if (VisibilityMap & (1 << ViewIndex)) { const FSceneView* View = Views[ViewIndex]; const FLinearColor DrawColor = GetViewSelectionColor(FColor::White, *View, IsSelected(), IsHovered(), false, IsIndividuallySelected()); FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex); DrawOrientedWireBox(PDI, LocalToWorld.GetOrigin(), LocalToWorld.GetScaledAxis(EAxis::X), LocalToWorld.GetScaledAxis(EAxis::Y), LocalToWorld.GetScaledAxis(EAxis::Z), BoxExtents, DrawColor, SDPG_World); } } } virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override { FPrimitiveViewRelevance Result; if (!View->bIsGameView) { // Should we draw this because collision drawing is enabled, and we have collision const bool bShowForCollision = View->Family->EngineShowFlags.Collision && IsCollisionEnabled(); Result.bDrawRelevance = IsShown(View) || bShowForCollision; Result.bDynamicRelevance = true; Result.bShadowRelevance = IsShadowCast(View); Result.bEditorPrimitiveRelevance = UseEditorCompositing(View); } return Result; } virtual uint32 GetMemoryFootprint(void) const override { return(sizeof(*this) + GetAllocatedSize()); } SIZE_T GetAllocatedSize(void) const { return(FPrimitiveSceneProxy::GetAllocatedSize()); } private: const FVector BoxExtents; }
901   Возвращает new FWidgetBoxProxy(this)
902   Ветка препроцессора — #else
903     Возвращает nullptr
```

<a id="sym-1586366"></a>

## UWidgetComponent::CreateSceneProxy::FWidgetBoxProxy::GetTypeHash

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 847 · function

```
SIZE_T UWidgetComponent::CreateSceneProxy::FWidgetBoxProxy::GetTypeHash() const
```

AST · строки 847–851

```
849 Объявляет — static size_t UniquePointer;
850 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1586367"></a>

## UWidgetComponent::CreateSceneProxy::FWidgetBoxProxy::FWidgetBoxProxy

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 853 · function

```
UWidgetComponent::CreateSceneProxy::FWidgetBoxProxy::FWidgetBoxProxy(const UWidgetComponent * InComponent)
```

AST · строки 853–858

```
854 Инициализирует — : FPrimitiveSceneProxy(InComponent) , BoxExtents(1.f, InComponent->GetCurrentDrawSize().X / 2.0f, InComponent->GetCurrentDrawSize().Y / 2.0f)
857 Записывает в bWillEverBeLit значение false
```

<a id="sym-1586368"></a>

## UWidgetComponent::CreateSceneProxy::FWidgetBoxProxy::GetDynamicMeshElements

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 860 · function

```
void UWidgetComponent::CreateSceneProxy::FWidgetBoxProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 860–878

```
862 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BoxSceneProxy_GetDynamicMeshElements)
864 Объявляет — const FMatrix& LocalToWorld = GetLocalToWorld();
866 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
868   Если (VisibilityMap & (1 << ViewIndex))
870     Объявляет — const FSceneView* View = Views[ViewIndex];
872     Объявляет — const FLinearColor DrawColor = GetViewSelectionColor(FColor::White, *View, IsSelected(), IsHovered(), false, IsIndividuallySelected());
874     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
875     Вызывает DrawOrientedWireBox(PDI, LocalToWorld.GetOrigin(), LocalToWorld.GetScaledAxis(EAxis::X), LocalToWorld.GetScaledAxis(EAxis::Y), LocalToWorld.GetScaledAxis(EAxis::Z), BoxExtents, DrawColor, SDPG_World)
```

<a id="sym-1586369"></a>

## UWidgetComponent::CreateSceneProxy::FWidgetBoxProxy::GetViewRelevance

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 880 · function

```
FPrimitiveViewRelevance UWidgetComponent::CreateSceneProxy::FWidgetBoxProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 880–893

```
882 Объявляет — FPrimitiveViewRelevance Result;
883 Если (!View->bIsGameView)
886   Объявляет — const bool bShowForCollision = View->Family->EngineShowFlags.Collision && IsCollisionEnabled();
887   Записывает в Result.bDrawRelevance значение IsShown(View) || bShowForCollision
888   Записывает в Result.bDynamicRelevance значение true
889   Записывает в Result.bShadowRelevance значение IsShadowCast(View)
890   Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
892 Возвращает Result
```

<a id="sym-1586370"></a>

## UWidgetComponent::CreateSceneProxy::FWidgetBoxProxy::GetMemoryFootprint

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 894 · function

```
uint32 UWidgetComponent::CreateSceneProxy::FWidgetBoxProxy::GetMemoryFootprint(void) const
```

AST · строки 894–894

```
894 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-1586371"></a>

## UWidgetComponent::CreateSceneProxy::FWidgetBoxProxy::GetAllocatedSize

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 895 · function

```
SIZE_T UWidgetComponent::CreateSceneProxy::FWidgetBoxProxy::GetAllocatedSize(void) const
```

AST · строки 895–895

```
895 Возвращает (FPrimitiveSceneProxy::GetAllocatedSize())
```

<a id="sym-1586372"></a>

## UWidgetComponent::CalcBounds

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 907 · function

```
FBoxSphereBounds UWidgetComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 907–929

```
909 Если ( Space != EWidgetSpace::Screen )
911   Объявляет — const FVector Origin = FVector(.5f, -( CurrentDrawSize.X * 0.5f ) + (CurrentDrawSize.X * Pivot.X ), -( CurrentDrawSize.Y * 0.5f ) + ( CurrentDrawSize.Y * Pivot.Y ));
915   Объявляет — const FVector BoxExtent = FVector(1.f, CurrentDrawSize.X / 2.0f, CurrentDrawSize.Y / 2.0f);
917   Объявляет — FBoxSphereBounds NewBounds(Origin, BoxExtent, CurrentDrawSize.Size() / 2.0f);
918   Записывает в NewBounds значение NewBounds.TransformBy(LocalToWorld)
920   Обновляет NewBounds.BoxExtent операцией *= с BoundsScale
921   Обновляет NewBounds.SphereRadius операцией *= с BoundsScale
923   Возвращает NewBounds
925 Иначе
927   Возвращает FBoxSphereBounds(ForceInit).TransformBy(LocalToWorld)
```

<a id="sym-1586373"></a>

## UWidgetComponent::GetBodySetup

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 931 · function

```
UBodySetup * UWidgetComponent::GetBodySetup()
```

AST · строки 931–935

```
933 Вызывает UpdateBodySetup()
934 Возвращает BodySetup
```

<a id="sym-1586374"></a>

## UWidgetComponent::GetCollisionShape

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 937 · function

```
FCollisionShape UWidgetComponent::GetCollisionShape(float Inflation) const
```

AST · строки 937–948

```
939 Если ( Space != EWidgetSpace::Screen )
941   Объявляет — const FVector BoxHalfExtent = ( FVector(0.01f, CurrentDrawSize.X * 0.5f, CurrentDrawSize.Y * 0.5f) * GetComponentTransform().GetScale3D() );
942   Возвращает FCollisionShape::MakeBox(BoxHalfExtent).Inflate(Inflation)
944 Иначе
946   Возвращает FCollisionShape::MakeBox(FVector::ZeroVector)
```

<a id="sym-1586375"></a>

## UWidgetComponent::OnRegister

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 950 · function

```
void UWidgetComponent::OnRegister()
```

AST · строки 950–987

```
953 Записывает в CurrentDrawSize значение DrawSize
955 Вызывает Super::OnRegister()
957 Ветка препроцессора — #if !UE_SERVER
958   Вызывает FWorldDelegates::LevelRemovedFromWorld.AddUObject(this, &ThisClass::OnLevelRemovedFromWorld)
960   Если ( !IsRunningDedicatedServer() )
962     Объявляет — const bool bIsGameWorld = GetWorld()->IsGameWorld();
963     Если ( Space != EWidgetSpace::Screen )
965       Если ( CanReceiveHardwareInput() && bIsGameWorld )
967         Объявляет — TSharedPtr<SViewport> GameViewportWidget = GEngine->GetGameViewportWidget();
968         Вызывает RegisterHitTesterWithViewport(GameViewportWidget)
971       Если ( !WidgetRenderer && !GUsingNullRHI )
973         Записывает в WidgetRenderer значение new FWidgetRenderer(bApplyGammaCorrection)
977     Записывает в BodySetup значение nullptr
979     Ветка препроцессора — #if WITH_EDITOR
980       Если (!bIsGameWorld)
982         Вызывает InitWidget()
```

<a id="sym-1586376"></a>

## UWidgetComponent::SetWindowFocusable

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 989 · function

```
void UWidgetComponent::SetWindowFocusable(bool bInWindowFocusable)
```

AST · строки 989–996

```
991 Записывает в bWindowFocusable значение bInWindowFocusable
992 Если (SlateWindow.IsValid())
994   Вызывает SlateWindow->SetIsFocusable(bWindowFocusable)
```

<a id="sym-1586377"></a>

## UWidgetComponent::ConvertWindowVisibilityToVisibility

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 998 · function

```
EVisibility UWidgetComponent::ConvertWindowVisibilityToVisibility(EWindowVisibility visibility)
```

AST · строки 998–1010

```
1000 Выбор ветви — switch (visibility)
1002   Ветка EWindowVisibility::Visible
1003     Возвращает EVisibility::Visible
1004   Ветка EWindowVisibility::SelfHitTestInvisible
1005     Возвращает EVisibility::SelfHitTestInvisible
1006   Ветка default
1007     Вызывает checkNoEntry()
1008     Возвращает EVisibility::SelfHitTestInvisible
```

<a id="sym-1586378"></a>

## UWidgetComponent::OnWidgetVisibilityChanged

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1012 · function

```
void UWidgetComponent::OnWidgetVisibilityChanged(ESlateVisibility InVisibility)
```

AST · строки 1012–1034

```
1014 Вызывает ensure(TickMode != ETickMode::Enabled)
1015 Вызывает ensure(Widget)
1016 Вызывает ensure(bOnWidgetVisibilityChangedRegistered)
1018 Если (InVisibility != ESlateVisibility::Collapsed && InVisibility != ESlateVisibility::Hidden)
1020   Если (ShouldReenableComponentTickWhenWidgetBecomesVisible())
1022     Вызывает SetComponentTickEnabled(true)
1025   Если (bOnWidgetVisibilityChangedRegistered)
1027     Если (Widget)
1029       Вызывает Widget->OnNativeVisibilityChanged.RemoveAll(this)
1031     Записывает в bOnWidgetVisibilityChangedRegistered значение false
```

<a id="sym-1586379"></a>

## UWidgetComponent::SetWindowVisibility

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1036 · function

```
void UWidgetComponent::SetWindowVisibility(EWindowVisibility InVisibility)
```

AST · строки 1036–1066

```
1038 Вызывает ensure(Widget)
1040 Записывает в WindowVisibility значение InVisibility
1041 Если (SlateWindow.IsValid())
1043   Вызывает SlateWindow->SetVisibility(ConvertWindowVisibilityToVisibility(WindowVisibility))
1044   Если (bUseInvalidationInWorldSpace)
1046     Вызывает SlateWindow->InvalidateRootLayout()
1050 Если (IsWidgetVisible())
1052   Если (ShouldReenableComponentTickWhenWidgetBecomesVisible())
1054     Вызывает SetComponentTickEnabled(true)
1057   Если (bOnWidgetVisibilityChangedRegistered)
1059     Если (Widget)
1061       Вызывает Widget->OnNativeVisibilityChanged.RemoveAll(this)
1063     Записывает в bOnWidgetVisibilityChangedRegistered значение false
```

<a id="sym-1586380"></a>

## UWidgetComponent::SetTickMode

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1068 · function

```
void UWidgetComponent::SetTickMode(ETickMode InTickMode)
```

AST · строки 1068–1072

```
1070 Записывает в TickMode значение InTickMode
1071 Вызывает SetComponentTickEnabled(InTickMode != ETickMode::Disabled)
```

<a id="sym-1586381"></a>

## UWidgetComponent::IsWidgetVisible

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1074 · function

```
bool UWidgetComponent::IsWidgetVisible() const
```

AST · строки 1074–1090

```
1077 Если (Space == EWidgetSpace::World && (!IsVisible() || !SlateWindow.IsValid() || !SlateWindow->GetVisibility().IsVisible()))
1079   Возвращает false
1083 Если (Widget)
1085   Возвращает Widget->IsVisible()
1089 Возвращает SlateWidget.IsValid() && SlateWidget->GetVisibility().IsVisible()
```

<a id="sym-1586382"></a>

## UWidgetComponent::CanReceiveHardwareInput

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1092 · function

```
bool UWidgetComponent::CanReceiveHardwareInput() const
```

AST · строки 1092–1095

```
1094 Возвращает bReceiveHardwareInput && GeometryMode == EWidgetGeometryMode::Plane
```

<a id="sym-1586383"></a>

## UWidgetComponent::RegisterHitTesterWithViewport

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1097 · function

```
void UWidgetComponent::RegisterHitTesterWithViewport(TSharedPtr<SViewport> ViewportWidget)
```

AST · строки 1097–1117

```
1099 Ветка препроцессора — #if !UE_SERVER
1100   Если ( ViewportWidget.IsValid() )
1102     Объявляет — TSharedPtr<ICustomHitTestPath> CustomHitTestPath = ViewportWidget->GetCustomHitTestPath();
1103     Если ( !CustomHitTestPath.IsValid() )
1105       Записывает в CustomHitTestPath значение MakeShareable(new FWidget3DHitTester(GetWorld()))
1106       Вызывает ViewportWidget->SetCustomHitTestPath(CustomHitTestPath)
1109     Объявляет — TSharedPtr<FWidget3DHitTester> Widget3DHitTester = StaticCastSharedPtr<FWidget3DHitTester>(CustomHitTestPath);
1110     Если ( Widget3DHitTester->GetWorld() == GetWorld() )
1112       Вызывает Widget3DHitTester->RegisterWidgetComponent(this)
```

<a id="sym-1586384"></a>

## UWidgetComponent::UnregisterHitTesterWithViewport

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1119 · function

```
void UWidgetComponent::UnregisterHitTesterWithViewport(TSharedPtr<SViewport> ViewportWidget)
```

AST · строки 1119–1138

```
1121 Ветка препроцессора — #if !UE_SERVER
1122   Если ( CanReceiveHardwareInput() )
1124     Объявляет — TSharedPtr<ICustomHitTestPath> CustomHitTestPath = ViewportWidget->GetCustomHitTestPath();
1125     Если ( CustomHitTestPath.IsValid() )
1127       Объявляет — TSharedPtr<FWidget3DHitTester> WidgetHitTestPath = StaticCastSharedPtr<FWidget3DHitTester>(CustomHitTestPath);
1129       Вызывает WidgetHitTestPath->UnregisterWidgetComponent(this)
1131       Если ( WidgetHitTestPath->GetNumRegisteredComponents() == 0 )
1133         Вызывает ViewportWidget->SetCustomHitTestPath(nullptr)
```

<a id="sym-1586385"></a>

## UWidgetComponent::OnUnregister

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1140 · function

```
void UWidgetComponent::OnUnregister()
```

AST · строки 1140–1163

```
1142 Ветка препроцессора — #if !UE_SERVER
1143   Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
1145   Если ( GetWorld()->IsGameWorld() )
1147     Объявляет — TSharedPtr<SViewport> GameViewportWidget = GEngine->GetGameViewportWidget();
1148     Если ( GameViewportWidget.IsValid() )
1150       Вызывает UnregisterHitTesterWithViewport(GameViewportWidget)
1155 Ветка препроцессора — #if WITH_EDITOR
1156   Если (!GetWorld()->IsGameWorld())
1158     Вызывает ReleaseResources()
1162 Вызывает Super::OnUnregister()
```

<a id="sym-1586386"></a>

## UWidgetComponent::DestroyComponent

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1165 · function

```
void UWidgetComponent::DestroyComponent(bool bPromoteChildren)
```

AST · строки 1165–1170

```
1167 Вызывает Super::DestroyComponent(bPromoteChildren)
1169 Вызывает ReleaseResources()
```

<a id="sym-1586387"></a>

## UWidgetComponent::ReleaseResources

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1172 · function

```
void UWidgetComponent::ReleaseResources()
```

AST · строки 1172–1198

```
1174 Если (Widget)
1176   Вызывает RemoveWidgetFromScreen()
1177   Если (bOnWidgetVisibilityChangedRegistered)
1179     Вызывает Widget->OnNativeVisibilityChanged.RemoveAll(this)
1180     Записывает в bOnWidgetVisibilityChangedRegistered значение false
1182   Записывает в Widget значение nullptr
1185 Если (SlateWidget.IsValid())
1187   Вызывает RemoveWidgetFromScreen()
1188   Вызывает SlateWidget.Reset()
1191 Если (WidgetRenderer)
1193   Вызывает BeginCleanup(WidgetRenderer)
1194   Записывает в WidgetRenderer значение nullptr
1197 Вызывает UnregisterWindow()
```

<a id="sym-1586388"></a>

## UWidgetComponent::RegisterWindow

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1200 · function

```
void UWidgetComponent::RegisterWindow()
```

AST · строки 1200–1226

```
1202 Если ( SlateWindow.IsValid() )
1204   Если (!CanReceiveHardwareInput() && FSlateApplication::IsInitialized() )
1206     Вызывает FSlateApplication::Get().RegisterVirtualWindow(SlateWindow.ToSharedRef())
1209   Если (Widget && !Widget->IsDesignTime())
1211     Если (UWorld* LocalWorld = GetWorld())
1213       Если (LocalWorld->IsGameWorld())
1215         Если (UGameInstance* GameInstance = LocalWorld->GetGameInstance())
1217           Если (UGameViewportClient* GameViewportClient = GameInstance->GetGameViewportClient())
1219             Вызывает SlateWindow->AssignParentWidget(GameViewportClient->GetGameViewportWidget())
```

<a id="sym-1586389"></a>

## UWidgetComponent::UnregisterWindow

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1228 · function

```
void UWidgetComponent::UnregisterWindow()
```

AST · строки 1228–1239

```
1230 Если ( SlateWindow.IsValid() )
1232   Если ( !CanReceiveHardwareInput() && FSlateApplication::IsInitialized() )
1234     Вызывает FSlateApplication::Get().UnregisterVirtualWindow(SlateWindow.ToSharedRef())
1237   Вызывает SlateWindow.Reset()
```

<a id="sym-1586390"></a>

## UWidgetComponent::TickComponent

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1241 · function

```
void UWidgetComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 1241–1301

```
1243 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
1245 Если (IsRunningDedicatedServer())
1247   Вызывает SetTickMode(ETickMode::Disabled)
1248   Завершает вызов без значения
1252 Ветка препроцессора — #if !UE_SERVER
1253   Если (!IsRunningDedicatedServer())
1255     Вызывает UpdateWidget()
1258     Если (Widget == nullptr && !SlateWidget.IsValid() && bRenderCleared)
1260       Завершает вызов без значения
1264     Если (Widget && TickMode != ETickMode::Enabled && !IsWidgetVisible())
1266       Вызывает SetComponentTickEnabled(false)
1267       Если (!bOnWidgetVisibilityChangedRegistered)
1269         Вызывает Widget->OnNativeVisibilityChanged.AddUObject(this, &UWidgetComponent::OnWidgetVisibilityChanged)
1270         Записывает в bOnWidgetVisibilityChangedRegistered значение true
1275     Если (TickMode == ETickMode::Disabled && !bRedrawRequested)
1277       Вызывает SetComponentTickEnabled(false)
1278       Завершает вызов без значения
1281     Если ( Space == EWidgetSpace::World)
1283       Если ( ShouldDrawWidget() )
1288         Объявляет — const float DeltaTimeFromLastDraw = static_cast<float>(LastWidgetRenderTime == 0 ? 0 : (GetCurrentTime() - LastWidgetRenderTime));
1289         Вызывает DrawWidgetToRenderTarget(DeltaTimeFromLastDraw)
1292         Если (Widget == nullptr && !SlateWidget.IsValid())
1294           Записывает в bRenderCleared значение true
```

<a id="sym-1586391"></a>

## UWidgetComponent::ShouldReenableComponentTickWhenWidgetBecomesVisible

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1303 · function

```
bool UWidgetComponent::ShouldReenableComponentTickWhenWidgetBecomesVisible() const
```

AST · строки 1303–1306

```
1305 Возвращает (TickMode != ETickMode::Disabled) || bRedrawRequested
```

<a id="sym-1586392"></a>

## UWidgetComponent::UpdateWidgetOnScreen

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1308 · function

```
void UWidgetComponent::UpdateWidgetOnScreen()
```

AST · строки 1308–1331

```
1310 Если ((GetUserWidgetObject() || GetSlateWidget().IsValid()) && Space == EWidgetSpace::Screen)
1312   Объявляет — UWorld* ThisWorld = GetWorld();
1313   Если (ThisWorld && ThisWorld->IsGameWorld())
1315     Объявляет — ULocalPlayer* TargetPlayer = GetOwnerPlayer();
1316     Объявляет — APlayerController* PlayerController = TargetPlayer ? ToRawPtr(TargetPlayer->PlayerController) : nullptr;
1317     Если (TargetPlayer && PlayerController && IsVisible() && !(GetOwner()->IsHidden()))
1319       Если (!bAddedToScreen)
1321         Вызывает AddWidgetToScreen(TargetPlayer)
1323       Завершает вызов без значения
1327 Если (bAddedToScreen)
1329   Вызывает RemoveWidgetFromScreen()
```

<a id="sym-1586393"></a>

## UWidgetComponent::AddWidgetToScreen

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1333 · function

```
void UWidgetComponent::AddWidgetToScreen(ULocalPlayer * TargetPlayer)
```

AST · строки 1333–1367

```
1335 Если (GetUserWidgetObject() || GetSlateWidget().IsValid())
1337   Объявляет — UWorld* ThisWorld = GetWorld();
1338   Если (ThisWorld && ThisWorld->IsGameWorld())
1340     Если (UGameViewportClient* ViewportClient = ThisWorld->GetGameViewport())
1342       Объявляет — TSharedPtr<IGameLayerManager> LayerManager = ViewportClient->GetGameLayerManager();
1343       Если (LayerManager.IsValid())
1345         Объявляет — TSharedPtr<FWorldWidgetScreenLayer> ScreenLayer;
1347         Объявляет — FLocalPlayerContext PlayerContext(TargetPlayer, ThisWorld);
1349         Объявляет — TSharedPtr<IGameLayer> Layer = LayerManager->FindLayerForPlayer(TargetPlayer, SharedLayerName);
1350         Если (!Layer.IsValid())
1352           Объявляет — TSharedRef<FWorldWidgetScreenLayer> NewScreenLayer = MakeShareable(new FWorldWidgetScreenLayer(PlayerContext));
1353           Вызывает LayerManager->AddLayerForPlayer(TargetPlayer, SharedLayerName, NewScreenLayer, LayerZOrder)
1354           Записывает в ScreenLayer значение NewScreenLayer
1356         Иначе
1358           Записывает в ScreenLayer значение StaticCastSharedPtr<FWorldWidgetScreenLayer>(Layer)
1361         Записывает в bAddedToScreen значение true
1362         Вызывает ScreenLayer->AddComponent(this)
```

<a id="sym-1586394"></a>

## UWidgetComponent::ShouldDrawWidget

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1369 · function

```
bool UWidgetComponent::ShouldDrawWidget() const
```

AST · строки 1369–1385

```
1371 Объявляет — const float RenderTimeThreshold = .5f;
1372 Если (IsVisible())
1375   Если (TickWhenOffscreen || WasRecentlyRendered(RenderTimeThreshold) || LastWidgetRenderTime == 0.0)
1377     Если ( ( GetCurrentTime() - LastWidgetRenderTime) >= RedrawTime )
1379       Возвращает bManuallyRedraw ? bRedrawRequested : true
1384 Возвращает false
```

<a id="sym-1586395"></a>

## UWidgetComponent::DrawWidgetToRenderTarget

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1387 · function

```
void UWidgetComponent::DrawWidgetToRenderTarget(float DeltaTime)
```

AST · строки 1387–1494

```
1389 Если ( GUsingNullRHI )
1391   Завершает вызов без значения
1394 Если ( !SlateWindow.IsValid() )
1396   Завершает вызов без значения
1399 Если ( !WidgetRenderer )
1401   Завершает вызов без значения
1404 Объявляет — const int32 MaxAllowedDrawSize = GetMax2DTextureDimension();
1405 Если ( DrawSize.X <= 0 || DrawSize.Y <= 0 || DrawSize.X > MaxAllowedDrawSize || DrawSize.Y > MaxAllowedDrawSize )
1407   Завершает вызов без значения
1410 Объявляет — const FIntPoint PreviousDrawSize = CurrentDrawSize;
1411 Записывает в CurrentDrawSize значение DrawSize
1413 Объявляет — const float DrawScale = 1.0f;
1415 Если (bUseInvalidationInWorldSpace)
1417   Вызывает SlateWindow->ProcessWindowInvalidation()
1418   Вызывает SlateWindow->SlatePrepass(DrawScale)
1419   Вызывает WidgetRenderer->SetIsPrepassNeeded(false)
1421 Иначе
1421   Если (bDrawAtDesiredSize)
1423     Вызывает SlateWindow->SlatePrepass(DrawScale)
1424     Вызывает WidgetRenderer->SetIsPrepassNeeded(false)
1426   Иначе
1428     Вызывает WidgetRenderer->SetIsPrepassNeeded(true)
1431 Объявляет — bool bHasValidSize = true;
1432 Если ( bDrawAtDesiredSize )
1434   Объявляет — FVector2D DesiredSize = SlateWindow->GetDesiredSize();
1435   Записывает в DesiredSize.X значение FMath::RoundToDouble(DesiredSize.X)
1436   Записывает в DesiredSize.Y значение FMath::RoundToDouble(DesiredSize.Y)
1437   Записывает в CurrentDrawSize значение DesiredSize.IntPoint()
1439   Если (DesiredSize.X <= 0 || DesiredSize.Y <= 0)
1441     Записывает в bHasValidSize значение false
1445 Если ( CurrentDrawSize != PreviousDrawSize )
1447   Если (bHasValidSize)
1449     Вызывает UpdateBodySetup(true)
1450     Вызывает RecreatePhysicsState()
1452   Иначе
1454     Вызывает DestroyPhysicsState()
1458 Вызывает UpdateRenderTarget(CurrentDrawSize)
1461 Если (RenderTarget)
1463   Записывает в bRedrawRequested значение false
1465   Если (bUseInvalidationInWorldSpace)
1467     Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.DeferRetainedRenderingRenderThread"));
1468     Вызывает ensure(CVar)
1469     Объявляет — bool bDeferRetainedRenderingRenderThread = CVar ? CVar->GetInt() != 0 : false;
1471     Объявляет — FPaintArgs PaintArgs(nullptr, SlateWindow->GetHittestGrid(), FVector2D::ZeroVector, FApp::GetCurrentTime(), DeltaTime);
1472     Объявляет — TSharedRef<SVirtualWindow> WindowToDraw = SlateWindow.ToSharedRef();
1474     Вызывает WidgetRenderer->DrawInvalidationRoot(WindowToDraw, RenderTarget, PaintArgs, DrawScale, CurrentDrawSize, bDeferRetainedRenderingRenderThread)
1476   Иначе
1478     Вызывает WidgetRenderer->DrawWindow( RenderTarget, SlateWindow->GetHittestGrid(), SlateWindow.ToSharedRef(), DrawScale, CurrentDrawSize, DeltaTime)
1487   Записывает в LastWidgetRenderTime значение GetCurrentTime()
1489   Если (TickMode == ETickMode::Disabled && IsComponentTickEnabled())
1491     Вызывает SetComponentTickEnabled(false)
```

<a id="sym-1586396"></a>

## UWidgetComponent::ComputeComponentWidth

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1496 · function

```
double UWidgetComponent::ComputeComponentWidth() const
```

AST · строки 1496–1510

```
1498 Выбор ветви — switch (GeometryMode)
1500   Ветка default
1501   Ветка EWidgetGeometryMode::Plane
1502     Возвращает CurrentDrawSize.X
1504   Ветка EWidgetGeometryMode::Cylinder
1505     Объявляет — const double ArcAngleRadians = FMath::DegreesToRadians(GetCylinderArcAngle());
1506     Объявляет — const double Radius = CurrentDrawSize.X / ArcAngleRadians;
1508     Возвращает 2.0f * Radius * FMath::Sin(0.5f*ArcAngleRadians)
```

<a id="sym-1586397"></a>

## UWidgetComponent::GetCurrentTime

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1512 · function

```
double UWidgetComponent::GetCurrentTime() const
```

AST · строки 1512–1515

```
1514 Возвращает (TimingPolicy == EWidgetTimingPolicy::RealTime) ? FApp::GetCurrentTime() : static_cast<double>(GetWorld()->GetTimeSeconds())
```

<a id="sym-1586398"></a>

## UWidgetComponent::OnWorldUserEntered

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1517 · function

```
void UWidgetComponent::OnWorldUserEntered(int32 SlateUserIndex)
```

Передаёт управление UsersEnteredWorldWidget.Add с аргументами SlateUserIndex. Сам вызов записан как отдельная инструкция.

AST · строки 1517–1520

```
1519 Вызывает UsersEnteredWorldWidget.Add(SlateUserIndex)
```

<a id="sym-1586399"></a>

## UWidgetComponent::ResetWorldUserFocusOnWidget

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1522 · function

```
void UWidgetComponent::ResetWorldUserFocusOnWidget()
```

AST · строки 1522–1548

```
1526 Перебор — for(int32 UserIndex : UsersEnteredWorldWidget)
1528   Объявляет — TSharedPtr<FSlateUser> SlateUser = FSlateApplication::Get().GetUser(UserIndex);
1529   Если (!SlateUser)
1531     Переходит к следующей итерации — continue;
1534   Объявляет — TSharedPtr<SWidget> CurrentWidgetInPath = SlateUser->GetFocusedWidget();
1535   Цикл с условием — while(CurrentWidgetInPath != nullptr)
1537     Если (CurrentWidgetInPath == SlateWindow)
1539       Вызывает FSlateApplication::Get().ClearUserFocus(UserIndex, EFocusCause::SetDirectly)
1541       Выходит из ближайшего цикла или switch — break;
1544     Записывает в CurrentWidgetInPath значение CurrentWidgetInPath->GetParentWidget()
1547 Вызывает UsersEnteredWorldWidget.Reset()
```

<a id="sym-1586400"></a>

## UWidgetComponent::RemoveWidgetFromScreen

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1550 · function

```
void UWidgetComponent::RemoveWidgetFromScreen()
```

AST · строки 1550–1590

```
1552 Ветка препроцессора — #if !UE_SERVER
1553   Если (!IsRunningDedicatedServer())
1555     Если (SlateWindow != nullptr)
1557       Вызывает ResetWorldUserFocusOnWidget()
1559       Если (GetWidgetSpace() == EWidgetSpace::World)
1561         Вызывает SlateWindow->SetContent(SNullWidget::NullWidget)
1564       Вызывает SlateWindow.Reset()
1567     Записывает в bAddedToScreen значение false
1569     Если (UWorld* World = GetWorld())
1571       Если (UGameViewportClient* ViewportClient = World->GetGameViewport())
1573         Если (ULocalPlayer* TargetPlayer = GetOwnerPlayer())
1575           Объявляет — TSharedPtr<IGameLayerManager> LayerManager = ViewportClient->GetGameLayerManager();
1576           Если (LayerManager.IsValid())
1578             Объявляет — TSharedPtr<IGameLayer> Layer = LayerManager->FindLayerForPlayer(TargetPlayer, SharedLayerName);
1579             Если (Layer.IsValid())
1581               Объявляет — TSharedPtr<FWorldWidgetScreenLayer> ScreenLayer = StaticCastSharedPtr<FWorldWidgetScreenLayer>(Layer);
1582               Вызывает ScreenLayer->RemoveComponent(this)
```

<a id="sym-1586401"></a>

## UWidgetComponent::GetComponentInstanceData

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1592 · function

```
TStructOnScope<FActorComponentInstanceData> UWidgetComponent::GetComponentInstanceData() const
```

AST · строки 1592–1595

```
1594 Возвращает MakeStructOnScope<FActorComponentInstanceData, FWidgetComponentInstanceData>(this)
```

<a id="sym-1586402"></a>

## UWidgetComponent::ApplyComponentInstanceData

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1597 · function

```
void UWidgetComponent::ApplyComponentInstanceData(FWidgetComponentInstanceData * WidgetInstanceData)
```

AST · строки 1597–1616

```
1599 Вызывает check(WidgetInstanceData)
1604 Если (GetWidgetClass() != WidgetInstanceData->WidgetClass)
1606   Завершает вызов без значения
1609 Записывает в RenderTarget значение WidgetInstanceData->RenderTarget
1610 Если ( MaterialInstance && RenderTarget )
1612   Вызывает MaterialInstance->SetTextureParameterValue("SlateUI", RenderTarget)
1615 Вызывает MarkRenderStateDirty()
```

<a id="sym-1586403"></a>

## UWidgetComponent::GetUsedMaterials

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1618 · function

```
void UWidgetComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 1618–1624

```
1620 Если (MaterialInstance)
1622   Вызывает OutMaterials.AddUnique(MaterialInstance)
```

<a id="sym-1586404"></a>

## UWidgetComponent::CanEditChange

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1628 · function

```
bool UWidgetComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 1628–1662

```
1630 Если ( InProperty )
1632   Объявляет — FString PropertyName = InProperty->GetName();
1634   Если ( PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UWidgetComponent, GeometryMode) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UWidgetComponent, TimingPolicy) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UWidgetComponent, bWindowFocusable) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UWidgetComponent, WindowVisibility) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UWidgetComponent, bManuallyRedraw) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UWidgetComponent, RedrawTime) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UWidgetComponent, BackgroundColor) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UWidgetComponent, TintColorAndOpacity) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UWidgetComponent, OpacityFromTexture) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UWidgetComponent, BlendMode) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UWidgetComponent, bIsTwoSided) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UWidgetComponent, TickWhenOffscreen) )
1647     Возвращает Space != EWidgetSpace::Screen
1650   Если ( PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UWidgetComponent, bReceiveHardwareInput) )
1652     Возвращает Space != EWidgetSpace::Screen && GeometryMode == EWidgetGeometryMode::Plane
1655   Если ( PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UWidgetComponent, CylinderArcAngle) )
1657     Возвращает GeometryMode == EWidgetGeometryMode::Cylinder
1661 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-1586405"></a>

## UWidgetComponent::PostEditChangeProperty

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1664 · function

```
void UWidgetComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1664–1742

```
1666 Объявляет — FProperty* Property = PropertyChangedEvent.MemberProperty;
1668 Если ( Property && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive )
1670   Объявляет — static FName DrawSizeName = GET_MEMBER_NAME_CHECKED(UWidgetComponent, DrawSize);
1671   Объявляет — static FName PivotName = GET_MEMBER_NAME_CHECKED(UWidgetComponent, Pivot);
1672   Объявляет — static FName WidgetClassName = GET_MEMBER_NAME_CHECKED(UWidgetComponent, WidgetClass);
1673   Объявляет — static FName IsTwoSidedName = GET_MEMBER_NAME_CHECKED(UWidgetComponent, bIsTwoSided);
1674   Объявляет — static FName BackgroundColorName = GET_MEMBER_NAME_CHECKED(UWidgetComponent, BackgroundColor);
1675   Объявляет — static FName TintColorAndOpacityName = GET_MEMBER_NAME_CHECKED(UWidgetComponent, TintColorAndOpacity);
1676   Объявляет — static FName OpacityFromTextureName = GET_MEMBER_NAME_CHECKED(UWidgetComponent, OpacityFromTexture);
1677   Объявляет — static FName BlendModeName = GET_MEMBER_NAME_CHECKED(UWidgetComponent, BlendMode);
1678   Объявляет — static FName GeometryModeName = GET_MEMBER_NAME_CHECKED(UWidgetComponent, GeometryMode);
1679   Объявляет — static FName CylinderArcAngleName = GET_MEMBER_NAME_CHECKED(UWidgetComponent, CylinderArcAngle);
1680   Объявляет — static FName bWindowFocusableName = GET_MEMBER_NAME_CHECKED(UWidgetComponent, bWindowFocusable);
1681   Объявляет — static FName WindowVisibilityName = GET_MEMBER_NAME_CHECKED(UWidgetComponent, WindowVisibility);
1682   Объявляет — static FName UseInvalidationName = GET_MEMBER_NAME_CHECKED(UWidgetComponent, bUseInvalidationInWorldSpace);
1684   Объявляет — auto PropertyName = Property->GetFName();
1686   Если (PropertyName == DrawSizeName)
1688     Если (DrawSize.X > MaximumRenderTargetWidth)
1690       Записывает в DrawSize.X значение MaximumRenderTargetWidth
1692     Если (DrawSize.Y > MaximumRenderTargetHeight)
1694       Записывает в DrawSize.Y значение MaximumRenderTargetHeight
1698   Если (PropertyName == WidgetClassName)
1700     Записывает в Widget значение nullptr
1702     Вызывает UpdateWidget()
1703     Вызывает MarkRenderStateDirty()
1705   Иначе
1705     Если (PropertyName == UseInvalidationName)
1707       Если (SlateWindow)
1709         Вызывает SlateWindow->SetAllowFastUpdate(bUseInvalidationInWorldSpace)
1710         Вызывает SlateWindow->InvalidateRootLayout()
1713     Иначе
1713       Если (PropertyName == DrawSizeName || PropertyName == PivotName || PropertyName == GeometryModeName || PropertyName == CylinderArcAngleName)
1718         Вызывает MarkRenderStateDirty()
1719         Вызывает UpdateBodySetup(true)
1720         Вызывает RecreatePhysicsState()
1722       Иначе
1722         Если (PropertyName == IsTwoSidedName || PropertyName == BlendModeName || PropertyName == BackgroundColorName || PropertyName == TintColorAndOpacityName || PropertyName == OpacityFromTextureName)
1728           Вызывает MarkRenderStateDirty()
1730         Иначе
1730           Если (PropertyName == bWindowFocusableName)
1732             Вызывает SetWindowFocusable(bWindowFocusable)
1734           Иначе
1734             Если (PropertyName == WindowVisibilityName)
1736               Вызывает SetWindowVisibility(WindowVisibility)
1741 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1586406"></a>

## UWidgetComponent::InitWidget

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1746 · function

```
void UWidgetComponent::InitWidget()
```

AST · строки 1746–1777

```
1748 Если (IsRunningDedicatedServer())
1750   Вызывает SetTickMode(ETickMode::Disabled)
1751   Завершает вызов без значения
1755 Если ( FSlateApplication::IsInitialized() )
1757   Если (UWorld* World = GetWorld())
1759     Если (WidgetClass && Widget == nullptr && !World->bIsTearingDown)
1761       Записывает в Widget значение CreateWidget(World, WidgetClass)
1762       Вызывает SetTickMode(TickMode)
1765     Ветка препроцессора — #if WITH_EDITOR
1766       Если (Widget && !World->IsGameWorld() && !bEditTimeUsable)
1768         Если (!GEnableVREditorHacks)
1771           Вызывает Widget->SetDesignerFlags(EWidgetDesignFlags::Designing)
```

<a id="sym-1586407"></a>

## UWidgetComponent::SetOwnerPlayer

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1779 · function

```
void UWidgetComponent::SetOwnerPlayer(ULocalPlayer * LocalPlayer)
```

AST · строки 1779–1786

```
1781 Если ( OwnerPlayer != LocalPlayer )
1783   Вызывает RemoveWidgetFromScreen()
1784   Записывает в OwnerPlayer значение LocalPlayer
```

<a id="sym-1586408"></a>

## UWidgetComponent::SetManuallyRedraw

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1788 · function

```
void UWidgetComponent::SetManuallyRedraw(bool bUseManualRedraw)
```

Выполняет присваивание bManuallyRedraw из bUseManualRedraw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1788–1791

```
1790 Записывает в bManuallyRedraw значение bUseManualRedraw
```

<a id="sym-1586409"></a>

## UWidgetComponent::GetOwnerPlayer

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1793 · function

```
ULocalPlayer * UWidgetComponent::GetOwnerPlayer() const
```

AST · строки 1793–1820

```
1795 Если (OwnerPlayer)
1797   Возвращает OwnerPlayer
1800 Если (APawn* OwningPawn = Cast<APawn>(GetOwner()))
1802   Если (APlayerController* OwningController = Cast<APlayerController>(OwningPawn->GetController()))
1804     Если (ULocalPlayer* OwningLocalPlayer = OwningController->GetLocalPlayer())
1806       Возвращает OwningLocalPlayer
1811 Если (const UWorld* LocalWorld = GetWorld())
1813   Если (const UGameInstance* GameInstance = LocalWorld->GetGameInstance())
1815     Возвращает GameInstance->GetFirstGamePlayer()
1819 Возвращает nullptr
```

<a id="sym-1586410"></a>

## UWidgetComponent::GetWidget

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1822 · function

```
UUserWidget * UWidgetComponent::GetWidget() const
```

AST · строки 1822–1825

```
1824 Возвращает Widget
```

<a id="sym-1586411"></a>

## UWidgetComponent::SetWidget

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1827 · function

```
void UWidgetComponent::SetWidget(UUserWidget * InWidget)
```

AST · строки 1827–1842

```
1829 Если (InWidget != nullptr)
1831   Вызывает SetSlateWidget(nullptr)
1834 Если (Widget)
1836   Вызывает RemoveWidgetFromScreen()
1839 Записывает в Widget значение InWidget
1841 Вызывает UpdateWidget()
```

<a id="sym-1586412"></a>

## UWidgetComponent::SetSlateWidget

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1844 · function

```
void UWidgetComponent::SetSlateWidget(const TSharedPtr<SWidget> & InSlateWidget)
```

AST · строки 1844–1860

```
1846 Если (Widget != nullptr)
1848   Вызывает SetWidget(nullptr)
1851 Если (SlateWidget.IsValid())
1853   Вызывает RemoveWidgetFromScreen()
1854   Вызывает SlateWidget.Reset()
1857 Записывает в SlateWidget значение InSlateWidget
1859 Вызывает UpdateWidget()
```

<a id="sym-1586413"></a>

## UWidgetComponent::UpdateWidget

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1862 · function

```
void UWidgetComponent::UpdateWidget()
```

AST · строки 1862–1938

```
1865 Если (FSlateApplication::IsInitialized() && IsValidChecked(this))
1867   Если (Space == EWidgetSpace::World)
1870     Объявляет — TSharedPtr<SWidget> NewSlateWidget;
1871     Если (Widget)
1873       Записывает в NewSlateWidget значение Widget->TakeWidget()
1877     Объявляет — bool bNeededNewWindow = false;
1878     Если (!SlateWindow.IsValid())
1880       Вызывает UpdateMaterialInstance()
1882       Записывает в SlateWindow значение SNew(SVirtualWindow).Size(CurrentDrawSize)
1883       Вызывает SlateWindow->SetIsFocusable(bWindowFocusable)
1884       Вызывает SlateWindow->SetAllowFastUpdate(bUseInvalidationInWorldSpace)
1885       Вызывает SlateWindow->SetVisibility(ConvertWindowVisibilityToVisibility(WindowVisibility))
1886       Вызывает RegisterWindow()
1888       Записывает в bNeededNewWindow значение true
1891     Вызывает SlateWindow->Resize(CurrentDrawSize)
1894     Объявляет — bool bWidgetChanged = false;
1897     Если (NewSlateWidget.IsValid())
1899       Если (NewSlateWidget != CurrentSlateWidget || bNeededNewWindow)
1901         Записывает в CurrentSlateWidget значение NewSlateWidget
1902         Вызывает SlateWindow->SetContent(NewSlateWidget.ToSharedRef())
1903         Записывает в bRenderCleared значение false
1904         Записывает в bWidgetChanged значение true
1908     Иначе
1908       Если (SlateWidget.IsValid())
1910         Если (SlateWidget != CurrentSlateWidget || bNeededNewWindow)
1912           Записывает в CurrentSlateWidget значение SlateWidget
1913           Вызывает SlateWindow->SetContent(SlateWidget.ToSharedRef())
1914           Записывает в bRenderCleared значение false
1915           Записывает в bWidgetChanged значение true
1918       Иначе
1920         Если (CurrentSlateWidget != SNullWidget::NullWidget)
1922           Записывает в CurrentSlateWidget значение SNullWidget::NullWidget
1923           Записывает в bRenderCleared значение false
1924           Записывает в bWidgetChanged значение true
1926         Вызывает SlateWindow->SetContent(SNullWidget::NullWidget)
1929     Если (bNeededNewWindow || bWidgetChanged)
1931       Вызывает MarkRenderStateDirty()
1932       Вызывает SetComponentTickEnabled(true)
1936   Вызывает UpdateWidgetOnScreen()
```

<a id="sym-1586414"></a>

## UWidgetComponent::UpdateRenderTarget

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 1940 · function

```
void UWidgetComponent::UpdateRenderTarget(FIntPoint DesiredRenderTargetSize)
```

AST · строки 1940–2004

```
1942 Объявляет — bool bWidgetRenderStateDirty = false;
1943 Объявляет — bool bClearColorChanged = false;
1945 Объявляет — FLinearColor ActualBackgroundColor = BackgroundColor;
1946 Выбор ветви — switch ( BlendMode )
1948   Ветка EWidgetBlendMode::Opaque
1949     Записывает в ActualBackgroundColor.A значение 1.0f
1950     Выходит из ближайшего цикла или switch — break;
1951   Ветка EWidgetBlendMode::Masked
1952     Записывает в ActualBackgroundColor.A значение 0.0f
1953     Выходит из ближайшего цикла или switch — break;
1956 Если ( DesiredRenderTargetSize.X != 0 && DesiredRenderTargetSize.Y != 0 )
1958   Объявляет — const EPixelFormat requestedFormat = bOverrideRenderTargetFormat ? GetPixelFormatFromRenderTargetFormat(RenderTargetFormatOverride) : FSlateApplication::Get().GetRenderer()->GetSlateRecommendedColorFormat();
1962   Если ( RenderTarget == nullptr )
1964     Записывает в RenderTarget значение NewObject<UTextureRenderTarget2D>(this)
1965     Записывает в RenderTarget->ClearColor значение ActualBackgroundColor
1967     Записывает в bClearColorChanged значение bWidgetRenderStateDirty = true
1969     Вызывает RenderTarget->InitCustomFormat(DesiredRenderTargetSize.X, DesiredRenderTargetSize.Y, requestedFormat, false)
1971     Если ( MaterialInstance )
1973       Вызывает MaterialInstance->SetTextureParameterValue("SlateUI", RenderTarget)
1976   Иначе
1978     Записывает в bClearColorChanged значение (RenderTarget->ClearColor != ActualBackgroundColor)
1981     Если ( bClearColorChanged || RenderTarget->SizeX != DesiredRenderTargetSize.X || RenderTarget->SizeY != DesiredRenderTargetSize.Y )
1983       Записывает в RenderTarget->ClearColor значение ActualBackgroundColor
1984       Вызывает RenderTarget->InitCustomFormat(DesiredRenderTargetSize.X, DesiredRenderTargetSize.Y, requestedFormat, false)
1985       Вызывает RenderTarget->UpdateResourceImmediate()
1986       Записывает в bWidgetRenderStateDirty значение true
1991 Если ( RenderTarget )
1994   Если ( bClearColorChanged && MaterialInstance )
1996     Вызывает MaterialInstance->SetVectorParameterValue("BackColor", RenderTarget->ClearColor)
1999   Если ( bWidgetRenderStateDirty )
2001     Вызывает MarkRenderStateDirty()
```

<a id="sym-1586415"></a>

## UWidgetComponent::UpdateBodySetup

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2006 · function

```
void UWidgetComponent::UpdateBodySetup(bool bDrawSizeChanged)
```

AST · строки 2006–2034

```
2008 Если (Space == EWidgetSpace::Screen)
2011   Записывает в BodySetup значение nullptr
2013 Иначе
2013   Если ( !BodySetup || bDrawSizeChanged )
2015     Записывает в BodySetup значение NewObject<UBodySetup>(this)
2016     Записывает в BodySetup->CollisionTraceFlag значение CTF_UseSimpleAsComplex
2017     Вызывает BodySetup->AggGeom.BoxElems.Add(FKBoxElem())
2019     Объявляет — FKBoxElem* BoxElem = BodySetup->AggGeom.BoxElems.GetData();
2021     Объявляет — const double Width = ComputeComponentWidth();
2022     Объявляет — const double Height = CurrentDrawSize.Y;
2023     Объявляет — const FVector Origin = FVector(.5f, -( Width * 0.5f ) + ( Width * Pivot.X ), -( Height * 0.5f ) + ( Height * Pivot.Y ));
2027     Записывает в BoxElem->X значение 0.01f
2028     Записывает в BoxElem->Y значение static_cast<float>(Width)
2029     Записывает в BoxElem->Z значение static_cast<float>(Height)
2031     Вызывает BoxElem->SetTransform(FTransform::Identity)
2032     Записывает в BoxElem->Center значение Origin
```

<a id="sym-1586416"></a>

## UWidgetComponent::GetLocalHitLocation

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2036 · function

```
void UWidgetComponent::GetLocalHitLocation(FVector WorldHitLocation,FVector2D & OutLocalWidgetHitLocation) const
```

AST · строки 2036–2054

```
2038 Вызывает ensureMsgf(GeometryMode == EWidgetGeometryMode::Plane, TEXT("Method does not support non-planar widgets."))
2041 Объявляет — FVector ComponentHitLocation = GetComponentTransform().InverseTransformPosition(WorldHitLocation);
2044 Записывает в OutLocalWidgetHitLocation значение FVector2D(-ComponentHitLocation.Y, -ComponentHitLocation.Z)
2047 Обновляет OutLocalWidgetHitLocation.X операцией += с CurrentDrawSize.X * Pivot.X
2048 Обновляет OutLocalWidgetHitLocation.Y операцией += с CurrentDrawSize.Y * Pivot.Y
2051 Объявляет — FVector2D NormalizedLocation = OutLocalWidgetHitLocation / CurrentDrawSize;
2053 Записывает в OutLocalWidgetHitLocation.Y значение CurrentDrawSize.Y * NormalizedLocation.Y
```

<a id="sym-1586417"></a>

## FindLineSphereIntersection

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2057 · function

```
TOptional<double> FindLineSphereIntersection(const FVector & Start,const FVector & Dir,float Radius)
```

AST · строки 2057–2081

```
2064 Объявляет — const double a = FVector::DotProduct(Dir,Dir);
2065 Объявляет — const double b = 2 * FVector::DotProduct(Start,Dir);
2066 Объявляет — const double c = FVector::DotProduct(Start,Start) - Radius*Radius;
2068 Объявляет — const double Discriminant = b*b - 4 * a * c;
2070 Если (Discriminant >= 0)
2072   Объявляет — const double SqrtDiscr = FMath::Sqrt(Discriminant);
2073   Объявляет — const double Soln1 = (-b + SqrtDiscr) / (2 * a);
2075   Возвращает Soln1
2077 Иначе
2079   Возвращает TOptional<double>()
```

<a id="sym-1586418"></a>

## UWidgetComponent::GetCylinderHitLocation

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2083 · function

```
TTuple<FVector,FVector2D> UWidgetComponent::GetCylinderHitLocation(FVector WorldHitLocation,FVector WorldHitDirection) const
```

AST · строки 2083–2169

```
2086 Объявляет — static const bool bDrawCollisionDebug = false;
2088 Вызывает ensure(GeometryMode == EWidgetGeometryMode::Cylinder)
2091 Объявляет — FTransform ToWorld = GetComponentToWorld();
2093 Объявляет — const FVector HitLocation_ComponentSpace = GetComponentTransform().InverseTransformPosition(WorldHitLocation);
2094 Объявляет — const FVector HitDirection_ComponentSpace = GetComponentTransform().InverseTransformVector(WorldHitDirection);
2097 Объявляет — const double ArcAngleRadians = FMath::DegreesToRadians(GetCylinderArcAngle());
2098 Объявляет — const double Radius = CurrentDrawSize.X / ArcAngleRadians;
2099 Объявляет — const double Apothem = Radius * FMath::Cos(0.5f*ArcAngleRadians);
2100 Объявляет — const double ChordLength = 2.0f * Radius * FMath::Sin(0.5f*ArcAngleRadians);
2102 Объявляет — const double PivotOffsetX = ChordLength * (0.5-Pivot.X);
2104 Если (bDrawCollisionDebug)
2107   Вызывает UKismetSystemLibrary::DrawDebugArrow((UWidgetComponent*)(this), ToWorld.TransformPosition(FVector::ZeroVector), ToWorld.TransformPosition(FVector(50.f, 0, 0)), 2.0f, FLinearColor::Red)
2108   Вызывает UKismetSystemLibrary::DrawDebugArrow((UWidgetComponent*)(this), ToWorld.TransformPosition(FVector::ZeroVector), ToWorld.TransformPosition(FVector(0, 50.f, 0)), 2.0f, FLinearColor::Green)
2109   Вызывает UKismetSystemLibrary::DrawDebugArrow((UWidgetComponent*)(this), ToWorld.TransformPosition(FVector::ZeroVector), ToWorld.TransformPosition(FVector(0, 0, 50.f)), 2.0f, FLinearColor::Blue)
2113   Вызывает UKismetSystemLibrary::DrawDebugCircle((UWidgetComponent*)(this), ToWorld.TransformPosition(FVector::ZeroVector), static_cast<float>(ToWorld.GetScale3D().X*Radius), 64, FLinearColor::Green, 0, 1.0f, FVector(0, 1, 0), FVector(1, 0, 0))
2115   Вызывает UKismetSystemLibrary::DrawDebugLine((UWidgetComponent*)(this), ToWorld.TransformPosition(FVector(-Apothem, -Radius, 0.0f)), ToWorld.TransformPosition(FVector(-Apothem, +Radius, 0.0f)), FLinearColor::Green)
2118 Объявляет — const FVector HitLocation_CircleSpace( -Apothem, HitLocation_ComponentSpace.Y + PivotOffsetX, 0.0f );
2119 Объявляет — const FVector HitDirection_CircleSpace( HitDirection_ComponentSpace.X, HitDirection_ComponentSpace.Y, 0.0f );
2122 Если (bDrawCollisionDebug)
2124   Вызывает UKismetSystemLibrary::DrawDebugCircle((UWidgetComponent*)(this), ToWorld.TransformPosition(FVector(HitLocation_CircleSpace.X, HitLocation_CircleSpace.Y,0)), 2.0f)
2125   Объявляет — FVector HitDirection_CircleSpace_Normalized = HitDirection_CircleSpace;
2126   Вызывает HitDirection_CircleSpace_Normalized.Normalize()
2127   Обновляет HitDirection_CircleSpace_Normalized операцией *= с 40
2128   Вызывает UKismetSystemLibrary::DrawDebugLine( (UWidgetComponent*)(this), ToWorld.TransformPosition(FVector(HitLocation_CircleSpace.X, HitLocation_CircleSpace.Y, 0.0f)), ToWorld.TransformPosition(FVector(HitLocation_CircleSpace.X + HitDirection_CircleSpace_Normalized.X, HitLocation_CircleSpace.Y + HitDirection_CircleSpace_Normalized.Y, 0.0f)), FLinearColor::White, 0, 0.1f)
2136 Объявляет — const TOptional<double> Solution = FindLineSphereIntersection(HitLocation_CircleSpace, HitDirection_CircleSpace, static_cast<float>(Radius));
2137 Если (Solution.IsSet())
2139   Объявляет — const double Time = Solution.GetValue();
2141   Объявляет — const FVector TrueHitLocation_CircleSpace = HitLocation_CircleSpace + HitDirection_CircleSpace * Time;
2142   Если (bDrawCollisionDebug)
2144     Вызывает UKismetSystemLibrary::DrawDebugLine((UWidgetComponent*)(this), ToWorld.TransformPosition(FVector(HitLocation_CircleSpace.X, HitLocation_CircleSpace.Y, 0.0f)), ToWorld.TransformPosition(FVector(TrueHitLocation_CircleSpace.X, TrueHitLocation_CircleSpace.Y, 0.0f)), FLinearColor(1, 0, 1, 1), 0, 0.5f)
2151   Объявляет — const double Endpoint1 = FMath::Fmod(FMath::Atan2(-0.5f*ChordLength, -Apothem) + 2*PI, 2*PI);
2152   Объявляет — const double Endpoint2 = FMath::Fmod(FMath::Atan2(+0.5f*ChordLength, -Apothem) + 2*PI, 2*PI);
2153   Объявляет — const double HitAngleRads = FMath::Fmod((float)FMath::Atan2(TrueHitLocation_CircleSpace.Y, TrueHitLocation_CircleSpace.X) + 2*PI, 2*PI);
2154   Объявляет — const double HitAngleZeroToOne = (HitAngleRads - FMath::Min(Endpoint1, Endpoint2)) / FMath::Abs(Endpoint2 - Endpoint1);
2158   Объявляет — const FVector CylinderHitLocation_ComponentSpace = HitLocation_ComponentSpace + HitDirection_ComponentSpace*Time;
2159   Объявляет — const double YHitLocation = (-CylinderHitLocation_ComponentSpace.Z + CurrentDrawSize.Y*Pivot.Y);
2161   Объявляет — const FVector2D WidgetSpaceHitCoord = FVector2D(HitAngleZeroToOne * CurrentDrawSize.X, YHitLocation);
2163   Возвращает MakeTuple(GetComponentTransform().TransformPosition(CylinderHitLocation_ComponentSpace), WidgetSpaceHitCoord)
2165 Иначе
2167   Возвращает MakeTuple(FVector::ZeroVector, FVector2D::ZeroVector)
```

<a id="sym-1586419"></a>

## UWidgetComponent::GetUserWidgetObject

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2171 · function

```
UUserWidget * UWidgetComponent::GetUserWidgetObject() const
```

AST · строки 2171–2174

```
2173 Возвращает Widget
```

<a id="sym-1586420"></a>

## UWidgetComponent::GetRenderTarget

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2176 · function

```
UTextureRenderTarget2D * UWidgetComponent::GetRenderTarget() const
```

AST · строки 2176–2179

```
2178 Возвращает RenderTarget
```

<a id="sym-1586421"></a>

## UWidgetComponent::GetMaterialInstance

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2181 · function

```
UMaterialInstanceDynamic * UWidgetComponent::GetMaterialInstance() const
```

AST · строки 2181–2184

```
2183 Возвращает MaterialInstance
```

<a id="sym-1586422"></a>

## UWidgetComponent::GetSlateWidget

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2186 · function

```
const TSharedPtr<SWidget> & UWidgetComponent::GetSlateWidget() const
```

Границы Ctags · строки 2186–2189

```
2188 Возвращает SlateWidget
```

<a id="sym-1586423"></a>

## UWidgetComponent::GetHitWidgetPath

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2191 · function

```
TArray<FWidgetAndPointer> UWidgetComponent::GetHitWidgetPath(FVector WorldHitLocation,bool bIgnoreEnabledStatus,float CursorRadius)
```

AST · строки 2191–2199

```
2193 Вызывает ensure(GeometryMode == EWidgetGeometryMode::Plane)
2195 Объявляет — FVector2D LocalHitLocation;
2196 Вызывает GetLocalHitLocation(WorldHitLocation, LocalHitLocation)
2198 Возвращает GetHitWidgetPath(LocalHitLocation, bIgnoreEnabledStatus, CursorRadius)
```

<a id="sym-1586424"></a>

## UWidgetComponent::GetHitWidgetPath

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2202 · function

```
TArray<FWidgetAndPointer> UWidgetComponent::GetHitWidgetPath(FVector2D WidgetSpaceHitCoordinate,bool bIgnoreEnabledStatus,float CursorRadius)
```

AST · строки 2202–2224

```
2204 Объявляет — const FVector2D& LocalHitLocation = WidgetSpaceHitCoordinate;
2205 Объявляет — const FVirtualPointerPosition VirtualMouseCoordinate(LocalHitLocation, LastLocalHitLocation);
2208 Записывает в LastLocalHitLocation значение LocalHitLocation
2210 Объявляет — TArray<FWidgetAndPointer> ArrangedWidgets;
2211 Если ( SlateWindow.IsValid() )
2214   Объявляет — const int32 UserIndex = INDEX_NONE;
2215   Записывает в ArrangedWidgets значение SlateWindow->GetHittestGrid().GetBubblePath( LocalHitLocation, CursorRadius, bIgnoreEnabledStatus, UserIndex)
2217   Перебор — for( FWidgetAndPointer& ArrangedWidget : ArrangedWidgets )
2219     Вызывает ArrangedWidget.SetPointerPosition(VirtualMouseCoordinate)
2223 Возвращает ArrangedWidgets
```

<a id="sym-1586425"></a>

## UWidgetComponent::GetSlateWindow

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2226 · function

```
TSharedPtr<SWindow> UWidgetComponent::GetSlateWindow() const
```

AST · строки 2226–2229

```
2228 Возвращает SlateWindow
```

<a id="sym-1586426"></a>

## UWidgetComponent::GetDrawSize

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2231 · function

```
FVector2D UWidgetComponent::GetDrawSize() const
```

AST · строки 2231–2234

```
2233 Возвращает DrawSize
```

<a id="sym-1586427"></a>

## UWidgetComponent::GetCurrentDrawSize

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2236 · function

```
FVector2D UWidgetComponent::GetCurrentDrawSize() const
```

AST · строки 2236–2239

```
2238 Возвращает CurrentDrawSize
```

<a id="sym-1586428"></a>

## UWidgetComponent::SetDrawSize

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2241 · function

```
void UWidgetComponent::SetDrawSize(FVector2D Size)
```

AST · строки 2241–2250

```
2243 Объявляет — FIntPoint NewDrawSize((int32)Size.X, (int32)Size.Y);
2245 Если ( NewDrawSize != DrawSize )
2247   Записывает в DrawSize значение NewDrawSize
2248   Вызывает MarkRenderStateDirty()
```

<a id="sym-1586429"></a>

## UWidgetComponent::RequestRedraw

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2252 · function

```
void UWidgetComponent::RequestRedraw()
```

Выполняет присваивание bRedrawRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2252–2255

```
2254 Записывает в bRedrawRequested значение true
```

<a id="sym-1586430"></a>

## UWidgetComponent::RequestRenderUpdate

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2257 · function

```
void UWidgetComponent::RequestRenderUpdate()
```

AST · строки 2257–2264

```
2259 Записывает в bRedrawRequested значение true
2260 Если (TickMode == ETickMode::Disabled)
2262   Вызывает SetComponentTickEnabled(true)
```

<a id="sym-1586431"></a>

## UWidgetComponent::SetBlendMode

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2266 · function

```
void UWidgetComponent::SetBlendMode(const EWidgetBlendMode NewBlendMode)
```

AST · строки 2266–2276

```
2268 Если ( NewBlendMode != this->BlendMode )
2270   Записывает в this->BlendMode значение NewBlendMode
2271   Если ( IsRegistered() )
2273     Вызывает MarkRenderStateDirty()
```

<a id="sym-1586432"></a>

## UWidgetComponent::SetTwoSided

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2278 · function

```
void UWidgetComponent::SetTwoSided(const bool bWantTwoSided)
```

AST · строки 2278–2288

```
2280 Если ( bWantTwoSided != this->bIsTwoSided )
2282   Записывает в this->bIsTwoSided значение bWantTwoSided
2283   Если ( IsRegistered() )
2285     Вызывает MarkRenderStateDirty()
```

<a id="sym-1586433"></a>

## UWidgetComponent::SetBackgroundColor

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2290 · function

```
void UWidgetComponent::SetBackgroundColor(const FLinearColor NewBackgroundColor)
```

AST · строки 2290–2297

```
2292 Если ( NewBackgroundColor != this->BackgroundColor)
2294   Записывает в this->BackgroundColor значение NewBackgroundColor
2295   Вызывает MarkRenderStateDirty()
```

<a id="sym-1586434"></a>

## UWidgetComponent::SetTintColorAndOpacity

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2299 · function

```
void UWidgetComponent::SetTintColorAndOpacity(const FLinearColor NewTintColorAndOpacity)
```

AST · строки 2299–2306

```
2301 Если ( NewTintColorAndOpacity != this->TintColorAndOpacity )
2303   Записывает в this->TintColorAndOpacity значение NewTintColorAndOpacity
2304   Вызывает UpdateMaterialInstanceParameters()
```

<a id="sym-1586435"></a>

## UWidgetComponent::SetOpacityFromTexture

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2308 · function

```
void UWidgetComponent::SetOpacityFromTexture(const float NewOpacityFromTexture)
```

AST · строки 2308–2315

```
2310 Если ( NewOpacityFromTexture != this->OpacityFromTexture )
2312   Записывает в this->OpacityFromTexture значение NewOpacityFromTexture
2313   Вызывает UpdateMaterialInstanceParameters()
```

<a id="sym-1586436"></a>

## UWidgetComponent::GetVirtualWindow

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2317 · function

```
TSharedPtr<SWindow> UWidgetComponent::GetVirtualWindow() const
```

AST · строки 2317–2320

```
2319 Возвращает StaticCastSharedPtr<SWindow>(SlateWindow)
```

<a id="sym-1586437"></a>

## UWidgetComponent::GetMaterial

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2322 · function

```
UMaterialInterface * UWidgetComponent::GetMaterial(int32 MaterialIndex) const
```

AST · строки 2322–2342

```
2324 Если ( OverrideMaterials.IsValidIndex(MaterialIndex) && ( OverrideMaterials[MaterialIndex] != nullptr ) )
2326   Возвращает OverrideMaterials[MaterialIndex]
2328 Иначе
2330   Выбор ветви — switch ( BlendMode )
2332     Ветка EWidgetBlendMode::Opaque
2333       Возвращает bIsTwoSided ? OpaqueMaterial : OpaqueMaterial_OneSided
2334     Ветка EWidgetBlendMode::Masked
2335       Возвращает bIsTwoSided ? MaskedMaterial : MaskedMaterial_OneSided
2336     Ветка EWidgetBlendMode::Transparent
2337       Возвращает bIsTwoSided ? TranslucentMaterial : TranslucentMaterial_OneSided
2341 Возвращает nullptr
```

<a id="sym-1586438"></a>

## UWidgetComponent::GetNumMaterials

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2344 · function

```
int32 UWidgetComponent::GetNumMaterials() const
```

AST · строки 2344–2347

```
2346 Возвращает FMath::Max<int32>(OverrideMaterials.Num(), 1)
```

<a id="sym-1586439"></a>

## UWidgetComponent::UpdateMaterialInstanceParameters

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2349 · function

```
void UWidgetComponent::UpdateMaterialInstanceParameters()
```

AST · строки 2349–2357

```
2351 Если ( MaterialInstance )
2353   Вызывает MaterialInstance->SetTextureParameterValue("SlateUI", RenderTarget)
2354   Вызывает MaterialInstance->SetVectorParameterValue("TintColorAndOpacity", TintColorAndOpacity)
2355   Вызывает MaterialInstance->SetScalarParameterValue("OpacityFromTexture", OpacityFromTexture)
```

<a id="sym-1586440"></a>

## UWidgetComponent::SetWidgetClass

Source/Runtime/UMG/Private/Components/WidgetComponent.cpp, строка 2359 · function

```
void UWidgetComponent::SetWidgetClass(TSubclassOf<UUserWidget> InWidgetClass)
```

AST · строки 2359–2381

```
2361 Если (WidgetClass != InWidgetClass)
2363   Записывает в WidgetClass значение InWidgetClass
2365   Если (FSlateApplication::IsInitialized())
2367     Если (HasBegunPlay() && !GetWorld()->bIsTearingDown)
2369       Если (WidgetClass)
2371         Объявляет — UUserWidget* NewWidget = CreateWidget(GetWorld(), WidgetClass);
2372         Вызывает SetWidget(NewWidget)
2374       Иначе
2376         Вызывает SetWidget(nullptr)
```

<a id="sym-1586441"></a>

## UWidgetInteractionComponent::UWidgetInteractionComponent

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 23 · function

```
UWidgetInteractionComponent::UWidgetInteractionComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–53

```
24 Инициализирует — : Super(ObjectInitializer) , VirtualUserIndex(0) , PointerIndex(0) , InteractionDistance(500) , InteractionSource(EWidgetInteractionSource::World) , bEnableHitTesting(true) , bShowDebug(false) , DebugSphereLineThickness(2.f) , DebugLineThickness(1.f) , DebugColor(FLinearColor::Red)
35 Записывает в PrimaryComponentTick.bCanEverTick значение true
36 Записывает в PrimaryComponentTick.bTickEvenWhenPaused значение true
37 Записывает в TraceChannel значение ECC_Visibility
38 Записывает в bAutoActivate значение true
40 Ветка препроцессора — #if WITH_EDITORONLY_DATA
41   Записывает в ArrowComponent значение ObjectInitializer.CreateEditorOnlyDefaultSubobject<UArrowComponent>(this, TEXT("ArrowComponent0"))
43   Если ( ArrowComponent && !IsTemplate() )
45     Записывает в ArrowComponent->ArrowColor значение DebugColor.ToFColor(true)
46     Вызывает ArrowComponent->AttachToComponent(this, FAttachmentTransformRules(EAttachmentRule::KeepRelative, false))
50 Ветка препроцессора — #if WITH_EDITOR
51   Вызывает FWorldDelegates::OnPIEEnded.AddUObject(this, &UWidgetInteractionComponent::OnPIEEnded)
```

<a id="sym-1586442"></a>

## UWidgetInteractionComponent::OnComponentCreated

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 55 · function

```
void UWidgetInteractionComponent::OnComponentCreated()
```

AST · строки 55–66

```
57 Вызывает Super::OnComponentCreated()
59 Ветка препроцессора — #if WITH_EDITORONLY_DATA
60   Если ( ArrowComponent )
62     Записывает в ArrowComponent->ArrowColor значение DebugColor.ToFColor(true)
63     Вызывает ArrowComponent->SetVisibility(bEnableHitTesting)
```

<a id="sym-1586443"></a>

## UWidgetInteractionComponent::Activate

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 68 · function

```
void UWidgetInteractionComponent::Activate(bool bReset)
```

AST · строки 68–80

```
70 Вызывает Super::Activate(bReset)
73 Если ( FSlateApplication::IsInitialized() && !GetWorld()->IsPreviewWorld())
75   Если ( !VirtualUser.IsValid() )
77     Записывает в VirtualUser значение FSlateApplication::Get().FindOrCreateVirtualUser(VirtualUserIndex)
```

<a id="sym-1586444"></a>

## UWidgetInteractionComponent::Deactivate

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 82 · function

```
void UWidgetInteractionComponent::Deactivate()
```

AST · строки 82–94

```
84 Вызывает Super::Deactivate()
86 Если ( FSlateApplication::IsInitialized() )
88   Если ( VirtualUser.IsValid() )
90     Вызывает FSlateApplication::Get().UnregisterUser(VirtualUser->GetUserIndex())
91     Вызывает VirtualUser.Reset()
```

<a id="sym-1586445"></a>

## UWidgetInteractionComponent::TickComponent

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 96 · function

```
void UWidgetInteractionComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 96–101

```
98 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
100 Вызывает SimulatePointerMovement()
```

<a id="sym-1586446"></a>

## UWidgetInteractionComponent::CanSendInput

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 103 · function

```
bool UWidgetInteractionComponent::CanSendInput()
```

AST · строки 103–106

```
105 Возвращает FSlateApplication::IsInitialized() && VirtualUser.IsValid()
```

<a id="sym-1586447"></a>

## UWidgetInteractionComponent::SetCustomHitResult

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 108 · function

```
void UWidgetInteractionComponent::SetCustomHitResult(const FHitResult & HitResult)
```

Выполняет присваивание CustomHitResult из HitResult. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в CustomHitResult значение HitResult
```

<a id="sym-1586448"></a>

## UWidgetInteractionComponent::SetFocus

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 113 · function

```
void UWidgetInteractionComponent::SetFocus(UWidget * FocusWidget)
```

AST · строки 113–119

```
115 Если (VirtualUser.IsValid())
117   Вызывает FSlateApplication::Get().SetUserFocus(VirtualUser->GetUserIndex(), FocusWidget->GetCachedWidget(), EFocusCause::SetDirectly)
```

<a id="sym-1586449"></a>

## UWidgetInteractionComponent::OnPIEEnded

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 122 · function

```
void UWidgetInteractionComponent::OnPIEEnded(UGameInstance *)
```

AST · строки 122–134

```
124 Если (LastWidgetPath.IsValid() && VirtualUser.IsValid())
126   Объявляет — TSharedPtr<SWidget> LastVirtualUserWidget = LastWidgetPath.GetLastWidget().Pin();
127   Объявляет — int32 UserIndex = VirtualUser->GetUserIndex();
129   Если (LastVirtualUserWidget != nullptr && LastVirtualUserWidget->HasUserFocus(UserIndex))
131     Вызывает FSlateApplication::Get().ClearUserFocus(UserIndex, EFocusCause::SetDirectly)
```

<a id="sym-1586450"></a>

## UWidgetInteractionComponent::FindHoveredWidgetPath

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 137 · function

```
FWidgetPath UWidgetInteractionComponent::FindHoveredWidgetPath(const FWidgetTraceResult & TraceResult) const
```

AST · строки 137–147

```
139 Если (TraceResult.HitWidgetComponent)
141   Возвращает FWidgetPath(TraceResult.HitWidgetComponent->GetHitWidgetPath(TraceResult.LocalHitLocation, /*bIgnoreEnabledStatus*/ false))
143 Иначе
145   Возвращает FWidgetPath()
```

<a id="sym-1586451"></a>

## UWidgetInteractionComponent::PerformTrace

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 149 · function

```
UWidgetInteractionComponent::FWidgetTraceResult UWidgetInteractionComponent::PerformTrace() const
```

AST · строки 149–286

```
151 Объявляет — FWidgetTraceResult TraceResult;
153 Объявляет — TArray<FHitResult> MultiHits;
155 Объявляет — FVector WorldDirection = FVector::ZeroVector;
157 Выбор ветви — switch( InteractionSource )
159   Ветка EWidgetInteractionSource::World
161     Объявляет — const FVector WorldLocation = GetComponentLocation();
162     Объявляет — const FTransform WorldTransform = GetComponentTransform();
163     Записывает в WorldDirection значение WorldTransform.GetUnitAxis(EAxis::X)
165     Объявляет — TArray<UPrimitiveComponent*> PrimitiveChildren;
166     Вызывает GetRelatedComponentsToIgnoreInAutomaticHitTesting(PrimitiveChildren)
168     Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(WidgetInteractionComponentTrace));
169     Вызывает Params.AddIgnoredComponents(PrimitiveChildren)
171     Записывает в TraceResult.LineStartLocation значение WorldLocation
172     Записывает в TraceResult.LineEndLocation значение WorldLocation + (WorldDirection * InteractionDistance)
174     Вызывает GetWorld()->LineTraceMultiByChannel(MultiHits, TraceResult.LineStartLocation, TraceResult.LineEndLocation, TraceChannel, Params)
175     Выходит из ближайшего цикла или switch — break;
177   Ветка EWidgetInteractionSource::Mouse
178   Ветка EWidgetInteractionSource::CenterScreen
180     Объявляет — TArray<UPrimitiveComponent*> PrimitiveChildren;
181     Вызывает GetRelatedComponentsToIgnoreInAutomaticHitTesting(PrimitiveChildren)
183     Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(WidgetInteractionComponentTrace));
184     Вызывает Params.AddIgnoredComponents(PrimitiveChildren)
186     Объявляет — const UWorld* World = GetWorld();
187     Объявляет — APlayerController* PlayerController = World ? World->GetFirstPlayerController():nullptr;
188     Если (!PlayerController)
190       Вызывает UE_LOGF(LogUMG, Warning, "Widget Interaction Component cannot perform trace without a valid PlayerController.")
191       Возвращает FWidgetTraceResult()
193     Объявляет — ULocalPlayer* LocalPlayer = PlayerController->GetLocalPlayer();
195     Если ( LocalPlayer && LocalPlayer->ViewportClient )
197       Если ( InteractionSource == EWidgetInteractionSource::Mouse )
199         Объявляет — FVector2D MousePosition;
200         Если ( LocalPlayer->ViewportClient->GetMousePosition(MousePosition) )
202           Объявляет — FVector WorldOrigin;
203           Если ( UGameplayStatics::DeprojectScreenToWorld(PlayerController, MousePosition, WorldOrigin, WorldDirection) == true )
205             Записывает в TraceResult.LineStartLocation значение WorldOrigin
206             Записывает в TraceResult.LineEndLocation значение WorldOrigin + WorldDirection * InteractionDistance
208             Вызывает GetWorld()->LineTraceMultiByChannel(MultiHits, TraceResult.LineStartLocation, TraceResult.LineEndLocation, TraceChannel, Params)
212       Иначе
212         Если ( InteractionSource == EWidgetInteractionSource::CenterScreen )
214           Объявляет — FVector2D ViewportSize;
215           Вызывает LocalPlayer->ViewportClient->GetViewportSize(ViewportSize)
217           Объявляет — FVector WorldOrigin;
218           Если ( UGameplayStatics::DeprojectScreenToWorld(PlayerController, ViewportSize * 0.5f, WorldOrigin, WorldDirection) == true )
220             Записывает в TraceResult.LineStartLocation значение WorldOrigin
221             Записывает в TraceResult.LineEndLocation значение WorldOrigin + WorldDirection * InteractionDistance
223             Вызывает GetWorld()->LineTraceMultiByChannel(MultiHits, WorldOrigin, WorldOrigin + WorldDirection * InteractionDistance, TraceChannel, Params)
227     Выходит из ближайшего цикла или switch — break;
229   Ветка EWidgetInteractionSource::Custom
231     Записывает в WorldDirection значение (CustomHitResult.TraceEnd - CustomHitResult.TraceStart).GetSafeNormal()
232     Записывает в TraceResult.HitResult значение CustomHitResult
233     Записывает в TraceResult.bWasHit значение CustomHitResult.bBlockingHit
234     Записывает в TraceResult.LineStartLocation значение CustomHitResult.TraceStart
235     Записывает в TraceResult.LineEndLocation значение CustomHitResult.TraceEnd
236     Выходит из ближайшего цикла или switch — break;
241 Если ( InteractionSource != EWidgetInteractionSource::Custom )
243   Перебор — for ( const FHitResult& HitResult : MultiHits )
245     Если ( UWidgetComponent* HitWidgetComponent = Cast<UWidgetComponent>(HitResult.GetComponent()) )
247       Если ( HitWidgetComponent->IsVisible() )
249         Записывает в TraceResult.bWasHit значение true
250         Записывает в TraceResult.HitResult значение HitResult
251         Выходит из ближайшего цикла или switch — break;
254     Иначе
254       Если (HitResult.bBlockingHit)
257         Выходит из ближайшего цикла или switch — break;
263 Если (TraceResult.bWasHit)
265   Записывает в TraceResult.HitWidgetComponent значение Cast<UWidgetComponent>(TraceResult.HitResult.GetComponent())
266   Если (TraceResult.HitWidgetComponent)
270     Если (TraceResult.HitWidgetComponent->GetGeometryMode() == EWidgetGeometryMode::Cylinder)
272       Объявляет — TTuple<FVector, FVector2D> CylinderHitLocation = TraceResult.HitWidgetComponent->GetCylinderHitLocation(TraceResult.HitResult.ImpactPoint, WorldDirection);
273       Записывает в TraceResult.HitResult.ImpactPoint значение CylinderHitLocation.Get<0>()
274       Записывает в TraceResult.LocalHitLocation значение CylinderHitLocation.Get<1>()
276     Иначе
278       Вызывает ensure(TraceResult.HitWidgetComponent->GetGeometryMode() == EWidgetGeometryMode::Plane)
279       Вызывает TraceResult.HitWidgetComponent->GetLocalHitLocation(TraceResult.HitResult.ImpactPoint, TraceResult.LocalHitLocation)
281     Записывает в TraceResult.HitWidgetPath значение FindHoveredWidgetPath(TraceResult)
285 Возвращает TraceResult
```

<a id="sym-1586452"></a>

## UWidgetInteractionComponent::GetRelatedComponentsToIgnoreInAutomaticHitTesting

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 288 · function

```
void UWidgetInteractionComponent::GetRelatedComponentsToIgnoreInAutomaticHitTesting(TArray<UPrimitiveComponent * > & IgnorePrimitives) const
```

AST · строки 288–314

```
290 Объявляет — TArray<USceneComponent*> SceneChildren;
291 Если ( AActor* Owner = GetOwner() )
293   Если ( USceneComponent* Root = Owner->GetRootComponent() )
295     Записывает в Root значение Root->GetAttachmentRoot()
296     Вызывает Root->GetChildrenComponents(true, SceneChildren)
297     Вызывает SceneChildren.Add(Root)
301 Перебор — for ( USceneComponent* SceneComponent : SceneChildren )
303   Если ( UPrimitiveComponent* PrimtiveComponet = Cast<UPrimitiveComponent>(SceneComponent) )
306     Если ( SceneComponent->IsA<UWidgetComponent>() )
308       Переходит к следующей итерации — continue;
311     Вызывает IgnorePrimitives.Add(PrimtiveComponet)
```

<a id="sym-1586453"></a>

## UWidgetInteractionComponent::CanInteractWithComponent

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 316 · function

```
bool UWidgetInteractionComponent::CanInteractWithComponent(UWidgetComponent * Component) const
```

AST · строки 316–326

```
318 Объявляет — bool bCanInteract = false;
320 Если (Component)
322   Записывает в bCanInteract значение !GetWorld()->IsPaused() || Component->PrimaryComponentTick.bTickEvenWhenPaused
325 Возвращает bCanInteract
```

<a id="sym-1586454"></a>

## UWidgetInteractionComponent::DetermineWidgetUnderPointer

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 328 · function

```
FWidgetPath UWidgetInteractionComponent::DetermineWidgetUnderPointer()
```

AST · строки 328–422

```
330 Объявляет — FWidgetPath WidgetPathUnderPointer;
332 Записывает в bIsHoveredWidgetInteractable значение false
333 Записывает в bIsHoveredWidgetFocusable значение false
334 Записывает в bIsHoveredWidgetHitTestVisible значение false
336 Объявляет — UWidgetComponent* OldHoveredWidgetComponent = GetHoveredWidgetComponent();
337 Вызывает WeakHoveredWidgetComponent.Reset()
339 Объявляет — FWidgetTraceResult TraceResult = PerformTrace();
340 Записывает в LastHitResult значение TraceResult.HitResult
341 Записывает в WeakHoveredWidgetComponent значение TraceResult.HitWidgetComponent
342 Записывает в LastLocalHitLocation значение LocalHitLocation
343 Записывает в LocalHitLocation значение TraceResult.bWasHit ? TraceResult.LocalHitLocation : LastLocalHitLocation
346 Записывает в WidgetPathUnderPointer значение TraceResult.HitWidgetPath
348 Объявляет — UWidgetComponent* NewHoveredWidgetComponent = GetHoveredWidgetComponent();
350 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
351   Если ( bShowDebug )
353     Если ( NewHoveredWidgetComponent )
355       Вызывает UKismetSystemLibrary::DrawDebugSphere(this, LastHitResult.ImpactPoint, 2.5f, 12, DebugColor, 0, DebugSphereLineThickness)
358     Если ( InteractionSource == EWidgetInteractionSource::World || InteractionSource == EWidgetInteractionSource::Custom )
360       Если ( NewHoveredWidgetComponent )
362         Вызывает UKismetSystemLibrary::DrawDebugLine(this, LastHitResult.TraceStart, LastHitResult.ImpactPoint, DebugColor, 0, DebugLineThickness)
364       Иначе
366         Вызывает UKismetSystemLibrary::DrawDebugLine(this, TraceResult.LineStartLocation, TraceResult.LineEndLocation, DebugColor, 0, DebugLineThickness)
372 Если ( NewHoveredWidgetComponent )
374   Вызывает NewHoveredWidgetComponent->RequestRedraw()
377 Если ( WidgetPathUnderPointer.IsValid() )
379   Объявляет — const FArrangedChildren::FArrangedWidgetArray& AllArrangedWidgets = WidgetPathUnderPointer.Widgets.GetInternalArray();
380   Перебор — for ( const FArrangedWidget& ArrangedWidget : AllArrangedWidgets )
382     Объявляет — const TSharedRef<SWidget>& Widget = ArrangedWidget.Widget;
383     Если ( Widget->IsEnabled() )
385       Если ( Widget->IsInteractable() )
387         Записывает в bIsHoveredWidgetInteractable значение true
390       Если ( Widget->SupportsKeyboardFocus() )
392         Записывает в bIsHoveredWidgetFocusable значение true
396     Если ( Widget->GetVisibility().IsHitTestVisible() )
398       Записывает в bIsHoveredWidgetHitTestVisible значение true
403 Если ( NewHoveredWidgetComponent != OldHoveredWidgetComponent )
405   Если ( OldHoveredWidgetComponent )
407     Вызывает OldHoveredWidgetComponent->RequestRedraw()
410   Если ( NewHoveredWidgetComponent )
412     Если (VirtualUser.IsValid())
414       Вызывает NewHoveredWidgetComponent->OnWorldUserEntered(VirtualUser->GetUserIndex())
418   Вызывает OnHoveredWidgetChanged.Broadcast( NewHoveredWidgetComponent, OldHoveredWidgetComponent )
421 Возвращает WidgetPathUnderPointer
```

<a id="sym-1586455"></a>

## UWidgetInteractionComponent::SimulatePointerMovement

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 424 · function

```
void UWidgetInteractionComponent::SimulatePointerMovement()
```

AST · строки 424–463

```
426 Если ( !bEnableHitTesting )
428   Завершает вызов без значения
431 Если ( !CanSendInput() )
433   Завершает вызов без значения
436 Объявляет — FWidgetPath WidgetPathUnderFinger = DetermineWidgetUnderPointer();
438 Вызывает ensure(PointerIndex >= 0)
439 Объявляет — FPointerEvent PointerEvent( VirtualUser->GetUserIndex(), (uint32)PointerIndex, LocalHitLocation, LastLocalHitLocation, PressedKeys, FKey(), 0.0f, ModifierKeys);
449 Если (WidgetPathUnderFinger.IsValid())
451   Вызывает check(WeakHoveredWidgetComponent.IsValid())
452   Записывает в LastWidgetPath значение WidgetPathUnderFinger
454   Вызывает FSlateApplication::Get().RoutePointerMoveEvent(WidgetPathUnderFinger, PointerEvent, false)
456 Иначе
458   Объявляет — FWidgetPath EmptyWidgetPath;
459   Вызывает FSlateApplication::Get().RoutePointerMoveEvent(EmptyWidgetPath, PointerEvent, false)
461   Записывает в LastWidgetPath значение FWeakWidgetPath()
```

<a id="sym-1586456"></a>

## UWidgetInteractionComponent::PressPointerKey

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 465 · function

```
void UWidgetInteractionComponent::PressPointerKey(FKey Key)
```

AST · строки 465–540

```
467 Если ( !CanSendInput() )
469   Завершает вызов без значения
472 Если (PressedKeys.Contains(Key))
474   Завершает вызов без значения
477 Вызывает PressedKeys.Add(Key)
479 Если ( !LastWidgetPath.IsValid() )
482   Записывает в LastWidgetPath значение DetermineWidgetUnderPointer()
485 Объявляет — FWidgetPath WidgetPathUnderFinger = LastWidgetPath.ToWidgetPath();
487 Вызывает ensure(PointerIndex >= 0)
489 Объявляет — FPointerEvent PointerEvent;
492 Объявляет — FInputDeviceId InputDeviceId = INPUTDEVICEID_NONE;
493 Если (TSharedPtr<FSlateUser> SlateUser = FSlateApplication::Get().GetUser(VirtualUser->GetUserIndex()))
495   Объявляет — FPlatformUserId PlatUser = SlateUser->GetPlatformUserId();
496   Записывает в InputDeviceId значение IPlatformInputDeviceMapper::Get().GetPrimaryInputDeviceForUser(PlatUser)
501 Если (!InputDeviceId.IsValid())
503   Записывает в InputDeviceId значение IPlatformInputDeviceMapper::Get().GetDefaultInputDevice()
506 Если (Key.IsTouch())
508   Записывает в PointerEvent значение FPointerEvent( InputDeviceId, (uint32)PointerIndex, LocalHitLocation, LastLocalHitLocation, 1.0f, false, false, false, FModifierKeysState(), TOptional(VirtualUser->GetUserIndex()))
520 Иначе
522   Записывает в PointerEvent значение FPointerEvent( InputDeviceId, (uint32)PointerIndex, LocalHitLocation, LastLocalHitLocation, PressedKeys, Key, 0.0f, ModifierKeys, VirtualUser->GetUserIndex())
535 Объявляет — FReply Reply = FSlateApplication::Get().RoutePointerDownEvent(WidgetPathUnderFinger, PointerEvent);
```

<a id="sym-1586457"></a>

## UWidgetInteractionComponent::ReleasePointerKey

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 542 · function

```
void UWidgetInteractionComponent::ReleasePointerKey(FKey Key)
```

AST · строки 542–607

```
544 Если ( !CanSendInput() )
546   Завершает вызов без значения
549 Если (!PressedKeys.Contains(Key))
551   Завершает вызов без значения
554 Вызывает PressedKeys.Remove(Key)
556 Объявляет — FWidgetPath WidgetPathUnderFinger = LastWidgetPath.ToWidgetPath();
558 Записывает в LastWidgetPath значение FWeakWidgetPath()
560 Вызывает ensure(PointerIndex >= 0)
561 Объявляет — FPointerEvent PointerEvent;
564 Объявляет — FInputDeviceId InputDeviceId = INPUTDEVICEID_NONE;
565 Если (TSharedPtr<FSlateUser> SlateUser = FSlateApplication::Get().GetUser(VirtualUser->GetUserIndex()))
567   Объявляет — FPlatformUserId PlatUser = SlateUser->GetPlatformUserId();
568   Записывает в InputDeviceId значение IPlatformInputDeviceMapper::Get().GetPrimaryInputDeviceForUser(PlatUser)
573 Если (!InputDeviceId.IsValid())
575   Записывает в InputDeviceId значение IPlatformInputDeviceMapper::Get().GetDefaultInputDevice()
578 Если (Key.IsTouch())
580   Записывает в PointerEvent значение FPointerEvent( InputDeviceId, (uint32)PointerIndex, LocalHitLocation, LastLocalHitLocation, 0.0f, false, false, false, FModifierKeysState(), TOptional(VirtualUser->GetUserIndex()))
592 Иначе
594   Записывает в PointerEvent значение FPointerEvent( InputDeviceId, (uint32)PointerIndex, LocalHitLocation, LastLocalHitLocation, PressedKeys, Key, 0.0f, ModifierKeys, VirtualUser->GetUserIndex())
606 Объявляет — FReply Reply = FSlateApplication::Get().RoutePointerUpEvent(WidgetPathUnderFinger, PointerEvent);
```

<a id="sym-1586458"></a>

## UWidgetInteractionComponent::PressKey

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 609 · function

```
bool UWidgetInteractionComponent::PressKey(FKey Key,bool bRepeat)
```

AST · строки 609–634

```
611 Если ( !CanSendInput() )
613   Возвращает false
616 Объявляет — bool bHasKeyCode, bHasCharCode;
617 Объявляет — uint32 KeyCode, CharCode;
618 Вызывает GetKeyAndCharCodes(Key, bHasKeyCode, KeyCode, bHasCharCode, CharCode)
620 Объявляет — FKeyEvent KeyEvent(Key, ModifierKeys, VirtualUser->GetUserIndex(), bRepeat, CharCode, KeyCode);
621 Объявляет — bool bDownResult = FSlateApplication::Get().ProcessKeyDownEvent(KeyEvent);
623 Объявляет — bool bKeyCharResult = false;
624 Если (bHasCharCode)
626   Если (CharCode <= 0xD7FF || (CharCode >= 0xE000 && CharCode <= 0xFFFF))
628     Объявляет — FCharacterEvent CharacterEvent(static_cast<const TCHAR>(CharCode), ModifierKeys, VirtualUser->GetUserIndex(), bRepeat);
629     Записывает в bKeyCharResult значение FSlateApplication::Get().ProcessKeyCharEvent(CharacterEvent)
633 Возвращает bDownResult || bKeyCharResult
```

<a id="sym-1586459"></a>

## UWidgetInteractionComponent::ReleaseKey

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 636 · function

```
bool UWidgetInteractionComponent::ReleaseKey(FKey Key)
```

AST · строки 636–649

```
638 Если ( !CanSendInput() )
640   Возвращает false
643 Объявляет — bool bHasKeyCode, bHasCharCode;
644 Объявляет — uint32 KeyCode, CharCode;
645 Вызывает GetKeyAndCharCodes(Key, bHasKeyCode, KeyCode, bHasCharCode, CharCode)
647 Объявляет — FKeyEvent KeyEvent(Key, ModifierKeys, VirtualUser->GetUserIndex(), false, CharCode, KeyCode);
648 Возвращает FSlateApplication::Get().ProcessKeyUpEvent(KeyEvent)
```

<a id="sym-1586460"></a>

## UWidgetInteractionComponent::GetKeyAndCharCodes

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 651 · function

```
void UWidgetInteractionComponent::GetKeyAndCharCodes(const FKey & Key,bool & bHasKeyCode,uint32 & KeyCode,bool & bHasCharCode,uint32 & CharCode)
```

AST · строки 651–683

```
653 Объявляет — const uint32* KeyCodePtr;
654 Объявляет — const uint32* CharCodePtr;
655 Вызывает FInputKeyManager::Get().GetCodesFromKey(Key, KeyCodePtr, CharCodePtr)
657 Записывает в bHasKeyCode значение KeyCodePtr ? true : false
658 Записывает в bHasCharCode значение CharCodePtr ? true : false
660 Записывает в KeyCode значение KeyCodePtr ? *KeyCodePtr : 0
661 Записывает в CharCode значение CharCodePtr ? *CharCodePtr : 0
665 Если (CharCodePtr == nullptr)
667   Если (Key == EKeys::Tab)
669     Записывает в CharCode значение '\t'
670     Записывает в bHasCharCode значение true
672   Иначе
672     Если (Key == EKeys::BackSpace)
674       Записывает в CharCode значение '\b'
675       Записывает в bHasCharCode значение true
677     Иначе
677       Если (Key == EKeys::Enter)
679         Записывает в CharCode значение '\n'
680         Записывает в bHasCharCode значение true
```

<a id="sym-1586461"></a>

## UWidgetInteractionComponent::PressAndReleaseKey

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 685 · function

```
bool UWidgetInteractionComponent::PressAndReleaseKey(FKey Key)
```

AST · строки 685–691

```
687 Объявляет — const bool PressResult = PressKey(Key, false);
688 Объявляет — const bool ReleaseResult = ReleaseKey(Key);
690 Возвращает PressResult || ReleaseResult
```

<a id="sym-1586462"></a>

## UWidgetInteractionComponent::SendKeyChar

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 693 · function

```
bool UWidgetInteractionComponent::SendKeyChar(FString Characters,bool bRepeat)
```

AST · строки 693–711

```
695 Если ( !CanSendInput() )
697   Возвращает false
700 Объявляет — bool bProcessResult = false;
702 Цикл — for ( int32 CharIndex = 0; CharIndex < Characters.Len(); CharIndex++ )
704   Объявляет — TCHAR CharKey = Characters[CharIndex];
706   Объявляет — FCharacterEvent CharacterEvent(CharKey, ModifierKeys, VirtualUser->GetUserIndex(), bRepeat);
707   Обновляет bProcessResult операцией |= с FSlateApplication::Get().ProcessKeyCharEvent(CharacterEvent)
710 Возвращает bProcessResult
```

<a id="sym-1586463"></a>

## UWidgetInteractionComponent::ScrollWheel

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 713 · function

```
void UWidgetInteractionComponent::ScrollWheel(float ScrollDelta)
```

AST · строки 713–734

```
715 Если ( !CanSendInput() )
717   Завершает вызов без значения
720 Объявляет — FWidgetPath WidgetPathUnderFinger = LastWidgetPath.ToWidgetPath();
722 Вызывает ensure(PointerIndex >= 0)
723 Объявляет — FPointerEvent MouseWheelEvent( VirtualUser->GetUserIndex(), (uint32)PointerIndex, LocalHitLocation, LastLocalHitLocation, PressedKeys, EKeys::MouseWheelAxis, ScrollDelta, ModifierKeys);
733 Вызывает FSlateApplication::Get().RouteMouseWheelOrGestureEvent(WidgetPathUnderFinger, MouseWheelEvent, nullptr)
```

<a id="sym-1586464"></a>

## UWidgetInteractionComponent::GetHoveredWidgetComponent

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 736 · function

```
UWidgetComponent * UWidgetInteractionComponent::GetHoveredWidgetComponent() const
```

Возвращает результат WeakHoveredWidgetComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 736–739

```
738 Возвращает WeakHoveredWidgetComponent.Get()
```

<a id="sym-1586465"></a>

## UWidgetInteractionComponent::IsOverInteractableWidget

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 741 · function

```
bool UWidgetInteractionComponent::IsOverInteractableWidget() const
```

AST · строки 741–744

```
743 Возвращает bIsHoveredWidgetInteractable
```

<a id="sym-1586466"></a>

## UWidgetInteractionComponent::IsOverFocusableWidget

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 746 · function

```
bool UWidgetInteractionComponent::IsOverFocusableWidget() const
```

AST · строки 746–749

```
748 Возвращает bIsHoveredWidgetFocusable
```

<a id="sym-1586467"></a>

## UWidgetInteractionComponent::IsOverHitTestVisibleWidget

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 751 · function

```
bool UWidgetInteractionComponent::IsOverHitTestVisibleWidget() const
```

AST · строки 751–754

```
753 Возвращает bIsHoveredWidgetHitTestVisible
```

<a id="sym-1586468"></a>

## UWidgetInteractionComponent::GetHoveredWidgetPath

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 756 · function

```
const FWeakWidgetPath & UWidgetInteractionComponent::GetHoveredWidgetPath() const
```

Границы Ctags · строки 756–759

```
758 Возвращает LastWidgetPath
```

<a id="sym-1586469"></a>

## UWidgetInteractionComponent::GetLastHitResult

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 761 · function

```
const FHitResult & UWidgetInteractionComponent::GetLastHitResult() const
```

Границы Ctags · строки 761–764

```
763 Возвращает LastHitResult
```

<a id="sym-1586470"></a>

## UWidgetInteractionComponent::Get2DHitLocation

Source/Runtime/UMG/Private/Components/WidgetInteractionComponent.cpp, строка 766 · function

```
FVector2D UWidgetInteractionComponent::Get2DHitLocation() const
```

AST · строки 766–769

```
768 Возвращает LocalHitLocation
```

<a id="sym-1586471"></a>

## UWidgetSwitcher::UWidgetSwitcher

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 14 · function

```
UWidgetSwitcher::UWidgetSwitcher(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–19

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bIsVariable значение true
18 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-1586472"></a>

## UWidgetSwitcher::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 21 · function

```
void UWidgetSwitcher::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 21–26

```
23 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
25 Вызывает MyWidgetSwitcher.Reset()
```

<a id="sym-1586473"></a>

## UWidgetSwitcher::GetNumWidgets

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 28 · function

```
int32 UWidgetSwitcher::GetNumWidgets() const
```

AST · строки 28–36

```
30 Если ( MyWidgetSwitcher.IsValid() )
32   Возвращает MyWidgetSwitcher->GetNumWidgets()
35 Возвращает Slots.Num()
```

<a id="sym-1586474"></a>

## UWidgetSwitcher::GetActiveWidgetIndex

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 38 · function

```
int32 UWidgetSwitcher::GetActiveWidgetIndex() const
```

AST с фрагментами · строки 38–47

```
40 Если ( MyWidgetSwitcher.IsValid() )
42   Возвращает MyWidgetSwitcher->GetActiveWidgetIndex()
44 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ActiveWidgetIndex;
46 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586475"></a>

## UWidgetSwitcher::SetActiveWidgetIndex

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 50 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UWidgetSwitcher::SetActiveWidgetIndex(int32 Index)
```

AST · строки 50–58

```
52 Если (ActiveWidgetIndex != Index)
54   Записывает в ActiveWidgetIndex значение Index
55   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::ActiveWidgetIndex)
56   Вызывает SetActiveWidgetIndexForSlateWidget()
```

<a id="sym-1586476"></a>

## UWidgetSwitcher::SetActiveWidget

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 61 · function

```
void UWidgetSwitcher::SetActiveWidget(UWidget * Widget)
```

AST · строки 61–70

```
63 Объявляет — int32 NewIndex = GetChildIndex(Widget);
64 Если (ActiveWidgetIndex != NewIndex)
66   Записывает в ActiveWidgetIndex значение NewIndex
67   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::ActiveWidgetIndex)
68   Вызывает SetActiveWidgetIndexForSlateWidget()
```

<a id="sym-1586477"></a>

## UWidgetSwitcher::SetActiveWidgetIndexForSlateWidget

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 72 · function

```
void UWidgetSwitcher::SetActiveWidgetIndexForSlateWidget()
```

AST · строки 72–80

```
74 Если (MyWidgetSwitcher.IsValid())
77   Объявляет — int32 SafeIndex = FMath::Clamp(ActiveWidgetIndex, 0, FMath::Max(0, Slots.Num() - 1));
78   Вызывает MyWidgetSwitcher->SetActiveWidgetIndex(SafeIndex)
```

<a id="sym-1586478"></a>

## UWidgetSwitcher::GetWidgetAtIndex

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 83 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UWidget * UWidgetSwitcher::GetWidgetAtIndex(int32 Index) const
```

AST · строки 83–91

```
85 Если ( Slots.IsValidIndex( Index ) )
87   Возвращает Slots[ Index ]->Content
90 Возвращает nullptr
```

<a id="sym-1586479"></a>

## UWidgetSwitcher::GetActiveWidget

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 93 · function

```
UWidget * UWidgetSwitcher::GetActiveWidget() const
```

AST · строки 93–96

```
95 Возвращает GetWidgetAtIndex(GetActiveWidgetIndex())
```

<a id="sym-1586480"></a>

## UWidgetSwitcher::GetSlotClass

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 98 · function

```
UClass * UWidgetSwitcher::GetSlotClass() const
```

Возвращает результат UWidgetSwitcherSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает UWidgetSwitcherSlot::StaticClass()
```

<a id="sym-1586481"></a>

## UWidgetSwitcher::OnSlotAdded

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 103 · function

```
void UWidgetSwitcher::OnSlotAdded(UPanelSlot * InSlot)
```

AST с фрагментами · строки 103–115

```
106 Если ( MyWidgetSwitcher.IsValid() )
108   Вызывает CastChecked<UWidgetSwitcherSlot>(InSlot)->BuildSlot(MyWidgetSwitcher.ToSharedRef())
111   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveWidgetIndex = MyWidgetSwitcher->GetActiveWidgetIndex();
113   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586482"></a>

## UWidgetSwitcher::OnSlotRemoved

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 117 · function

```
void UWidgetSwitcher::OnSlotRemoved(UPanelSlot * InSlot)
```

AST с фрагментами · строки 117–133

```
120 Если ( MyWidgetSwitcher.IsValid() && InSlot->Content)
122   Объявляет — TSharedPtr<SWidget> Widget = InSlot->Content->GetCachedWidget();
123   Если ( Widget.IsValid() )
125     Вызывает MyWidgetSwitcher->RemoveSlot(Widget.ToSharedRef())
128     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveWidgetIndex = MyWidgetSwitcher->GetActiveWidgetIndex();
130     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586483"></a>

## UWidgetSwitcher::RebuildWidget

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 135 · function

```
TSharedRef<SWidget> UWidgetSwitcher::RebuildWidget()
```

AST · строки 135–149

```
137 Записывает в MyWidgetSwitcher значение SNew(SWidgetSwitcher)
139 Перебор — for ( UPanelSlot* PanelSlot : Slots )
141   Если ( UWidgetSwitcherSlot* TypedSlot = Cast<UWidgetSwitcherSlot>(PanelSlot) )
143     Записывает в TypedSlot->Parent значение this
144     Вызывает TypedSlot->BuildSlot(MyWidgetSwitcher.ToSharedRef())
148 Возвращает MyWidgetSwitcher.ToSharedRef()
```

<a id="sym-1586484"></a>

## UWidgetSwitcher::SynchronizeProperties

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 151 · function

```
void UWidgetSwitcher::SynchronizeProperties()
```

AST · строки 151–155

```
153 Вызывает Super::SynchronizeProperties()
154 Вызывает SetActiveWidgetIndexForSlateWidget()
```

<a id="sym-1586485"></a>

## UWidgetSwitcher::GetPaletteCategory

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 159 · function

```
const FText UWidgetSwitcher::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Panel", "Panel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает LOCTEXT("Panel", "Panel")
```

<a id="sym-1586486"></a>

## UWidgetSwitcher::OnDescendantSelectedByDesigner

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 164 · function

```
void UWidgetSwitcher::OnDescendantSelectedByDesigner(UWidget * DescendantWidget)
```

AST · строки 164–177

```
168 Объявляет — UWidget* SelectedChild = UWidget::FindChildContainingDescendant(this, DescendantWidget);
169 Если ( SelectedChild )
171   Объявляет — int32 OverrideIndex = GetChildIndex(SelectedChild);
172   Если ( OverrideIndex != -1 && MyWidgetSwitcher.IsValid() )
174     Вызывает MyWidgetSwitcher->SetActiveWidgetIndex(OverrideIndex)
```

<a id="sym-1586487"></a>

## UWidgetSwitcher::OnDescendantDeselectedByDesigner

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 180 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UWidgetSwitcher::OnDescendantDeselectedByDesigner(UWidget * DescendantWidget)
```

Передаёт управление SetActiveWidgetIndex с аргументами ActiveWidgetIndex. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает SetActiveWidgetIndex(ActiveWidgetIndex)
```

<a id="sym-1586488"></a>

## UWidgetSwitcher::PostEditChangeProperty

Source/Runtime/UMG/Private/Components/WidgetSwitcher.cpp, строка 185 · function

```
void UWidgetSwitcher::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 185–190

```
187 Записывает в ActiveWidgetIndex значение FMath::Clamp(ActiveWidgetIndex, 0, FMath::Max(0, Slots.Num() - 1))
189 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1586489"></a>

## UWidgetSwitcherSlot::UWidgetSwitcherSlot

Source/Runtime/UMG/Private/Components/WidgetSwitcherSlot.cpp, строка 12 · function

```
UWidgetSwitcherSlot::UWidgetSwitcherSlot(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 12–20

```
13 Инициализирует — : Super(ObjectInitializer) , Slot(nullptr)
16 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS HorizontalAlignment = HAlign_Fill;
18 Записывает в VerticalAlignment значение VAlign_Fill
19 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586490"></a>

## UWidgetSwitcherSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/WidgetSwitcherSlot.cpp, строка 22 · function

```
void UWidgetSwitcherSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 22–27

```
24 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
26 Записывает в Slot значение nullptr
```

<a id="sym-1586491"></a>

## UWidgetSwitcherSlot::BuildSlot

Source/Runtime/UMG/Private/Components/WidgetSwitcherSlot.cpp, строка 29 · function

```
void UWidgetSwitcherSlot::BuildSlot(TSharedRef<SWidgetSwitcher> WidgetSwitcher)
```

AST с фрагментами · строки 29–41

```
31 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WidgetSwitcher->AddSlot() .Expose(Slot) .Padding(Padding) .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) [ Content == nullptr ? SNullWidget::NullWidget : Content->TakeWidget() ];
40 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586492"></a>

## UWidgetSwitcherSlot::SetContent

Source/Runtime/UMG/Private/Components/WidgetSwitcherSlot.cpp, строка 43 · function

```
void UWidgetSwitcherSlot::SetContent(UWidget * NewContent)
```

AST · строки 43–50

```
45 Записывает в Content значение NewContent
46 Если (Slot)
48   Вызывает Slot->AttachWidget(NewContent ? NewContent->TakeWidget() : SNullWidget::NullWidget)
```

<a id="sym-1586493"></a>

## UWidgetSwitcherSlot::GetPadding

Source/Runtime/UMG/Private/Components/WidgetSwitcherSlot.cpp, строка 53 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMargin UWidgetSwitcherSlot::GetPadding() const
```

AST · строки 53–56

```
55 Возвращает Padding
```

<a id="sym-1586494"></a>

## UWidgetSwitcherSlot::SetPadding

Source/Runtime/UMG/Private/Components/WidgetSwitcherSlot.cpp, строка 58 · function

```
void UWidgetSwitcherSlot::SetPadding(FMargin InPadding)
```

AST · строки 58–65

```
60 Записывает в Padding значение InPadding
61 Если ( Slot )
63   Вызывает Slot->SetPadding(InPadding)
```

<a id="sym-1586495"></a>

## UWidgetSwitcherSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/WidgetSwitcherSlot.cpp, строка 67 · function

```
EHorizontalAlignment UWidgetSwitcherSlot::GetHorizontalAlignment() const
```

AST · строки 67–70

```
69 Возвращает HorizontalAlignment
```

<a id="sym-1586496"></a>

## UWidgetSwitcherSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/WidgetSwitcherSlot.cpp, строка 72 · function

```
void UWidgetSwitcherSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 72–79

```
74 Записывает в HorizontalAlignment значение InHorizontalAlignment
75 Если ( Slot )
77   Вызывает Slot->SetHorizontalAlignment(InHorizontalAlignment)
```

<a id="sym-1586497"></a>

## UWidgetSwitcherSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/WidgetSwitcherSlot.cpp, строка 81 · function

```
EVerticalAlignment UWidgetSwitcherSlot::GetVerticalAlignment() const
```

AST · строки 81–84

```
83 Возвращает VerticalAlignment
```

<a id="sym-1586498"></a>

## UWidgetSwitcherSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/WidgetSwitcherSlot.cpp, строка 86 · function

```
void UWidgetSwitcherSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 86–93

```
88 Записывает в VerticalAlignment значение InVerticalAlignment
89 Если ( Slot )
91   Вызывает Slot->SetVerticalAlignment(InVerticalAlignment)
```

<a id="sym-1586499"></a>

## UWidgetSwitcherSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/WidgetSwitcherSlot.cpp, строка 96 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UWidgetSwitcherSlot::SynchronizeProperties()
```

AST с фрагментами · строки 96–103

```
98 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetPadding(Padding);
100 Вызывает SetHorizontalAlignment(HorizontalAlignment)
101 Вызывает SetVerticalAlignment(VerticalAlignment)
102 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586500"></a>

## UWindowTitleBarArea::UWindowTitleBarArea

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 29 · function

```
UWindowTitleBarArea::UWindowTitleBarArea(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 29–37

```
30 Инициализирует — : Super(ObjectInitializer)
32 Записывает в bIsVariable значение false
33 Вызывает SetVisibilityInternal(ESlateVisibility::Visible)
34 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bDoubleClickTogglesFullscreen = false;
36 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586501"></a>

## UWindowTitleBarArea::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 39 · function

```
void UWindowTitleBarArea::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 39–50

```
41 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
43 Вызывает MyWindowTitleBarArea.Reset()
45 Если (WindowActionNotificationHandle.IsValid())
47   Вызывает FSlateApplication::Get().UnregisterOnWindowActionNotification(WindowActionNotificationHandle)
48   Вызывает WindowActionNotificationHandle.Reset()
```

<a id="sym-1586502"></a>

## UWindowTitleBarArea::RebuildWidget

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 52 · function

```
TSharedRef<SWidget> UWindowTitleBarArea::RebuildWidget()
```

AST с фрагментами · строки 52–83

```
54 Записывает в MyWindowTitleBarArea значение SNew(SWindowTitleBarArea)
55 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
60 Объявляет — else if (WindowActionNotificationHandle.IsValid())
62 Вызывает FSlateApplication::Get().UnregisterOnWindowActionNotification(WindowActionNotificationHandle)
63 Вызывает WindowActionNotificationHandle.Reset()
65 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS MyWindowTitleBarArea->SetRequestToggleFullscreenCallback(BIND_UOBJECT_DELEGATE(FSimpleDelegate, RequestToggleFullscreen));
68 Если (GetChildrenCount() > 0)
70   Вызывает Cast<UWindowTitleBarAreaSlot>(GetContentSlot())->BuildSlot(MyWindowTitleBarArea.ToSharedRef())
73 Если (GEngine && GEngine->GameViewport && GEngine->GameViewport->GetWindow().IsValid())
75   Вызывает MyWindowTitleBarArea->SetGameWindow(GEngine->GameViewport->GetWindow())
78 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyWindowTitleBarArea->SetWindowButtonsVisibility(UE::UMG::Private::CVarForceWindowButtonsHidden.GetValueOnAnyThread() ? false : bWindowButtonsEnabled);
80 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return MyWindowTitleBarArea.ToSharedRef();
```

<a id="sym-1586503"></a>

## UWindowTitleBarArea::GetSlotClass

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 85 · function

```
UClass * UWindowTitleBarArea::GetSlotClass() const
```

Возвращает результат UWindowTitleBarAreaSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает UWindowTitleBarAreaSlot::StaticClass()
```

<a id="sym-1586504"></a>

## UWindowTitleBarArea::OnSlotAdded

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 90 · function

```
void UWindowTitleBarArea::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 90–99

```
93 Если (MyWindowTitleBarArea.IsValid())
96   Объявляет — UWindowTitleBarAreaSlot* WindowTitleBarAreaSlot = CastChecked<UWindowTitleBarAreaSlot>(InSlot);
97   Вызывает WindowTitleBarAreaSlot->BuildSlot(MyWindowTitleBarArea.ToSharedRef())
```

<a id="sym-1586505"></a>

## UWindowTitleBarArea::OnSlotRemoved

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 101 · function

```
void UWindowTitleBarArea::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 101–108

```
104 Если (MyWindowTitleBarArea.IsValid())
106   Вызывает MyWindowTitleBarArea->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1586506"></a>

## UWindowTitleBarArea::SetPadding

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 110 · function

```
void UWindowTitleBarArea::SetPadding(FMargin InPadding)
```

AST · строки 110–116

```
112 Если (MyWindowTitleBarArea.IsValid())
114   Вызывает MyWindowTitleBarArea->SetPadding(InPadding)
```

<a id="sym-1586507"></a>

## UWindowTitleBarArea::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 118 · function

```
void UWindowTitleBarArea::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 118–124

```
120 Если (MyWindowTitleBarArea.IsValid())
122   Вызывает MyWindowTitleBarArea->SetHAlign(InHorizontalAlignment)
```

<a id="sym-1586508"></a>

## UWindowTitleBarArea::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 126 · function

```
void UWindowTitleBarArea::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 126–132

```
128 Если (MyWindowTitleBarArea.IsValid())
130   Вызывает MyWindowTitleBarArea->SetVAlign(InVerticalAlignment)
```

<a id="sym-1586509"></a>

## UWindowTitleBarArea::SetWindowButtonsEnabled

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 134 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UWindowTitleBarArea::SetWindowButtonsEnabled(bool InWindowButtonsEnabled)
```

AST · строки 134–142

```
136 Записывает в bWindowButtonsEnabled значение InWindowButtonsEnabled
138 Если (MyWindowTitleBarArea.IsValid())
140   Вызывает MyWindowTitleBarArea->SetWindowButtonsVisibility(bWindowButtonsEnabled)
```

<a id="sym-1586510"></a>

## UWindowTitleBarArea::IsWindowButtonsEnabled

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 144 · function

```
bool UWindowTitleBarArea::IsWindowButtonsEnabled() const
```

AST · строки 144–147

```
146 Возвращает bWindowButtonsEnabled
```

<a id="sym-1586511"></a>

## UWindowTitleBarArea::SetDoubleClickTogglesFullscreen

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 149 · function

```
void UWindowTitleBarArea::SetDoubleClickTogglesFullscreen(bool InDoubleClickTogglesFullscreen)
```

AST · строки 149–162

```
151 Записывает в bDoubleClickTogglesFullscreen значение InDoubleClickTogglesFullscreen
153 Если (bDoubleClickTogglesFullscreen)
155   Записывает в WindowActionNotificationHandle значение FSlateApplication::Get().RegisterOnWindowActionNotification(BIND_UOBJECT_DELEGATE(FOnWindowAction, HandleWindowAction))
157 Иначе
157   Если (WindowActionNotificationHandle.IsValid())
159     Вызывает FSlateApplication::Get().UnregisterOnWindowActionNotification(WindowActionNotificationHandle)
160     Вызывает WindowActionNotificationHandle.Reset()
```

<a id="sym-1586512"></a>

## UWindowTitleBarArea::IsDoubleClickTogglesFullscreen

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 164 · function

```
bool UWindowTitleBarArea::IsDoubleClickTogglesFullscreen() const
```

AST · строки 164–167

```
166 Возвращает bDoubleClickTogglesFullscreen
```

<a id="sym-1586513"></a>

## UWindowTitleBarArea::PostLoad

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 170 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UWindowTitleBarArea::PostLoad()
```

AST · строки 170–189

```
172 Вызывает Super::PostLoad()
174 Если (GetChildrenCount() > 0)
177   Если (UPanelSlot* PanelSlot = GetContentSlot())
179     Объявляет — UWindowTitleBarAreaSlot* WindowTitleBarAreaSlot = Cast<UWindowTitleBarAreaSlot>(PanelSlot);
180     Если (WindowTitleBarAreaSlot == NULL)
182       Записывает в WindowTitleBarAreaSlot значение NewObject<UWindowTitleBarAreaSlot>(this)
183       Записывает в WindowTitleBarAreaSlot->Content значение GetContentSlot()->Content
184       Записывает в WindowTitleBarAreaSlot->Content->Slot значение WindowTitleBarAreaSlot
185       Записывает в Slots[0] значение WindowTitleBarAreaSlot
```

<a id="sym-1586514"></a>

## UWindowTitleBarArea::GetPaletteCategory

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 192 · function

```
const FText UWindowTitleBarArea::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Advanced", "Advanced". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает LOCTEXT("Advanced", "Advanced")
```

<a id="sym-1586515"></a>

## UWindowTitleBarArea::HandleWindowAction

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 198 · function

```
bool UWindowTitleBarArea::HandleWindowAction(const TSharedRef<FGenericWindow> & PlatformWindow,EWindowAction::Type WindowAction)
```

AST · строки 198–206

```
200 Если (GEngine && (WindowAction == EWindowAction::Maximize || WindowAction == EWindowAction::Restore))
202   Вызывает GEngine->DeferredCommands.Add(TEXT("TOGGLE_FULLSCREEN"))
203   Возвращает true
205 Возвращает false
```

<a id="sym-1586516"></a>

## UWindowTitleBarArea::RequestToggleFullscreen

Source/Runtime/UMG/Private/Components/WindowTitleBarArea.cpp, строка 208 · function

```
void UWindowTitleBarArea::RequestToggleFullscreen()
```

AST · строки 208–215

```
211 Если (GEngine)
213   Вызывает GEngine->DeferredCommands.Add(TEXT("TOGGLE_FULLSCREEN"))
```

<a id="sym-1586517"></a>

## UWindowTitleBarAreaSlot::UWindowTitleBarAreaSlot

Source/Runtime/UMG/Private/Components/WindowTitleBarAreaSlot.cpp, строка 12 · function

```
UWindowTitleBarAreaSlot::UWindowTitleBarAreaSlot(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 12–21

```
13 Инициализирует — : Super(ObjectInitializer)
15 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Padding = FMargin(0.f);
18 Записывает в HorizontalAlignment значение HAlign_Fill
19 Записывает в VerticalAlignment значение VAlign_Fill
20 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586518"></a>

## UWindowTitleBarAreaSlot::BuildSlot

Source/Runtime/UMG/Private/Components/WindowTitleBarAreaSlot.cpp, строка 23 · function

```
void UWindowTitleBarAreaSlot::BuildSlot(TSharedRef<SWindowTitleBarArea> InWindowTitleBarArea)
```

AST с фрагментами · строки 23–34

```
25 Записывает в WindowTitleBarArea значение InWindowTitleBarArea
27 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WindowTitleBarArea->SetPadding(Padding);
29 Вызывает WindowTitleBarArea->SetHAlign(HorizontalAlignment)
30 Вызывает WindowTitleBarArea->SetVAlign(VerticalAlignment)
31 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS WindowTitleBarArea->SetContent(Content ? Content->TakeWidget() : SNullWidget::NullWidget);
```

<a id="sym-1586519"></a>

## UWindowTitleBarAreaSlot::GetPadding

Source/Runtime/UMG/Private/Components/WindowTitleBarAreaSlot.cpp, строка 37 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMargin UWindowTitleBarAreaSlot::GetPadding() const
```

AST · строки 37–40

```
39 Возвращает Padding
```

<a id="sym-1586520"></a>

## UWindowTitleBarAreaSlot::SetPadding

Source/Runtime/UMG/Private/Components/WindowTitleBarAreaSlot.cpp, строка 42 · function

```
void UWindowTitleBarAreaSlot::SetPadding(FMargin InPadding)
```

AST · строки 42–46

```
44 Записывает в Padding значение InPadding
45 Вызывает CastChecked<UWindowTitleBarArea>(Parent)->SetPadding(InPadding)
```

<a id="sym-1586521"></a>

## UWindowTitleBarAreaSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/WindowTitleBarAreaSlot.cpp, строка 48 · function

```
EHorizontalAlignment UWindowTitleBarAreaSlot::GetHorizontalAlignment() const
```

AST · строки 48–51

```
50 Возвращает HorizontalAlignment
```

<a id="sym-1586522"></a>

## UWindowTitleBarAreaSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/WindowTitleBarAreaSlot.cpp, строка 53 · function

```
void UWindowTitleBarAreaSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 53–57

```
55 Записывает в HorizontalAlignment значение InHorizontalAlignment
56 Вызывает CastChecked<UWindowTitleBarArea>(Parent)->SetHorizontalAlignment(InHorizontalAlignment)
```

<a id="sym-1586523"></a>

## UWindowTitleBarAreaSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/WindowTitleBarAreaSlot.cpp, строка 59 · function

```
EVerticalAlignment UWindowTitleBarAreaSlot::GetVerticalAlignment() const
```

AST · строки 59–62

```
61 Возвращает VerticalAlignment
```

<a id="sym-1586524"></a>

## UWindowTitleBarAreaSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/WindowTitleBarAreaSlot.cpp, строка 64 · function

```
void UWindowTitleBarAreaSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 64–68

```
66 Записывает в VerticalAlignment значение InVerticalAlignment
67 Вызывает CastChecked<UWindowTitleBarArea>(Parent)->SetVerticalAlignment(InVerticalAlignment)
```

<a id="sym-1586525"></a>

## UWindowTitleBarAreaSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/WindowTitleBarAreaSlot.cpp, строка 71 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UWindowTitleBarAreaSlot::SynchronizeProperties()
```

AST с фрагментами · строки 71–81

```
73 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (WindowTitleBarArea.IsValid())
76 Вызывает SetPadding(Padding)
77 Вызывает SetHorizontalAlignment(HorizontalAlignment)
78 Вызывает SetVerticalAlignment(VerticalAlignment)
80 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586526"></a>

## UWindowTitleBarAreaSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/WindowTitleBarAreaSlot.cpp, строка 83 · function

```
void UWindowTitleBarAreaSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 83–88

```
85 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
87 Вызывает WindowTitleBarArea.Reset()
```

<a id="sym-1586527"></a>

## UWrapBox::UWrapBox

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 13 · function

```
UWrapBox::UWrapBox(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 13–24

```
14 Инициализирует — : Super(ObjectInitializer)
16 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bIsVariable = false;
18 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
19 Записывает в WrapSize значение 500
20 Записывает в bExplicitWrapSize значение false
21 Записывает в HorizontalAlignment значение HAlign_Left
22 Записывает в Orientation значение EOrientation::Orient_Horizontal
23 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586528"></a>

## UWrapBox::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 26 · function

```
void UWrapBox::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 26–31

```
28 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
30 Вызывает MyWrapBox.Reset()
```

<a id="sym-1586529"></a>

## UWrapBox::GetSlotClass

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 33 · function

```
UClass * UWrapBox::GetSlotClass() const
```

Возвращает результат UWrapBoxSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает UWrapBoxSlot::StaticClass()
```

<a id="sym-1586530"></a>

## UWrapBox::OnSlotAdded

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 38 · function

```
void UWrapBox::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 38–45

```
41 Если ( MyWrapBox.IsValid() )
43   Вызывает CastChecked<UWrapBoxSlot>(InSlot)->BuildSlot(MyWrapBox.ToSharedRef())
```

<a id="sym-1586531"></a>

## UWrapBox::OnSlotRemoved

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 47 · function

```
void UWrapBox::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 47–58

```
50 Если ( MyWrapBox.IsValid() && InSlot->Content)
52   Объявляет — TSharedPtr<SWidget> Widget = InSlot->Content->GetCachedWidget();
53   Если ( Widget.IsValid() )
55     Вызывает MyWrapBox->RemoveSlot(Widget.ToSharedRef())
```

<a id="sym-1586532"></a>

## UWrapBox::AddChildToWrapBox

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 60 · function

```
UWrapBoxSlot * UWrapBox::AddChildToWrapBox(UWidget * Content)
```

AST · строки 60–63

```
62 Возвращает Cast<UWrapBoxSlot>(Super::AddChild(Content))
```

<a id="sym-1586533"></a>

## UWrapBox::RebuildWidget

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 65 · function

```
TSharedRef<SWidget> UWrapBox::RebuildWidget()
```

AST с фрагментами · строки 65–85

```
67 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyWrapBox = SNew(SWrapBox) .UseAllottedSize(!bExplicitWrapSize) .PreferredSize(WrapSize) .HAlign(HorizontalAlignment) .Orientation(Orientation);
73 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for ( UPanelSlot* PanelSlot : Slots )
77 Если ( UWrapBoxSlot* TypedSlot = Cast<UWrapBoxSlot>(PanelSlot) )
79   Записывает в TypedSlot->Parent значение this
80   Вызывает TypedSlot->BuildSlot(MyWrapBox.ToSharedRef())
84 Возвращает MyWrapBox.ToSharedRef()
```

<a id="sym-1586534"></a>

## UWrapBox::SynchronizeProperties

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 88 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UWrapBox::SynchronizeProperties()
```

AST · строки 88–102

```
90 Вызывает Super::SynchronizeProperties()
92 Если (!MyWrapBox.IsValid())
94   Завершает вызов без значения
97 Вызывает MyWrapBox->SetInnerSlotPadding(InnerSlotPadding)
98 Вызывает MyWrapBox->SetUseAllottedSize(!bExplicitWrapSize)
99 Вызывает MyWrapBox->SetWrapSize(WrapSize)
100 Вызывает MyWrapBox->SetHorizontalAlignment(HorizontalAlignment)
101 Вызывает MyWrapBox->SetOrientation(Orientation)
```

<a id="sym-1586535"></a>

## UWrapBox::GetInnerSlotPadding

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 104 · function

```
FVector2D UWrapBox::GetInnerSlotPadding() const
```

AST · строки 104–107

```
106 Возвращает InnerSlotPadding
```

<a id="sym-1586536"></a>

## UWrapBox::SetInnerSlotPadding

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 109 · function

```
void UWrapBox::SetInnerSlotPadding(FVector2D InPadding)
```

AST · строки 109–116

```
111 Записывает в InnerSlotPadding значение InPadding
112 Если (MyWrapBox.IsValid())
114   Вызывает MyWrapBox->SetInnerSlotPadding(InPadding)
```

<a id="sym-1586537"></a>

## UWrapBox::GetWrapSize

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 118 · function

```
float UWrapBox::GetWrapSize() const
```

AST · строки 118–121

```
120 Возвращает WrapSize
```

<a id="sym-1586538"></a>

## UWrapBox::SetWrapSize

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 123 · function

```
void UWrapBox::SetWrapSize(float InWrapSize)
```

AST · строки 123–130

```
125 Записывает в WrapSize значение InWrapSize
126 Если (MyWrapBox.IsValid())
128   Вызывает MyWrapBox->SetWrapSize(InWrapSize)
```

<a id="sym-1586539"></a>

## UWrapBox::UseExplicitWrapSize

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 132 · function

```
bool UWrapBox::UseExplicitWrapSize() const
```

AST · строки 132–135

```
134 Возвращает bExplicitWrapSize
```

<a id="sym-1586540"></a>

## UWrapBox::SetExplicitWrapSize

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 137 · function

```
void UWrapBox::SetExplicitWrapSize(bool bInExplicitWrapSize)
```

AST · строки 137–144

```
139 Записывает в bExplicitWrapSize значение bInExplicitWrapSize
140 Если (MyWrapBox.IsValid())
142   Вызывает MyWrapBox->SetUseAllottedSize(!bExplicitWrapSize)
```

<a id="sym-1586541"></a>

## UWrapBox::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 146 · function

```
EHorizontalAlignment UWrapBox::GetHorizontalAlignment() const
```

AST · строки 146–149

```
148 Возвращает HorizontalAlignment
```

<a id="sym-1586542"></a>

## UWrapBox::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 151 · function

```
void UWrapBox::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 151–158

```
153 Записывает в HorizontalAlignment значение InHorizontalAlignment
154 Если (MyWrapBox)
156   Вызывает MyWrapBox->SetHorizontalAlignment(InHorizontalAlignment)
```

<a id="sym-1586543"></a>

## UWrapBox::GetOrientation

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 160 · function

```
EOrientation UWrapBox::GetOrientation() const
```

AST · строки 160–163

```
162 Возвращает Orientation
```

<a id="sym-1586544"></a>

## UWrapBox::SetOrientation

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 165 · function

```
void UWrapBox::SetOrientation(EOrientation InOrientation)
```

AST · строки 165–172

```
167 Записывает в Orientation значение InOrientation
168 Если (MyWrapBox)
170   Вызывает MyWrapBox->SetOrientation(InOrientation)
```

<a id="sym-1586545"></a>

## UWrapBox::GetPaletteCategory

Source/Runtime/UMG/Private/Components/WrapBox.cpp, строка 177 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FText UWrapBox::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Panel", "Panel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает LOCTEXT("Panel", "Panel")
```

<a id="sym-1586546"></a>

## UWrapBoxSlot::UWrapBoxSlot

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 11 · function

```
UWrapBoxSlot::UWrapBoxSlot(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 11–23

```
12 Инициализирует — : Super(ObjectInitializer) , Slot(nullptr)
15 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS HorizontalAlignment = HAlign_Fill;
17 Записывает в VerticalAlignment значение VAlign_Fill
19 Записывает в bFillEmptySpace значение false
20 Записывает в FillSpanWhenLessThan значение 0
21 Записывает в bForceNewLine значение false
22 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586547"></a>

## UWrapBoxSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 25 · function

```
void UWrapBoxSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 25–30

```
27 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
29 Записывает в Slot значение nullptr
```

<a id="sym-1586548"></a>

## UWrapBoxSlot::BuildSlot

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 32 · function

```
void UWrapBoxSlot::BuildSlot(TSharedRef<SWrapBox> WrapBox)
```

AST с фрагментами · строки 32–47

```
34 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WrapBox->AddSlot() .Padding(Padding) .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) .FillEmptySpace(bFillEmptySpace) .FillLineWhenSizeLessThan(FillSpanWhenLessThan == 0 ? TOptional<float>() : TOptional<float>(FillSpanWhenLessThan)) .ForceNewLine(bForceNewLine) .Expose(Slot) [ Content == nullptr ? SNullWidget::NullWidget : Content->TakeWidget() ];
46 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586549"></a>

## UWrapBoxSlot::GetPadding

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 50 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMargin UWrapBoxSlot::GetPadding() const
```

AST · строки 50–53

```
52 Возвращает Padding
```

<a id="sym-1586550"></a>

## UWrapBoxSlot::SetPadding

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 55 · function

```
void UWrapBoxSlot::SetPadding(FMargin InPadding)
```

AST · строки 55–62

```
57 Записывает в Padding значение InPadding
58 Если ( Slot )
60   Вызывает Slot->SetPadding(InPadding)
```

<a id="sym-1586551"></a>

## UWrapBoxSlot::DoesFillEmptySpace

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 64 · function

```
bool UWrapBoxSlot::DoesFillEmptySpace() const
```

AST · строки 64–67

```
66 Возвращает bFillEmptySpace
```

<a id="sym-1586552"></a>

## UWrapBoxSlot::SetFillEmptySpace

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 69 · function

```
void UWrapBoxSlot::SetFillEmptySpace(bool InbFillEmptySpace)
```

AST · строки 69–76

```
71 Записывает в bFillEmptySpace значение InbFillEmptySpace
72 Если ( Slot )
74   Вызывает Slot->SetFillEmptySpace(InbFillEmptySpace)
```

<a id="sym-1586553"></a>

## UWrapBoxSlot::GetFillSpanWhenLessThan

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 78 · function

```
float UWrapBoxSlot::GetFillSpanWhenLessThan() const
```

AST · строки 78–81

```
80 Возвращает FillSpanWhenLessThan
```

<a id="sym-1586554"></a>

## UWrapBoxSlot::SetFillSpanWhenLessThan

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 83 · function

```
void UWrapBoxSlot::SetFillSpanWhenLessThan(float InFillSpanWhenLessThan)
```

AST · строки 83–90

```
85 Записывает в FillSpanWhenLessThan значение InFillSpanWhenLessThan
86 Если ( Slot )
88   Вызывает Slot->SetFillLineWhenSizeLessThan(InFillSpanWhenLessThan == 0 ? TOptional<float>() : TOptional<float>(InFillSpanWhenLessThan))
```

<a id="sym-1586555"></a>

## UWrapBoxSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 92 · function

```
EHorizontalAlignment UWrapBoxSlot::GetHorizontalAlignment() const
```

AST · строки 92–95

```
94 Возвращает HorizontalAlignment
```

<a id="sym-1586556"></a>

## UWrapBoxSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 97 · function

```
void UWrapBoxSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 97–104

```
99 Записывает в HorizontalAlignment значение InHorizontalAlignment
100 Если ( Slot )
102   Вызывает Slot->SetHorizontalAlignment(InHorizontalAlignment)
```

<a id="sym-1586557"></a>

## UWrapBoxSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 106 · function

```
EVerticalAlignment UWrapBoxSlot::GetVerticalAlignment() const
```

AST · строки 106–109

```
108 Возвращает VerticalAlignment
```

<a id="sym-1586558"></a>

## UWrapBoxSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 111 · function

```
void UWrapBoxSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 111–118

```
113 Записывает в VerticalAlignment значение InVerticalAlignment
114 Если ( Slot )
116   Вызывает Slot->SetVerticalAlignment(InVerticalAlignment)
```

<a id="sym-1586559"></a>

## UWrapBoxSlot::DoesForceNewLine

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 120 · function

```
bool UWrapBoxSlot::DoesForceNewLine() const
```

AST · строки 120–123

```
122 Возвращает bForceNewLine
```

<a id="sym-1586560"></a>

## UWrapBoxSlot::SetNewLine

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 125 · function

```
void UWrapBoxSlot::SetNewLine(bool InForceNewLine)
```

AST · строки 125–132

```
127 Записывает в bForceNewLine значение InForceNewLine
128 Если (Slot)
130   Вызывает Slot->SetForceNewLine(InForceNewLine)
```

<a id="sym-1586561"></a>

## UWrapBoxSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/WrapBoxSlot.cpp, строка 135 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UWrapBoxSlot::SynchronizeProperties()
```

AST с фрагментами · строки 135–145

```
137 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetPadding(Padding);
139 Вызывает SetFillEmptySpace(bFillEmptySpace)
140 Вызывает SetFillSpanWhenLessThan(FillSpanWhenLessThan)
141 Вызывает SetHorizontalAlignment(HorizontalAlignment)
142 Вызывает SetVerticalAlignment(VerticalAlignment)
143 Вызывает SetNewLine(bForceNewLine)
144 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586562"></a>

## UDragDropOperation::UDragDropOperation

Source/Runtime/UMG/Private/DragDropOperation.cpp, строка 10 · function

```
UDragDropOperation::UDragDropOperation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в Pivot значение EDragPivot::CenterCenter
```

<a id="sym-1586563"></a>

## UDragDropOperation::ConvertSlateDropZoneToUMG

Source/Runtime/UMG/Private/DragDropOperation.cpp, строка 16 · function

```
EUMGItemDropZone UDragDropOperation::ConvertSlateDropZoneToUMG(TOptional<EItemDropZone> DropZone)
```

AST · строки 16–36

```
18 Если (DropZone != NullOpt)
20   Выбор ветви — switch (DropZone.GetValue())
22     Ветка EItemDropZone::AboveItem
23       Возвращает EUMGItemDropZone::AboveItem
24     Ветка EItemDropZone::OntoItem
25       Возвращает EUMGItemDropZone::OntoItem
26     Ветка EItemDropZone::BelowItem
27       Возвращает EUMGItemDropZone::BelowItem
28     Ветка default
29       Возвращает EUMGItemDropZone::None
32 Иначе
34   Возвращает EUMGItemDropZone::None
```

<a id="sym-1586564"></a>

## UDragDropOperation::Drop_Implementation

Source/Runtime/UMG/Private/DragDropOperation.cpp, строка 40 · function

```
void UDragDropOperation::Drop_Implementation(const FPointerEvent & PointerEvent)
```

Передаёт управление OnDrop.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает OnDrop.Broadcast(this)
```

<a id="sym-1586565"></a>

## UDragDropOperation::DragCancelled_Implementation

Source/Runtime/UMG/Private/DragDropOperation.cpp, строка 45 · function

```
void UDragDropOperation::DragCancelled_Implementation(const FPointerEvent & PointerEvent)
```

Передаёт управление OnDragCancelled.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает OnDragCancelled.Broadcast(this)
```

<a id="sym-1586566"></a>

## UDragDropOperation::Dragged_Implementation

Source/Runtime/UMG/Private/DragDropOperation.cpp, строка 50 · function

```
void UDragDropOperation::Dragged_Implementation(const FPointerEvent & PointerEvent)
```

Передаёт управление OnDragged.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает OnDragged.Broadcast(this)
```

<a id="sym-1586567"></a>

## UUIComponent::Initialize

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 12 · function

```
void UUIComponent::Initialize(UWidget * Target)
```

AST · строки 12–22

```
14 Вызывает ensure(!bInitialized)
15 Вызывает ensure(!Target->IsConstructed())
16 Вызывает ensure(Target)
17 Вызывает ensure(Owner.IsExplicitlyNull())
18 Записывает в Owner значение Target
19 Записывает в Owner->bWrappedByComponent значение true
20 Вызывает OnInitialize()
21 Записывает в bInitialized значение true
```

<a id="sym-1586568"></a>

## UUIComponent::PreConstruct

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 24 · function

```
void UUIComponent::PreConstruct(bool bIsDesignTime)
```

AST · строки 24–28

```
26 Вызывает ensure(bInitialized)
27 Вызывает OnPreConstruct(bIsDesignTime)
```

<a id="sym-1586569"></a>

## UUIComponent::Construct

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 31 · function

```
void UUIComponent::Construct()
```

Передаёт управление OnConstruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает OnConstruct()
```

<a id="sym-1586570"></a>

## UUIComponent::Destruct

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 36 · function

```
void UUIComponent::Destruct()
```

Передаёт управление OnDestruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает OnDestruct()
```

<a id="sym-1586571"></a>

## UUIComponent::GraphRenamed

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 41 · function

```
void UUIComponent::GraphRenamed(UEdGraph * Graph,const FName & OldName,const FName & NewName)
```

Передаёт управление OnGraphRenamed с аргументами Graph, OldName, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает OnGraphRenamed(Graph, OldName, NewName)
```

<a id="sym-1586572"></a>

## UUIComponent::GetOwner

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 46 · function

```
TWeakObjectPtr<UWidget> UUIComponent::GetOwner() const
```

AST · строки 46–49

```
48 Возвращает Owner
```

<a id="sym-1586573"></a>

## UUIComponent::OnInitialize

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 51 · function

```
void UUIComponent::OnInitialize()
```

AST · строки 51–54

```
52 Пустое тело функции.
```

<a id="sym-1586574"></a>

## UUIComponent::OnPreConstruct

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 56 · function

```
void UUIComponent::OnPreConstruct(bool bIsDesignTime)
```

AST · строки 56–59

```
57 Пустое тело функции.
```

<a id="sym-1586575"></a>

## UUIComponent::OnConstruct

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 61 · function

```
void UUIComponent::OnConstruct()
```

AST · строки 61–64

```
62 Пустое тело функции.
```

<a id="sym-1586576"></a>

## UUIComponent::OnDestruct

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 66 · function

```
void UUIComponent::OnDestruct()
```

AST · строки 66–69

```
67 Пустое тело функции.
```

<a id="sym-1586577"></a>

## UUIComponent::OnGraphRenamed

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 71 · function

```
void UUIComponent::OnGraphRenamed(UEdGraph * Graph,const FName & OldName,const FName & NewName)
```

AST · строки 71–74

```
72 Пустое тело функции.
```

<a id="sym-1586578"></a>

## UUIComponent::RebuildWidgetWithContent

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 76 · function

```
TSharedRef<SWidget> UUIComponent::RebuildWidgetWithContent(TSharedRef<SWidget> Content)
```

AST · строки 76–79

```
78 Возвращает Content
```

<a id="sym-1586579"></a>

## UUIComponent::FFieldNotificationClassDescriptor::ForEachField

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 81 · function

```
void UUIComponent::FFieldNotificationClassDescriptor::ForEachField(const UClass * Class,TFunctionRef<bool (::UE::FieldNotification::FFieldId FieldId)> Callback) const
```

Границы Ctags · строки 81–87

```
83 Если (const UBlueprintGeneratedClass* BPClass = Cast<const UBlueprintGeneratedClass>(Class))
85   Вызывает BPClass->ForEachFieldNotify(Callback, true)
```

<a id="sym-1586580"></a>

## UUIComponent::AddFieldValueChangedDelegate

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 89 · function

```
FDelegateHandle UUIComponent::AddFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FFieldValueChangedDelegate InNewDelegate)
```

AST · строки 89–92

```
91 Возвращает (InFieldId.IsValid()) ? Delegates.Add(this, InFieldId, MoveTemp(InNewDelegate)) : FDelegateHandle()
```

<a id="sym-1586581"></a>

## UUIComponent::RemoveFieldValueChangedDelegate

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 94 · function

```
bool UUIComponent::RemoveFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FDelegateHandle InHandle)
```

AST · строки 94–101

```
96 Если (InFieldId.IsValid() && InHandle.IsValid())
98   Возвращает Delegates.RemoveFrom(this, InFieldId, InHandle).bRemoved
100 Возвращает false
```

<a id="sym-1586582"></a>

## UUIComponent::RemoveAllFieldValueChangedDelegates

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 103 · function

```
int32 UUIComponent::RemoveAllFieldValueChangedDelegates(FDelegateUserObjectConst InUserObject)
```

AST · строки 103–110

```
105 Если (InUserObject)
107   Возвращает Delegates.RemoveAll(this, InUserObject).RemoveCount
109 Возвращает false
```

<a id="sym-1586583"></a>

## UUIComponent::RemoveAllFieldValueChangedDelegates

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 112 · function

```
int32 UUIComponent::RemoveAllFieldValueChangedDelegates(UE::FieldNotification::FFieldId InFieldId,FDelegateUserObjectConst InUserObject)
```

AST · строки 112–119

```
114 Если (InFieldId.IsValid() && InUserObject)
116   Возвращает Delegates.RemoveAll(this, InFieldId, InUserObject).RemoveCount
118 Возвращает false
```

<a id="sym-1586584"></a>

## UUIComponent::BroadcastFieldValueChanged

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 121 · function

```
void UUIComponent::BroadcastFieldValueChanged(UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 121–127

```
123 Если (InFieldId.IsValid())
125   Вызывает Delegates.Broadcast(this, InFieldId)
```

<a id="sym-1586585"></a>

## UUIComponent::GetFieldNotificationDescriptor

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 129 · function

```
const UE::FieldNotification::IClassDescriptor & UUIComponent::GetFieldNotificationDescriptor() const
```

Границы Ctags · строки 129–133

```
131 Объявляет — static FFieldNotificationClassDescriptor Local;
132 Возвращает Local
```

<a id="sym-1586586"></a>

## UUIComponent::IsDataValidForOwner

Source/Runtime/UMG/Private/Extensions/UIComponent.cpp, строка 136 · function

```
EDataValidationResult UUIComponent::IsDataValidForOwner(const UWidget * OwnerWidget,FDataValidationContext & Context) const
```

Возвращает результат IsDataValid с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает IsDataValid(Context)
```

<a id="sym-1586587"></a>

## FUIComponentTarget::FUIComponentTarget

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 13 · function

```
FUIComponentTarget::FUIComponentTarget()
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-1586588"></a>

## FUIComponentTarget::FUIComponentTarget

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 16 · function

```
FUIComponentTarget::FUIComponentTarget(UUIComponent * InComponent,FName InChildName)
```

AST · строки 16–20

```
18 Записывает в TargetName значение InChildName
19 Записывает в Component значение InComponent
```

<a id="sym-1586589"></a>

## FUIComponentTarget::Resolve

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 22 · function

```
UWidget * FUIComponentTarget::Resolve(const UWidgetTree * WidgetTree)
```

AST · строки 22–30

```
24 Если (!TargetName.IsNone() && WidgetTree)
26   Возвращает WidgetTree->FindWidget(TargetName)
29 Возвращает nullptr
```

<a id="sym-1586590"></a>

## FUIComponentTarget::SetTargetName

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 32 · function

```
void FUIComponentTarget::SetTargetName(FName NewName)
```

Выполняет присваивание TargetName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в TargetName значение NewName
```

<a id="sym-1586591"></a>

## UUIComponentContainer::AddComponent

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 37 · function

```
void UUIComponentContainer::AddComponent(FName TargetName,UUIComponent * Component)
```

AST · строки 37–47

```
39 Если (ensure(!TargetName.IsNone() && Component != nullptr))
41   Если (!GetComponent(Component->GetClass(), TargetName))
43     Вызывает Modify()
44     Вызывает Components.Emplace(FUIComponentTarget(Component, TargetName))
```

<a id="sym-1586592"></a>

## UUIComponentContainer::RemoveComponent

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 49 · function

```
void UUIComponentContainer::RemoveComponent(FName TargetName,UUIComponent * Component)
```

AST · строки 49–75

```
51 Объявляет — bool bModified = false;
52 Объявляет — auto UpdateModify = [&bModified, Self = this]() { if (!bModified) { bModified = true; Self->Modify(); } };
61 Если (ensure(!TargetName.IsNone() && Component != nullptr))
63   Цикл — for (int i = 0; i < Components.Num(); i++)
65     Объявляет — FUIComponentTarget& Target = Components[i];
66     Если (Target.GetComponent() == Component)
68       Вызывает ensure(Target.GetTargetName() == TargetName)
69       Вызывает UpdateModify()
70       Вызывает Components.RemoveAt(i)
71       Завершает вызов без значения
```

<a id="sym-1586593"></a>

## UUIComponentContainer::RemoveComponent::__anonaab42ade0102

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 53 · function

```
UUIComponentContainer::RemoveComponent::__anonaab42ade0102()
```

Лямбда AST · строки 53–59

```
52 Захват лямбды — [&bModified, Self = this]
54 Если (!bModified)
56   Записывает в bModified значение true
57   Вызывает Self->Modify()
```

<a id="sym-1586594"></a>

## UUIComponentContainer::RemoveAllComponentsOfType

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 77 · function

```
void UUIComponentContainer::RemoveAllComponentsOfType(const UClass * ComponentClass,FName TargetName)
```

AST · строки 77–100

```
79 Вызывает ensure(!TargetName.IsNone())
81 Объявляет — bool bModified = false;
82 Объявляет — auto UpdateModify = [&bModified, Self = this]() { if (!bModified) { bModified = true; Self->Modify(); } };
91 Цикл — for (int32 Index = Components.Num() - 1; Index >= 0; --Index)
93   Объявляет — FUIComponentTarget& Target = Components[Index];
94   Если (Target.GetComponent()->GetClass() == ComponentClass && Target.GetTargetName() == TargetName)
96     Вызывает UpdateModify()
97     Вызывает Components.RemoveAt(Index)
```

<a id="sym-1586595"></a>

## UUIComponentContainer::RemoveAllComponentsOfType::__anonaab42ade0202

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 83 · function

```
UUIComponentContainer::RemoveAllComponentsOfType::__anonaab42ade0202()
```

Лямбда AST · строки 83–89

```
82 Захват лямбды — [&bModified, Self = this]
84 Если (!bModified)
86   Записывает в bModified значение true
87   Вызывает Self->Modify()
```

<a id="sym-1586596"></a>

## UUIComponentContainer::RemoveAllComponentsFor

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 102 · function

```
void UUIComponentContainer::RemoveAllComponentsFor(FName TargetName)
```

AST · строки 102–123

```
104 Объявляет — bool bModified = false;
105 Объявляет — auto UpdateModify = [&bModified, Self = this]() { if (!bModified) { bModified = true; Self->Modify(); } };
114 Цикл — for (int32 Index = Components.Num() - 1; Index >= 0; --Index)
116   Объявляет — FUIComponentTarget& Target = Components[Index];
117   Если (Target.GetTargetName() == TargetName)
119     Вызывает UpdateModify()
120     Вызывает Components.RemoveAt(Index)
```

<a id="sym-1586597"></a>

## UUIComponentContainer::RemoveAllComponentsFor::__anonaab42ade0302

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 106 · function

```
UUIComponentContainer::RemoveAllComponentsFor::__anonaab42ade0302()
```

Лямбда AST · строки 106–112

```
105 Захват лямбды — [&bModified, Self = this]
107 Если (!bModified)
109   Записывает в bModified значение true
110   Вызывает Self->Modify()
```

<a id="sym-1586598"></a>

## UUIComponentContainer::MoveComponent

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 125 · function

```
void UUIComponentContainer::MoveComponent(FName TargetName,const UClass * ComponentClassToMove,const UClass * RelativeToComponentClass,bool bMoveAfter)
```

AST · строки 125–167

```
127 Если (!ensure(!TargetName.IsNone() && ComponentClassToMove != nullptr && ComponentClassToMove != RelativeToComponentClass))
129   Завершает вызов без значения
132 Объявляет — FUIComponentTarget TargetToMove;
133 Цикл — for (int i = 0; i < Components.Num(); i++)
135   Объявляет — FUIComponentTarget& Target = Components[i];
136   Если (Target.GetTargetName() == TargetName && Target.GetComponent()->GetClass() == ComponentClassToMove)
139     Записывает в TargetToMove значение Target
141     Вызывает Modify()
142     Вызывает Components.RemoveAt(i, EAllowShrinking::No)
143     Выходит из ближайшего цикла или switch — break;
147 Если (!TargetToMove.IsValid())
149   Завершает вызов без значения
152 Объявляет — int IndexToAddTo = 0;
153 Если (RelativeToComponentClass)
155   Цикл — for (int i = 0; i < Components.Num(); i++)
157     Объявляет — FUIComponentTarget& Target = Components[i];
158     Если (Target.GetTargetName() == TargetName && Target.GetComponent()->GetClass() == RelativeToComponentClass)
161       Записывает в IndexToAddTo значение bMoveAfter ? (i+1) : i
162       Выходит из ближайшего цикла или switch — break;
166 Вызывает Components.Insert(TargetToMove, IndexToAddTo)
```

<a id="sym-1586599"></a>

## UUIComponentContainer::GetComponent

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 169 · function

```
UUIComponent * UUIComponentContainer::GetComponent(const UClass * ComponentClass,FName TargetName) const
```

AST · строки 169–180

```
171 Цикл — for (int32 Index = Components.Num() - 1; Index >= 0; --Index)
173   Объявляет — const FUIComponentTarget& Target = Components[Index];
174   Если (Target.GetTargetName() == TargetName && Target.GetComponent()->GetClass()->IsChildOf(ComponentClass))
176     Возвращает Target.GetComponent()
179 Возвращает nullptr
```

<a id="sym-1586600"></a>

## UUIComponentContainer::ForEachComponent

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 182 · function

```
void UUIComponentContainer::ForEachComponent(TFunctionRef<void (UUIComponent *)> Predicate) const
```

AST · строки 182–191

```
184 Перебор — for (const FUIComponentTarget& ComponentTarget : Components)
186   Если (UUIComponent* Component = ComponentTarget.GetComponent())
188     Вызывает Predicate(Component)
```

<a id="sym-1586601"></a>

## UUIComponentContainer::ForEachComponentTarget

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 193 · function

```
void UUIComponentContainer::ForEachComponentTarget(TFunctionRef<void (const FUIComponentTarget &)> Predicate) const
```

AST · строки 193–199

```
195 Перебор — for (const FUIComponentTarget& ComponentTarget : Components)
197   Вызывает Predicate(ComponentTarget)
```

<a id="sym-1586602"></a>

## UUIComponentContainer::InitializeComponents

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 201 · function

```
void UUIComponentContainer::InitializeComponents(const UUserWidget * UserWidget)
```

AST · строки 201–214

```
203 Перебор — for (FUIComponentTarget& ComponentTarget : Components)
205   Если (UUIComponent* Component = ComponentTarget.GetComponent())
207     Объявляет — UWidget* Widget = ComponentTarget.Resolve(UserWidget->WidgetTree);
208     Если (ensure(Widget))
210       Вызывает Component->Initialize(Widget)
```

<a id="sym-1586603"></a>

## UUIComponentContainer::IsEmpty

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 216 · function

```
bool UUIComponentContainer::IsEmpty() const
```

Возвращает результат Components.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает Components.IsEmpty()
```

<a id="sym-1586604"></a>

## UUIComponentContainer::GetPropertyNameForComponent

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 221 · function

```
FName UUIComponentContainer::GetPropertyNameForComponent(const UUIComponent * Component,const FName & TargetName)
```

AST · строки 221–224

```
223 Возвращает FName(Component->GetName() + "_" + TargetName.ToString())
```

<a id="sym-1586605"></a>

## UUIComponentContainer::RenameWidget

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 227 · function

```
void UUIComponentContainer::RenameWidget(const FName & OldName,const FName & NewName)
```

AST · строки 227–247

```
229 Объявляет — bool bModified = false;
230 Объявляет — auto UpdateModify = [&bModified, Self = this]() { if (!bModified) { bModified = true; Self->Modify(); } };
239 Перебор — for (FUIComponentTarget& Target : Components)
241   Если (Target.GetTargetName() == OldName)
243     Вызывает UpdateModify()
244     Вызывает Target.SetTargetName(NewName)
```

<a id="sym-1586606"></a>

## UUIComponentContainer::RenameWidget::__anonaab42ade0402

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 231 · function

```
UUIComponentContainer::RenameWidget::__anonaab42ade0402()
```

Лямбда AST · строки 231–237

```
230 Захват лямбды — [&bModified, Self = this]
232 Если (!bModified)
234   Записывает в bModified значение true
235   Вызывает Self->Modify()
```

<a id="sym-1586607"></a>

## UUIComponentContainer::CleanupUIComponents

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 248 · function

```
void UUIComponentContainer::CleanupUIComponents(const UWidgetTree * WidgetTree)
```

AST · строки 248–307

```
250 Если (WidgetTree)
252   Объявляет — bool bModified = false;
253   Объявляет — auto UpdateModify = [&bModified, Self = this]() { if (!bModified) { bModified = true; Self->Modify(); } };
262   Объявляет — TArray <FName, TInlineAllocator<4>> TargetNamesToRemove;
263   Цикл — for (int32 Index = Components.Num() - 1; Index >= 0; --Index)
266     Если (Components[Index].GetComponent() == nullptr)
268       Вызывает UpdateModify()
269       Вызывает Components.RemoveAt(Index)
271     Иначе
271       Если (!Components[Index].GetTargetName().IsNone())
274         Вызывает TargetNamesToRemove.AddUnique(Components[Index].GetTargetName())
279   Если (TargetNamesToRemove.Num() > 0)
281     Вызывает WidgetTree->ForEachWidget([&TargetNamesToRemove, this](TObjectPtr<UWidget> Widget) { if (Widget) { for (int32 Index = TargetNamesToRemove.Num() - 1; Index >= 0; Index--) { const FName TargetName = TargetNamesToRemove[Index]; if (TargetName == Widget->GetFName()) { TargetNamesToRemove.RemoveSingleSwap(TargetName); } } } })
297   Если (TargetNamesToRemove.Num() > 0)
299     Вызывает UpdateModify()
301     Перебор — for (FName TargetName : TargetNamesToRemove)
303       Вызывает RemoveAllComponentsFor(TargetName)
```

<a id="sym-1586608"></a>

## UUIComponentContainer::CleanupUIComponents::__anonaab42ade0502

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 254 · function

```
UUIComponentContainer::CleanupUIComponents::__anonaab42ade0502()
```

Лямбда AST · строки 254–260

```
253 Захват лямбды — [&bModified, Self = this]
255 Если (!bModified)
257   Записывает в bModified значение true
258   Вызывает Self->Modify()
```

<a id="sym-1586609"></a>

## UUIComponentContainer::CleanupUIComponents::__anonaab42ade0602

Source/Runtime/UMG/Private/Extensions/UIComponentContainer.cpp, строка 281 · function

```
UUIComponentContainer::CleanupUIComponents::__anonaab42ade0602(TObjectPtr<UWidget> Widget)
```

Лямбда AST · строки 281–293

```
281 Захват лямбды — [&TargetNamesToRemove, this]
282 Если (Widget)
284   Цикл — for (int32 Index = TargetNamesToRemove.Num() - 1; Index >= 0; Index--)
286     Объявляет — const FName TargetName = TargetNamesToRemove[Index];
287     Если (TargetName == Widget->GetFName())
289       Вызывает TargetNamesToRemove.RemoveSingleSwap(TargetName)
```

<a id="sym-1586610"></a>

## UUIComponentUserWidgetExtension::Initialize

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 14 · function

```
void UUIComponentUserWidgetExtension::Initialize()
```

AST · строки 14–19

```
16 Вызывает ensure(!bInitialized)
17 Вызывает InitializeComponents()
18 Записывает в bInitialized значение true
```

<a id="sym-1586611"></a>

## UUIComponentUserWidgetExtension::PreConstruct

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 21 · function

```
void UUIComponentUserWidgetExtension::PreConstruct(bool bIsDesignTime)
```

AST · строки 21–37

```
23 Вызывает ensure(bInitialized)
24 Вызывает Super::PreConstruct(bIsDesignTime)
26 Если (ComponentContainer)
28   Вызывает ComponentContainer->ForEachComponent([bIsDesignTime](UUIComponent* Component) { if(ensure(Component)) { Component->PreConstruct(bIsDesignTime); } } )
```

<a id="sym-1586612"></a>

## UUIComponentUserWidgetExtension::PreConstruct::__anonf569bbdb0102

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 29 · function

```
UUIComponentUserWidgetExtension::PreConstruct::__anonf569bbdb0102(UUIComponent* Component)
```

Лямбда AST · строки 29–34

```
28 Захват лямбды — [bIsDesignTime]
30 Если (ensure(Component))
32   Вызывает Component->PreConstruct(bIsDesignTime)
```

<a id="sym-1586613"></a>

## UUIComponentUserWidgetExtension::Construct

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 38 · function

```
void UUIComponentUserWidgetExtension::Construct()
```

AST · строки 38–52

```
40 Вызывает Super::Construct()
41 Если (ComponentContainer)
43   Вызывает ComponentContainer->ForEachComponent([](UUIComponent* Component) { if (ensure(Component)) { Component->Construct(); } } )
```

<a id="sym-1586614"></a>

## UUIComponentUserWidgetExtension::Construct::__anonf569bbdb0202

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 44 · function

```
UUIComponentUserWidgetExtension::Construct::__anonf569bbdb0202(UUIComponent* Component)
```

Лямбда AST · строки 44–49

```
43 Захват лямбды — []
45 Если (ensure(Component))
47   Вызывает Component->Construct()
```

<a id="sym-1586615"></a>

## UUIComponentUserWidgetExtension::Destruct

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 54 · function

```
void UUIComponentUserWidgetExtension::Destruct()
```

AST · строки 54–68

```
56 Вызывает Super::Destruct()
57 Если (ComponentContainer)
59   Вызывает ComponentContainer->ForEachComponent([](UUIComponent* Component) { if (ensure(Component)) { Component->Destruct(); } } )
```

<a id="sym-1586616"></a>

## UUIComponentUserWidgetExtension::Destruct::__anonf569bbdb0302

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 60 · function

```
UUIComponentUserWidgetExtension::Destruct::__anonf569bbdb0302(UUIComponent* Component)
```

Лямбда AST · строки 60–65

```
59 Захват лямбды — []
61 Если (ensure(Component))
63   Вызывает Component->Destruct()
```

<a id="sym-1586617"></a>

## UUIComponentUserWidgetExtension::InitializeContainer

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 70 · function

```
void UUIComponentUserWidgetExtension::InitializeContainer(UUIComponentContainer * InComponentContainer)
```

AST · строки 70–75

```
72 Вызывает check(InComponentContainer != nullptr)
73 Вызывает check(ComponentContainer == nullptr)
74 Записывает в ComponentContainer значение InComponentContainer
```

<a id="sym-1586618"></a>

## UUIComponentUserWidgetExtension::IsContainerInitialized

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 77 · function

```
bool UUIComponentUserWidgetExtension::IsContainerInitialized() const
```

Результат определяет оператор != для левого операнда ComponentContainer и правого операнда nullptr.

AST · строки 77–80

```
79 Возвращает ComponentContainer != nullptr
```

<a id="sym-1586619"></a>

## UUIComponentUserWidgetExtension::InitializeComponents

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 82 · function

```
void UUIComponentUserWidgetExtension::InitializeComponents()
```

AST · строки 82–90

```
84 Если (ComponentContainer)
86   Объявляет — const UUserWidget* UserWidget = GetUserWidget();
87   Вызывает check(UserWidget)
88   Вызывает ComponentContainer->InitializeComponents(UserWidget)
```

<a id="sym-1586620"></a>

## UUIComponentUserWidgetExtension::InitializeInEditor

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 94 · function

```
void UUIComponentUserWidgetExtension::InitializeInEditor()
```

AST · строки 94–99

```
96 Вызывает CleanupComponents()
98 Вызывает Initialize()
```

<a id="sym-1586621"></a>

## UUIComponentUserWidgetExtension::RenameWidget

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 101 · function

```
void UUIComponentUserWidgetExtension::RenameWidget(const FName & OldVarName,const FName & NewVarName)
```

AST · строки 101–107

```
103 Если (ensure(ComponentContainer))
105   Вызывает ComponentContainer->RenameWidget(OldVarName, NewVarName)
```

<a id="sym-1586622"></a>

## UUIComponentUserWidgetExtension::CreateAndAddComponent

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 110 · function

```
void UUIComponentUserWidgetExtension::CreateAndAddComponent(UUIComponent * ArchetypeComponent,FName OwnerName)
```

AST · строки 110–130

```
112 Вызывает ensure(ArchetypeComponent)
113 Вызывает ensure(ComponentContainer)
114 Если (ArchetypeComponent && ComponentContainer)
116   Вызывает ensure(ComponentContainer && ArchetypeComponent && ArchetypeComponent->HasAllFlags(RF_ArchetypeObject))
119   Вызывает RemoveComponent(ArchetypeComponent->GetClass(), OwnerName)
122   Объявляет — UObject* Outer = ComponentContainer;
123   Объявляет — UUIComponent* PreviewWidgetComponent = NewObject<UUIComponent>(Outer, ArchetypeComponent->GetClass(), NAME_None, RF_Transactional, ArchetypeComponent);
128   Вызывает ComponentContainer->AddComponent(OwnerName, PreviewWidgetComponent)
```

<a id="sym-1586623"></a>

## UUIComponentUserWidgetExtension::RemoveComponent

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 132 · function

```
void UUIComponentUserWidgetExtension::RemoveComponent(const UClass * ComponentClass,FName OwnerName)
```

AST · строки 132–138

```
134 Если (ComponentContainer)
136   Вызывает ComponentContainer->RemoveAllComponentsOfType(ComponentClass, OwnerName)
```

<a id="sym-1586624"></a>

## UUIComponentUserWidgetExtension::CleanupComponents

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 140 · function

```
void UUIComponentUserWidgetExtension::CleanupComponents()
```

AST · строки 140–147

```
142 Объявляет — const UUserWidget* UserWidget = GetUserWidget();
143 Если (UserWidget && UserWidget->WidgetTree && ComponentContainer)
145   Вызывает ComponentContainer->CleanupUIComponents(UserWidget->WidgetTree)
```

<a id="sym-1586625"></a>

## UUIComponentUserWidgetExtension::MoveComponent

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 149 · function

```
void UUIComponentUserWidgetExtension::MoveComponent(FName OwnerName,const UClass * ComponentClass,const UClass * RelativeToComponentClass,bool bMoveAfter)
```

AST · строки 149–155

```
151 Если (ComponentContainer)
153   Вызывает ComponentContainer->MoveComponent(OwnerName, ComponentClass, RelativeToComponentClass, bMoveAfter)
```

<a id="sym-1586626"></a>

## UUIComponentUserWidgetExtension::GetComponentsFor

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 159 · function

```
TArray<UUIComponent * > UUIComponentUserWidgetExtension::GetComponentsFor(UWidget * Target) const
```

AST · строки 159–174

```
161 Вызывает ensure(Target)
163 Объявляет — TArray<UUIComponent*> Components;
164 Если (Target)
166   Вызывает ComponentContainer->ForEachComponent([Target, &Components](UUIComponent* Component){ if(ensure(Component) && Component->GetOwner() == Target) { Components.Push(Component); } })
173 Возвращает Components
```

<a id="sym-1586627"></a>

## UUIComponentUserWidgetExtension::GetComponentsFor::__anonf569bbdb0402

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 166 · function

```
UUIComponentUserWidgetExtension::GetComponentsFor::__anonf569bbdb0402(UUIComponent* Component)
```

Лямбда AST · строки 166–171

```
166 Захват лямбды — [Target, &Components]
167 Если (ensure(Component) && Component->GetOwner() == Target)
169   Вызывает Components.Push(Component)
```

<a id="sym-1586628"></a>

## UUIComponentUserWidgetExtension::GetComponent

Source/Runtime/UMG/Private/Extensions/UIComponentUserWidgetExtension.cpp, строка 176 · function

```
UUIComponent * UUIComponentUserWidgetExtension::GetComponent(const UClass * ComponentClass,FName OwnerName) const
```

AST · строки 176–180

```
178 Вызывает check(ComponentContainer)
179 Возвращает ComponentContainer->GetComponent(ComponentClass, OwnerName)
```

<a id="sym-1586629"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::DuplicateContainer

Source/Runtime/UMG/Private/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.cpp, строка 16 · function

```
UUIComponentContainer * UUIComponentWidgetBlueprintGeneratedClassExtension::DuplicateContainer(UUserWidget * UserWidget) const
```

AST · строки 16–32

```
18 Вызывает check(ComponentContainer)
19 Вызывает check(!ComponentContainer->IsEmpty())
21 Объявляет — UObject* Outer = UserWidget;
24 Объявляет — UUIComponentContainer* NewContainer = NewObject<UUIComponentContainer>(Outer, ComponentContainer->GetClass(), NAME_None, RF_Transactional, ComponentContainer, false);
31 Возвращает NewContainer
```

<a id="sym-1586630"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::VerifyContainer

Source/Runtime/UMG/Private/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.cpp, строка 34 · function

```
bool UUIComponentWidgetBlueprintGeneratedClassExtension::VerifyContainer(const UUserWidget * UserWidget) const
```

AST · строки 34–58

```
36 Если (const UUIComponentUserWidgetExtension* UserWidgetExtension = UserWidget->GetExtension<UUIComponentUserWidgetExtension>())
38   Объявляет — TArray<FUIComponentTarget> Components;
39   Вызывает ComponentContainer->ForEachComponentTarget([&Components](const FUIComponentTarget& ComponentTarget){ Components.Push(ComponentTarget); })
43   Цикл с условием — while(Components.Num() > 0)
45     Объявляет — const FUIComponentTarget& Target = Components[Components.Num()-1];
46     Если (!UserWidgetExtension->GetComponent(Target.GetComponent()->GetClass(), Target.GetTargetName()))
48       Возвращает false
50     Иначе
52       Вызывает Components.RemoveAt(Components.Num()-1)
55   Возвращает true
57 Возвращает false
```

<a id="sym-1586631"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::VerifyContainer::__anon6a5852f60102

Source/Runtime/UMG/Private/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.cpp, строка 39 · function

```
UUIComponentWidgetBlueprintGeneratedClassExtension::VerifyContainer::__anon6a5852f60102(const FUIComponentTarget& ComponentTarget)
```

Лямбда AST · строки 39–41

```
39 Захват лямбды — [&Components]
40 Вызывает Components.Push(ComponentTarget)
```

<a id="sym-1586632"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::InitializeInEditor

Source/Runtime/UMG/Private/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.cpp, строка 62 · function

```
void UUIComponentWidgetBlueprintGeneratedClassExtension::InitializeInEditor(UUserWidget * UserWidget)
```

Передаёт управление Initialize с аргументами UserWidget. Сам вызов записан как отдельная инструкция.

AST · строки 62–66

```
65 Вызывает Initialize(UserWidget)
```

<a id="sym-1586633"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::VerifyAllWidgetsExists

Source/Runtime/UMG/Private/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.cpp, строка 68 · function

```
bool UUIComponentWidgetBlueprintGeneratedClassExtension::VerifyAllWidgetsExists(const UWidgetTree * WidgetTree) const
```

AST · строки 68–84

```
70 Объявляет — TSet<FName> Targets;
71 Вызывает ComponentContainer->ForEachComponentTarget([&Targets](const FUIComponentTarget& ComponentTarget){ Targets.FindOrAdd(ComponentTarget.GetTargetName()); })
75 Перебор — for (FName& WidgetName : Targets)
77   Если (WidgetTree->FindWidget(WidgetName))
79     Переходит к следующей итерации — continue;
81   Возвращает false
83 Возвращает true
```

<a id="sym-1586634"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::VerifyAllWidgetsExists::__anon6a5852f60202

Source/Runtime/UMG/Private/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.cpp, строка 71 · function

```
UUIComponentWidgetBlueprintGeneratedClassExtension::VerifyAllWidgetsExists::__anon6a5852f60202(const FUIComponentTarget& ComponentTarget)
```

Лямбда AST · строки 71–73

```
71 Захват лямбды — [&Targets]
72 Вызывает Targets.FindOrAdd(ComponentTarget.GetTargetName())
```

<a id="sym-1586635"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::InitializeContainer

Source/Runtime/UMG/Private/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.cpp, строка 87 · function

```
void UUIComponentWidgetBlueprintGeneratedClassExtension::InitializeContainer(UUIComponentContainer * InComponentContainer)
```

AST · строки 87–92

```
89 Вызывает check(InComponentContainer != nullptr)
90 Вызывает check(ComponentContainer == nullptr)
91 Записывает в ComponentContainer значение InComponentContainer
```

<a id="sym-1586636"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::Initialize

Source/Runtime/UMG/Private/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.cpp, строка 94 · function

```
void UUIComponentWidgetBlueprintGeneratedClassExtension::Initialize(UUserWidget * UserWidget)
```

AST · строки 94–108

```
96 Объявляет — UUIComponentUserWidgetExtension* UserWidgetExtension = UserWidget->GetExtension<UUIComponentUserWidgetExtension>();
97 Если (!UserWidgetExtension)
99   Записывает в UserWidgetExtension значение UserWidget->AddExtension<UUIComponentUserWidgetExtension>()
104 Если (!UserWidgetExtension->IsContainerInitialized())
106   Вызывает UserWidgetExtension->InitializeContainer(DuplicateContainer(UserWidget))
```

<a id="sym-1586637"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::PreConstruct

Source/Runtime/UMG/Private/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.cpp, строка 111 · function

```
void UUIComponentWidgetBlueprintGeneratedClassExtension::PreConstruct(UUserWidget * UserWidget,bool IsDesignTime)
```

AST · строки 111–149

```
116 Объявляет — UUIComponentUserWidgetExtension* UserWidgetExtension = UserWidget->GetExtension<UUIComponentUserWidgetExtension>();
117 Если (!UserWidgetExtension)
119   Записывает в UserWidgetExtension значение UserWidget->AddExtension<UUIComponentUserWidgetExtension>()
120   Вызывает UserWidgetExtension->InitializeContainer(DuplicateContainer(UserWidget))
122 Иначе
124   Если (UserWidget != UserWidgetExtension->GetOuterUUserWidget())
126     Вызывает UserWidgetExtension->Rename(nullptr, UserWidget)
130 Если (!IsDesignTime)
133   Вызывает ComponentContainer->ForEachComponentTarget([UserWidgetExtension, UserWidget](const FUIComponentTarget& ComponentTarget) { FName ComponentPropertyName = UUIComponentContainer::GetPropertyNameForComponent(ComponentTarget.GetComponent(), ComponentTarget.GetTargetName()); FObjectPropertyBase* FoundPanelObjectProperty = FindFProperty<FObjectPropertyBase>(UserWidget->GetClass(), ComponentPropertyName); bool bValidPanelObject = FoundPanelObjectProperty && FoundPanelObjectProperty->PropertyClass->IsChildOf(UUIComponent::StaticClass()); if (ensureAlwaysMsgf(bValidPanelObject, TEXT("The compiler should have added the property"))) { if (ensure(FoundPanelObjectProperty->PropertyClass == ComponentTarget.GetComponent()->GetClass())) { UUIComponent* UserWidgetComponent = UserWidgetExtension->GetComponent(FoundPanelObjectProperty->PropertyClass, ComponentTarget.GetTargetName()); FoundPanelObjectProperty->SetObjectPropertyValue_InContainer(UserWidget, UserWidgetComponent); } } })
```

<a id="sym-1586638"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::PreConstruct::__anon6a5852f60302

Source/Runtime/UMG/Private/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.cpp, строка 133 · function

```
UUIComponentWidgetBlueprintGeneratedClassExtension::PreConstruct::__anon6a5852f60302(const FUIComponentTarget& ComponentTarget)
```

Лямбда AST · строки 133–146

```
133 Захват лямбды — [UserWidgetExtension, UserWidget]
134 Объявляет — FName ComponentPropertyName = UUIComponentContainer::GetPropertyNameForComponent(ComponentTarget.GetComponent(), ComponentTarget.GetTargetName());
136 Объявляет — FObjectPropertyBase* FoundPanelObjectProperty = FindFProperty<FObjectPropertyBase>(UserWidget->GetClass(), ComponentPropertyName);
137 Объявляет — bool bValidPanelObject = FoundPanelObjectProperty && FoundPanelObjectProperty->PropertyClass->IsChildOf(UUIComponent::StaticClass());
138 Если (ensureAlwaysMsgf(bValidPanelObject, TEXT("The compiler should have added the property")))
140   Если (ensure(FoundPanelObjectProperty->PropertyClass == ComponentTarget.GetComponent()->GetClass()))
142     Объявляет — UUIComponent* UserWidgetComponent = UserWidgetExtension->GetComponent(FoundPanelObjectProperty->PropertyClass, ComponentTarget.GetTargetName());
143     Вызывает FoundPanelObjectProperty->SetObjectPropertyValue_InContainer(UserWidget, UserWidgetComponent)
```

<a id="sym-1586639"></a>

## UIComponent::Private::FindNearestUserWidget

Source/Runtime/UMG/Private/Extensions/UIComponents/NavigationUIComponent.cpp, строка 15 · function

```
UUserWidget * UIComponent::Private::FindNearestUserWidget(TWeakPtr<SWidget> Widget)
```

AST · строки 15–27

```
17 Объявляет — TSharedPtr<SWidget> PinnedWidget = Widget.Pin();
18 Цикл с условием — while (PinnedWidget.IsValid())
20   Если (PinnedWidget->GetWidgetClass().GetWidgetType() == SObjectWidget::StaticWidgetClass().GetWidgetType())
22     Возвращает StaticCastSharedPtr<SObjectWidget>(PinnedWidget)->GetWidgetObject()
24   Записывает в PinnedWidget значение PinnedWidget->GetParentWidget()
26 Возвращает nullptr
```

<a id="sym-1586640"></a>

## UIComponent::Private::FindUMGWidget

Source/Runtime/UMG/Private/Extensions/UIComponents/NavigationUIComponent.cpp, строка 29 · function

```
UWidget * UIComponent::Private::FindUMGWidget(TWeakPtr<SWidget> Widget)
```

AST · строки 29–70

```
31 Объявляет — UUserWidget* OwningUserWidget = FindNearestUserWidget(Widget);
32 Если (OwningUserWidget == nullptr || OwningUserWidget->WidgetTree == nullptr)
34   Возвращает nullptr
37 Объявляет — UWidget* NearestUMGWidget = nullptr;
38 Объявляет — int32 NearestUMGWidgetDistance = INT32_MAX;
40 Вызывает OwningUserWidget->WidgetTree->ForEachWidgetUntil([Widget, &NearestUMGWidget, &NearestUMGWidgetDistance](UWidget* UMGWidget) { if (NearestUMGWidget == nullptr) { NearestUMGWidget = UMGWidget; } else { int32 UMGWidgetDistance = 0; TSharedPtr<SWidget> PinnedWidget = Widget.Pin(); while (PinnedWidget.IsValid()) { if (UMGWidget->GetCachedWidget() == PinnedWidget && UMGWidgetDistance < NearestUMGWidgetDistance) { NearestUMGWidget = UMGWidget; NearestUMGWidgetDistance = UMGWidgetDistance; //break widget search if can not find closer widget return NearestUMGWidgetDistance != 0; } ++UMGWidgetDistance; PinnedWidget = PinnedWidget->GetParentWidget(); } } // Stop searching when slate widget is found return UMGWidget->GetCachedWidget() != Widget; })
69 Возвращает NearestUMGWidget
```

<a id="sym-1586641"></a>

## UIComponent::Private::FindUMGWidget::__anon5b7d0f7e0102

Source/Runtime/UMG/Private/Extensions/UIComponents/NavigationUIComponent.cpp, строка 40 · function

```
UIComponent::Private::FindUMGWidget::__anon5b7d0f7e0102(UWidget* UMGWidget)
```

Лямбда AST · строки 40–67

```
40 Захват лямбды — [Widget, &NearestUMGWidget, &NearestUMGWidgetDistance]
41 Если (NearestUMGWidget == nullptr)
43   Записывает в NearestUMGWidget значение UMGWidget
45 Иначе
47   Объявляет — int32 UMGWidgetDistance = 0;
49   Объявляет — TSharedPtr<SWidget> PinnedWidget = Widget.Pin();
50   Цикл с условием — while (PinnedWidget.IsValid())
52     Если (UMGWidget->GetCachedWidget() == PinnedWidget && UMGWidgetDistance < NearestUMGWidgetDistance)
54       Записывает в NearestUMGWidget значение UMGWidget
55       Записывает в NearestUMGWidgetDistance значение UMGWidgetDistance
58       Возвращает NearestUMGWidgetDistance != 0
61     Операция — ++UMGWidgetDistance
62     Записывает в PinnedWidget значение PinnedWidget->GetParentWidget()
66 Возвращает UMGWidget->GetCachedWidget() != Widget
```

<a id="sym-1586642"></a>

## UNavigationUIComponent::OnConstruct

Source/Runtime/UMG/Private/Extensions/UIComponents/NavigationUIComponent.cpp, строка 73 · function

```
void UNavigationUIComponent::OnConstruct()
```

AST · строки 73–107

```
75 Объявляет — TWeakObjectPtr<UWidget> OwningWidget = GetOwner();
76 Если (!ensure(OwningWidget.IsValid()))
78   Завершает вызов без значения
81 Объявляет — UUserWidget* OwningUserWidget = OwningWidget->GetTypedOuter<UUserWidget>();
82 Если (!ensure(OwningUserWidget))
84   Завершает вызов без значения
89 Объявляет — FScriptDelegate EnteredDelegate;
90 Вызывает EnteredDelegate.BindUFunction(OwningUserWidget, OnNavigationEntered)
91 Вызывает OnNavigationEnteredDelegate.AddUnique(EnteredDelegate)
93 Объявляет — FScriptDelegate ExitedDelegate;
94 Вызывает ExitedDelegate.BindUFunction(OwningUserWidget, OnNavigationExited)
95 Вызывает OnNavigationExitedDelegate.AddUnique(ExitedDelegate)
97 Объявляет — TSharedPtr<SWidget> Content = OwningUserWidget->GetCachedWidget();
98 Если (!Content.IsValid())
100   Завершает вызов без значения
103 Записывает в NavigationTransitionMetadata значение MakeShared<FNavigationTransitionMetadata>()
104 Вызывает NavigationTransitionMetadata->OnNavigationTransition.BindUObject(this, &UNavigationUIComponent::HandleNavigationTransition)
106 Вызывает Content->AddMetadata(NavigationTransitionMetadata.ToSharedRef())
```

<a id="sym-1586643"></a>

## UNavigationUIComponent::OnDestruct

Source/Runtime/UMG/Private/Extensions/UIComponents/NavigationUIComponent.cpp, строка 109 · function

```
void UNavigationUIComponent::OnDestruct()
```

AST · строки 109–113

```
111 Вызывает OnNavigationEnteredDelegate.Clear()
112 Вызывает OnNavigationExitedDelegate.Clear()
```

<a id="sym-1586644"></a>

## UNavigationUIComponent::OnGraphRenamed

Source/Runtime/UMG/Private/Extensions/UIComponents/NavigationUIComponent.cpp, строка 115 · function

```
void UNavigationUIComponent::OnGraphRenamed(UEdGraph * Graph,const FName & OldName,const FName & NewName)
```

AST · строки 115–125

```
117 Если (OnNavigationEntered == OldName)
119   Записывает в OnNavigationEntered значение NewName
121 Если (OnNavigationExited == OldName)
123   Записывает в OnNavigationExited значение NewName
```

<a id="sym-1586645"></a>

## UNavigationUIComponent::HandleNavigationTransition

Source/Runtime/UMG/Private/Extensions/UIComponents/NavigationUIComponent.cpp, строка 127 · function

```
void UNavigationUIComponent::HandleNavigationTransition(const FNavigationTransition & NavigationTransition)
```

AST · строки 127–147

```
131 Объявляет — UWidget* OldUMGWidget = UIComponent::Private::FindUMGWidget(NavigationTransition.OldFocusedWidget);
132 Объявляет — UWidget* NewUMGWidget = UIComponent::Private::FindUMGWidget(NavigationTransition.NewFocusedWidget);
134 Выбор ветви — switch (NavigationTransition.Direction)
136   Ветка ENavigationTransitionDirection::Incoming
138     Вызывает OnNavigationEnteredDelegate.Broadcast(NavigationTransition.Type, OldUMGWidget, NewUMGWidget)
139     Выходит из ближайшего цикла или switch — break;
141   Ветка ENavigationTransitionDirection::Outgoing
143     Вызывает OnNavigationExitedDelegate.Broadcast(NavigationTransition.Type, OldUMGWidget, NewUMGWidget)
144     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1586646"></a>

## SlateMeshToSlateRenderData

Source/Runtime/UMG/Private/Slate/SMeshWidget.cpp, строка 20 · function

```
void SlateMeshToSlateRenderData(const USlateVectorArtData & DataSource,TArray<FSlateVertex> & OutSlateVerts,TArray<SlateIndex> & OutIndexes)
```

AST · строки 20–72

```
26 Объявляет — const TArray<uint32>& IndexDataSource = DataSource.GetIndexData();
27 Объявляет — const int32 NumIndexes = IndexDataSource.Num();
28 Вызывает OutIndexes.Empty()
29 Вызывает OutIndexes.Reserve(NumIndexes)
30 Цикл — for (int32 i = 0; i < NumIndexes; ++i)
32   Вызывает OutIndexes.Add(IndexDataSource[i])
38 Объявляет — const TArray<FSlateMeshVertex> VertexDataSource = DataSource.GetVertexData();
39 Объявляет — const uint32 NumVerts = VertexDataSource.Num();
40 Вызывает OutSlateVerts.Empty()
41 Вызывает OutSlateVerts.Reserve(NumVerts)
43 Цикл — for (uint32 i = 0; i < NumVerts; ++i)
45   Объявляет — const FSlateMeshVertex& SourceVertex = VertexDataSource[i];
46   Объявляет — FSlateVertex& NewVert = OutSlateVerts[OutSlateVerts.AddUninitialized()];
50   Записывает в NewVert.Position[0] значение SourceVertex.Position.X
51   Записывает в NewVert.Position[1] значение SourceVertex.Position.Y
56   Записывает в NewVert.Color значение SourceVertex.Color
61   Записывает в NewVert.TexCoords[0] значение SourceVertex.UV0.X
62   Записывает в NewVert.TexCoords[1] значение SourceVertex.UV0.Y
64   Записывает в NewVert.TexCoords[2] значение SourceVertex.UV1.X
65   Записывает в NewVert.TexCoords[3] значение SourceVertex.UV1.Y
67   Записывает в NewVert.MaterialTexCoords[0] значение SourceVertex.UV2.X
68   Записывает в NewVert.MaterialTexCoords[1] значение SourceVertex.UV2.Y
```

<a id="sym-1586647"></a>

## SMeshWidget::Construct

Source/Runtime/UMG/Private/Slate/SMeshWidget.cpp, строка 76 · function

```
void SMeshWidget::Construct(const FArguments & Args)
```

AST · строки 76–82

```
78 Если (Args._MeshData != nullptr)
80   Вызывает AddMesh(*Args._MeshData)
```

<a id="sym-1586648"></a>

## SMeshWidget::AddMesh

Source/Runtime/UMG/Private/Slate/SMeshWidget.cpp, строка 85 · function

```
uint32 SMeshWidget::AddMesh(USlateVectorArtData & InMeshData)
```

AST · строки 85–98

```
87 Вызывает InMeshData.EnsureValidData()
89 Объявляет — FRenderData& NewRenderData = RenderData[RenderData.Add(FRenderData())];
90 Объявляет — UMaterialInterface* MaterialFromMesh = InMeshData.GetMaterial();
91 Если (MaterialFromMesh != nullptr)
93   Записывает в NewRenderData.Brush значение MakeShareable(new FSlateMaterialBrush(*MaterialFromMesh, DontCare))
94   Записывает в NewRenderData.RenderingResourceHandle значение FSlateApplication::Get().GetRenderer()->GetResourceHandle( *NewRenderData.Brush )
96 Вызывает SlateMeshToSlateRenderData(InMeshData, NewRenderData.VertexData, NewRenderData.IndexData)
97 Возвращает RenderData.Num()-1
```

<a id="sym-1586649"></a>

## SMeshWidget::AddMeshWithInstancing

Source/Runtime/UMG/Private/Slate/SMeshWidget.cpp, строка 100 · function

```
uint32 SMeshWidget::AddMeshWithInstancing(USlateVectorArtData & InMeshData,int32 InitialBufferSize)
```

AST · строки 100–105

```
102 Объявляет — const uint32 NewMeshId = AddMesh(InMeshData);
103 Вызывает EnableInstancing(NewMeshId, InitialBufferSize)
104 Возвращает NewMeshId
```

<a id="sym-1586650"></a>

## SMeshWidget::ConvertToMID

Source/Runtime/UMG/Private/Slate/SMeshWidget.cpp, строка 108 · function

```
UMaterialInstanceDynamic * SMeshWidget::ConvertToMID(uint32 MeshId)
```

AST · строки 108–126

```
110 Объявляет — FRenderData& MeshRenderData = RenderData[MeshId];
111 Объявляет — UObject* ResourceObject = MeshRenderData.Brush->GetResourceObject();
112 Объявляет — UMaterialInterface* Material = Cast<UMaterialInterface>(ResourceObject);
114 Объявляет — UMaterialInstanceDynamic* ExistingMID = Cast<UMaterialInstanceDynamic>(Material);
115 Если (ExistingMID == nullptr)
117   Объявляет — UMaterialInstanceDynamic* NewMID = UMaterialInstanceDynamic::Create(Material, nullptr);
118   Вызывает MeshRenderData.Brush->SetResourceObject(NewMID)
119   Записывает в MeshRenderData.RenderingResourceHandle значение FSlateApplication::Get().GetRenderer()->GetResourceHandle(*MeshRenderData.Brush)
120   Возвращает NewMID
122 Иначе
124   Возвращает ExistingMID
```

<a id="sym-1586651"></a>

## SMeshWidget::ClearRuns

Source/Runtime/UMG/Private/Slate/SMeshWidget.cpp, строка 129 · function

```
void SMeshWidget::ClearRuns(int32 NumRuns)
```

Передаёт управление RenderRuns.Reset с аргументами NumRuns. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает RenderRuns.Reset(NumRuns)
```

<a id="sym-1586652"></a>

## SMeshWidget::EnableInstancing

Source/Runtime/UMG/Private/Slate/SMeshWidget.cpp, строка 135 · function

```
void SMeshWidget::EnableInstancing(uint32 MeshId,int32 InitialSize)
```

AST · строки 135–141

```
137 Если (!RenderData[MeshId].PerInstanceBuffer.IsValid())
139   Записывает в RenderData[MeshId].PerInstanceBuffer значение FModuleManager::Get().GetModuleChecked<ISlateRHIRendererModule>(SlateRHIModuleName).CreateInstanceBuffer(InitialSize)
```

<a id="sym-1586653"></a>

## SMeshWidget::UpdatePerInstanceBuffer

Source/Runtime/UMG/Private/Slate/SMeshWidget.cpp, строка 143 · function

```
void SMeshWidget::UpdatePerInstanceBuffer(uint32 MeshId,FSlateInstanceBufferData & Data)
```

AST · строки 143–147

```
145 Вызывает EnableInstancing(MeshId, Data.Num() * Data.GetTypeSize())
146 Вызывает RenderData[MeshId].PerInstanceBuffer->Update(Data)
```

<a id="sym-1586654"></a>

## SMeshWidget::OnPaint

Source/Runtime/UMG/Private/Slate/SMeshWidget.cpp, строка 150 · function

```
int32 SMeshWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 150–222

```
153 Если (RenderRuns.Num() > 0)
156   Цикл — for (int RunIndex = 0; RunIndex < RenderRuns.Num(); ++RunIndex)
158     Объявляет — const FRenderRun& Run = RenderRuns[RunIndex];
159     Объявляет — const FRenderData& RunRenderData = RenderData[Run.GetMeshIndex()];
160     Если (RunRenderData.RenderingResourceHandle.IsValid() && RunRenderData.VertexData.Num() > 0 && RunRenderData.IndexData.Num() > 0 && RunRenderData.PerInstanceBuffer.IsValid())
162       Вызывает ensure(Run.GetInstanceOffset() + Run.GetNumInstances() <= RunRenderData.PerInstanceBuffer->GetNumInstances())
163       Вызывает FSlateDrawElement::MakeCustomVerts(OutDrawElements, LayerId, RunRenderData.RenderingResourceHandle, RunRenderData.VertexData, RunRenderData.IndexData, RunRenderData.PerInstanceBuffer.Get(), Run.GetInstanceOffset(), Run.GetNumInstances())
172     Иначе
174       Если ( !GUsingNullRHI )
176         Вызывает UE_LOGF(LogUMG, Warning, "SMeshWidget did not render a run because of one of these Brush: %ls, InstanceBuffer: %ls, NumVertexes: %d, NumIndexes: %d", RunRenderData.RenderingResourceHandle.IsValid() ? TEXT("valid") : TEXT("nullptr"), RunRenderData.PerInstanceBuffer.IsValid() ? TEXT("valid") : TEXT("nullptr"), RunRenderData.VertexData.Num(), RunRenderData.IndexData.Num())
185 Иначе
188   Цикл — for (int i = 0; i < RenderData.Num(); ++i)
190     Объявляет — const FRenderData& RunRenderData = RenderData[i];
191     Если (RunRenderData.RenderingResourceHandle.IsValid() && RunRenderData.VertexData.Num() > 0 && RunRenderData.IndexData.Num() > 0)
193       Если (RunRenderData.PerInstanceBuffer.IsValid())
196         Объявляет — const int32 NumInstances = RunRenderData.PerInstanceBuffer->GetNumInstances();
197         Если (NumInstances > 0)
199           Вызывает FSlateDrawElement::MakeCustomVerts(OutDrawElements, LayerId, RunRenderData.RenderingResourceHandle, RunRenderData.VertexData, RunRenderData.IndexData, RunRenderData.PerInstanceBuffer.Get(), 0, NumInstances)
202       Иначе
205         Вызывает FSlateDrawElement::MakeCustomVerts(OutDrawElements, LayerId, RunRenderData.RenderingResourceHandle, RunRenderData.VertexData, RunRenderData.IndexData, nullptr, 0, 0)
208     Иначе
210       Если ( !GUsingNullRHI )
212         Вызывает UE_LOGF(LogUMG, Warning, "SMeshWidget did not render a run because of one of these Brush: %ls, NumVertexes: %d, NumIndexes: %d", RunRenderData.RenderingResourceHandle.IsValid() ? TEXT("valid") : TEXT("nullptr"), RunRenderData.VertexData.Num(), RunRenderData.IndexData.Num())
221 Возвращает LayerId
```

<a id="sym-1586655"></a>

## SMeshWidget::ComputeDesiredSize

Source/Runtime/UMG/Private/Slate/SMeshWidget.cpp, строка 225 · function

```
FVector2D SMeshWidget::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 256,256. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает FVector2D(256,256)
```

<a id="sym-1586656"></a>

## SMeshWidget::AddReferencedObjects

Source/Runtime/UMG/Private/Slate/SMeshWidget.cpp, строка 231 · function

```
void SMeshWidget::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 231–240

```
233 Перебор — for (const FRenderData& SomeRenderData : RenderData)
235   Если (SomeRenderData.Brush.IsValid())
237     Вызывает SomeRenderData.Brush->AddReferencedObjects(Collector)
```

<a id="sym-1586657"></a>

## SMeshWidget::GetReferencerName

Source/Runtime/UMG/Private/Slate/SMeshWidget.cpp, строка 243 · function

```
FString SMeshWidget::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SMeshWidget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает TEXT("SMeshWidget")
```

<a id="sym-1586658"></a>

## SMeshWidget::PushUpdate

Source/Runtime/UMG/Private/Slate/SMeshWidget.cpp, строка 248 · function

```
void SMeshWidget::PushUpdate(uint32 VectorArtId,SMeshWidget & Widget,const FVector2D & Position,float Scale,uint32 BaseAddress)
```

AST · строки 248–251

```
250 Вызывает PushUpdate(VectorArtId, Widget, Position, Scale, static_cast<float>(BaseAddress))
```

<a id="sym-1586659"></a>

## SMeshWidget::PushUpdate

Source/Runtime/UMG/Private/Slate/SMeshWidget.cpp, строка 253 · function

```
void SMeshWidget::PushUpdate(uint32 VectorArtId,SMeshWidget & Widget,const FVector2D & Position,float Scale,float OptionalFloat)
```

AST · строки 253–265

```
255 Объявляет — FSlateVectorArtInstanceData Data;
256 Вызывает Data.SetPosition(Position)
257 Вызывает Data.SetScale(Scale)
258 Вызывает Data.SetBaseAddress(OptionalFloat)
261 Объявляет — FSlateInstanceBufferData PerInstanceData;
262 Вызывает PerInstanceData.Add((FVector4f)Data.GetData())
263 Вызывает Widget.UpdatePerInstanceBuffer(VectorArtId, PerInstanceData)
```

<a id="sym-1586660"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 12 · function

```
SLATE_IMPLEMENT_WIDGET(SObjectWidget)
```

Границы Ctags · строки 12–15

```
14 Пустое тело функции.
```

<a id="sym-1586661"></a>

## SObjectWidget::Construct

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 17 · function

```
void SObjectWidget::Construct(const FArguments & InArgs,UUserWidget * InWidgetObject)
```

AST · строки 17–38

```
19 Записывает в WidgetObject значение InWidgetObject
21 Операция — ChildSlot [ InArgs._Content.Widget ]
27 Вызывает SetCanTick(false)
29 Если (WidgetObject)
31   Ветка препроцессора — #if SLATE_VERBOSE_NAMED_EVENTS
32     Записывает в DebugName значение WidgetObject->GetFullName()
33     Записывает в DebugPaintEventName значение DebugName + TEXT("_Paint")
34     Записывает в DebugTickEventName значение DebugName + TEXT("_Tick")
36   Вызывает WidgetObject->UpdateCanTick()
```

<a id="sym-1586662"></a>

## SObjectWidget::SObjectWidget

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 40 · prototype

```
SObjectWidget::SObjectWidget()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1586663"></a>

## SObjectWidget::~SObjectWidget

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 42 · function

```
SObjectWidget::~SObjectWidget()
```

AST · строки 42–53

```
44 Ветка препроцессора — #if SLATE_VERBOSE_NAMED_EVENTS && !WITH_EDITOR
46   Если (!WidgetObject || !WidgetObject->IsDesignTime())
48     Вызывает ensureMsgf(GExitPurge || !IsGarbageCollecting(), TEXT("SObjectWidget for '%s' destroyed while collecting garbage.  This can lead to multiple GCs being required to cleanup the object.  Possible causes might be,\n1) ReleaseSlateResources not being implemented for the owner of this pointer.\n2) You may just be holding onto some slate pointers on an actor that don't get reset until the actor is Garbage Collected.  You should avoid doing this, and instead reset those references when the actor is Destroyed."), *DebugName)
52 Вызывает ResetWidget()
```

<a id="sym-1586664"></a>

## SObjectWidget::ResetWidget

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 55 · function

```
void SObjectWidget::ResetWidget()
```

AST · строки 55–86

```
57 Если ( UObjectInitialized() && WidgetObject )
59   Вызывает UnregisterGCObject()
61   Если ( CanRouteEvent() )
63     Вызывает WidgetObject->NativeDestruct()
70   Объявляет — const bool bReleaseChildren = true;
71   Вызывает WidgetObject->ReleaseSlateResources(bReleaseChildren)
73   Записывает в WidgetObject значение nullptr
75   Ветка препроцессора — #if SLATE_VERBOSE_NAMED_EVENTS
76     Записывает в DebugTickEventName значение TEXT("")
77     Записывает в DebugPaintEventName значение TEXT("")
82 Операция — ChildSlot [ SNullWidget::NullWidget ]
```

<a id="sym-1586665"></a>

## SObjectWidget::GetReferencerName

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 88 · function

```
FString SObjectWidget::GetReferencerName() const
```

AST · строки 88–102

```
90 Объявляет — TStringBuilder<512> Builder;
91 Операция — Builder << TEXT("SObjectWidget(")
92 Если (WidgetObject)
94   Операция — Builder << WidgetObject->GetFName()
96 Иначе
98   Операция — Builder << TEXT("nullptr")
100 Операция — Builder << TEXT(")")
101 Возвращает Builder.ToString()
```

<a id="sym-1586666"></a>

## SObjectWidget::AddReferencedObjects

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 104 · function

```
void SObjectWidget::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddStableReference с аргументами &WidgetObject. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает Collector.AddStableReference(&WidgetObject)
```

<a id="sym-1586667"></a>

## SObjectWidget::SetPadding

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 109 · function

```
void SObjectWidget::SetPadding(const TAttribute<FMargin> & InMargin)
```

Передаёт управление ChildSlot.Padding с аргументами InMargin. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает ChildSlot.Padding(InMargin)
```

<a id="sym-1586668"></a>

## SObjectWidget::Tick

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 114 · function

```
void SObjectWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 114–130

```
117 Ветка препроцессора — #if SLATE_VERBOSE_NAMED_EVENTS
118   Вызывает SCOPED_NAMED_EVENT_FSTRING(DebugTickEventName, FColor::Turquoise)
119   Вызывает CSV_SCOPED_TIMING_STAT(Slate, SObjectWidget_Tick)
122 Ветка препроцессора — #if WITH_VERY_VERBOSE_SLATE_STATS
123   Объявляет — FScopeCycleCounterUObject NativeFunctionScope(WidgetObject);
126 Если ( CanRouteEvent() )
128   Вызывает WidgetObject->NativeTick(AllottedGeometry, InDeltaTime)
```

<a id="sym-1586669"></a>

## SObjectWidget::OnPaint

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 132 · function

```
int32 SObjectWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 132–150

```
134 Ветка препроцессора — #if SLATE_VERBOSE_NAMED_EVENTS
135   Вызывает SCOPED_NAMED_EVENT_FSTRING(DebugPaintEventName, FColor::Silver)
138 Ветка препроцессора — #if WITH_VERY_VERBOSE_SLATE_STATS
139   Объявляет — FScopeCycleCounterUObject NativeFunctionScope(WidgetObject);
142 Объявляет — int32 MaxLayer = SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
144 Если ( CanRoutePaint() )
146   Возвращает WidgetObject->NativePaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, MaxLayer, InWidgetStyle, bParentEnabled)
149 Возвращает MaxLayer
```

<a id="sym-1586670"></a>

## SObjectWidget::ComputeDesiredSize

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 152 · function

```
FVector2D SObjectWidget::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 152–163

```
154 Объявляет — const FVector2D BaseDesiredSize = SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier);
156 Если (WidgetObject)
158   Объявляет — const FVector2D MinimumDesiredSize = WidgetObject->GetMinimumDesiredSize();
159   Возвращает FVector2D::Max(BaseDesiredSize, MinimumDesiredSize)
162 Возвращает BaseDesiredSize
```

<a id="sym-1586671"></a>

## SObjectWidget::IsInteractable

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 165 · function

```
bool SObjectWidget::IsInteractable() const
```

AST · строки 165–173

```
167 Если ( CanRouteEvent() )
169   Возвращает WidgetObject->NativeIsInteractable()
172 Возвращает false
```

<a id="sym-1586672"></a>

## SObjectWidget::SupportsKeyboardFocus

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 175 · function

```
bool SObjectWidget::SupportsKeyboardFocus() const
```

AST · строки 175–183

```
177 Если ( CanRouteEvent() )
179   Возвращает WidgetObject->NativeSupportsKeyboardFocus()
182 Возвращает false
```

<a id="sym-1586673"></a>

## SObjectWidget::OnFocusReceived

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 185 · function

```
FReply SObjectWidget::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 185–193

```
187 Если ( CanRouteEvent() )
189   Возвращает WidgetObject->NativeOnFocusReceived( MyGeometry, InFocusEvent )
192 Возвращает FReply::Unhandled()
```

<a id="sym-1586674"></a>

## SObjectWidget::OnFocusLost

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 195 · function

```
void SObjectWidget::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 195–201

```
197 Если ( CanRouteEvent() )
199   Вызывает WidgetObject->NativeOnFocusLost( InFocusEvent )
```

<a id="sym-1586675"></a>

## SObjectWidget::OnFocusChanging

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 203 · function

```
void SObjectWidget::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 203–209

```
205 Если ( CanRouteEvent() )
207   Вызывает WidgetObject->NativeOnFocusChanging(PreviousFocusPath, NewWidgetPath, InFocusEvent)
```

<a id="sym-1586676"></a>

## SObjectWidget::OnKeyChar

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 211 · function

```
FReply SObjectWidget::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

AST · строки 211–219

```
213 Если ( CanRouteEvent() )
215   Возвращает WidgetObject->NativeOnKeyChar( MyGeometry, InCharacterEvent )
218 Возвращает FReply::Unhandled()
```

<a id="sym-1586677"></a>

## SObjectWidget::OnPreviewKeyDown

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 221 · function

```
FReply SObjectWidget::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 221–229

```
223 Если ( CanRouteEvent() )
225   Возвращает WidgetObject->NativeOnPreviewKeyDown( MyGeometry, InKeyEvent )
228 Возвращает FReply::Unhandled()
```

<a id="sym-1586678"></a>

## SObjectWidget::OnKeyDown

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 231 · function

```
FReply SObjectWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 231–245

```
233 Если ( CanRouteEvent() )
235   Объявляет — FReply Result = WidgetObject->NativeOnKeyDown( MyGeometry, InKeyEvent );
236   Если ( !Result.IsEventHandled() )
238     Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
241   Возвращает Result
244 Возвращает FReply::Unhandled()
```

<a id="sym-1586679"></a>

## SObjectWidget::OnKeyUp

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 247 · function

```
FReply SObjectWidget::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 247–261

```
249 Если ( CanRouteEvent() )
251   Объявляет — FReply Result = WidgetObject->NativeOnKeyUp(MyGeometry, InKeyEvent);
252   Если ( !Result.IsEventHandled() )
254     Возвращает SCompoundWidget::OnKeyUp(MyGeometry, InKeyEvent)
257   Возвращает Result
260 Возвращает FReply::Unhandled()
```

<a id="sym-1586680"></a>

## SObjectWidget::OnAnalogValueChanged

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 263 · function

```
FReply SObjectWidget::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 263–277

```
265 Если ( CanRouteEvent() )
267   Объявляет — FReply Result = WidgetObject->NativeOnAnalogValueChanged(MyGeometry, InAnalogInputEvent);
268   Если ( !Result.IsEventHandled() )
270     Возвращает SCompoundWidget::OnAnalogValueChanged(MyGeometry, InAnalogInputEvent)
273   Возвращает Result
276 Возвращает FReply::Unhandled()
```

<a id="sym-1586681"></a>

## SObjectWidget::OnMouseButtonDown

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 279 · function

```
FReply SObjectWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 279–287

```
281 Если ( CanRouteEvent() )
283   Возвращает WidgetObject->NativeOnMouseButtonDown( MyGeometry, MouseEvent )
286 Возвращает FReply::Unhandled()
```

<a id="sym-1586682"></a>

## SObjectWidget::OnPreviewMouseButtonDown

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 289 · function

```
FReply SObjectWidget::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 289–297

```
291 Если ( CanRouteEvent() )
293   Возвращает WidgetObject->NativeOnPreviewMouseButtonDown( MyGeometry, MouseEvent )
296 Возвращает FReply::Unhandled()
```

<a id="sym-1586683"></a>

## SObjectWidget::OnMouseButtonUp

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 299 · function

```
FReply SObjectWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 299–307

```
301 Если ( CanRouteEvent() )
303   Возвращает WidgetObject->NativeOnMouseButtonUp( MyGeometry, MouseEvent )
306 Возвращает FReply::Unhandled()
```

<a id="sym-1586684"></a>

## SObjectWidget::OnMouseMove

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 309 · function

```
FReply SObjectWidget::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 309–317

```
311 Если ( CanRouteEvent() )
313   Возвращает WidgetObject->NativeOnMouseMove( MyGeometry, MouseEvent )
316 Возвращает FReply::Unhandled()
```

<a id="sym-1586685"></a>

## SObjectWidget::OnMouseEnter

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 319 · function

```
void SObjectWidget::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 319–328

```
322 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
324 Если ( CanRouteEvent() )
326   Вызывает WidgetObject->NativeOnMouseEnter( MyGeometry, MouseEvent )
```

<a id="sym-1586686"></a>

## SObjectWidget::OnMouseLeave

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 330 · function

```
void SObjectWidget::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 330–339

```
333 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
335 Если ( CanRouteEvent() )
337   Вызывает WidgetObject->NativeOnMouseLeave( MouseEvent )
```

<a id="sym-1586687"></a>

## SObjectWidget::OnMouseWheel

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 341 · function

```
FReply SObjectWidget::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 341–349

```
343 Если ( CanRouteEvent() )
345   Возвращает WidgetObject->NativeOnMouseWheel( MyGeometry, MouseEvent )
348 Возвращает FReply::Unhandled()
```

<a id="sym-1586688"></a>

## SObjectWidget::OnCursorQuery

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 351 · function

```
FCursorReply SObjectWidget::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 351–359

```
353 Если ( CanRouteEvent() )
355   Возвращает WidgetObject->NativeOnCursorQuery( MyGeometry, CursorEvent )
358 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1586689"></a>

## SObjectWidget::OnMouseButtonDoubleClick

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 361 · function

```
FReply SObjectWidget::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 361–369

```
363 Если ( CanRouteEvent() )
365   Возвращает WidgetObject->NativeOnMouseButtonDoubleClick( MyGeometry, MouseEvent )
368 Возвращает FReply::Unhandled()
```

<a id="sym-1586690"></a>

## SObjectWidget::OnDragDetected

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 371 · function

```
FReply SObjectWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

AST · строки 371–392

```
373 Если ( CanRouteEvent() )
375   Объявляет — UDragDropOperation* Operation = nullptr;
376   Вызывает WidgetObject->NativeOnDragDetected( MyGeometry, PointerEvent, Operation )
378   Если ( Operation )
380     Объявляет — FVector2D ScreenCursorPos = PointerEvent.GetScreenSpacePosition();
381     Объявляет — FVector2D ScreenDrageePosition = MyGeometry.GetAbsolutePosition();
383     Объявляет — float DPIScale = UWidgetLayoutLibrary::GetViewportScale(WidgetObject);
385     Объявляет — TSharedRef<FUMGDragDropOp> DragDropOp = FUMGDragDropOp::New(Operation, PointerEvent.GetPointerIndex(), ScreenCursorPos, ScreenDrageePosition, DPIScale, SharedThis(this));
387     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
391 Возвращает FReply::Unhandled()
```

<a id="sym-1586691"></a>

## SObjectWidget::OnDragEnter

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 394 · function

```
void SObjectWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 394–404

```
396 Объявляет — TSharedPtr<FUMGDragDropOp> NativeOp = DragDropEvent.GetOperationAs<FUMGDragDropOp>();
397 Если ( NativeOp.IsValid() )
399   Если ( CanRouteEvent() )
401     Вызывает WidgetObject->NativeOnDragEnter( MyGeometry, DragDropEvent, NativeOp->GetOperation() )
```

<a id="sym-1586692"></a>

## SObjectWidget::OnDragLeave

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 406 · function

```
void SObjectWidget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 406–416

```
408 Объявляет — TSharedPtr<FUMGDragDropOp> NativeOp = DragDropEvent.GetOperationAs<FUMGDragDropOp>();
409 Если ( NativeOp.IsValid() )
411   Если ( CanRouteEvent() )
413     Вызывает WidgetObject->NativeOnDragLeave( DragDropEvent, NativeOp->GetOperation() )
```

<a id="sym-1586693"></a>

## SObjectWidget::OnDragOver

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 418 · function

```
FReply SObjectWidget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 418–433

```
420 Объявляет — TSharedPtr<FUMGDragDropOp> NativeOp = DragDropEvent.GetOperationAs<FUMGDragDropOp>();
421 Если ( NativeOp.IsValid() )
423   Если ( CanRouteEvent() )
425     Если ( WidgetObject->NativeOnDragOver( MyGeometry, DragDropEvent, NativeOp->GetOperation() ) )
427       Возвращает FReply::Handled()
432 Возвращает FReply::Unhandled()
```

<a id="sym-1586694"></a>

## SObjectWidget::OnDrop

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 435 · function

```
FReply SObjectWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 435–450

```
437 Объявляет — TSharedPtr<FUMGDragDropOp> NativeOp = DragDropEvent.GetOperationAs<FUMGDragDropOp>();
438 Если ( NativeOp.IsValid() )
440   Если ( CanRouteEvent() )
442     Если ( WidgetObject->NativeOnDrop( MyGeometry, DragDropEvent, NativeOp->GetOperation() ) )
444       Возвращает FReply::Handled()
449 Возвращает FReply::Unhandled()
```

<a id="sym-1586695"></a>

## SObjectWidget::OnDragCancelled

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 452 · function

```
void SObjectWidget::OnDragCancelled(const FDragDropEvent & DragDropEvent,UDragDropOperation * Operation)
```

AST · строки 452–462

```
454 Объявляет — TSharedPtr<FUMGDragDropOp> NativeOp = DragDropEvent.GetOperationAs<FUMGDragDropOp>();
455 Если ( NativeOp.IsValid() )
457   Если ( CanRouteEvent() )
459     Вызывает WidgetObject->NativeOnDragCancelled( DragDropEvent, NativeOp->GetOperation() )
```

<a id="sym-1586696"></a>

## SObjectWidget::OnTouchGesture

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 464 · function

```
FReply SObjectWidget::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

AST · строки 464–472

```
466 Если ( CanRouteEvent() )
468   Возвращает WidgetObject->NativeOnTouchGesture( MyGeometry, GestureEvent )
471 Возвращает FReply::Unhandled()
```

<a id="sym-1586697"></a>

## SObjectWidget::OnTouchStarted

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 474 · function

```
FReply SObjectWidget::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 474–482

```
476 Если ( CanRouteEvent() )
478   Возвращает WidgetObject->NativeOnTouchStarted( MyGeometry, InTouchEvent )
481 Возвращает FReply::Unhandled()
```

<a id="sym-1586698"></a>

## SObjectWidget::OnTouchMoved

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 484 · function

```
FReply SObjectWidget::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 484–492

```
486 Если ( CanRouteEvent() )
488   Возвращает WidgetObject->NativeOnTouchMoved( MyGeometry, InTouchEvent )
491 Возвращает FReply::Unhandled()
```

<a id="sym-1586699"></a>

## SObjectWidget::OnTouchEnded

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 494 · function

```
FReply SObjectWidget::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 494–502

```
496 Если ( CanRouteEvent() )
498   Возвращает WidgetObject->NativeOnTouchEnded( MyGeometry, InTouchEvent )
501 Возвращает FReply::Unhandled()
```

<a id="sym-1586700"></a>

## SObjectWidget::OnMotionDetected

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 504 · function

```
FReply SObjectWidget::OnMotionDetected(const FGeometry & MyGeometry,const FMotionEvent & InMotionEvent)
```

AST · строки 504–512

```
506 Если ( CanRouteEvent() )
508   Возвращает WidgetObject->NativeOnMotionDetected( MyGeometry, InMotionEvent )
511 Возвращает FReply::Unhandled()
```

<a id="sym-1586701"></a>

## SObjectWidget::OnTouchForceChanged

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 514 · function

```
FReply SObjectWidget::OnTouchForceChanged(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 514–521

```
516 Если (CanRouteEvent())
518   Возвращает WidgetObject->NativeOnTouchForceChanged(MyGeometry, InTouchEvent)
520 Возвращает FReply::Unhandled()
```

<a id="sym-1586702"></a>

## SObjectWidget::OnTouchFirstMove

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 523 · function

```
FReply SObjectWidget::OnTouchFirstMove(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 523–530

```
525 Если (CanRouteEvent())
527   Возвращает WidgetObject->NativeOnTouchFirstMove(MyGeometry, InTouchEvent)
529 Возвращает FReply::Unhandled()
```

<a id="sym-1586703"></a>

## SObjectWidget::OnFinishedPointerInput

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 532 · function

```
void SObjectWidget::OnFinishedPointerInput()
```

AST · строки 532–538

```
534 Если (CanRouteEvent())
536   Вызывает WidgetObject->NativeOnFinishedPointerInput()
```

<a id="sym-1586704"></a>

## SObjectWidget::OnNavigation

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 540 · function

```
FNavigationReply SObjectWidget::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 540–554

```
542 Если (WidgetObject && WidgetObject->NativeSupportsCustomNavigation())
544   Возвращает WidgetObject->NativeOnNavigation(MyGeometry, InNavigationEvent)
546 Объявляет — FNavigationReply Reply = SCompoundWidget::OnNavigation(MyGeometry, InNavigationEvent);
548 Если ( CanRouteEvent() )
550   Возвращает WidgetObject->NativeOnNavigation(MyGeometry, InNavigationEvent, Reply)
553 Возвращает Reply
```

<a id="sym-1586705"></a>

## SObjectWidget::OnMouseCaptureLost

Source/Runtime/UMG/Private/Slate/SObjectWidget.cpp, строка 556 · function

```
void SObjectWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 556–564

```
558 Вызывает SCompoundWidget::OnMouseCaptureLost(CaptureLostEvent)
560 Если ( CanRouteEvent() )
562   Возвращает WidgetObject->NativeOnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-1586706"></a>

## FPostBufferUpdater::Draw_RenderThread

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 33 · prototype

```
void FPostBufferUpdater::Draw_RenderThread(FRDGBuilder & GraphBuilder,const FDrawPassInputs & Inputs)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586708)

Комментарий исходника

```
~ Begin ICustomSlateElement interface
```

<a id="sym-1586707"></a>

## FPostBufferUpdater::PostCustomElementAdded

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 34 · prototype

```
void FPostBufferUpdater::PostCustomElementAdded(class FSlateElementBatcher & ElementBatcher) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586709)

<a id="sym-1586708"></a>

## FPostBufferUpdater::Draw_RenderThread

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 64 · function

```
void FPostBufferUpdater::Draw_RenderThread(FRDGBuilder & GraphBuilder,const FDrawPassInputs & Inputs)
```

AST с фрагментами · строки 64–173

```
66 Объявляет — const USlateRHIRendererSettings* RendererSettings = USlateRHIRendererSettings::Get();
67 Если (!RendererSettings)
69   Завершает вызов без значения
72 Операция — struct FActivePostBuffer { FRDGTexture* Texture = nullptr; TSharedPtr<FSlateRHIPostBufferProcessorProxy> Proxy; int32 Downscale; }
80 Объявляет — TStaticArray<FActivePostBuffer, (int32)ESlatePostRT::Num> ActivePostBuffers;
81 Объявляет — int32 SlatePostBufferIndex = 0;
83 Перебор — for (ESlatePostRT SlatePostBufferBit : MakeFlagsRange(Inputs.UsedSlatePostBuffers & BuffersToUpdate_Renderthread))
85   Операция — ON_SCOPE_EXIT { SlatePostBufferIndex++; }
90   Объявляет — UTextureRenderTarget2D* SlatePostBuffer = Cast<UTextureRenderTarget2D>(RendererSettings->TryGetPostBufferRT(SlatePostBufferBit));
91   Если (!SlatePostBuffer)
93     Переходит к следующей итерации — continue;
96   Объявляет — TSharedPtr<FSlateRHIPostBufferProcessorProxy> PostProcessorProxy = USlateFXSubsystem::GetPostProcessorProxy(SlatePostBufferBit);
98   Если (PostProcessorProxy)
100     Если (TSharedPtr<FSlatePostProcessorUpdaterProxy>* ProcessorUpdaterItr = ProcessorUpdaters.Find(SlatePostBufferBit))
102       Если (TSharedPtr<FSlatePostProcessorUpdaterProxy> ProcessorUpdater = *ProcessorUpdaterItr)
104         Вызывает ProcessorUpdater->UpdateProcessor_RenderThread(PostProcessorProxy)
110   Объявляет — FRDGTexture* Texture = RegisterExternalTexture(GraphBuilder, SlatePostBuffer->GetRenderTargetResource()->GetTextureRHI(), TEXT("SlatePostProcessTexture"), ERDGTextureFlags::ForceImmediateFirstBarrier);
112   Объявляет — const int32 Downscale = RendererSettings->GetSlatePostBufferDownscaleFactor(SlatePostBufferBit);
114   Записывает в ActivePostBuffers[SlatePostBufferIndex] значение FActivePostBuffer { .Texture = Texture , .Proxy = MoveTemp(PostProcessorProxy) , .Downscale = Downscale }
121   Вызывает GraphBuilder.UseInternalAccessMode(Texture)
124 Объявляет — const FIntPoint ViewRectMinimumSize = FIntPoint(1, 1);
125 Перебор — for (const FActivePostBuffer& ActivePostBuffer : ActivePostBuffers)
127   Если (ActivePostBuffer.Texture)
130     Объявляет — FScreenPassTexture InputTexture(Inputs.OutputTexture, Inputs.SceneViewRect);
131     Объявляет — FScreenPassTexture OutputTexture(ActivePostBuffer.Texture);
133     Если (ActivePostBuffer.Proxy)
136       Если (bUsePaintGeometry_Renderthread && !FMath::IsNearlyZero(PaintGeometry_Renderthread.GetLocalSize().X) && !FMath::IsNearlyZero(PaintGeometry_Renderthread.GetLocalSize().Y))
138         Объявляет — const FSlateRenderTransform& RenderTransform = PaintGeometry_Renderthread.GetAccumulatedRenderTransform();
139         Объявляет — const FIntPoint DownscalePt(ActivePostBuffer.Downscale);
140         Объявляет — const float InvDownscale = 1.f / float(ActivePostBuffer.Downscale);
142         Объявляет — const FVector2f WorldTopLeft = (InvDownscale * TransformPoint(RenderTransform, FVector2f::ZeroVector)).RoundToVector();
143         Объявляет — const FVector2f WorldBottomRight = (InvDownscale * TransformPoint(RenderTransform, FVector2f(PaintGeometry_Renderthread.GetLocalSize()))).RoundToVector();
145         Объявляет — const FVector2f InputOffset = InvDownscale * FVector2f(InputTexture.ViewRect.Min.X, InputTexture.ViewRect.Min.Y);
146         Объявляет — const FVector2f OutputOffset = InvDownscale * FVector2f(OutputTexture.ViewRect.Min.X, OutputTexture.ViewRect.Min.Y);
148         Объявляет — const FIntPoint InputTextureTopLeft = DownscalePt * WorldTopLeft.IntPoint();
149         Объявляет — const FIntPoint InputTextureBottomRight = DownscalePt * WorldBottomRight.IntPoint();
150         Записывает в InputTexture.ViewRect значение FIntRect(InputTextureTopLeft, InputTextureBottomRight.ComponentMax(InputTextureTopLeft + ViewRectMinimumSize))
153         Объявляет — const FIntPoint OutputTextureTopLeft = (WorldTopLeft - InputOffset + OutputOffset).IntPoint();
154         Объявляет — const FIntPoint OutputTextureBottomRight = (WorldBottomRight - InputOffset + OutputOffset).IntPoint();
155         Записывает в OutputTexture.ViewRect значение FIntRect(OutputTextureTopLeft, OutputTextureBottomRight.ComponentMax(OutputTextureTopLeft + ViewRectMinimumSize))
157       Вызывает ActivePostBuffer.Proxy->PostProcess_Renderthread(GraphBuilder, InputTexture, OutputTexture)
159     Иначе
161       Вызывает AddSlatePostProcessCopy(GraphBuilder, InputTexture, OutputTexture)
166 Перебор — for (const FActivePostBuffer& ActivePostBuffer : ActivePostBuffers)
168   Если (ActivePostBuffer.Texture)
170     Вызывает GraphBuilder.UseExternalAccessMode(ActivePostBuffer.Texture, ERHIAccess::SRVMask)
```

<a id="sym-1586709"></a>

## FPostBufferUpdater::PostCustomElementAdded

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 175 · function

```
void FPostBufferUpdater::PostCustomElementAdded(FSlateElementBatcher & ElementBatcher) const
```

AST · строки 175–196

```
177 Объявляет — ESlatePostRT PrevResourceUpdatingPostBuffers = ElementBatcher.GetResourceUpdatingPostBuffers();
178 Вызывает ElementBatcher.SetResourceUpdatingPostBuffers(PrevResourceUpdatingPostBuffers | BuffersToUpdate_Renderthread)
181 Если (const USlateRHIRendererSettings* RendererSettings = USlateRHIRendererSettings::Get())
183   Перебор — for (ESlatePostRT SlatePostBufferBit : MakeFlagsRange(BuffersToUpdate_Renderthread))
185     Если (!RendererSettings->GetSlatePostSetting(SlatePostBufferBit).bEnabled)
187       Переходит к следующей итерации — continue;
190     Если (TSharedPtr<FSlateRHIPostBufferProcessorProxy> PostProcessorProxy = USlateFXSubsystem::GetPostProcessorProxy(SlatePostBufferBit))
192       Вызывает PostProcessorProxy->OnUpdateValuesRenderThread()
```

<a id="sym-1586710"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 203 · function

```
SLATE_IMPLEMENT_WIDGET(SPostBufferUpdate)
```

Границы Ctags · строки 203–206

```
205 Пустое тело функции.
```

<a id="sym-1586711"></a>

## SPostBufferUpdate::SPostBufferUpdate

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 208 · function

```
SPostBufferUpdate::SPostBufferUpdate()
```

AST · строки 208–213

```
209 Инициализирует — : bUsePaintGeometry(false) , BuffersToUpdate({}) , PostBufferUpdater(nullptr)
212 Пустое тело функции.
```

<a id="sym-1586712"></a>

## SPostBufferUpdate::Construct

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 215 · function

```
void SPostBufferUpdate::Construct(const FArguments & InArgs)
```

AST · строки 215–229

```
217 Ветка препроцессора — #if !UE_SERVER
218   Записывает в bUsePaintGeometry значение InArgs._bUsePaintGeometry
220   Записывает в BuffersToUpdate значение {}
222   Записывает в PostBufferUpdater значение MakeShared<FPostBufferUpdater>()
223   Если (PostBufferUpdater)
226     Записывает в PostBufferUpdater->bUsePaintGeometry_Renderthread значение bUsePaintGeometry
```

<a id="sym-1586713"></a>

## SPostBufferUpdate::SetUsePaintGeometry

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 231 · function

```
void SPostBufferUpdate::SetUsePaintGeometry(bool bInUsePaintGeometry)
```

AST · строки 231–250

```
233 Ветка препроцессора — #if !UE_SERVER
234   Записывает в bUsePaintGeometry значение bInUsePaintGeometry
236   Если (PostBufferUpdater)
238     Объявляет — TWeakPtr<FPostBufferUpdater> TempWeakPostBufferUpdater = PostBufferUpdater;
239     Объявляет — bool bTempUsePaintGeometry = bUsePaintGeometry;
241     Вызывает ENQUEUE_RENDER_COMMAND(FUpdateValuesRenderThreadFX_UsePaintGeometry)([TempWeakPostBufferUpdater, bTempUsePaintGeometry](FRHICommandListImmediate& RHICmdList) { if (TSharedPtr<FPostBufferUpdater> PinnedPostBufferUpdater = TempWeakPostBufferUpdater.Pin()) { PinnedPostBufferUpdater->bUsePaintGeometry_Renderthread = bTempUsePaintGeometry; } })
```

<a id="sym-1586714"></a>

## SPostBufferUpdate::SetUsePaintGeometry::__anon7be044290102

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 242 · function

```
SPostBufferUpdate::SetUsePaintGeometry::__anon7be044290102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 242–247

```
241 Захват лямбды — [TempWeakPostBufferUpdater, bTempUsePaintGeometry]
243 Если (TSharedPtr<FPostBufferUpdater> PinnedPostBufferUpdater = TempWeakPostBufferUpdater.Pin())
245   Записывает в PinnedPostBufferUpdater->bUsePaintGeometry_Renderthread значение bTempUsePaintGeometry
```

<a id="sym-1586715"></a>

## SPostBufferUpdate::SetBuffersToUpdate

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 252 · function

```
void SPostBufferUpdate::SetBuffersToUpdate(const TArrayView<ESlatePostRT> InBuffersToUpdate)
```

AST · строки 252–274

```
254 Ветка препроцессора — #if !UE_SERVER
255   Записывает в BuffersToUpdate значение InBuffersToUpdate
257   Если (PostBufferUpdater && !PostBufferUpdater->bBuffersToUpdateInitialized)
259     Записывает в PostBufferUpdater->BuffersToUpdate_Renderthread значение ESlatePostRT::None
260     Если (const USlateRHIRendererSettings* RendererSettings = USlateRHIRendererSettings::Get())
262       Перебор — for (ESlatePostRT BufferToUpdate : BuffersToUpdate)
264         Если (RendererSettings->GetSlatePostSetting(BufferToUpdate).bEnabled)
266           Обновляет PostBufferUpdater->BuffersToUpdate_Renderthread операцией |= с BufferToUpdate
271     Записывает в PostBufferUpdater->bBuffersToUpdateInitialized значение true
```

<a id="sym-1586716"></a>

## SPostBufferUpdate::SetProcessorUpdaters

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 276 · function

```
void SPostBufferUpdate::SetProcessorUpdaters(TMap<ESlatePostRT,TSharedPtr<FSlatePostProcessorUpdaterProxy>> InProcessorUpdaters)
```

AST · строки 276–284

```
278 Ветка препроцессора — #if !UE_SERVER
279   Если (PostBufferUpdater)
281     Записывает в PostBufferUpdater->ProcessorUpdaters значение InProcessorUpdaters
```

<a id="sym-1586717"></a>

## SPostBufferUpdate::GetBuffersToUpdate

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 286 · function

```
const TArrayView<const ESlatePostRT> SPostBufferUpdate::GetBuffersToUpdate() const
```

Возвращает результат MakeArrayView с аргументами BuffersToUpdate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает MakeArrayView(BuffersToUpdate)
```

<a id="sym-1586718"></a>

## SPostBufferUpdate::ReleasePostBufferUpdater

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 291 · function

```
void SPostBufferUpdate::ReleasePostBufferUpdater()
```

AST · строки 291–303

```
293 Ветка препроцессора — #if !UE_SERVER
295   Объявляет — TSharedPtr<FPostBufferUpdater> ReleaseMe = PostBufferUpdater;
296   Вызывает ENQUEUE_RENDER_COMMAND(ReleaseCommand)([ReleaseMe](FRHICommandList& RHICmdList) mutable { ReleaseMe.Reset(); })
301   Вызывает PostBufferUpdater.Reset()
```

<a id="sym-1586719"></a>

## SPostBufferUpdate::ReleasePostBufferUpdater::__anon7be044290202

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 297 · function

```
SPostBufferUpdate::ReleasePostBufferUpdater::__anon7be044290202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — [ReleaseMe]
298 Вызывает ReleaseMe.Reset()
```

<a id="sym-1586720"></a>

## SPostBufferUpdate::OnPaint

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 305 · function

```
int32 SPostBufferUpdate::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 305–332

```
307 Ветка препроцессора — #if !UE_SERVER
308   Объявляет — FSlateRect RenderBoundingRect = AllottedGeometry.GetRenderBoundingRect();
309   Объявляет — FPaintGeometry PaintGeometry(RenderBoundingRect.GetTopLeft(), RenderBoundingRect.GetSize(), AllottedGeometry.GetAccumulatedLayoutTransform().GetScale());
311   Если (PostBufferUpdater && bUsePaintGeometry)
313     Вызывает PaintGeometry.CommitTransformsIfUsingLegacyConstructor()
315     Объявляет — TWeakPtr<FPostBufferUpdater> TempWeakPostBufferUpdater = PostBufferUpdater;
317     Вызывает ENQUEUE_RENDER_COMMAND(FUpdateValuesRenderThreadFX_PaintGeometry)([TempWeakPostBufferUpdater, PaintGeometry](FRHICommandListImmediate& RHICmdList) { if (TSharedPtr<FPostBufferUpdater> PinnedPostBufferUpdater = TempWeakPostBufferUpdater.Pin()) { PinnedPostBufferUpdater->PaintGeometry_Renderthread = PaintGeometry; PinnedPostBufferUpdater->bUsePaintGeometry_Renderthread = true; } })
327   Вызывает FSlateDrawElement::MakeCustom(OutDrawElements, LayerId, PostBufferUpdater)
331 Возвращает ++LayerId
```

<a id="sym-1586721"></a>

## SPostBufferUpdate::OnPaint::__anon7be044290302

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 318 · function

```
SPostBufferUpdate::OnPaint::__anon7be044290302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 318–324

```
317 Захват лямбды — [TempWeakPostBufferUpdater, PaintGeometry]
319 Если (TSharedPtr<FPostBufferUpdater> PinnedPostBufferUpdater = TempWeakPostBufferUpdater.Pin())
321   Записывает в PinnedPostBufferUpdater->PaintGeometry_Renderthread значение PaintGeometry
322   Записывает в PinnedPostBufferUpdater->bUsePaintGeometry_Renderthread значение true
```

<a id="sym-1586722"></a>

## SPostBufferUpdate::ComputeDesiredSize

Source/Runtime/UMG/Private/Slate/SPostBufferUpdate.cpp, строка 334 · function

```
FVector2D SPostBufferUpdate::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 334–337

```
336 Возвращает FVector2D::ZeroVector
```

<a id="sym-1586723"></a>

## HandleDesignerRetainedRenderingToggled

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 22 · function

```
void HandleDesignerRetainedRenderingToggled(IConsoleVariable * CVar)
```

AST · строки 22–25

```
24 Вызывает FSlateApplication::Get().InvalidateAllWidgets(false)
```

<a id="sym-1586724"></a>

## IsRetainedRenderingEnabled

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 52 · function

```
bool IsRetainedRenderingEnabled()
```

Результат определяет оператор != для левого операнда GEnableRetainedRendering и правого операнда 0.

AST · строки 52–55

```
54 Возвращает GEnableRetainedRendering != 0
```

<a id="sym-1586725"></a>

## FRetainerWidgetRenderingResources::FRetainerWidgetRenderingResources

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 74 · function

```
FRetainerWidgetRenderingResources::FRetainerWidgetRenderingResources()
```

AST · строки 74–78

```
75 Инициализирует — : WidgetRenderer(nullptr) , RenderTarget(nullptr) , DynamicEffect(nullptr)
78 Пустое тело функции.
```

<a id="sym-1586726"></a>

## FRetainerWidgetRenderingResources::~FRetainerWidgetRenderingResources

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 80 · function

```
FRetainerWidgetRenderingResources::~FRetainerWidgetRenderingResources()
```

AST · строки 80–87

```
83 Если (WidgetRenderer)
85   Операция — delete WidgetRenderer
```

<a id="sym-1586727"></a>

## FRetainerWidgetRenderingResources::AddReferencedObjects

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 90 · function

```
void FRetainerWidgetRenderingResources::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 90–94

```
92 Вызывает Collector.AddReferencedObject(RenderTarget)
93 Вызывает Collector.AddReferencedObject(DynamicEffect)
```

<a id="sym-1586728"></a>

## FRetainerWidgetRenderingResources::GetReferencerName

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 96 · function

```
FString FRetainerWidgetRenderingResources::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FRetainerWidgetRenderingResources". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает TEXT("FRetainerWidgetRenderingResources")
```

<a id="sym-1586729"></a>

## SRetainerWidget::SRetainerWidget

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 112 · function

```
SRetainerWidget::SRetainerWidget()
```

AST · строки 112–132

```
113 Инициализирует — : PreviousRenderSize(FIntPoint::NoneValue) , PreviousClipRectSize(FIntPoint::NoneValue) , PreviousColorAndOpacity(FColor::Transparent) , LastIncomingLayerId(0) , VirtualWindow(SNew(SVirtualWindow)) , HittestGrid(MakeShared<FHittestGrid>()) , RenderingResources(new FRetainerWidgetRenderingResources)
121 Вызывает FSlateApplicationBase::Get().OnGlobalInvalidationToggled().AddRaw(this, &SRetainerWidget::OnGlobalInvalidationToggled)
122 Если (FSlateApplication::IsInitialized())
124   Ветка препроцессора — #if !UE_BUILD_SHIPPING
125     Вызывает OnRetainerModeChangedDelegate.RemoveAll(this)
128 Записывает в bHasCustomPrepass значение true
129 Вызывает SetInvalidationRootWidget(*this)
130 Вызывает SetInvalidationRootHittestGrid(HittestGrid.Get())
131 Вызывает SetCanTick(false)
```

<a id="sym-1586730"></a>

## SRetainerWidget::~SRetainerWidget

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 134 · function

```
SRetainerWidget::~SRetainerWidget()
```

AST · строки 134–148

```
136 Если ( FSlateApplication::IsInitialized() )
138   Вызывает FSlateApplicationBase::Get().OnGlobalInvalidationToggled().RemoveAll(this)
139   Ветка препроцессора — #if !UE_BUILD_SHIPPING
140     Вызывает OnRetainerModeChangedDelegate.RemoveAll( this )
145 Вызывает BeginCleanup(RenderingResources)
147 Вызывает Shared_WaitingToRender.Remove(this)
```

<a id="sym-1586731"></a>

## SRetainerWidget::UpdateWidgetRenderer

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 150 · function

```
void SRetainerWidget::UpdateWidgetRenderer()
```

AST · строки 150–183

```
155 Объявляет — const bool bWriteContentInGammaSpace = true;
157 Если (!RenderingResources->WidgetRenderer)
159   Записывает в RenderingResources->WidgetRenderer значение new FWidgetRenderer(bWriteContentInGammaSpace)
162 Объявляет — UTextureRenderTarget2D* RenderTarget = RenderingResources->RenderTarget;
163 Объявляет — FWidgetRenderer* WidgetRenderer = RenderingResources->WidgetRenderer;
165 Вызывает WidgetRenderer->SetUseGammaCorrection(bWriteContentInGammaSpace)
168 Вызывает WidgetRenderer->SetApplyColorDeficiencyCorrection(false)
170 Вызывает WidgetRenderer->SetIsPrepassNeeded(false)
171 Вызывает WidgetRenderer->SetClearHitTestGrid(false)
174 Если (RenderTarget && RenderTarget->SRGB != !bWriteContentInGammaSpace)
178   Записывает в RenderTarget->TargetGamma значение !bWriteContentInGammaSpace ? 0.0f : 1.0
179   Записывает в RenderTarget->SRGB значение !bWriteContentInGammaSpace
181   Вызывает RenderTarget->UpdateResource()
```

<a id="sym-1586732"></a>

## SRetainerWidget::Construct

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 185 · function

```
void SRetainerWidget::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 185–245

```
187 Вызывает STAT(MyStatId = FDynamicStats::CreateStatId<FStatGroup_STATGROUP_Slate>(InArgs._StatId);)
189 Объявляет — UTextureRenderTarget2D* RenderTarget = NewObject<UTextureRenderTarget2D>();
190 Записывает в RenderTarget->ClearColor значение FLinearColor::Transparent
191 Записывает в RenderTarget->RenderTargetFormat значение RTF_RGBA8_SRGB
193 Записывает в RenderingResources->RenderTarget значение RenderTarget
194 Вызывает SurfaceBrush.SetResourceObject(RenderTarget)
196 Вызывает VirtualWindow->SetVisibility(EVisibility::SelfHitTestInvisible)
197 Вызывает VirtualWindow->SetShouldResolveDeferred(false)
199 Вызывает UpdateWidgetRenderer()
201 Записывает в MyWidget значение InArgs._Content.Widget
203 Записывает в RenderOnPhase значение InArgs._RenderOnPhase
204 Записывает в RenderOnInvalidation значение InArgs._RenderOnInvalidation
206 Записывает в Phase значение InArgs._Phase
207 Записывает в PhaseCount значение InArgs._PhaseCount
209 Записывает в LastDrawTime значение FApp::GetCurrentTime()
210 Записывает в LastTickedFrame значение 0
212 Записывает в bEnableRetainedRenderingDesire значение true
213 Записывает в bEnableRetainedRendering значение false
214 Вызывает SetVolatilePrepass(bEnableRetainedRendering)
216 Ветка препроцессора — #if WITH_EDITOR
217   Записывает в bIsDesignTime значение false
218   Записывает в bShowEffectsInDesigner значение true
219   Записывает в bWarnOnInvalidSize значение InArgs._bWarnOnInvalidSize
222 Вызывает RefreshRenderingMode()
223 Записывает в bRenderRequested значение true
224 Записывает в bInvalidSizeLogged значение false
226 Операция — ChildSlot [ MyWidget.ToSharedRef() ]
231 Если ( FSlateApplication::IsInitialized() )
233   Ветка препроцессора — #if !UE_BUILD_SHIPPING
234     Вызывает OnRetainerModeChangedDelegate.AddRaw(this, &SRetainerWidget::OnRetainerModeChanged)
236     Объявляет — static bool bStaticInit = false;
238     Если ( !bStaticInit )
240       Записывает в bStaticInit значение true
241       Вызывает EnableRetainedRendering->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&SRetainerWidget::OnRetainerModeCVarChanged))
```

<a id="sym-1586733"></a>

## SRetainerWidget::ShouldBeRenderingOffscreen

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 247 · function

```
bool SRetainerWidget::ShouldBeRenderingOffscreen() const
```

AST · строки 247–250

```
249 Возвращает bEnableRetainedRenderingDesire && IsRetainedRenderingEnabled()
```

<a id="sym-1586734"></a>

## SRetainerWidget::IsAnythingVisibleToRender

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 252 · function

```
bool SRetainerWidget::IsAnythingVisibleToRender() const
```

AST · строки 252–255

```
254 Возвращает MyWidget.IsValid() && MyWidget->GetVisibility().IsVisible()
```

<a id="sym-1586735"></a>

## SRetainerWidget::OnRetainerModeChanged

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 257 · function

```
void SRetainerWidget::OnRetainerModeChanged()
```

AST · строки 257–277

```
259 Если (MyWidget.IsValid())
261   Вызывает InvalidateChildRemovedFromTree(*MyWidget.Get())
265 Вызывает Advanced_ResetInvalidation(true)
269 Если (FSlateInvalidationRoot* MyInvalidationRoot = GetProxyHandle().GetInvalidationRootHandle().GetInvalidationRoot())
271   Вызывает MyInvalidationRoot->Advanced_ResetInvalidation(true)
274 Вызывает RefreshRenderingMode()
276 Записывает в bRenderRequested значение true
```

<a id="sym-1586736"></a>

## SRetainerWidget::OnRootInvalidated

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 279 · function

```
void SRetainerWidget::OnRootInvalidated()
```

Передаёт управление RequestRender без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает RequestRender()
```

<a id="sym-1586737"></a>

## SRetainerWidget::OnRetainerModeCVarChanged

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 286 · function

```
void SRetainerWidget::OnRetainerModeCVarChanged(IConsoleVariable * CVar)
```

Передаёт управление OnRetainerModeChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает OnRetainerModeChangedDelegate.Broadcast()
```

<a id="sym-1586738"></a>

## SRetainerWidget::SetRetainedRendering

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 293 · function

```
void SRetainerWidget::SetRetainedRendering(bool bRetainRendering)
```

AST · строки 293–300

```
295 Если (bEnableRetainedRenderingDesire != bRetainRendering)
297   Записывает в bEnableRetainedRenderingDesire значение bRetainRendering
298   Вызывает OnRetainerModeChanged()
```

<a id="sym-1586739"></a>

## SRetainerWidget::RefreshRenderingMode

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 302 · function

```
void SRetainerWidget::RefreshRenderingMode()
```

AST · строки 302–312

```
304 Объявляет — const bool bShouldBeRenderingOffscreen = ShouldBeRenderingOffscreen();
306 Если ( bEnableRetainedRendering != bShouldBeRenderingOffscreen )
308   Записывает в bEnableRetainedRendering значение bShouldBeRenderingOffscreen
309   Вызывает SetVolatilePrepass(bEnableRetainedRendering)
310   Вызывает InvalidateRootChildOrder()
```

<a id="sym-1586740"></a>

## SRetainerWidget::SetContent

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 314 · function

```
void SRetainerWidget::SetContent(const TSharedRef<SWidget> & InContent)
```

AST · строки 314–321

```
316 Записывает в MyWidget значение InContent
317 Операция — ChildSlot [ InContent ]
```

<a id="sym-1586741"></a>

## SRetainerWidget::GetEffectMaterial

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 323 · function

```
UMaterialInstanceDynamic * SRetainerWidget::GetEffectMaterial() const
```

AST · строки 323–326

```
325 Возвращает RenderingResources->DynamicEffect
```

<a id="sym-1586742"></a>

## SRetainerWidget::SetEffectMaterial

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 328 · function

```
void SRetainerWidget::SetEffectMaterial(UMaterialInterface * EffectMaterial)
```

AST · строки 328–348

```
330 Если ( EffectMaterial )
332   Объявляет — UMaterialInstanceDynamic* DynamicEffect = Cast<UMaterialInstanceDynamic>(EffectMaterial);
333   Если ( !DynamicEffect )
335     Записывает в DynamicEffect значение UMaterialInstanceDynamic::Create(EffectMaterial, GetTransientPackage())
337   Записывает в RenderingResources->DynamicEffect значение DynamicEffect
339   Вызывает SurfaceBrush.SetResourceObject(RenderingResources->DynamicEffect)
341 Иначе
343   Записывает в RenderingResources->DynamicEffect значение nullptr
344   Вызывает SurfaceBrush.SetResourceObject(RenderingResources->RenderTarget)
347 Вызывает UpdateWidgetRenderer()
```

<a id="sym-1586743"></a>

## SRetainerWidget::SetTextureParameter

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 350 · function

```
void SRetainerWidget::SetTextureParameter(FName TextureParameter)
```

Выполняет присваивание DynamicEffectTextureParameter из TextureParameter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 350–353

```
352 Записывает в DynamicEffectTextureParameter значение TextureParameter
```

<a id="sym-1586744"></a>

## SRetainerWidget::SetWorld

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 355 · function

```
void SRetainerWidget::SetWorld(UWorld * World)
```

Выполняет присваивание OuterWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 355–358

```
357 Записывает в OuterWorld значение World
```

<a id="sym-1586745"></a>

## SRetainerWidget::GetChildren

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 360 · function

```
FChildren * SRetainerWidget::GetChildren()
```

AST · строки 360–370

```
362 Если (bEnableRetainedRendering)
364   Возвращает &FNoChildren::NoChildrenInstance
366 Иначе
368   Возвращает SCompoundWidget::GetChildren()
```

<a id="sym-1586746"></a>

## SRetainerWidget::Debug_GetChildrenForReflector

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 373 · function

```
FChildren * SRetainerWidget::Debug_GetChildrenForReflector()
```

Возвращает результат SCompoundWidget::GetChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает SCompoundWidget::GetChildren()
```

<a id="sym-1586747"></a>

## SRetainerWidget::SetRenderingPhase

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 379 · function

```
void SRetainerWidget::SetRenderingPhase(int32 InPhase,int32 InPhaseCount)
```

AST · строки 379–383

```
381 Записывает в Phase значение InPhase
382 Записывает в PhaseCount значение InPhaseCount
```

<a id="sym-1586748"></a>

## SRetainerWidget::RequestRender

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 385 · function

```
void SRetainerWidget::RequestRender()
```

AST · строки 385–389

```
387 Записывает в bRenderRequested значение true
388 Вызывает InvalidateRootChildOrder()
```

<a id="sym-1586749"></a>

## SRetainerWidget::SetIsDesignTime

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 392 · function

```
void SRetainerWidget::SetIsDesignTime(bool bInIsDesignTime)
```

Выполняет присваивание bIsDesignTime из bInIsDesignTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 392–395

```
394 Записывает в bIsDesignTime значение bInIsDesignTime
```

<a id="sym-1586750"></a>

## SRetainerWidget::SetShowEffectsInDesigner

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 397 · function

```
void SRetainerWidget::SetShowEffectsInDesigner(bool bInShowEffectsInDesigner)
```

Выполняет присваивание bShowEffectsInDesigner из bInShowEffectsInDesigner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 397–400

```
399 Записывает в bShowEffectsInDesigner значение bInShowEffectsInDesigner
```

<a id="sym-1586751"></a>

## SRetainerWidget::PaintRetainedContentImpl

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 403 · function

```
SRetainerWidget::EPaintRetainedContentResult SRetainerWidget::PaintRetainedContentImpl(const FSlateInvalidationContext & Context,const FGeometry & AllottedGeometry,int32 LayerId)
```

AST с фрагментами · строки 403–586

```
405 Если (RenderOnPhase)
407   Если (LastTickedFrame != GFrameCounter && (GFrameCounter % PhaseCount) == Phase)
410     Записывает в bRenderRequested значение true
411     Вызывает InvalidateRootLayout()
415 Объявляет — const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry();
416 Объявляет — FSlateRenderTransform AccumulatedRenderTransform = PaintGeometry.GetAccumulatedRenderTransform();
417 Объявляет — const FVector2f RenderSize = FVector2f(PaintGeometry.GetLocalSize()) * AccumulatedRenderTransform.GetMatrix().GetScale().GetVector();
418 Объявляет — const FIntPoint RoundedRenderSize = RenderSize.IntPoint();
420 Если (RenderOnInvalidation)
423   Записывает в bRenderRequested значение true
425   Объявляет — const FIntPoint ClipRectSize = Context.CullingRect.GetSize().IntPoint();
426   Объявляет — const TOptional<FSlateClippingState> ClippingState = Context.WindowElementList->GetClippingState();
427   Объявляет — const FColor ColorAndOpacityTint = Context.WidgetStyle.GetColorAndOpacityTint().ToFColor(false);
431   Если (RoundedRenderSize != PreviousRenderSize || AllottedGeometry != PreviousAllottedGeometry || AllottedGeometry.GetAccumulatedRenderTransform() != PreviousAllottedGeometry.GetAccumulatedRenderTransform() || ClipRectSize != PreviousClipRectSize || ClippingState != PreviousClippingState)
437     Записывает в PreviousRenderSize значение RoundedRenderSize
438     Записывает в PreviousAllottedGeometry значение AllottedGeometry
439     Записывает в PreviousClipRectSize значение ClipRectSize
440     Записывает в PreviousClippingState значение ClippingState
442     Вызывает InvalidateRootLayout()
446   Если (LayerId != LastIncomingLayerId || ColorAndOpacityTint != PreviousColorAndOpacity)
449     Записывает в LastIncomingLayerId значение LayerId
450     Записывает в PreviousColorAndOpacity значение ColorAndOpacityTint
452     Вызывает GetRootWidget()->Invalidate(EInvalidateWidgetReason::Paint)
455 Иначе
455   Если (RoundedRenderSize != PreviousRenderSize)
457     Записывает в bRenderRequested значение true
458     Вызывает InvalidateRootLayout()
459     Записывает в PreviousRenderSize значение RoundedRenderSize
462 Если (Shared_MaxRetainerWorkPerFrame > 0)
464   Если (Shared_RetainerWorkThisFrame.TryGetValue(0) > Shared_MaxRetainerWorkPerFrame)
466     Вызывает Shared_WaitingToRender.AddUnique(this)
467     Возвращает EPaintRetainedContentResult::Queued
471 Если (bRenderRequested)
476   Объявляет — UE::Slate::FSceneRegistrationScope SceneScope;
477   Объявляет — UWorld* TickWorld = OuterWorld.Get();
478   Если (TickWorld && TickWorld->Scene && IsInGameThread())
480     Записывает в SceneScope значение FSlateApplication::Get().GetRenderer()->RegisterCurrentScene(TickWorld->Scene)
484   Записывает в Shared_RetainerWorkThisFrame значение Shared_RetainerWorkThisFrame.TryGetValue(0) + 1
486   Записывает в LastTickedFrame значение GFrameCounter
487   Объявляет — const double TimeSinceLastDraw = FApp::GetCurrentTime() - LastDrawTime;
490   Объявляет — const uint32 RenderTargetWidth = FMath::RoundToInt(FMath::Abs(RenderSize.X));
491   Объявляет — const uint32 RenderTargetHeight = FMath::RoundToInt(FMath::Abs(RenderSize.Y));
492   Объявляет — const bool bTextureIsTooLarge = FMath::Max(RenderTargetWidth, RenderTargetHeight) > GetMax2DTextureDimension();
493   Объявляет — const bool bTextureSizeZero = (RenderTargetWidth == 0 || RenderTargetHeight == 0);
495   Если (bTextureIsTooLarge || bTextureSizeZero)
498     Если (!bInvalidSizeLogged)
500       Записывает в bInvalidSizeLogged значение true
502       Фрагмент с неоднозначным синтаксисом — const bool bEnableWarnOnInvalidSize =
503       Ветка препроцессора — #if WITH_EDITOR
504         Операция — bWarnOnInvalidSize
505         Ветка препроцессора — #else
506           Операция — true
508       Если (bTextureIsTooLarge)
510         Если (bEnableWarnOnInvalidSize)
512           Вызывает UE_LOGF(LogUMG, Warning, "The requested size for SRetainerWidget is too large. W:%i H:%i", RenderTargetWidth, RenderTargetHeight)
515       Иначе
517         Если (bEnableWarnOnInvalidSize)
519           Вызывает UE_LOGF(LogUMG, Warning, "The requested size for SRetainerWidget is 0. W:%i H:%i", RenderTargetWidth, RenderTargetHeight)
523     Возвращает bTextureIsTooLarge ? EPaintRetainedContentResult::TextureSizeTooBig : EPaintRetainedContentResult::TextureSizeZero
525   Записывает в bInvalidSizeLogged значение false
527   Если (RenderTargetWidth >= 1 && RenderTargetHeight >= 1)
529     Объявляет — const FVector2D ViewOffset = PaintGeometry.GetAccumulatedRenderTransform().GetTranslation();
531     Объявляет — UTextureRenderTarget2D* RenderTarget = RenderingResources->RenderTarget;
532     Объявляет — FWidgetRenderer* WidgetRenderer = RenderingResources->WidgetRenderer;
534     Если ( MyWidget->GetVisibility().IsVisible() )
536       Если ( (int32)RenderTarget->GetSurfaceWidth() != (int32)RenderTargetWidth || (int32)RenderTarget->GetSurfaceHeight() != (int32)RenderTargetHeight )
541         Если (RenderTarget->GameThread_GetRenderTargetResource() && RenderTarget->OverrideFormat == PF_B8G8R8A8)
543           Вызывает RenderTarget->ResizeTarget(RenderTargetWidth, RenderTargetHeight)
545         Иначе
547           Объявляет — const bool bForceLinearGamma = false;
548           Вызывает RenderTarget->InitCustomFormat(RenderTargetWidth, RenderTargetHeight, PF_B8G8R8A8, bForceLinearGamma)
549           Вызывает RenderTarget->UpdateResourceImmediate()
553       Объявляет — const float Scale = AllottedGeometry.Scale;
555       Объявляет — const FVector2D DrawSize = FVector2D(RenderTargetWidth, RenderTargetHeight);
559       Записывает в SurfaceBrush.ImageSize значение DrawSize
561       Записывает в WidgetRenderer->ViewOffset значение -ViewOffset
562       Вызывает WidgetRenderer->SetIsPrepassNeeded(false)
564       Объявляет — FVector2f WindowSize(RenderSize);
565       Объявляет — SWindow* PaintWindow = Context.WindowElementList->GetPaintWindow();
566       Если (PaintWindow)
568         Объявляет — const FVector2f ViewportSize = PaintWindow->GetViewportSize();
569         Записывает в WindowSize.X значение FMath::Max(WindowSize.X, ViewportSize.X)
570         Записывает в WindowSize.Y значение FMath::Max(WindowSize.Y, ViewportSize.Y)
572       Вызывает VirtualWindow->Resize(WindowSize)
574       Объявляет — bool bRepaintedWidgets = WidgetRenderer->DrawInvalidationRoot(VirtualWindow, RenderTarget, *this, Context, GDeferRetainedRenderingRenderThread != 0);
575       Записывает в bRenderRequested значение false
576       Вызывает Shared_WaitingToRender.Remove(this)
578       Записывает в LastDrawTime значение FApp::GetCurrentTime()
580       Возвращает bRepaintedWidgets ? EPaintRetainedContentResult::Painted : EPaintRetainedContentResult::NotPainted
585 Возвращает EPaintRetainedContentResult::NotPainted
```

<a id="sym-1586752"></a>

## SRetainerWidget::OnPaint

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 588 · function

```
int32 SRetainerWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST с фрагментами · строки 588–695

```
590 Фрагмент с неоднозначным синтаксисом — STAT(FScopeCycleCounter PaintCycleCounter(MyStatId);)
590 Операция — ;
592 Объявляет — SRetainerWidget* MutableThis = const_cast<SRetainerWidget*>(this);
594 Объявляет — bool bShouldRetainRendering = bEnableRetainedRendering;
596 Ветка препроцессора — #if WITH_EDITOR
597   Объявляет — bool bShouldSkipDesignerRendering = bIsDesignTime && (!bShowEffectsInDesigner || !GEnableDesignerRetainedRendering);
598   Записывает в bShouldRetainRendering значение bEnableRetainedRendering && !bShouldSkipDesignerRendering
601 Если (bShouldRetainRendering && IsAnythingVisibleToRender())
603   Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateRetainerWidgetPaint)
606   Объявляет — const bool bHittestCleared = HittestGrid->SetHittestArea(Args.RootGrid.GetGridOrigin(), Args.RootGrid.GetGridSize(), Args.RootGrid.GetGridWindowOrigin());
607   Если (bHittestCleared)
609     Вызывает MutableThis->RequestRender()
611   Вызывает HittestGrid->SetOwner(this)
612   Вызывает HittestGrid->SetCullingRect(MyCullingRect)
614   Объявляет — FPaintArgs NewArgs = Args.WithNewHitTestGrid(HittestGrid.Get());
617   Вызывает NewArgs.GetHittestGrid().SetUserIndex(Args.RootGrid.GetUserIndex())
619   Объявляет — FSlateInvalidationContext Context(OutDrawElements, InWidgetStyle);
620   Записывает в Context.bParentEnabled значение bParentEnabled
621   Записывает в Context.bAllowFastPathUpdate значение true
622   Записывает в Context.LayoutScaleMultiplier значение GetPrepassLayoutScaleMultiplier()
623   Записывает в Context.PaintArgs значение &NewArgs
624   Записывает в Context.IncomingLayerId значение LayerId
625   Записывает в Context.CullingRect значение MyCullingRect
627   Объявляет — EPaintRetainedContentResult PaintResult = MutableThis->PaintRetainedContentImpl(Context, AllottedGeometry, LayerId);
629   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
630     Если (PaintResult == EPaintRetainedContentResult::NotPainted || PaintResult == EPaintRetainedContentResult::TextureSizeZero || PaintResult == EPaintRetainedContentResult::TextureSizeTooBig)
634       Вызывает MutableThis->SetLastPaintType(ESlateInvalidationPaintType::None)
638   Если (PaintResult == EPaintRetainedContentResult::TextureSizeTooBig)
640     Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
642   Иначе
642     Если (PaintResult == EPaintRetainedContentResult::TextureSizeZero)
645       Возвращает LayerId
647     Иначе
649       Объявляет — UTextureRenderTarget2D* RenderTarget = RenderingResources->RenderTarget;
650       Вызывает check(RenderTarget)
652       Если (RenderTarget->GetSurfaceWidth() >= 1 && RenderTarget->GetSurfaceHeight() >= 1)
654         Объявляет — const FLinearColor ComputedColorAndOpacity(Context.WidgetStyle.GetColorAndOpacityTint() * GetColorAndOpacity() * SurfaceBrush.GetTint(Context.WidgetStyle));
656         Объявляет — const FLinearColor PremultipliedColorAndOpacity(ComputedColorAndOpacity * ComputedColorAndOpacity.A);
658         Объявляет — FWidgetRenderer* WidgetRenderer = RenderingResources->WidgetRenderer;
659         Объявляет — UMaterialInstanceDynamic* DynamicEffect = RenderingResources->DynamicEffect;
661         Объявляет — const bool bDynamicMaterialInUse = (DynamicEffect != nullptr);
662         Если (bDynamicMaterialInUse)
664           Вызывает DynamicEffect->SetTextureParameterValue(DynamicEffectTextureParameter, RenderTarget)
667         Вызывает FSlateDrawElement::MakeBox( *Context.WindowElementList, Context.IncomingLayerId, AllottedGeometry.ToPaintGeometry(), &SurfaceBrush, // We always write out the content in gamma space, so when we render the final version we need to // render without gamma correction enabled. ESlateDrawEffect::PreMultipliedAlpha | ESlateDrawEffect::NoGamma, FLinearColor(PremultipliedColorAndOpacity.R, PremultipliedColorAndOpacity.G, PremultipliedColorAndOpacity.B, PremultipliedColorAndOpacity.A) )
679       Объявляет — const bool bInheritedHittestability = Args.GetInheritedHittestability();
680       Объявляет — const bool bOutgoingHittestability = bInheritedHittestability && GetVisibility().AreChildrenHitTestVisible();
683       Если (bOutgoingHittestability)
685         Вызывает Args.GetHittestGrid().AddGrid(HittestGrid)
688       Возвращает GetCachedMaxLayerId()
691 Иначе
693   Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1586753"></a>

## SRetainerWidget::ComputeDesiredSize

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 697 · function

```
FVector2D SRetainerWidget::ComputeDesiredSize(float LayoutScaleMuliplier) const
```

AST · строки 697–707

```
699 Если ( bEnableRetainedRendering )
701   Возвращает MyWidget->GetDesiredSize()
703 Иначе
705   Возвращает SCompoundWidget::ComputeDesiredSize(LayoutScaleMuliplier)
```

<a id="sym-1586754"></a>

## SRetainerWidget::OnGlobalInvalidationToggled

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 709 · function

```
void SRetainerWidget::OnGlobalInvalidationToggled(bool bGlobalInvalidationEnabled)
```

AST · строки 709–714

```
711 Вызывает InvalidateRootChildOrder()
713 Вызывает ClearAllFastPathData(true)
```

<a id="sym-1586755"></a>

## SRetainerWidget::CustomPrepass

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 716 · function

```
bool SRetainerWidget::CustomPrepass(float LayoutScaleMultiplier)
```

AST · строки 716–736

```
718 Если (bEnableRetainedRendering)
720   Если (NeedsPrepass())
722     Вызывает SetNeedsSlowPath(true)
724   Вызывает ProcessInvalidation()
725   Если (NeedsSlowPath())
727     Объявляет — FChildren* Children = SCompoundWidget::GetChildren();
728     Вызывает Prepass_ChildLoop(LayoutScaleMultiplier, Children)
730   Возвращает false
732 Иначе
734   Возвращает true
```

<a id="sym-1586756"></a>

## SRetainerWidget::GetRootWidget

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 738 · function

```
TSharedRef<SWidget> SRetainerWidget::GetRootWidget()
```

AST · строки 738–741

```
740 Возвращает bEnableRetainedRendering ? SCompoundWidget::GetChildren()->GetChildAt(0) : SNullWidget::NullWidget
```

<a id="sym-1586757"></a>

## SRetainerWidget::PaintSlowPath

Source/Runtime/UMG/Private/Slate/SRetainerWidget.cpp, строка 743 · function

```
int32 SRetainerWidget::PaintSlowPath(const FSlateInvalidationContext & Context)
```

AST · строки 743–769

```
745 Вызывает HittestGrid->Clear()
747 Объявляет — const FGeometry& OriginalPaintSpaceGeometry = GetPaintSpaceGeometry();
748 Объявляет — FSlateRenderTransform SimplifiedRenderTransform(OriginalPaintSpaceGeometry.GetAccumulatedRenderTransform().GetMatrix().GetScale(), OriginalPaintSpaceGeometry.GetAccumulatedRenderTransform().GetTranslation());
749 Объявляет — FTransform2D ScalePosTransform(OriginalPaintSpaceGeometry.Scale, OriginalPaintSpaceGeometry.AbsolutePosition);
750 Записывает в SimplifiedRenderTransform значение Concatenate(SimplifiedRenderTransform, Inverse(ScalePosTransform))
751 Объявляет — const FGeometry NewPaintSpaceGeometry = FGeometry::MakeRoot(OriginalPaintSpaceGeometry.GetLocalSize(), FSlateLayoutTransform(OriginalPaintSpaceGeometry.Scale, OriginalPaintSpaceGeometry.AbsolutePosition)).MakeChild(SimplifiedRenderTransform, FVector2D::ZeroVector);
753 Если (GSlateEnableRetainedRenderingHittestRemap)
756   Объявляет — const FSlateRenderTransform NewToOriginalPaintSpace = Concatenate( Inverse(NewPaintSpaceGeometry.GetAccumulatedRenderTransform()), OriginalPaintSpaceGeometry.GetAccumulatedRenderTransform());
761   Вызывает HittestGrid->SetPaintToHitTestTransform(NewToOriginalPaintSpace)
763 Иначе
765   Вызывает HittestGrid->SetPaintToHitTestTransform(FSlateRenderTransform())
768 Возвращает SCompoundWidget::OnPaint(*Context.PaintArgs, NewPaintSpaceGeometry, Context.CullingRect, *Context.WindowElementList, Context.IncomingLayerId, Context.WidgetStyle, Context.bParentEnabled)
```

<a id="sym-1586758"></a>

## SWorldWidgetScreenLayer::FComponentEntry::FComponentEntry

Source/Runtime/UMG/Private/Slate/SWorldWidgetScreenLayer.cpp, строка 30 · function

```
SWorldWidgetScreenLayer::FComponentEntry::FComponentEntry()
```

Границы Ctags · строки 30–33

```
32 Пустое тело функции.
```

<a id="sym-1586759"></a>

## SWorldWidgetScreenLayer::FComponentEntry::~FComponentEntry

Source/Runtime/UMG/Private/Slate/SWorldWidgetScreenLayer.cpp, строка 35 · function

```
SWorldWidgetScreenLayer::FComponentEntry::~FComponentEntry()
```

Границы Ctags · строки 35–39

```
37 Вызывает Widget.Reset()
38 Вызывает ContainerWidget.Reset()
```

<a id="sym-1586760"></a>

## SWorldWidgetScreenLayer::Construct

Source/Runtime/UMG/Private/Slate/SWorldWidgetScreenLayer.cpp, строка 41 · function

```
void SWorldWidgetScreenLayer::Construct(const FArguments & InArgs,const FLocalPlayerContext & InPlayerContext)
```

AST · строки 41–53

```
43 Записывает в PlayerContext значение InPlayerContext
45 Записывает в bCanSupportFocus значение false
46 Записывает в DrawSize значение FVector2D(0, 0)
47 Записывает в Pivot значение FVector2D(0.5f, 0.5f)
49 Операция — ChildSlot [ SAssignNew(Canvas, SConstraintCanvas) ]
```

<a id="sym-1586761"></a>

## SWorldWidgetScreenLayer::SetWidgetDrawSize

Source/Runtime/UMG/Private/Slate/SWorldWidgetScreenLayer.cpp, строка 55 · function

```
void SWorldWidgetScreenLayer::SetWidgetDrawSize(FVector2D InDrawSize)
```

Выполняет присваивание DrawSize из InDrawSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в DrawSize значение InDrawSize
```

<a id="sym-1586762"></a>

## SWorldWidgetScreenLayer::SetWidgetPivot

Source/Runtime/UMG/Private/Slate/SWorldWidgetScreenLayer.cpp, строка 60 · function

```
void SWorldWidgetScreenLayer::SetWidgetPivot(FVector2D InPivot)
```

Выполняет присваивание Pivot из InPivot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в Pivot значение InPivot
```

<a id="sym-1586763"></a>

## SWorldWidgetScreenLayer::AddComponent

Source/Runtime/UMG/Private/Slate/SWorldWidgetScreenLayer.cpp, строка 65 · function

```
void SWorldWidgetScreenLayer::AddComponent(USceneComponent * Component,TSharedRef<SWidget> Widget)
```

AST · строки 65–83

```
67 Если ( Component )
69   Объявляет — FComponentEntry& Entry = ComponentMap.FindOrAdd(FObjectKey(Component));
70   Записывает в Entry.Component значение Component
71   Записывает в Entry.WidgetComponent значение Cast<UWidgetComponent>(Component)
72   Записывает в Entry.Widget значение Widget
74   Операция — Canvas->AddSlot() .Expose(Entry.Slot) [ SAssignNew(Entry.ContainerWidget, SBox) [ Widget ] ]
```

<a id="sym-1586764"></a>

## SWorldWidgetScreenLayer::RemoveComponent

Source/Runtime/UMG/Private/Slate/SWorldWidgetScreenLayer.cpp, строка 85 · function

```
void SWorldWidgetScreenLayer::RemoveComponent(USceneComponent * Component)
```

AST · строки 85–98

```
87 Если (ensure(Component))
89   Если (FComponentEntry* EntryPtr = ComponentMap.Find(Component))
91     Если (!EntryPtr->bRemoving)
93       Вызывает RemoveEntryFromCanvas(*EntryPtr)
94       Вызывает ComponentMap.Remove(Component)
```

<a id="sym-1586765"></a>

## SWorldWidgetScreenLayer::Tick

Source/Runtime/UMG/Private/Slate/SWorldWidgetScreenLayer.cpp, строка 100 · function

```
void SWorldWidgetScreenLayer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST с фрагментами · строки 100–232

```
102 Вызывает QUICK_SCOPE_CYCLE_COUNTER(SWorldWidgetScreenLayer_Tick)
104 Если ( APlayerController* PlayerController = PlayerContext.GetPlayerController() )
106   Если ( UGameViewportClient* ViewportClient = PlayerController->GetWorld()->GetGameViewport() )
108     Объявляет — const FGeometry& ViewportGeometry = ViewportClient->GetGameLayerManager()->GetViewportWidgetHostGeometry();
111     Объявляет — FSceneViewProjectionData ProjectionData;
112     Объявляет — FMatrix ViewProjectionMatrix;
113     Объявляет — bool bHasProjectionData = false;
115     Объявляет — ULocalPlayer const* const LP = PlayerController->GetLocalPlayer();
116     Если (LP && LP->ViewportClient)
118       Записывает в bHasProjectionData значение LP->GetProjectionData(ViewportClient->Viewport, /*out*/ ProjectionData)
119       Если (bHasProjectionData)
121         Записывает в ViewProjectionMatrix значение ProjectionData.ComputeViewProjectionMatrix()
125     Цикл — for ( auto It = ComponentMap.CreateIterator(); It; ++It )
127       Объявляет — FComponentEntry& Entry = It.Value();
129       Если ( USceneComponent* SceneComponent = Entry.Component.Get() )
131         Объявляет — FVector WorldLocation = SceneComponent->GetComponentLocation();
133         Объявляет — FVector2D ScreenPosition2D;
134         Объявляет — const bool bProjected = [&Entry, bHasProjectionData, &WorldLocation, &ScreenPosition2D, &ProjectionData, &ViewProjectionMatrix]() { if (!bHasProjectionData) { return false; } if (GSlateWorldWidgetIgnoreNotVisibleWidgets && Entry.WidgetComponent && !Entry.WidgetComponent->IsWidgetVisible()) { return false; } return FSceneView::ProjectWorldToScreen(WorldLocation, ProjectionData.GetConstrainedViewRect(), ViewProjectionMatrix, ScreenPosition2D); }();
151         Если (bProjected)
153           Объявляет — const double ViewportDist = FVector::Dist(ProjectionData.ViewOrigin, WorldLocation);
154           Объявляет — const FVector2D RoundedPosition2D(FMath::RoundToDouble(ScreenPosition2D.X), FMath::RoundToDouble(ScreenPosition2D.Y));
159           Объявляет — bool bDisablePixelSnapping = Entry.Widget->GetPixelSnapping() == EWidgetPixelSnapping::Disabled;
160           Объявляет — const FVector2D ScreenPositionToUse = bDisablePixelSnapping ? ScreenPosition2D : RoundedPosition2D;
162           Объявляет — FVector2D ViewportPosition2D;
163           Фрагмент с неоднозначным синтаксисом — USlateBlueprintLibrary::ScreenToViewport(PlayerController, ScreenPositionToUse, OUT ViewportPosition2D)
163           Операция — ;
165           Объявляет — const FVector ViewportPosition(ViewportPosition2D.X, ViewportPosition2D.Y, ViewportDist);
167           Вызывает Entry.ContainerWidget->SetVisibility(EVisibility::SelfHitTestInvisible)
169           Если ( SConstraintCanvas::FSlot* CanvasSlot = Entry.Slot )
171             Объявляет — FVector2D AbsoluteProjectedLocation = ViewportGeometry.LocalToAbsolute(FVector2D(ViewportPosition.X, ViewportPosition.Y));
172             Объявляет — FVector2D LocalPosition = AllottedGeometry.AbsoluteToLocal(AbsoluteProjectedLocation);
174             Если ( Entry.WidgetComponent )
176               Записывает в LocalPosition значение Entry.WidgetComponent->ModifyProjectedLocalPosition(ViewportGeometry, LocalPosition)
178               Объявляет — FVector2D ComponentDrawSize = Entry.WidgetComponent->GetDrawSize();
179               Объявляет — FVector2D ComponentPivot = Entry.WidgetComponent->GetPivot();
181               Вызывает CanvasSlot->SetAutoSize(ComponentDrawSize.IsZero() || Entry.WidgetComponent->GetDrawAtDesiredSize())
182               Вызывает CanvasSlot->SetOffset(FMargin(LocalPosition.X, LocalPosition.Y, ComponentDrawSize.X, ComponentDrawSize.Y))
183               Вызывает CanvasSlot->SetAnchors(FAnchors(0, 0, 0, 0))
184               Вызывает CanvasSlot->SetAlignment(ComponentPivot)
186               Если (GSlateWorldWidgetZOrder != 0)
188                 Вызывает CanvasSlot->SetZOrder(static_cast<float>(- ViewportPosition.Z))
191             Иначе
193               Вызывает CanvasSlot->SetAutoSize(DrawSize.IsZero())
194               Вызывает CanvasSlot->SetOffset(FMargin(LocalPosition.X, LocalPosition.Y, DrawSize.X, DrawSize.Y))
195               Вызывает CanvasSlot->SetAnchors(FAnchors(0, 0, 0, 0))
196               Вызывает CanvasSlot->SetAlignment(Pivot)
198               Если (GSlateWorldWidgetZOrder != 0)
200                 Вызывает CanvasSlot->SetZOrder(static_cast<float>( - ViewportPosition.Z))
205         Иначе
207           Вызывает Entry.ContainerWidget->SetVisibility(EVisibility::Collapsed)
210       Иначе
212         Вызывает RemoveEntryFromCanvas(Entry)
213         Вызывает It.RemoveCurrent()
214         Переходит к следующей итерации — continue;
219     Завершает вызов без значения
223 Если (GSlateIsOnFastUpdatePath)
226   Цикл — for (auto It = ComponentMap.CreateIterator(); It; ++It)
228     Объявляет — FComponentEntry& Entry = It.Value();
229     Вызывает Entry.ContainerWidget->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-1586766"></a>

## SWorldWidgetScreenLayer::Tick::__anon91fb4ecf0102

Source/Runtime/UMG/Private/Slate/SWorldWidgetScreenLayer.cpp, строка 135 · function

```
SWorldWidgetScreenLayer::Tick::__anon91fb4ecf0102()
```

Лямбда AST · строки 135–149

```
134 Захват лямбды — [&Entry, bHasProjectionData, &WorldLocation, &ScreenPosition2D, &ProjectionData, &ViewProjectionMatrix]
136 Если (!bHasProjectionData)
138   Возвращает false
141 Если (GSlateWorldWidgetIgnoreNotVisibleWidgets && Entry.WidgetComponent && !Entry.WidgetComponent->IsWidgetVisible())
145   Возвращает false
148 Возвращает FSceneView::ProjectWorldToScreen(WorldLocation, ProjectionData.GetConstrainedViewRect(), ViewProjectionMatrix, ScreenPosition2D)
```

<a id="sym-1586767"></a>

## SWorldWidgetScreenLayer::RemoveEntryFromCanvas

Source/Runtime/UMG/Private/Slate/SWorldWidgetScreenLayer.cpp, строка 234 · function

```
void SWorldWidgetScreenLayer::RemoveEntryFromCanvas(SWorldWidgetScreenLayer::FComponentEntry & Entry)
```

AST · строки 234–243

```
237 Записывает в Entry.bRemoving значение true
239 Если (TSharedPtr<SWidget> ContainerWidget = Entry.ContainerWidget)
241   Вызывает Canvas->RemoveSlot(ContainerWidget.ToSharedRef())
```

<a id="sym-1586768"></a>

## SWorldWidgetScreenLayer::ComputeDesiredSize

Source/Runtime/UMG/Private/Slate/SWorldWidgetScreenLayer.cpp, строка 245 · function

```
FVector2D SWorldWidgetScreenLayer::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает FVector2D(0, 0)
```

<a id="sym-1586769"></a>

## StaticMeshToSlateRenderData

Source/Runtime/UMG/Private/Slate/SlateVectorArtData.cpp, строка 14 · function

```
void StaticMeshToSlateRenderData(const UStaticMesh & DataSource,TArray<FSlateMeshVertex> & OutSlateVerts,TArray<uint32> & OutIndexes,FVector2D & OutExtentMin,FVector2D & OutExtentMax)
```

AST · строки 14–110

```
16 Записывает в OutExtentMin значение FVector2D(FLT_MAX, FLT_MAX)
17 Записывает в OutExtentMax значение FVector2D(-FLT_MAX, -FLT_MAX)
19 Объявляет — const FStaticMeshLODResources& LOD = DataSource.GetRenderData()->LODResources[0];
20 Объявляет — const int32 NumSections = LOD.Sections.Num();
21 Если (NumSections > 1)
23   Вызывает UE_LOGF(LogUMG, Warning, "StaticMesh %ls has %d sections. SMeshWidget expects a static mesh with 1 section.", *DataSource.GetName(), NumSections)
25 Иначе
29   Объявляет — const uint32 NumVerts = LOD.VertexBuffers.PositionVertexBuffer.GetNumVertices();
30   Вызывает OutSlateVerts.Empty()
31   Вызывает OutSlateVerts.Reserve(NumVerts)
33   Объявляет — static const int32 MAX_SUPPORTED_UV_SETS = 6;
34   Объявляет — const int32 TexCoordsPerVertex = LOD.GetNumTexCoords();
35   Если (TexCoordsPerVertex > MAX_SUPPORTED_UV_SETS)
37     Вызывает UE_LOGF(LogStaticMesh, Warning, "[%ls] has %d UV sets; slate vertex data supports at most %d", *DataSource.GetName(), TexCoordsPerVertex, MAX_SUPPORTED_UV_SETS)
40   Цикл — for (uint32 i = 0; i < NumVerts; ++i)
43     Объявляет — const FVector3f& Position = LOD.VertexBuffers.PositionVertexBuffer.VertexPosition(i);
44     Записывает в OutExtentMin.X значение FMath::Min(Position.X, OutExtentMin.X)
45     Записывает в OutExtentMin.Y значение FMath::Min(Position.Y, OutExtentMin.Y)
46     Записывает в OutExtentMax.X значение FMath::Max(Position.X, OutExtentMax.X)
47     Записывает в OutExtentMax.Y значение FMath::Max(Position.Y, OutExtentMax.Y)
50     Объявляет — FColor Color = (LOD.VertexBuffers.ColorVertexBuffer.GetNumVertices() > 0) ? LOD.VertexBuffers.ColorVertexBuffer.VertexColor(i) : FColor::White;
53     Объявляет — const FVector2f& UV0 = (TexCoordsPerVertex > 0) ? LOD.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(i, 0) : FVector2f(1, 1);
55     Объявляет — const FVector2f& UV1 = (TexCoordsPerVertex > 1) ? LOD.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(i, 1) : FVector2f(1, 1);
57     Объявляет — const FVector2f& UV2 = (TexCoordsPerVertex > 2) ? LOD.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(i, 2) : FVector2f(1, 1);
59     Объявляет — const FVector2f& UV3 = (TexCoordsPerVertex > 3) ? LOD.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(i, 3) : FVector2f(1, 1);
61     Объявляет — const FVector2f& UV4 = (TexCoordsPerVertex > 4) ? LOD.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(i, 4) : FVector2f(1, 1);
63     Объявляет — const FVector2f& UV5 = (TexCoordsPerVertex > 5) ? LOD.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(i, 5) : FVector2f(1, 1);
65     Вызывает OutSlateVerts.Add(FSlateMeshVertex( FVector2f(Position.X, Position.Y), Color, UV0, UV1, UV2, UV3, UV4, UV5 ))
80   Объявляет — FIndexArrayView SourceIndexes = LOD.IndexBuffer.GetArrayView();
81   Объявляет — const int32 NumIndexes = SourceIndexes.Num();
82   Вызывает OutIndexes.Empty()
83   Вызывает OutIndexes.Reserve(NumIndexes)
84   Цикл — for (int32 i = 0; i < NumIndexes; ++i)
86     Вызывает OutIndexes.Add(SourceIndexes[i])
92   Вызывает ensure(NumIndexes % 3 == 0)
93   Цикл — for (int32 a = 0; a < NumIndexes; a += 3)
95     Цикл — for (int32 b = 0; b < NumIndexes; b += 3)
97       Объявляет — const float VertADepth = LOD.VertexBuffers.PositionVertexBuffer.VertexPosition(OutIndexes[a]).Z;
98       Объявляет — const float VertBDepth = LOD.VertexBuffers.PositionVertexBuffer.VertexPosition(OutIndexes[b]).Z;
99       Если ( VertADepth < VertBDepth )
102         Вызывает Swap(OutIndexes[a + 0], OutIndexes[b + 0])
103         Вызывает Swap(OutIndexes[a + 1], OutIndexes[b + 1])
104         Вызывает Swap(OutIndexes[a + 2], OutIndexes[b + 2])
```

<a id="sym-1586770"></a>

## USlateVectorArtData::USlateVectorArtData

Source/Runtime/UMG/Private/Slate/SlateVectorArtData.cpp, строка 113 · function

```
USlateVectorArtData::USlateVectorArtData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 113–117

```
114 Инициализирует — : Super(ObjectInitializer)
115 Пустое тело функции.
```

<a id="sym-1586771"></a>

## USlateVectorArtData::GetVertexData

Source/Runtime/UMG/Private/Slate/SlateVectorArtData.cpp, строка 119 · function

```
const TArray<FSlateMeshVertex> & USlateVectorArtData::GetVertexData() const
```

Границы Ctags · строки 119–122

```
121 Возвращает VertexData
```

<a id="sym-1586772"></a>

## USlateVectorArtData::GetIndexData

Source/Runtime/UMG/Private/Slate/SlateVectorArtData.cpp, строка 124 · function

```
const TArray<uint32> & USlateVectorArtData::GetIndexData() const
```

Границы Ctags · строки 124–127

```
126 Возвращает IndexData
```

<a id="sym-1586773"></a>

## USlateVectorArtData::GetMaterial

Source/Runtime/UMG/Private/Slate/SlateVectorArtData.cpp, строка 129 · function

```
UMaterialInterface * USlateVectorArtData::GetMaterial() const
```

AST · строки 129–132

```
131 Возвращает Material
```

<a id="sym-1586774"></a>

## USlateVectorArtData::ConvertToMaterialInstanceDynamic

Source/Runtime/UMG/Private/Slate/SlateVectorArtData.cpp, строка 134 · function

```
UMaterialInstanceDynamic * USlateVectorArtData::ConvertToMaterialInstanceDynamic()
```

AST · строки 134–148

```
136 Вызывает EnsureValidData()
137 Объявляет — UMaterialInstanceDynamic* ExistingMID = Cast<UMaterialInstanceDynamic>(Material);
138 Если (ExistingMID == nullptr)
140   Объявляет — UMaterialInstanceDynamic* NewMID = UMaterialInstanceDynamic::Create(Material, this);
141   Записывает в Material значение NewMID
142   Возвращает NewMID
144 Иначе
146   Возвращает ExistingMID
```

<a id="sym-1586775"></a>

## USlateVectorArtData::EnsureValidData

Source/Runtime/UMG/Private/Slate/SlateVectorArtData.cpp, строка 150 · function

```
void USlateVectorArtData::EnsureValidData()
```

AST · строки 150–167

```
152 Ветка препроцессора — #if WITH_EDITORONLY_DATA
153   Если (MeshAsset)
155     Вызывает InitFromStaticMesh(*MeshAsset)
157   Иначе
159     Записывает в SourceMaterial значение nullptr
160     Вызывает VertexData.Reset()
161     Вызывает IndexData.Reset()
162     Записывает в Material значение nullptr
163     Записывает в ExtentMin значение FVector2D(FLT_MAX, FLT_MAX)
164     Записывает в ExtentMax значение FVector2D(-FLT_MAX, -FLT_MAX)
```

<a id="sym-1586776"></a>

## USlateVectorArtData::PreSave

Source/Runtime/UMG/Private/Slate/SlateVectorArtData.cpp, строка 169 · function

```
void USlateVectorArtData::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 169–173

```
171 Вызывает Super::PreSave(ObjectSaveContext)
172 Вызывает EnsureValidData()
```

<a id="sym-1586777"></a>

## USlateVectorArtData::InitFromStaticMesh

Source/Runtime/UMG/Private/Slate/SlateVectorArtData.cpp, строка 176 · function

```
void USlateVectorArtData::InitFromStaticMesh(const UStaticMesh & InSourceMesh)
```

AST · строки 176–187

```
178 Если (SourceMaterial != InSourceMesh.GetMaterial(0))
180   Записывает в SourceMaterial значение InSourceMesh.GetMaterial(0)
181   Записывает в Material значение SourceMaterial
184 Вызывает ensureMsgf(Material != nullptr, TEXT("USlateVectorArtData::InitFromStaticMesh() expected %s to have a material assigned."), *InSourceMesh.GetFullName())
186 Вызывает StaticMeshToSlateRenderData(InSourceMesh, VertexData, IndexData, ExtentMin, ExtentMax)
```

<a id="sym-1586778"></a>

## USlateVectorArtData::GetDesiredSize

Source/Runtime/UMG/Private/Slate/SlateVectorArtData.cpp, строка 190 · function

```
FVector2D USlateVectorArtData::GetDesiredSize() const
```

AST · строки 190–193

```
192 Возвращает GetExtentMax() - GetExtentMin()
```

<a id="sym-1586779"></a>

## USlateVectorArtData::GetExtentMin

Source/Runtime/UMG/Private/Slate/SlateVectorArtData.cpp, строка 195 · function

```
FVector2D USlateVectorArtData::GetExtentMin() const
```

AST · строки 195–198

```
197 Возвращает ExtentMin
```

<a id="sym-1586780"></a>

## USlateVectorArtData::GetExtentMax

Source/Runtime/UMG/Private/Slate/SlateVectorArtData.cpp, строка 200 · function

```
FVector2D USlateVectorArtData::GetExtentMax() const
```

AST · строки 200–203

```
202 Возвращает ExtentMax
```

<a id="sym-1586781"></a>

## FSlateVectorArtInstanceData::SetPositionFixedPoint16

Source/Runtime/UMG/Private/Slate/SlateVectorArtInstanceData.cpp, строка 5 · function

```
void FSlateVectorArtInstanceData::SetPositionFixedPoint16(FVector2D Position)
```

AST · строки 5–20

```
12 Объявляет — uint32 CurrentDataX = static_cast<uint32>(GetData().X) & 0xFFFF0000;
13 Записывает в GetData().X значение CurrentDataX | FMath::RoundToInt32(Position.X*8.0f) << 0
17 Объявляет — uint32 CurrentDataY = static_cast<uint32>(GetData().Y) & 0xFFFF0000;
18 Записывает в GetData().Y значение CurrentDataY | FMath::RoundToInt32(Position.Y*8.0f) << 0
```

<a id="sym-1586782"></a>

## FSlateVectorArtInstanceData::SetScaleFixedPoint16

Source/Runtime/UMG/Private/Slate/SlateVectorArtInstanceData.cpp, строка 22 · function

```
void FSlateVectorArtInstanceData::SetScaleFixedPoint16(float Scale)
```

AST · строки 22–28

```
26 Объявляет — uint32 CurrentDataZ = static_cast<uint32>(GetData().Z) & 0xFFFF0000;
27 Записывает в GetData().Z значение CurrentDataZ | FMath::RoundToInt(Scale*256.0f) << 0
```

<a id="sym-1586783"></a>

## FSlateVectorArtInstanceData::SetPosition

Source/Runtime/UMG/Private/Slate/SlateVectorArtInstanceData.cpp, строка 30 · function

```
void FSlateVectorArtInstanceData::SetPosition(FVector2D Position)
```

AST · строки 30–34

```
32 Записывает в GetData().X значение Position.X
33 Записывает в GetData().Y значение Position.Y
```

<a id="sym-1586784"></a>

## FSlateVectorArtInstanceData::SetScale

Source/Runtime/UMG/Private/Slate/SlateVectorArtInstanceData.cpp, строка 36 · function

```
void FSlateVectorArtInstanceData::SetScale(float Scale)
```

AST · строки 36–39

```
38 Записывает в GetData().Z значение Scale
```

<a id="sym-1586785"></a>

## FSlateVectorArtInstanceData::SetBaseAddress

Source/Runtime/UMG/Private/Slate/SlateVectorArtInstanceData.cpp, строка 41 · function

```
void FSlateVectorArtInstanceData::SetBaseAddress(float Address)
```

AST · строки 41–44

```
43 Записывает в GetData().W значение Address
```

<a id="sym-1586786"></a>

## FUMGDragDropOp::FUMGDragDropOp

Source/Runtime/UMG/Private/Slate/UMGDragDropOp.cpp, строка 18 · function

```
FUMGDragDropOp::FUMGDragDropOp()
```

AST · строки 18–23

```
19 Инициализирует — : DragOperation(nullptr) , GameViewport(nullptr)
22 Записывает в StartTime значение FSlateApplicationBase::Get().GetCurrentTime()
```

<a id="sym-1586787"></a>

## FUMGDragDropOp::AddReferencedObjects

Source/Runtime/UMG/Private/Slate/UMGDragDropOp.cpp, строка 25 · function

```
void FUMGDragDropOp::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами DragOperation. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Collector.AddReferencedObject(DragOperation)
```

<a id="sym-1586788"></a>

## FUMGDragDropOp::GetReferencerName

Source/Runtime/UMG/Private/Slate/UMGDragDropOp.cpp, строка 30 · function

```
FString FUMGDragDropOp::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FUMGDragDropOp". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает TEXT("FUMGDragDropOp")
```

<a id="sym-1586789"></a>

## FUMGDragDropOp::Construct

Source/Runtime/UMG/Private/Slate/UMGDragDropOp.cpp, строка 35 · function

```
void FUMGDragDropOp::Construct()
```

AST · строки 35–38

```
36 Пустое тело функции.
```

<a id="sym-1586790"></a>

## FUMGDragDropOp::AffectedByPointerEvent

Source/Runtime/UMG/Private/Slate/UMGDragDropOp.cpp, строка 40 · function

```
bool FUMGDragDropOp::AffectedByPointerEvent(const FPointerEvent & PointerEvent)
```

AST · строки 40–43

```
42 Возвращает DragOperation && PointerEvent.GetPointerIndex() == PointerIndex
```

<a id="sym-1586791"></a>

## FUMGDragDropOp::OnDrop

Source/Runtime/UMG/Private/Slate/UMGDragDropOp.cpp, строка 45 · function

```
void FUMGDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 45–65

```
47 Если ( DragOperation )
49   Если ( bDropWasHandled && MouseEvent.GetPointerIndex() == PointerIndex )
51     Вызывает DragOperation->Drop(MouseEvent)
53   Иначе
55     Если ( TSharedPtr<SObjectWidget> SourceUserWidgetPtr = SourceUserWidget.Pin() )
57       Вызывает SourceUserWidgetPtr->OnDragCancelled(FDragDropEvent(MouseEvent, AsShared()), DragOperation)
60     Вызывает DragOperation->DragCancelled(MouseEvent)
64 Вызывает FDragDropOperation::OnDrop(bDropWasHandled, MouseEvent)
```

<a id="sym-1586792"></a>

## FUMGDragDropOp::OnDragged

Source/Runtime/UMG/Private/Slate/UMGDragDropOp.cpp, строка 67 · function

```
void FUMGDragDropOp::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 67–131

```
69 Если ( DragOperation && DragDropEvent.GetPointerIndex() == PointerIndex)
71   Вызывает DragOperation->Dragged(DragDropEvent)
73   Объявляет — FVector2D CachedDesiredSize = DecoratorWidget->GetDesiredSize();
75   Объявляет — FVector2D Position = DragDropEvent.GetScreenSpacePosition();
76   Обновляет Position операцией += с CachedDesiredSize * DragOperation->Offset
78   Выбор ветви — switch ( DragOperation->Pivot )
80     Ветка EDragPivot::MouseDown
81       Обновляет Position операцией += с MouseDownOffset
82       Выходит из ближайшего цикла или switch — break;
84     Ветка EDragPivot::TopLeft
86       Выходит из ближайшего цикла или switch — break;
87     Ветка EDragPivot::TopCenter
88       Обновляет Position операцией -= с CachedDesiredSize * FVector2D(0.5f, 0)
89       Выходит из ближайшего цикла или switch — break;
90     Ветка EDragPivot::TopRight
91       Обновляет Position операцией -= с CachedDesiredSize * FVector2D(1, 0)
92       Выходит из ближайшего цикла или switch — break;
94     Ветка EDragPivot::CenterLeft
95       Обновляет Position операцией -= с CachedDesiredSize * FVector2D(0, 0.5f)
96       Выходит из ближайшего цикла или switch — break;
97     Ветка EDragPivot::CenterCenter
98       Обновляет Position операцией -= с CachedDesiredSize * FVector2D(0.5f, 0.5f)
99       Выходит из ближайшего цикла или switch — break;
100     Ветка EDragPivot::CenterRight
101       Обновляет Position операцией -= с CachedDesiredSize * FVector2D(1.0f, 0.5f)
102       Выходит из ближайшего цикла или switch — break;
104     Ветка EDragPivot::BottomLeft
105       Обновляет Position операцией -= с CachedDesiredSize * FVector2D(0, 1)
106       Выходит из ближайшего цикла или switch — break;
107     Ветка EDragPivot::BottomCenter
108       Обновляет Position операцией -= с CachedDesiredSize * FVector2D(0.5f, 1)
109       Выходит из ближайшего цикла или switch — break;
110     Ветка EDragPivot::BottomRight
111       Обновляет Position операцией -= с CachedDesiredSize * FVector2D(1, 1)
112       Выходит из ближайшего цикла или switch — break;
115   Объявляет — const double AnimationTime = 0.150;
117   Объявляет — double DeltaTime = FSlateApplicationBase::Get().GetCurrentTime() - StartTime;
119   Если ( DeltaTime < AnimationTime )
121     Объявляет — double T = DeltaTime / AnimationTime;
122     Объявляет — FVector2D LerpPosition = ( Position - StartingScreenPos ) * T;
124     Записывает в DecoratorPosition значение StartingScreenPos + LerpPosition
126   Иначе
128     Записывает в DecoratorPosition значение Position
```

<a id="sym-1586793"></a>

## FUMGDragDropOp::GetDefaultDecorator

Source/Runtime/UMG/Private/Slate/UMGDragDropOp.cpp, строка 133 · function

```
TSharedPtr<SWidget> FUMGDragDropOp::GetDefaultDecorator() const
```

AST · строки 133–136

```
135 Возвращает DecoratorWidget
```

<a id="sym-1586794"></a>

## FUMGDragDropOp::OnCursorQuery

Source/Runtime/UMG/Private/Slate/UMGDragDropOp.cpp, строка 138 · function

```
FCursorReply FUMGDragDropOp::OnCursorQuery()
```

AST · строки 138–168

```
140 Объявляет — FCursorReply CursorReply = FGameDragDropOperation::OnCursorQuery();
142 Если ( !CursorReply.IsEventHandled() )
144   Записывает в CursorReply значение CursorReply.Cursor(EMouseCursor::Default)
147 Если ( UGameViewportClient* GameViewportPtr = GameViewport.Get() )
149   Объявляет — TOptional<TSharedRef<SWidget>> CursorWidget = GameViewportPtr->MapCursor(nullptr, CursorReply);
150   Если ( CursorWidget.IsSet() )
152     Вызывает CursorReply.SetCursorWidget(GameViewportPtr->GetWindow(), CursorWidget.GetValue())
156 Если (TSharedPtr<SObjectWidget> SourceUserWidgetObj = SourceUserWidget.Pin())
158   Если (UUserWidget* SourceUserWidgetPtr = SourceUserWidgetObj->GetWidgetObject())
160     Если (SourceUserWidgetPtr->bOverride_Cursor)
162       Записывает в CursorReply значение CursorReply.Cursor(SourceUserWidgetPtr->GetCursor())
167 Возвращает CursorReply
```

<a id="sym-1586795"></a>

## FUMGDragDropOp::New

Source/Runtime/UMG/Private/Slate/UMGDragDropOp.cpp, строка 170 · function

```
TSharedRef<FUMGDragDropOp> FUMGDragDropOp::New(UDragDropOperation * InOperation,const int32 PointerIndex,const FVector2D & PointerPosition,const FVector2D & ScreenPositionOfDragee,float DPIScale,TSharedPtr<SObjectWidget> SourceUserWidget)
```

AST · строки 170–207

```
172 Вызывает check(InOperation)
173 Вызывает check(SourceUserWidget)
175 Объявляет — TSharedRef<FUMGDragDropOp> Operation = MakeShareable(new FUMGDragDropOp());
176 Записывает в Operation->PointerIndex значение PointerIndex
177 Записывает в Operation->MouseDownOffset значение ScreenPositionOfDragee - PointerPosition
178 Записывает в Operation->StartingScreenPos значение ScreenPositionOfDragee
179 Записывает в Operation->SourceUserWidget значение SourceUserWidget
180 Записывает в Operation->GameViewport значение SourceUserWidget->GetWidgetObject()->GetWorld()->GetGameViewport()
181 Записывает в Operation->DragOperation значение InOperation
183 Объявляет — TSharedPtr<SWidget> DragVisual;
184 Если ( InOperation->DefaultDragVisual == nullptr )
186   Записывает в DragVisual значение SNew(STextBlock) .Text(FText::FromString(InOperation->Tag))
189 Иначе
192   Записывает в DragVisual значение InOperation->DefaultDragVisual->TakeWidget()
195 Записывает в Operation->DecoratorWidget значение SNew(SDPIScaler) .DPIScale(DPIScale) [ DragVisual.ToSharedRef() ]
202 Вызывает Operation->DecoratorWidget->SlatePrepass()
204 Вызывает Operation->Construct()
206 Возвращает Operation
```

<a id="sym-1586796"></a>

## FWidgetRenderer::FWidgetRenderer

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 21 · function

```
FWidgetRenderer::FWidgetRenderer(bool bUseGammaCorrection,bool bInClearTarget)
```

AST · строки 21–34

```
22 Инициализирует — : bPrepassNeeded(true) , bClearHitTestGrid(true) , bUseGammaSpace(bUseGammaCorrection) , bClearTarget(bInClearTarget) , ViewOffset(0.0f, 0.0f)
28 Ветка препроцессора — #if !UE_SERVER
29   Если ( LIKELY(FApp::CanEverRender()) )
31     Записывает в Renderer значение FModuleManager::Get().LoadModuleChecked<ISlateRHIRendererModule>("SlateRHIRenderer").CreateSlate3DRenderer(bUseGammaSpace)
```

<a id="sym-1586797"></a>

## FWidgetRenderer::~FWidgetRenderer

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 36 · function

```
FWidgetRenderer::~FWidgetRenderer()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1586798"></a>

## FWidgetRenderer::GetSlateRenderer

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 40 · function

```
ISlate3DRenderer * FWidgetRenderer::GetSlateRenderer()
```

Возвращает результат Renderer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Renderer.Get()
```

<a id="sym-1586799"></a>

## FWidgetRenderer::SetUseGammaCorrection

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 45 · function

```
void FWidgetRenderer::SetUseGammaCorrection(bool bInUseGammaSpace)
```

AST · строки 45–55

```
47 Записывает в bUseGammaSpace значение bInUseGammaSpace
49 Ветка препроцессора — #if !UE_SERVER
50   Если (LIKELY(FApp::CanEverRender()))
52     Вызывает Renderer->SetUseGammaCorrection(bInUseGammaSpace)
```

<a id="sym-1586800"></a>

## FWidgetRenderer::SetApplyColorDeficiencyCorrection

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 57 · function

```
void FWidgetRenderer::SetApplyColorDeficiencyCorrection(bool bInApplyColorCorrection)
```

AST · строки 57–65

```
59 Ветка препроцессора — #if !UE_SERVER
60   Если (LIKELY(FApp::CanEverRender()))
62     Вызывает Renderer->SetApplyColorDeficiencyCorrection(bInApplyColorCorrection)
```

<a id="sym-1586801"></a>

## FWidgetRenderer::DrawWidget

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 67 · function

```
UTextureRenderTarget2D * FWidgetRenderer::DrawWidget(const TSharedRef<SWidget> & Widget,FVector2D DrawSize)
```

AST · строки 67–79

```
69 Если ( LIKELY(FApp::CanEverRender()) )
71   Объявляет — UTextureRenderTarget2D* RenderTarget = FWidgetRenderer::CreateTargetFor(DrawSize, TF_Bilinear, bUseGammaSpace);
73   Вызывает DrawWidget(RenderTarget, Widget, DrawSize, 0, false)
75   Возвращает RenderTarget
78 Возвращает nullptr
```

<a id="sym-1586802"></a>

## FWidgetRenderer::CreateTargetFor

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 81 · function

```
UTextureRenderTarget2D * FWidgetRenderer::CreateTargetFor(FVector2D DrawSize,TextureFilter InFilter,bool bUseGammaCorrection)
```

AST · строки 81–100

```
83 Если ( LIKELY(FApp::CanEverRender()) )
85   Объявляет — const bool bIsLinearSpace = !bUseGammaCorrection;
86   Объявляет — const EPixelFormat requestedFormat = FSlateApplication::Get().GetRenderer()->GetSlateRecommendedColorFormat();
88   Объявляет — UTextureRenderTarget2D* RenderTarget = NewObject<UTextureRenderTarget2D>();
89   Записывает в RenderTarget->Filter значение InFilter
90   Записывает в RenderTarget->ClearColor значение FLinearColor::Transparent
91   Записывает в RenderTarget->SRGB значение bIsLinearSpace
92   Записывает в RenderTarget->TargetGamma значение 1
93   Вызывает RenderTarget->InitCustomFormat(FMath::FloorToInt32(DrawSize.X), FMath::FloorToInt32(DrawSize.Y), requestedFormat, bIsLinearSpace)
94   Вызывает RenderTarget->UpdateResourceImmediate(true)
96   Возвращает RenderTarget
99 Возвращает nullptr
```

<a id="sym-1586803"></a>

## FWidgetRenderer::DrawWidget

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 102 · function

```
void FWidgetRenderer::DrawWidget(FRenderTarget * RenderTarget,const TSharedRef<SWidget> & Widget,FVector2D DrawSize,float DeltaTime,bool bDeferRenderTargetUpdate)
```

Передаёт управление DrawWidget с аргументами RenderTarget, Widget, 1.f, DrawSize, DeltaTime, bDeferRenderTargetUpdate. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает DrawWidget(RenderTarget, Widget, 1.f, DrawSize, DeltaTime, bDeferRenderTargetUpdate)
```

<a id="sym-1586804"></a>

## FWidgetRenderer::DrawWidget

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 107 · function

```
void FWidgetRenderer::DrawWidget(UTextureRenderTarget2D * RenderTarget,const TSharedRef<SWidget> & Widget,FVector2D DrawSize,float DeltaTime,bool bDeferRenderTargetUpdate)
```

AST · строки 107–110

```
109 Вызывает DrawWidget(RenderTarget->GameThread_GetRenderTargetResource(), Widget, DrawSize, DeltaTime, bDeferRenderTargetUpdate)
```

<a id="sym-1586805"></a>

## FWidgetRenderer::DrawWidget

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 112 · function

```
void FWidgetRenderer::DrawWidget(FRenderTarget * RenderTarget,const TSharedRef<SWidget> & Widget,float Scale,FVector2D DrawSize,float DeltaTime,bool bDeferRenderTargetUpdate)
```

AST · строки 112–135

```
120 Объявляет — TSharedRef<SVirtualWindow> Window = SNew(SVirtualWindow).Size(DrawSize);
121 Объявляет — TUniquePtr<FHittestGrid> HitTestGrid = MakeUnique<FHittestGrid>();
123 Объявляет — TSharedPtr<SWidget> OldParent = Widget->GetParentWidget();
124 Вызывает Window->SetContent(Widget)
125 Вызывает Window->Resize(DrawSize)
127 Вызывает DrawWindow(RenderTarget, *HitTestGrid, Window, Scale, DrawSize, DeltaTime, bDeferRenderTargetUpdate)
131 Если (OldParent.IsValid())
133   Вызывает Widget->AssignParentWidget(OldParent)
```

<a id="sym-1586806"></a>

## FWidgetRenderer::DrawWidget

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 137 · function

```
void FWidgetRenderer::DrawWidget(UTextureRenderTarget2D * RenderTarget,const TSharedRef<SWidget> & Widget,float Scale,FVector2D DrawSize,float DeltaTime,bool bDeferRenderTargetUpdate)
```

AST · строки 137–146

```
145 Вызывает DrawWidget(RenderTarget->GameThread_GetRenderTargetResource(), Widget, Scale, DrawSize, DeltaTime, bDeferRenderTargetUpdate)
```

<a id="sym-1586807"></a>

## FWidgetRenderer::DrawWindow

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 148 · function

```
void FWidgetRenderer::DrawWindow(FRenderTarget * RenderTarget,FHittestGrid & HitTestGrid,TSharedRef<SWindow> Window,float Scale,FVector2D DrawSize,float DeltaTime,bool bDeferRenderTargetUpdate)
```

AST · строки 148–169

```
157 Объявляет — FGeometry WindowGeometry = FGeometry::MakeRoot(DrawSize * (1.0f / Scale), FSlateLayoutTransform(Scale));
159 Вызывает DrawWindow ( RenderTarget, HitTestGrid, Window, WindowGeometry, WindowGeometry.GetLayoutBoundingRect(), DeltaTime, bDeferRenderTargetUpdate )
```

<a id="sym-1586808"></a>

## FWidgetRenderer::DrawWindow

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 171 · function

```
void FWidgetRenderer::DrawWindow(UTextureRenderTarget2D * RenderTarget,FHittestGrid & HitTestGrid,TSharedRef<SWindow> Window,float Scale,FVector2D DrawSize,float DeltaTime,bool bDeferRenderTargetUpdate)
```

AST · строки 171–181

```
180 Вызывает DrawWindow(RenderTarget->GameThread_GetRenderTargetResource(), HitTestGrid, Window, Scale, DrawSize, DeltaTime, bDeferRenderTargetUpdate)
```

<a id="sym-1586809"></a>

## FWidgetRenderer::DrawWindow

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 183 · function

```
void FWidgetRenderer::DrawWindow(FRenderTarget * RenderTarget,FHittestGrid & HitTestGrid,TSharedRef<SWindow> Window,FGeometry WindowGeometry,FSlateRect WindowClipRect,float DeltaTime,bool bDeferRenderTargetUpdate)
```

AST · строки 183–194

```
192 Объявляет — FPaintArgs PaintArgs(nullptr, HitTestGrid, FVector2D::ZeroVector, FApp::GetCurrentTime(), DeltaTime);
193 Вызывает DrawWindow(PaintArgs, RenderTarget, Window, WindowGeometry, WindowClipRect, DeltaTime, bDeferRenderTargetUpdate)
```

<a id="sym-1586810"></a>

## FWidgetRenderer::DrawWindow

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 196 · function

```
void FWidgetRenderer::DrawWindow(UTextureRenderTarget2D * RenderTarget,FHittestGrid & HitTestGrid,TSharedRef<SWindow> Window,FGeometry WindowGeometry,FSlateRect WindowClipRect,float DeltaTime,bool bDeferRenderTargetUpdate)
```

AST · строки 196–206

```
205 Вызывает DrawWindow(RenderTarget->GameThread_GetRenderTargetResource(), HitTestGrid, Window, WindowGeometry, WindowClipRect, DeltaTime, bDeferRenderTargetUpdate)
```

<a id="sym-1586811"></a>

## FWidgetRenderer::DrawWindow

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 208 · function

```
void FWidgetRenderer::DrawWindow(const FPaintArgs & PaintArgs,FRenderTarget * RenderTarget,TSharedRef<SWindow> Window,FGeometry WindowGeometry,FSlateRect WindowClipRect,float DeltaTime,bool bDeferRenderTargetUpdate)
```

AST · строки 208–274

```
217 Ветка препроцессора — #if !UE_SERVER
218   Объявляет — FSlateRenderer* MainSlateRenderer = FSlateApplication::Get().GetRenderer();
219   Объявляет — FScopeLock ScopeLock(MainSlateRenderer->GetResourceCriticalSection());
221   Если (LIKELY(FApp::CanEverRender()))
223     Если (bPrepassNeeded)
226       Вызывает Window->SlatePrepass(WindowGeometry.Scale)
229     Вызывает PaintArgs.GetHittestGrid().SetHittestArea(WindowClipRect.GetTopLeft(), WindowClipRect.GetSize())
231     Если (bClearHitTestGrid)
234       Вызывает PaintArgs.GetHittestGrid().Clear()
239     Объявляет — ISlate3DRenderer::FScopedAcquireDrawBuffer ScopedDrawBuffer{ *Renderer, bDeferRenderTargetUpdate };
240     Объявляет — FSlateWindowElementList& WindowElementList = ScopedDrawBuffer.GetDrawBuffer().AddWindowElementList(Window);
243     Объявляет — int32 MaxLayerId = Window->Paint( PaintArgs, WindowGeometry, WindowClipRect, WindowElementList, 0, FWidgetStyle(), Window->IsEnabled());
252     Записывает в DeferredPaints значение WindowElementList.GetDeferredPaintList()
254     Вызывает Renderer->DrawWindow_GameThread(ScopedDrawBuffer.GetDrawBuffer())
256     Записывает в ScopedDrawBuffer.GetDrawBuffer().ViewOffset значение ViewOffset
258     Объявляет — FRenderThreadUpdateContext RenderThreadUpdateContext = { &(ScopedDrawBuffer.GetDrawBuffer()), (FApp::GetCurrentTime() - GStartTime), static_cast<float>(FApp::GetDeltaTime()), (FPlatformTime::Seconds() - GStartTime), static_cast<float>(FApp::GetDeltaTime()), RenderTarget, Renderer.Get(), bClearTarget };
270     Вызывает MainSlateRenderer->AddWidgetRendererUpdate(RenderThreadUpdateContext, bDeferRenderTargetUpdate)
```

<a id="sym-1586812"></a>

## FWidgetRenderer::DrawWindow

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 276 · function

```
void FWidgetRenderer::DrawWindow(const FPaintArgs & PaintArgs,UTextureRenderTarget2D * RenderTarget,TSharedRef<SWindow> Window,FGeometry WindowGeometry,FSlateRect WindowClipRect,float DeltaTime,bool bDeferRenderTargetUpdate)
```

AST · строки 276–286

```
285 Вызывает DrawWindow(PaintArgs, RenderTarget->GameThread_GetRenderTargetResource(), Window, WindowGeometry, WindowClipRect, DeltaTime, bDeferRenderTargetUpdate)
```

<a id="sym-1586813"></a>

## FWidgetRenderer::DrawInvalidationRoot

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 288 · function

```
bool FWidgetRenderer::DrawInvalidationRoot(TSharedRef<SVirtualWindow> & VirtualWindow,UTextureRenderTarget2D * RenderTarget,FSlateInvalidationRoot & Root,const FSlateInvalidationContext & Context,bool bDeferRenderTargetUpdate)
```

AST · строки 288–358

```
290 Объявляет — bool bRepaintedWidgets = false;
291 Ветка препроцессора — #if !UE_SERVER
292   Объявляет — FSlateRenderer* MainSlateRenderer = FSlateApplication::Get().GetRenderer();
293   Объявляет — FScopeLock ScopeLock(MainSlateRenderer->GetResourceCriticalSection());
296   Если (LIKELY(FApp::CanEverRender()))
299     Если (bPrepassNeeded)
301       Вызывает VirtualWindow->ProcessWindowInvalidation()
302       Вызывает VirtualWindow->SlatePrepass(Context.LayoutScaleMultiplier)
306     Объявляет — FSlateInvalidationContext ContextCopy = Context;
307     Записывает в ContextCopy.ViewOffset значение ViewOffset
311     Объявляет — ISlate3DRenderer::FScopedAcquireDrawBuffer ScopedDrawBuffer{ *Renderer, bDeferRenderTargetUpdate };
312     Объявляет — FSlateWindowElementList& WindowElementList = ScopedDrawBuffer.GetDrawBuffer().AddWindowElementList(VirtualWindow);
315     Записывает в ContextCopy.WindowElementList значение &WindowElementList
316     Объявляет — FSlateInvalidationResult Result = Root.PaintInvalidationRoot(ContextCopy);
318     Если (Result.bRepaintedWidgets)
320       Записывает в DeferredPaints значение WindowElementList.GetDeferredPaintList()
322       Вызывает Renderer->DrawWindow_GameThread(ScopedDrawBuffer.GetDrawBuffer())
324       Записывает в ScopedDrawBuffer.GetDrawBuffer().ViewOffset значение Result.ViewOffset
326       Объявляет — FRenderThreadUpdateContext RenderThreadUpdateContext = { &(ScopedDrawBuffer.GetDrawBuffer()), (FApp::GetCurrentTime() - GStartTime), static_cast<float>(FApp::GetDeltaTime()), (FPlatformTime::Seconds() - GStartTime), static_cast<float>(FApp::GetDeltaTime()), static_cast<FRenderTarget*>(RenderTarget->GameThread_GetRenderTargetResource()), Renderer.Get(), bClearTarget };
338       Записывает в bRepaintedWidgets значение Result.bRepaintedWidgets
339       Вызывает FSlateApplication::Get().GetRenderer()->AddWidgetRendererUpdate(RenderThreadUpdateContext, bDeferRenderTargetUpdate)
344       Перебор — for (auto& DeferredPaint : DeferredPaints)
346         Вызывает Context.WindowElementList->QueueDeferredPainting(DeferredPaint->Copy(*Context.PaintArgs))
349     Иначе
351       Вызывает WindowElementList.ResetElementList()
357 Возвращает bRepaintedWidgets
```

<a id="sym-1586814"></a>

## FWidgetRenderer::DrawInvalidationRoot

Source/Runtime/UMG/Private/Slate/WidgetRenderer.cpp, строка 360 · function

```
bool FWidgetRenderer::DrawInvalidationRoot(TSharedRef<SVirtualWindow> & VirtualWindow,UTextureRenderTarget2D * RenderTarget,FPaintArgs PaintArgs,float DrawScale,FVector2D DrawSize,bool bDeferRenderTargetUpdate)
```

AST · строки 360–445

```
363 Объявляет — const bool bIsInvalidationRoot = VirtualWindow->Advanced_IsInvalidationRoot();
364 Вызывает ensure(bIsInvalidationRoot)
365 Если (!bIsInvalidationRoot)
367   Возвращает false
371 Объявляет — bool bRepaintedWidgets = false;
372 Ветка препроцессора — #if !UE_SERVER
373   Объявляет — FSlateRenderer* MainSlateRenderer = FSlateApplication::Get().GetRenderer();
374   Объявляет — FScopeLock ScopeLock(MainSlateRenderer->GetResourceCriticalSection());
376   Если (LIKELY(FApp::CanEverRender()))
378     Если (bPrepassNeeded)
380       Вызывает VirtualWindow->ProcessWindowInvalidation()
381       Вызывает VirtualWindow->SlatePrepass(DrawScale)
385     Объявляет — FGeometry WindowGeometry = FGeometry::MakeRoot(DrawSize * (1 / DrawScale), FSlateLayoutTransform(DrawScale));
386     Вызывает PaintArgs.GetHittestGrid().SetHittestArea(WindowGeometry.GetLayoutBoundingRect().GetTopLeft(), WindowGeometry.GetLayoutBoundingRect().GetSize())
391     Объявляет — ISlate3DRenderer::FScopedAcquireDrawBuffer ScopedDrawBuffer{ *Renderer, bDeferRenderTargetUpdate };
392     Объявляет — FSlateWindowElementList& WindowElementList = ScopedDrawBuffer.GetDrawBuffer().AddWindowElementList(VirtualWindow);
395     Объявляет — FWidgetStyle InitialWidgetStyle;
396     Объявляет — FSlateInvalidationContext InvalidationContext(WindowElementList, InitialWidgetStyle);
397     Записывает в InvalidationContext.bParentEnabled значение true
398     Записывает в InvalidationContext.bAllowFastPathUpdate значение true
399     Записывает в InvalidationContext.LayoutScaleMultiplier значение DrawScale
400     Записывает в InvalidationContext.PaintArgs значение &PaintArgs
401     Записывает в InvalidationContext.IncomingLayerId значение 0
402     Записывает в InvalidationContext.CullingRect значение VirtualWindow->GetClippingRectangleInWindow()
404     Объявляет — FSlateInvalidationResult Result = VirtualWindow->PaintInvalidationRoot(InvalidationContext);
405     Если (Result.bRepaintedWidgets)
407       Записывает в DeferredPaints значение WindowElementList.GetDeferredPaintList()
409       Вызывает Renderer->DrawWindow_GameThread(ScopedDrawBuffer.GetDrawBuffer())
411       Записывает в ScopedDrawBuffer.GetDrawBuffer().ViewOffset значение Result.ViewOffset
413       Объявляет — FRenderThreadUpdateContext RenderThreadUpdateContext = { &(ScopedDrawBuffer.GetDrawBuffer()), (FApp::GetCurrentTime() - GStartTime), static_cast<float>(FApp::GetDeltaTime()), (FPlatformTime::Seconds() - GStartTime), static_cast<float>(FApp::GetDeltaTime()), static_cast<FRenderTarget*>(RenderTarget->GameThread_GetRenderTargetResource()), Renderer.Get(), bClearTarget };
425       Записывает в bRepaintedWidgets значение Result.bRepaintedWidgets
426       Вызывает FSlateApplication::Get().GetRenderer()->AddWidgetRendererUpdate(RenderThreadUpdateContext, bDeferRenderTargetUpdate)
431       Перебор — for (auto& DeferredPaint : DeferredPaints)
433         Вызывает InvalidationContext.WindowElementList->QueueDeferredPainting(DeferredPaint->Copy(*InvalidationContext.PaintArgs))
436     Иначе
438       Вызывает WindowElementList.ResetElementList()
444 Возвращает bRepaintedWidgets
```

<a id="sym-1586815"></a>

## USlateBlueprintLibrary::USlateBlueprintLibrary

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 24 · function

```
USlateBlueprintLibrary::USlateBlueprintLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–27

```
25 Инициализирует — : Super(ObjectInitializer)
26 Пустое тело функции.
```

<a id="sym-1586816"></a>

## USlateBlueprintLibrary::IsUnderLocation

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 29 · function

```
bool USlateBlueprintLibrary::IsUnderLocation(const FGeometry & Geometry,const FVector2D & AbsoluteCoordinate)
```

Возвращает результат Geometry.IsUnderLocation с аргументами AbsoluteCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Geometry.IsUnderLocation(AbsoluteCoordinate)
```

<a id="sym-1586817"></a>

## USlateBlueprintLibrary::AbsoluteToLocal

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 34 · function

```
FVector2D USlateBlueprintLibrary::AbsoluteToLocal(const FGeometry & Geometry,FVector2D AbsoluteCoordinate)
```

Возвращает результат Geometry.AbsoluteToLocal с аргументами AbsoluteCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает Geometry.AbsoluteToLocal(AbsoluteCoordinate)
```

<a id="sym-1586818"></a>

## USlateBlueprintLibrary::LocalToAbsolute

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 39 · function

```
FVector2D USlateBlueprintLibrary::LocalToAbsolute(const FGeometry & Geometry,FVector2D LocalCoordinate)
```

Возвращает результат Geometry.LocalToAbsolute с аргументами LocalCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает Geometry.LocalToAbsolute(LocalCoordinate)
```

<a id="sym-1586819"></a>

## USlateBlueprintLibrary::GetLocalTopLeft

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 44 · function

```
FVector2D USlateBlueprintLibrary::GetLocalTopLeft(const FGeometry & Geometry)
```

AST · строки 44–48

```
46 Объявляет — const FVector2D TopLeft(0.0f, 0.0f);
47 Возвращает Geometry.GetLocalPositionAtCoordinates(TopLeft)
```

<a id="sym-1586820"></a>

## USlateBlueprintLibrary::GetLocalSize

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 50 · function

```
FVector2D USlateBlueprintLibrary::GetLocalSize(const FGeometry & Geometry)
```

Возвращает результат Geometry.GetLocalSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает Geometry.GetLocalSize()
```

<a id="sym-1586821"></a>

## USlateBlueprintLibrary::GetAbsoluteSize

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 55 · function

```
FVector2D USlateBlueprintLibrary::GetAbsoluteSize(const FGeometry & Geometry)
```

AST · строки 55–58

```
57 Возвращает TransformVector(Geometry.GetAccumulatedRenderTransform(), Geometry.GetLocalSize())
```

<a id="sym-1586822"></a>

## USlateBlueprintLibrary::EqualEqual_SlateBrush

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 60 · function

```
bool USlateBlueprintLibrary::EqualEqual_SlateBrush(const FSlateBrush & A,const FSlateBrush & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 60–63

```
62 Возвращает A == B
```

<a id="sym-1586823"></a>

## USlateBlueprintLibrary::LocalToViewport

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 65 · function

```
void USlateBlueprintLibrary::LocalToViewport(const UObject * WorldContextObject,const FGeometry & Geometry,FVector2D LocalCoordinate,FVector2D & PixelPosition,FVector2D & ViewportPosition)
```

AST · строки 65–69

```
67 Объявляет — FVector2D AbsoluteCoordinate = Geometry.LocalToAbsolute(LocalCoordinate);
68 Вызывает AbsoluteToViewport(WorldContextObject, AbsoluteCoordinate, PixelPosition, ViewportPosition)
```

<a id="sym-1586824"></a>

## USlateBlueprintLibrary::AbsoluteToViewport

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 71 · function

```
void USlateBlueprintLibrary::AbsoluteToViewport(const UObject * WorldContextObject,FVector2D AbsoluteDesktopCoordinate,FVector2D & PixelPosition,FVector2D & ViewportPosition)
```

AST · строки 71–96

```
73 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
74 Если ( World && World->IsGameWorld() )
76   Если ( UGameViewportClient* ViewportClient = World->GetGameViewport() )
78     Объявляет — TSharedPtr<IGameLayerManager> GameLayerManager = ViewportClient->GetGameLayerManager();
79     Если (GameLayerManager.IsValid())
81       Объявляет — FVector2D ViewportSize;
82       Вызывает ViewportClient->GetViewportSize(ViewportSize)
84       Объявляет — const FGeometry& ViewportGeometry = GameLayerManager->GetViewportWidgetHostGeometry();
86       Записывает в ViewportPosition значение ViewportGeometry.AbsoluteToLocal(AbsoluteDesktopCoordinate)
87       Записывает в PixelPosition значение (ViewportPosition / ViewportGeometry.GetLocalSize()) * ViewportSize
89       Завершает вызов без значения
94 Записывает в PixelPosition значение FVector2D(0, 0)
95 Записывает в ViewportPosition значение FVector2D(0, 0)
```

<a id="sym-1586825"></a>

## USlateBlueprintLibrary::ScreenToWidgetLocal

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 98 · function

```
void USlateBlueprintLibrary::ScreenToWidgetLocal(const UObject * WorldContextObject,const FGeometry & Geometry,FVector2D ScreenPosition,FVector2D & LocalCoordinate,bool bIncludeWindowPosition)
```

AST · строки 98–104

```
100 Объявляет — FVector2D AbsoluteCoordinate;
101 Вызывает ScreenToWidgetAbsolute(WorldContextObject, ScreenPosition, AbsoluteCoordinate, bIncludeWindowPosition)
103 Записывает в LocalCoordinate значение Geometry.AbsoluteToLocal(AbsoluteCoordinate)
```

<a id="sym-1586826"></a>

## USlateBlueprintLibrary::ScreenToWidgetAbsolute

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 106 · function

```
void USlateBlueprintLibrary::ScreenToWidgetAbsolute(const UObject * WorldContextObject,FVector2D ScreenPosition,FVector2D & AbsoluteCoordinate,bool bIncludeWindowPosition)
```

AST · строки 106–136

```
108 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
109 Если ( World && World->IsGameWorld() )
111   Если ( UGameViewportClient* ViewportClient = World->GetGameViewport() )
113     Объявляет — TSharedPtr<IGameLayerManager> GameLayerManager = ViewportClient->GetGameLayerManager();
114     Если (GameLayerManager.IsValid())
116       Объявляет — FVector2D ViewportSize;
117       Вызывает ViewportClient->GetViewportSize(ViewportSize)
119       Объявляет — const FGeometry& ViewportGeometry = GameLayerManager->GetViewportWidgetHostGeometry();
120       Объявляет — const FVector2D ViewportPosition = ViewportGeometry.GetLocalSize() * (ScreenPosition / ViewportSize);
122       Записывает в AbsoluteCoordinate значение ViewportGeometry.LocalToAbsolute(ViewportPosition)
123       Если (bIncludeWindowPosition)
125         Если (SWindow* Window = ViewportClient->GetWindow().Get())
127           Обновляет AbsoluteCoordinate операцией -= с Window->GetPositionInScreen()
130       Завершает вызов без значения
135 Записывает в AbsoluteCoordinate значение FVector2D(0, 0)
```

<a id="sym-1586827"></a>

## USlateBlueprintLibrary::ScreenToViewport

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 138 · function

```
void USlateBlueprintLibrary::ScreenToViewport(const UObject * WorldContextObject,FVector2D ScreenPosition,FVector2D & ViewportPosition)
```

AST · строки 138–144

```
140 Объявляет — FVector2D AbsolutePosition;
141 Вызывает USlateBlueprintLibrary::ScreenToWidgetAbsolute(WorldContextObject, ScreenPosition, AbsolutePosition)
142 Объявляет — FVector2D PixelPosition;
143 Вызывает USlateBlueprintLibrary::AbsoluteToViewport(WorldContextObject, AbsolutePosition, PixelPosition, ViewportPosition)
```

<a id="sym-1586828"></a>

## USlateBlueprintLibrary::Scalar_AbsoluteToLocal

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 146 · function

```
float USlateBlueprintLibrary::Scalar_AbsoluteToLocal(const FGeometry & Geometry,float AbsoluteScalar)
```

AST · строки 146–149

```
148 Возвращает Inverse(Geometry.GetAccumulatedRenderTransform()).TransformVector(FVector2f(AbsoluteScalar, 0.0f)).Size()
```

<a id="sym-1586829"></a>

## USlateBlueprintLibrary::Scalar_LocalToAbsolute

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 151 · function

```
float USlateBlueprintLibrary::Scalar_LocalToAbsolute(const FGeometry & Geometry,float LocalScalar)
```

AST · строки 151–154

```
153 Возвращает Geometry.GetAccumulatedRenderTransform().TransformVector(FVector2f(LocalScalar, 0.0f)).Size()
```

<a id="sym-1586830"></a>

## USlateBlueprintLibrary::Vector_AbsoluteToLocal

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 156 · function

```
FVector2D USlateBlueprintLibrary::Vector_AbsoluteToLocal(const FGeometry & Geometry,FVector2D AbsoluteVector)
```

AST · строки 156–159

```
158 Возвращает Inverse(Geometry.GetAccumulatedRenderTransform()).TransformVector(AbsoluteVector)
```

<a id="sym-1586831"></a>

## USlateBlueprintLibrary::Vector_LocalToAbsolute

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 161 · function

```
FVector2D USlateBlueprintLibrary::Vector_LocalToAbsolute(const FGeometry & Geometry,FVector2D LocalVector)
```

AST · строки 161–164

```
163 Возвращает Geometry.GetAccumulatedRenderTransform().TransformVector(LocalVector)
```

<a id="sym-1586832"></a>

## USlateBlueprintLibrary::TransformScalarAbsoluteToLocal

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 166 · function

```
float USlateBlueprintLibrary::TransformScalarAbsoluteToLocal(const FGeometry & Geometry,float AbsoluteScalar)
```

AST · строки 166–169

```
168 Возвращает Geometry.GetAccumulatedRenderTransform().TransformVector(FVector2f(AbsoluteScalar, 0.0f)).Size()
```

<a id="sym-1586833"></a>

## USlateBlueprintLibrary::TransformScalarLocalToAbsolute

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 171 · function

```
float USlateBlueprintLibrary::TransformScalarLocalToAbsolute(const FGeometry & Geometry,float LocalScalar)
```

AST · строки 171–174

```
173 Возвращает Inverse(Geometry.GetAccumulatedRenderTransform()).TransformVector(FVector2f(LocalScalar, 0.0f)).Size()
```

<a id="sym-1586834"></a>

## USlateBlueprintLibrary::TransformVectorAbsoluteToLocal

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 176 · function

```
FVector2D USlateBlueprintLibrary::TransformVectorAbsoluteToLocal(const FGeometry & Geometry,FVector2D AbsoluteVector)
```

AST · строки 176–179

```
178 Возвращает Geometry.GetAccumulatedRenderTransform().TransformVector(AbsoluteVector)
```

<a id="sym-1586835"></a>

## USlateBlueprintLibrary::TransformVectorLocalToAbsolute

Source/Runtime/UMG/Private/SlateBlueprintLibrary.cpp, строка 181 · function

```
FVector2D USlateBlueprintLibrary::TransformVectorLocalToAbsolute(const FGeometry & Geometry,FVector2D LocalVector)
```

AST · строки 181–184

```
183 Возвращает Inverse(Geometry.GetAccumulatedRenderTransform()).TransformVector(LocalVector)
```

<a id="sym-1586836"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/UMG/Private/UMGModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogUMG)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1586837"></a>

## FUMGModule::FUMGModule

Source/Runtime/UMG/Private/UMGModule.cpp, строка 17 · function

```
FUMGModule::FUMGModule()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1586838"></a>

## FUMGModule::StartupModule

Source/Runtime/UMG/Private/UMGModule.cpp, строка 22 · function

```
void FUMGModule::StartupModule()
```

AST · строки 22–34

```
24 Ветка препроцессора — #if WITH_EDITOR
25   Если (GIsEditor)
27     Вызывает FUMGStyle::Initialize()
32   Вызывает FModuleManager::Get().LoadModule(TEXT("UMGEditor"))
```

<a id="sym-1586839"></a>

## FUMGModule::ShutdownModule

Source/Runtime/UMG/Private/UMGModule.cpp, строка 37 · function

```
void FUMGModule::ShutdownModule()
```

AST · строки 37–45

```
39 Ветка препроцессора — #if WITH_EDITOR
40   Если (GIsEditor)
42     Вызывает FUMGStyle::Shutdown()
```

<a id="sym-1586840"></a>

## IMPLEMENT_MODULE

Source/Runtime/UMG/Private/UMGModule.cpp, строка 51 · prototype

```
IMPLEMENT_MODULE(FUMGModule,UMG)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1586841"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/UMG/Private/UMGPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUMG,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1586842"></a>

## FUMGStyle::Initialize

Source/Runtime/UMG/Private/UMGStyle.cpp, строка 10 · function

```
void FUMGStyle::Initialize()
```

AST · строки 10–17

```
12 Если ( !UMGStyleInstance.IsValid() )
14   Записывает в UMGStyleInstance значение Create()
15   Вызывает FSlateStyleRegistry::RegisterSlateStyle( *UMGStyleInstance )
```

<a id="sym-1586843"></a>

## FUMGStyle::Shutdown

Source/Runtime/UMG/Private/UMGStyle.cpp, строка 19 · function

```
void FUMGStyle::Shutdown()
```

AST · строки 19–24

```
21 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle( *UMGStyleInstance )
22 Вызывает ensure( UMGStyleInstance.IsUnique() )
23 Вызывает UMGStyleInstance.Reset()
```

<a id="sym-1586844"></a>

## FUMGStyle::GetStyleSetName

Source/Runtime/UMG/Private/UMGStyle.cpp, строка 26 · function

```
FName FUMGStyle::GetStyleSetName()
```

AST · строки 26–30

```
28 Объявляет — static FName StyleSetName("UMGStyle");
29 Возвращает StyleSetName
```

<a id="sym-1586845"></a>

## FUMGStyle::Create

Source/Runtime/UMG/Private/UMGStyle.cpp, строка 42 · function

```
TSharedRef<FSlateStyleSet> FUMGStyle::Create()
```

AST · строки 42–166

```
44 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("UMGStyle"));
45 Вызывает Style->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate/UMG"))
47 Вызывает Style->Set("MarchingAnts", new BORDER_BRUSH( TEXT("NonMarchingAnts"), FMargin(0.25f), FLinearColor(1,1,1,0.5) ))
49 Вызывает Style->Set("ClassIcon.Widget", new IMAGE_BRUSH(TEXT("Widget"), Icon16x16))
50 Вызывает Style->Set("ClassIcon.CheckBox", new IMAGE_BRUSH_SVG(TEXT("Checkbox"), Icon16x16))
51 Вызывает Style->Set("ClassIcon.Button", new IMAGE_BRUSH_SVG(TEXT("Button"), Icon16x16))
52 Вызывает Style->Set("ClassIcon.EditableTextBox", new IMAGE_BRUSH_SVG(TEXT("TextBox"), Icon16x16))
53 Вызывает Style->Set("ClassIcon.EditableText", new IMAGE_BRUSH_SVG(TEXT("EditableTextBox"), Icon16x16))
54 Вызывает Style->Set("ClassIcon.HorizontalBox", new IMAGE_BRUSH_SVG(TEXT("HorizontalBox"), Icon16x16))
55 Вызывает Style->Set("ClassIcon.VerticalBox", new IMAGE_BRUSH_SVG(TEXT("VerticalBox"), Icon16x16))
56 Вызывает Style->Set("ClassIcon.Image", new IMAGE_BRUSH_SVG(TEXT("Image"), Icon16x16))
57 Вызывает Style->Set("ClassIcon.CanvasPanel", new IMAGE_BRUSH_SVG(TEXT("CanvasPanel"), Icon16x16))
58 Вызывает Style->Set("ClassIcon.TextBlock", new IMAGE_BRUSH_SVG(TEXT("Text"), Icon16x16))
59 Вызывает Style->Set("ClassIcon.Border", new IMAGE_BRUSH_SVG(TEXT("Border"), Icon16x16))
60 Вызывает Style->Set("ClassIcon.Slider", new IMAGE_BRUSH_SVG(TEXT("Slider"), Icon16x16))
61 Вызывает Style->Set("ClassIcon.Spacer", new IMAGE_BRUSH_SVG(TEXT("Spacer"), Icon16x16))
62 Вызывает Style->Set("ClassIcon.ExpandableArea", new IMAGE_BRUSH_SVG(TEXT("ExpandableArea"), Icon16x16))
63 Вызывает Style->Set("ClassIcon.Scrollbox", new IMAGE_BRUSH_SVG(TEXT("Scrollbox"), Icon16x16))
64 Вызывает Style->Set("ClassIcon.ProgressBar", new IMAGE_BRUSH_SVG(TEXT("ProgressBar"), Icon16x16))
65 Вызывает Style->Set("ClassIcon.RichTextBlock", new IMAGE_BRUSH_SVG(TEXT("RichText"), Icon16x16))
66 Вызывает Style->Set("ClassIcon.SafeZone", new IMAGE_BRUSH_SVG(TEXT("SafeZone"), Icon16x16))
67 Вызывает Style->Set("ClassIcon.MenuAnchor", new IMAGE_BRUSH_SVG(TEXT("MenuAnchor"), Icon16x16))
68 Вызывает Style->Set("ClassIcon.InvalidationBox", new IMAGE_BRUSH_SVG(TEXT("MenuAnchor"), Icon16x16))
69 Вызывает Style->Set("ClassIcon.RetainerBox", new IMAGE_BRUSH_SVG(TEXT("MenuAnchor"), Icon16x16))
70 Вызывает Style->Set("ClassIcon.ScrollBar", new IMAGE_BRUSH_SVG(TEXT("ScrollBar"), Icon16x16))
71 Вызывает Style->Set("ClassIcon.UniformGridPanel", new IMAGE_BRUSH_SVG(TEXT("UniformGridPanel"), Icon16x16))
72 Вызывает Style->Set("ClassIcon.WidgetSwitcher", new IMAGE_BRUSH_SVG(TEXT("WidgetSwitcher"), Icon16x16))
73 Вызывает Style->Set("ClassIcon.MultiLineEditableText", new IMAGE_BRUSH_SVG(TEXT("EditableTextBoxMultiline"), Icon16x16))
74 Вызывает Style->Set("ClassIcon.MultilineEditableTextBox", new IMAGE_BRUSH_SVG(TEXT("TextBoxMultiline"), Icon16x16))
75 Вызывает Style->Set("ClassIcon.Viewport", new IMAGE_BRUSH_SVG(TEXT("Viewport"), Icon16x16))
76 Вызывает Style->Set("ClassIcon.ComboBox", new IMAGE_BRUSH_SVG(TEXT("ComboBox"), Icon16x16))
77 Вызывает Style->Set("ClassIcon.ComboBoxKey", new IMAGE_BRUSH_SVG(TEXT("ComboBox"), Icon16x16))
78 Вызывает Style->Set("ClassIcon.ComboBoxString", new IMAGE_BRUSH_SVG(TEXT("ComboBox"), Icon16x16))
79 Вызывает Style->Set("ClassIcon.ListView", new IMAGE_BRUSH_SVG(TEXT("ListView"), Icon16x16))
80 Вызывает Style->Set("ClassIcon.TileView", new IMAGE_BRUSH_SVG(TEXT("TileView"), Icon16x16))
81 Вызывает Style->Set("ClassIcon.TreeView", new IMAGE_BRUSH_SVG(TEXT("TreeView"), Icon16x16))
82 Вызывает Style->Set("ClassIcon.Overlay", new IMAGE_BRUSH_SVG(TEXT("Overlay"), Icon16x16))
83 Вызывает Style->Set("ClassIcon.Throbber", new IMAGE_BRUSH_SVG(TEXT("Throbber"), Icon16x16))
84 Вызывает Style->Set("ClassIcon.CircularThrobber", new IMAGE_BRUSH_SVG(TEXT("CircularThrobber"), Icon16x16))
85 Вызывает Style->Set("ClassIcon.NativeWidgetHost", new IMAGE_BRUSH_SVG(TEXT("NativeWidgetHost"), Icon16x16))
86 Вызывает Style->Set("ClassIcon.ScaleBox", new IMAGE_BRUSH_SVG(TEXT("ScaleBox"), Icon16x16))
87 Вызывает Style->Set("ClassIcon.Sizebox", new IMAGE_BRUSH_SVG(TEXT("Sizebox"), Icon16x16))
88 Вызывает Style->Set("ClassIcon.StackBox", new IMAGE_BRUSH_SVG(TEXT("StackBox"), Icon16x16))
89 Вызывает Style->Set("ClassIcon.SpinBox", new IMAGE_BRUSH_SVG(TEXT("SpinBox"), Icon16x16))
90 Вызывает Style->Set("ClassIcon.GridPanel", new IMAGE_BRUSH_SVG(TEXT("GridPanel"), Icon16x16))
91 Вызывает Style->Set("ClassIcon.WrapBox", new IMAGE_BRUSH_SVG(TEXT("WrapBox"), Icon16x16))
92 Вызывает Style->Set("ClassIcon.NamedSlot", new IMAGE_BRUSH_SVG(TEXT("NamedSlot"), Icon16x16))
94 Вызывает Style->Set("ClassIcon.UserWidget", new IMAGE_BRUSH(TEXT("UserWidget"), Icon16x16))
96 Вызывает Style->Set("ClassIcon.DetailsView", new IMAGE_BRUSH_SVG(TEXT("DetailsView"), Icon16x16))
97 Вызывает Style->Set("ClassIcon.SinglePropertyView", new IMAGE_BRUSH_SVG(TEXT("SinglePropertyView"), Icon16x16))
99 Вызывает Style->Set("Animations.TabIcon", new IMAGE_BRUSH(TEXT("Animations_16x"), Icon16x16))
100 Вызывает Style->Set("Designer.TabIcon", new IMAGE_BRUSH(TEXT("Designer_16x"), Icon16x16))
101 Вызывает Style->Set("Palette.TabIcon", new IMAGE_BRUSH(TEXT("Palette_16x"), Icon16x16))
102 Вызывает Style->Set("Sequencer.TabIcon", new IMAGE_BRUSH(TEXT("Timeline_16x"), Icon16x16))
104 Вызывает Style->Set("Animations.Icon", new IMAGE_BRUSH(TEXT("Animations_40x"), Icon40x40))
105 Вызывает Style->Set("Animations.Icon.Small", new IMAGE_BRUSH(TEXT("Animations_40x"), Icon20x20))
107 Вызывает Style->Set("Designer.Icon", new IMAGE_BRUSH(TEXT("Designer_40x"), Icon40x40))
108 Вызывает Style->Set("Designer.Icon.Small", new IMAGE_BRUSH(TEXT("Designer_40x"), Icon20x20))
110 Вызывает Style->Set("Palette.Icon", new IMAGE_BRUSH(TEXT("Palette_40x"), Icon40x40))
111 Вызывает Style->Set("Palette.Icon.Small", new IMAGE_BRUSH(TEXT("Palette_40x"), Icon20x20))
113 Вызывает Style->Set("Timeline.Icon", new IMAGE_BRUSH(TEXT("Timeline_40x"), Icon40x40))
114 Вызывает Style->Set("Timeline.Icon.Small", new IMAGE_BRUSH(TEXT("Timeline_40x"), Icon20x20))
117 Вызывает Style->Set("ClassThumbnail.Border", new IMAGE_BRUSH_SVG(TEXT("Border_64"), Icon64x64))
118 Вызывает Style->Set("ClassThumbnail.Button", new IMAGE_BRUSH_SVG(TEXT("Button_64"), Icon64x64))
119 Вызывает Style->Set("ClassThumbnail.CanvasPanel", new IMAGE_BRUSH_SVG(TEXT("CanvasPanel_64"), Icon64x64))
120 Вызывает Style->Set("ClassThumbnail.CheckBox", new IMAGE_BRUSH_SVG(TEXT("Checkmark_64"), Icon64x64))
121 Вызывает Style->Set("ClassThumbnail.CircularThrobber", new IMAGE_BRUSH_SVG(TEXT("CircularThrobber_64"), Icon64x64))
122 Вызывает Style->Set("ClassThumbnail.Viewport", new IMAGE_BRUSH_SVG(TEXT("Viewport_64"), Icon64x64))
123 Вызывает Style->Set("ClassThumbnail.ComboBox", new IMAGE_BRUSH_SVG(TEXT("ComboBox_64"), Icon64x64))
124 Вызывает Style->Set("ClassThumbnail.ComboBoxKey", new IMAGE_BRUSH_SVG(TEXT("ComboBox_64"), Icon64x64))
125 Вызывает Style->Set("ClassThumbnail.ComboBoxString", new IMAGE_BRUSH_SVG(TEXT("ComboBox_64"), Icon64x64))
126 Вызывает Style->Set("ClassThumbnail.MultilineEditableText", new IMAGE_BRUSH_SVG(TEXT("EditableTextBoxMultiline_64"), Icon64x64))
127 Вызывает Style->Set("ClassThumbnail.EditableText", new IMAGE_BRUSH_SVG(TEXT("EditableTextBox_64"), Icon64x64))
128 Вызывает Style->Set("ClassThumbnail.ExpandableArea", new IMAGE_BRUSH_SVG(TEXT("ExpandableArea_64"), Icon64x64))
129 Вызывает Style->Set("ClassThumbnail.Spacer", new IMAGE_BRUSH_SVG(TEXT("Spacer_64"), Icon64x64))
130 Вызывает Style->Set("ClassThumbnail.GridPanel", new IMAGE_BRUSH_SVG(TEXT("GridPanel_64"), Icon64x64))
131 Вызывает Style->Set("ClassThumbnail.HorizontalBox", new IMAGE_BRUSH_SVG(TEXT("HorizontalBox_64"), Icon64x64))
132 Вызывает Style->Set("ClassThumbnail.Image", new IMAGE_BRUSH_SVG(TEXT("Image_64"), Icon64x64))
133 Вызывает Style->Set("ClassThumbnail.List", new IMAGE_BRUSH_SVG(TEXT("List_64"), Icon64x64))
134 Вызывает Style->Set("ClassThumbnail.ListView", new IMAGE_BRUSH_SVG(TEXT("List_64"), Icon64x64))
135 Вызывает Style->Set("ClassThumbnail.InvalidationBox", new IMAGE_BRUSH_SVG(TEXT("MenuAnchor_64"), Icon64x64))
136 Вызывает Style->Set("ClassThumbnail.RetainerBox", new IMAGE_BRUSH_SVG(TEXT("MenuAnchor_64"), Icon64x64))
137 Вызывает Style->Set("ClassThumbnail.MenuAnchor", new IMAGE_BRUSH_SVG(TEXT("MenuAnchor_64"), Icon64x64))
138 Вызывает Style->Set("ClassThumbnail.NamedSlot", new IMAGE_BRUSH_SVG(TEXT("NamedSlot_64"), Icon64x64))
139 Вызывает Style->Set("ClassThumbnail.Overlay", new IMAGE_BRUSH_SVG(TEXT("Overlay_64"), Icon64x64))
140 Вызывает Style->Set("ClassThumbnail.ProgressBar", new IMAGE_BRUSH_SVG(TEXT("ProgressBar_64"), Icon64x64))
141 Вызывает Style->Set("ClassThumbnail.RichTextBlock", new IMAGE_BRUSH_SVG(TEXT("RichText_64"), Icon64x64))
142 Вызывает Style->Set("ClassThumbnail.SafeZone", new IMAGE_BRUSH_SVG(TEXT("SafeZone_64"), Icon64x64))
143 Вызывает Style->Set("ClassThumbnail.NativeWidgetHost", new IMAGE_BRUSH_SVG(TEXT("NativeHostWidget_64"), Icon64x64))
144 Вызывает Style->Set("ClassThumbnail.Scalebox", new IMAGE_BRUSH_SVG(TEXT("Scalebox_64"), Icon64x64))
145 Вызывает Style->Set("ClassThumbnail.Scrollbox", new IMAGE_BRUSH_SVG(TEXT("Scrollbox_64"), Icon64x64))
146 Вызывает Style->Set("ClassThumbnail.Sizebox", new IMAGE_BRUSH_SVG(TEXT("Sizebox_64"), Icon64x64))
147 Вызывает Style->Set("ClassThumbnail.Slider", new IMAGE_BRUSH_SVG(TEXT("Slider_64"), Icon64x64))
148 Вызывает Style->Set("ClassThumbnail.SpinBox", new IMAGE_BRUSH_SVG(TEXT("SpinBox_64"), Icon64x64))
149 Вызывает Style->Set("ClassThumbnail.StackBox", new IMAGE_BRUSH_SVG(TEXT("StackBox"), Icon64x64))
150 Вызывает Style->Set("ClassThumbnail.MultilineEditableTextBox", new IMAGE_BRUSH_SVG(TEXT("TextBoxMultiline_64"), Icon64x64))
151 Вызывает Style->Set("ClassThumbnail.EditableTextBox", new IMAGE_BRUSH_SVG(TEXT("TextBox_64"), Icon64x64))
152 Вызывает Style->Set("ClassThumbnail.TextBlock", new IMAGE_BRUSH_SVG(TEXT("Text_64"), Icon64x64))
153 Вызывает Style->Set("ClassThumbnail.Throbber", new IMAGE_BRUSH_SVG(TEXT("Throbber_64"), Icon64x64))
154 Вызывает Style->Set("ClassThumbnail.TileView", new IMAGE_BRUSH_SVG(TEXT("TileView_64"), Icon64x64))
155 Вызывает Style->Set("ClassThumbnail.TreeView", new IMAGE_BRUSH_SVG(TEXT("TreeView_64"), Icon64x64))
156 Вызывает Style->Set("ClassThumbnail.ScrollBar", new IMAGE_BRUSH_SVG(TEXT("ScrollBar_64"), Icon64x64))
157 Вызывает Style->Set("ClassThumbnail.UniformGridPanel", new IMAGE_BRUSH_SVG(TEXT("UniformGridPanel_64"), Icon64x64))
158 Вызывает Style->Set("ClassThumbnail.VerticalBox", new IMAGE_BRUSH_SVG(TEXT("VerticalBox_64"), Icon64x64))
159 Вызывает Style->Set("ClassThumbnail.WidgetSwitcher", new IMAGE_BRUSH_SVG(TEXT("WidgetSwitcher_64"), Icon64x64))
160 Вызывает Style->Set("ClassThumbnail.WrapBox", new IMAGE_BRUSH_SVG(TEXT("WrapBox_64"), Icon64x64))
162 Вызывает Style->Set("ClassThumbnail.DetailsView", new IMAGE_BRUSH_SVG(TEXT("DetailsView_64"), Icon64x64))
163 Вызывает Style->Set("ClassThumbnail.SinglePropertyView", new IMAGE_BRUSH_SVG(TEXT("SinglePropertyView_64"), Icon64x64))
165 Возвращает Style
```

<a id="sym-1586846"></a>

## FUMGStyle::ReloadTextures

Source/Runtime/UMG/Private/UMGStyle.cpp, строка 172 · function

```
void FUMGStyle::ReloadTextures()
```

AST · строки 172–175

```
174 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-1586847"></a>

## FUMGStyle::Get

Source/Runtime/UMG/Private/UMGStyle.cpp, строка 177 · function

```
const ISlateStyle & FUMGStyle::Get()
```

Границы Ctags · строки 177–180

```
179 Возвращает *UMGStyleInstance
```

<a id="sym-1586848"></a>

## FWidgetNavigationData::Resolve

Source/Runtime/UMG/Private/UWidgetNavigation.cpp, строка 11 · function

```
void FWidgetNavigationData::Resolve(UUserWidget * InInstance,UWidgetTree * WidgetTree)
```

AST · строки 11–23

```
13 Выбор ветви — switch (Rule)
15   Ветка EUINavigationRule::Explicit
16     Записывает в Widget значение WidgetTree->FindWidget(WidgetToFocus)
17     Выходит из ближайшего цикла или switch — break;
18   Ветка EUINavigationRule::Custom
19   Ветка EUINavigationRule::CustomBoundary
20     Вызывает CustomDelegate.BindUFunction(InInstance, WidgetToFocus)
21     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1586849"></a>

## FWidgetNavigationData::TryToRenameBinding

Source/Runtime/UMG/Private/UWidgetNavigation.cpp, строка 27 · function

```
void FWidgetNavigationData::TryToRenameBinding(FName OldName,FName NewName)
```

AST · строки 27–33

```
29 Если (WidgetToFocus == OldName)
31   Записывает в WidgetToFocus значение NewName
```

<a id="sym-1586850"></a>

## UWidgetNavigation::UWidgetNavigation

Source/Runtime/UMG/Private/UWidgetNavigation.cpp, строка 40 · function

```
UWidgetNavigation::UWidgetNavigation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 40–43

```
41 Инициализирует — : Super(ObjectInitializer)
42 Пустое тело функции.
```

<a id="sym-1586851"></a>

## UWidgetNavigation::GetNavigationData

Source/Runtime/UMG/Private/UWidgetNavigation.cpp, строка 47 · function

```
FWidgetNavigationData & UWidgetNavigation::GetNavigationData(EUINavigation Nav)
```

Границы Ctags · строки 47–71

```
49 Выбор ветви — switch ( Nav )
51   Ветка EUINavigation::Up
52     Возвращает Up
53   Ветка EUINavigation::Down
54     Возвращает Down
55   Ветка EUINavigation::Left
56     Возвращает Left
57   Ветка EUINavigation::Right
58     Возвращает Right
59   Ветка EUINavigation::Next
60     Возвращает Next
61   Ветка EUINavigation::Previous
62     Возвращает Previous
63   Ветка default
64     Выходит из ближайшего цикла или switch — break;
68 Вызывает check(false)
70 Возвращает Up
```

<a id="sym-1586852"></a>

## UWidgetNavigation::GetNavigationRule

Source/Runtime/UMG/Private/UWidgetNavigation.cpp, строка 73 · function

```
EUINavigationRule UWidgetNavigation::GetNavigationRule(EUINavigation Nav)
```

AST · строки 73–91

```
75 Выбор ветви — switch ( Nav )
77   Ветка EUINavigation::Up
78     Возвращает Up.Rule
79   Ветка EUINavigation::Down
80     Возвращает Down.Rule
81   Ветка EUINavigation::Left
82     Возвращает Left.Rule
83   Ветка EUINavigation::Right
84     Возвращает Right.Rule
85   Ветка EUINavigation::Next
86     Возвращает Next.Rule
87   Ветка EUINavigation::Previous
88     Возвращает Previous.Rule
90 Возвращает EUINavigationRule::Escape
```

<a id="sym-1586853"></a>

## UWidgetNavigation::TryToRenameBinding

Source/Runtime/UMG/Private/UWidgetNavigation.cpp, строка 93 · function

```
void UWidgetNavigation::TryToRenameBinding(FName OldName,FName NewName)
```

AST · строки 93–101

```
95 Вызывает Up.TryToRenameBinding(OldName, NewName)
96 Вызывает Down.TryToRenameBinding(OldName, NewName)
97 Вызывает Left.TryToRenameBinding(OldName, NewName)
98 Вызывает Right.TryToRenameBinding(OldName, NewName)
99 Вызывает Next.TryToRenameBinding(OldName, NewName)
100 Вызывает Previous.TryToRenameBinding(OldName, NewName)
```

<a id="sym-1586854"></a>

## UWidgetNavigation::ResolveRules

Source/Runtime/UMG/Private/UWidgetNavigation.cpp, строка 105 · function

```
void UWidgetNavigation::ResolveRules(UUserWidget * InOuter,UWidgetTree * WidgetTree)
```

AST · строки 105–113

```
107 Вызывает Up.Resolve(InOuter, WidgetTree)
108 Вызывает Down.Resolve(InOuter, WidgetTree)
109 Вызывает Left.Resolve(InOuter, WidgetTree)
110 Вызывает Right.Resolve(InOuter, WidgetTree)
111 Вызывает Next.Resolve(InOuter, WidgetTree)
112 Вызывает Previous.Resolve(InOuter, WidgetTree)
```

<a id="sym-1586855"></a>

## UWidgetNavigation::UpdateMetaData

Source/Runtime/UMG/Private/UWidgetNavigation.cpp, строка 115 · function

```
void UWidgetNavigation::UpdateMetaData(TSharedRef<FNavigationMetaData> MetaData)
```

AST · строки 115–126

```
117 Вызывает UpdateMetaDataEntry(MetaData, Up, EUINavigation::Up)
118 Вызывает UpdateMetaDataEntry(MetaData, Down, EUINavigation::Down)
119 Вызывает UpdateMetaDataEntry(MetaData, Left, EUINavigation::Left)
120 Вызывает UpdateMetaDataEntry(MetaData, Right, EUINavigation::Right)
121 Вызывает UpdateMetaDataEntry(MetaData, Next, EUINavigation::Next)
122 Вызывает UpdateMetaDataEntry(MetaData, Previous, EUINavigation::Previous)
124 Вызывает MetaData->SetNavigationMethodStruct(NavigationMethod)
125 Вызывает MetaData->SetNavigationRoutingPolicy(RoutingPolicy)
```

<a id="sym-1586856"></a>

## UWidgetNavigation::IsDefaultNavigation

Source/Runtime/UMG/Private/UWidgetNavigation.cpp, строка 128 · function

```
bool UWidgetNavigation::IsDefaultNavigation() const
```

AST · строки 128–138

```
130 Возвращает Up.Rule == EUINavigationRule::Escape && Down.Rule == EUINavigationRule::Escape && Left.Rule == EUINavigationRule::Escape && Right.Rule == EUINavigationRule::Escape && Next.Rule == EUINavigationRule::Escape && Previous.Rule == EUINavigationRule::Escape && RoutingPolicy == EWidgetNavigationRoutingPolicy::Default && !NavigationMethod.IsValid()
```

<a id="sym-1586857"></a>

## UWidgetNavigation::UpdateMetaDataEntry

Source/Runtime/UMG/Private/UWidgetNavigation.cpp, строка 140 · function

```
void UWidgetNavigation::UpdateMetaDataEntry(TSharedRef<FNavigationMetaData> MetaData,const FWidgetNavigationData & NavData,EUINavigation Nav)
```

AST · строки 140–175

```
142 Выбор ветви — switch ( NavData.Rule )
144   Ветка EUINavigationRule::Escape
145     Вызывает MetaData->SetNavigationEscape(Nav)
146     Выходит из ближайшего цикла или switch — break;
147   Ветка EUINavigationRule::Stop
148     Вызывает MetaData->SetNavigationStop(Nav)
149     Выходит из ближайшего цикла или switch — break;
150   Ветка EUINavigationRule::Wrap
151     Вызывает MetaData->SetNavigationWrap(Nav)
152     Выходит из ближайшего цикла или switch — break;
153   Ветка EUINavigationRule::Explicit
154     Если ( NavData.Widget.IsValid() )
156       Вызывает MetaData->SetNavigationExplicit(Nav, NavData.Widget.Get()->GetCachedWidget())
158     Выходит из ближайшего цикла или switch — break;
159   Ветка EUINavigationRule::Custom
160   Ветка EUINavigationRule::CustomBoundary
161     Если (NavData.CustomDelegate.IsBound())
163       Объявляет — FCustomWidgetNavigationDelegate CustomDelegate = NavData.CustomDelegate;
164       Вызывает MetaData->SetNavigationCustom(Nav, NavData.Rule, FNavigationDelegate::CreateLambda([CustomDelegate](EUINavigation CustomNav) { UWidget* CustomWidget = CustomDelegate.Execute(CustomNav); if (CustomWidget) { return CustomWidget->GetCachedWidget(); } return TSharedPtr<SWidget>(); }))
173     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1586858"></a>

## UWidgetNavigation::UpdateMetaDataEntry::__anon1030d8140102

Source/Runtime/UMG/Private/UWidgetNavigation.cpp, строка 164 · function

```
UWidgetNavigation::UpdateMetaDataEntry::__anon1030d8140102(EUINavigation CustomNav)
```

Лямбда AST · строки 164–171

```
164 Захват лямбды — [CustomDelegate]
165 Объявляет — UWidget* CustomWidget = CustomDelegate.Execute(CustomNav);
166 Если (CustomWidget)
168   Возвращает CustomWidget->GetCachedWidget()
170 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1586859"></a>

## UUserWidget::GetInitializingFromWidgetTree

Source/Runtime/UMG/Private/UserWidget.cpp, строка 51 · function

```
uint32 & UUserWidget::GetInitializingFromWidgetTree()
```

Границы Ctags · строки 51–54

```
53 Возвращает UE::UMG::Private::InitializingFromWidgetTree
```

<a id="sym-1586860"></a>

## GetNullElementList

Source/Runtime/UMG/Private/UserWidget.cpp, строка 60 · function

```
FSlateWindowElementList & GetNullElementList()
```

Границы Ctags · строки 60–64

```
62 Объявляет — static FSlateWindowElementList NullElementList(nullptr);
63 Возвращает NullElementList
```

<a id="sym-1586861"></a>

## FPaintContext::FPaintContext

Source/Runtime/UMG/Private/UserWidget.cpp, строка 66 · function

```
FPaintContext::FPaintContext()
```

AST · строки 66–75

```
67 Инициализирует — : AllottedGeometry(NullGeometry) , MyCullingRect(NullRect) , OutDrawElements(GetNullElementList()) , LayerId(0) , WidgetStyle(NullStyle) , bParentEnabled(true) , MaxLayer(0)
74 Пустое тело функции.
```

<a id="sym-1586862"></a>

## UUserWidgetFunctionLibrary::Conv_UMGSequencePlayer

Source/Runtime/UMG/Private/UserWidget.cpp, строка 77 · function

```
UUMGSequencePlayer * UUserWidgetFunctionLibrary::Conv_UMGSequencePlayer(const FWidgetAnimationHandle & WidgetAnimationHandle)
```

Возвращает результат WidgetAnimationHandle.GetSequencePlayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает WidgetAnimationHandle.GetSequencePlayer()
```

<a id="sym-1586863"></a>

## UUserWidgetFunctionLibrary::GetOuterUserWidget

Source/Runtime/UMG/Private/UserWidget.cpp, строка 82 · function

```
UUserWidget * UUserWidgetFunctionLibrary::GetOuterUserWidget(const UWidget * Widget)
```

AST · строки 82–85

```
84 Возвращает Widget != nullptr? Widget->GetTypedOuter<UUserWidget>() : nullptr
```

<a id="sym-1586864"></a>

## UUserWidget::UUserWidget

Source/Runtime/UMG/Private/UserWidget.cpp, строка 89 · function

```
UUserWidget::UUserWidget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 89–122

```
90 Инициализирует — : Super(ObjectInitializer) , bAutomaticallyRegisterInputOnConstruction(false) , bHasScriptImplementedTick(true) , bHasScriptImplementedPaint(true) , bInitialized(false) , bAreExtensionsPreConstructed(false) , bAreExtensionsConstructed(false) , bStoppingAllAnimations(false) , TickFrequency(EWidgetTickFrequency::Auto)
100 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
102 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bIsFocusable = false;
104 Записывает в ColorAndOpacity значение FLinearColor::White
105 Записывает в ForegroundColor значение FSlateColor::UseForeground()
106 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS MinimumDesiredSize = FVector2D(0, 0);
110 Ветка препроцессора — #if WITH_EDITORONLY_DATA
111   Записывает в DesignTimeSize значение FVector2D(100, 100)
112   Записывает в PaletteCategory значение LOCTEXT("UserCreated", "User Created")
113   Записывает в DesignSizeMode значение EDesignPreviewSizeMode::FillScreen
116 Объявляет — static bool bStaticInit = false;
117 Если (!bStaticInit)
119   Записывает в bStaticInit значение true
120   Вызывает FLatentActionManager::OnLatentActionsChanged().AddStatic(&UUserWidget::OnLatentActionsChanged)
```

<a id="sym-1586865"></a>

## UUserWidget::GetWidgetTreeOwningClass

Source/Runtime/UMG/Private/UserWidget.cpp, строка 124 · function

```
UWidgetBlueprintGeneratedClass * UUserWidget::GetWidgetTreeOwningClass() const
```

AST · строки 124–133

```
126 Объявляет — UWidgetBlueprintGeneratedClass* WidgetClass = Cast<UWidgetBlueprintGeneratedClass>(GetClass());
127 Если (WidgetClass != nullptr)
129   Записывает в WidgetClass значение WidgetClass->FindWidgetTreeOwningClass()
132 Возвращает WidgetClass
```

<a id="sym-1586866"></a>

## UUserWidget::Initialize

Source/Runtime/UMG/Private/UserWidget.cpp, строка 135 · function

```
bool UUserWidget::Initialize()
```

AST · строки 135–202

```
138 Если (!bInitialized && !HasAnyFlags(RF_ClassDefaultObject))
141   Если (UUserWidget* OwningUserWidget = GetTypedOuter<UUserWidget>())
143     Ветка препроцессора — #if WITH_EDITOR
144       Вызывает SetDesignerFlags(OwningUserWidget->GetDesignerFlags())
146     Вызывает SetPlayerContext(OwningUserWidget->GetPlayerContext())
149   Объявляет — UWidgetBlueprintGeneratedClass* BGClass = Cast<UWidgetBlueprintGeneratedClass>(GetClass());
151   Если (BGClass)
153     Вызывает BGClass->InitializeWidget(this)
155   Иначе
157     Вызывает InitializeNativeClassData()
160   Если ( WidgetTree == nullptr )
162     Записывает в WidgetTree значение NewObject<UWidgetTree>(this, TEXT("WidgetTree"), RF_Transient)
164   Иначе
166     Вызывает WidgetTree->SetFlags(RF_Transient)
168     Вызывает InitializeNamedSlots()
172   Объявляет — bool bClassWantsToRunInitialized = BGClass && BGClass->bCanCallInitializedWithoutPlayerContext;
173   Если (!IsDesignTime() && (PlayerContext.IsValid() || bClassWantsToRunInitialized))
175     Вызывает NativeOnInitialized()
177   Ветка препроцессора — #if WITH_EDITOR
178     Вложенное определение — else if (IsDesignTime())
197   Записывает в bInitialized значение true
198   Возвращает true
201 Возвращает false
```

<a id="sym-1586867"></a>

## UUserWidget::Initialize::__anonf14e6dce0102

Source/Runtime/UMG/Private/UserWidget.cpp, строка 183 · function

```
UUserWidget::Initialize::__anonf14e6dce0102(UWidgetBlueprintGeneratedClassExtension* Extension)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [this]
184 Вызывает Extension->InitializeInEditor(this)
```

<a id="sym-1586868"></a>

## UUserWidget::InitializeNamedSlots

Source/Runtime/UMG/Private/UserWidget.cpp, строка 204 · function

```
void UUserWidget::InitializeNamedSlots()
```

AST · строки 204–226

```
206 Перебор — for (const FNamedSlotBinding& Binding : NamedSlotBindings )
208   Если ( UWidget* BindingContent = Binding.Content )
210     Объявляет — FObjectPropertyBase* NamedSlotProperty = FindFProperty<FObjectPropertyBase>(GetClass(), Binding.Name);
211     Ветка препроцессора — #if !WITH_EDITOR
213       Вызывает ensure(NamedSlotProperty)
215     Если ( NamedSlotProperty )
217       Объявляет — UNamedSlot* NamedSlot = Cast<UNamedSlot>(NamedSlotProperty->GetObjectPropertyValue_InContainer(this));
218       Если ( ensure(NamedSlot) )
220         Вызывает NamedSlot->ClearChildren()
221         Вызывает NamedSlot->AddChild(BindingContent)
```

<a id="sym-1586869"></a>

## UUserWidget::DuplicateAndInitializeFromWidgetTree

Source/Runtime/UMG/Private/UserWidget.cpp, строка 228 · function

```
void UUserWidget::DuplicateAndInitializeFromWidgetTree(UWidgetTree * InWidgetTree,const TMap<FName,UWidget * > & NamedSlotContentToMerge)
```

AST · строки 228–337

```
230 Объявляет — TScopeCounter<uint32> ScopeInitializingFromWidgetTree(GetInitializingFromWidgetTree());
232 Если ( ensure(InWidgetTree) && !HasAnyFlags(RF_NeedPostLoad))
234   Объявляет — FObjectInstancingGraph ObjectInstancingGraph;
235   Записывает в WidgetTree значение NewObject<UWidgetTree>(this, InWidgetTree->GetClass(), NAME_None, RF_Transactional, InWidgetTree, false, &ObjectInstancingGraph)
236   Вызывает WidgetTree->SetFlags(RF_Transient | RF_DuplicateTransient)
240   Вызывает ObjectInstancingGraph.ForEachObjectInstance([this](UObject* Instanced) { // Make sure all widgets inherit the designer flags. #if WITH_EDITOR if (UWidget* InstancedWidget = Cast<UWidget>(Instanced)) { InstancedWidget->SetDesignerFlags(GetDesignerFlags()); } #endif if (UUserWidget* InstancedSubUserWidget = Cast<UUserWidget>(Instanced)) { InstancedSubUserWidget->SetPlayerContext(GetPlayerContext()); InstancedSubUserWidget->Initialize(); } })
256   Объявляет — TArray<UWidget*> AllNamedSlotContentWidgets;
257   Вызывает NamedSlotContentToMerge.GenerateValueArray(AllNamedSlotContentWidgets)
259   Объявляет — TSet<FName> const* ConflictingWidgetNames = nullptr;
260   Ветка препроцессора — #if WITH_EDITOR
261     Если (UWidgetBlueprintGeneratedClass* BGClass = Cast<UWidgetBlueprintGeneratedClass>(GetClass()))
263       Записывает в ConflictingWidgetNames значение &(BGClass->NameClashingInHierarchy)
267   Объявляет — auto SetContentWidgetForNamedSlot = [this,&ConflictingWidgetNames](FName NamedSlotName, UWidget* TemplateSlotContent) { FObjectInstancingGraph NamedSlotInstancingGraph; // We need to add a mapping from the template's widget tree to the new widget tree, that way
			// as we instance the widget hierarchy it's grafted onto the new widget tree. NamedSlotInstancingGraph.AddNewObject(WidgetTree, TemplateSlotContent->GetTypedOuter<UWidgetTree>()); FName TemplateSlotContentName = TemplateSlotContent->GetFName(); // ConflictingWidgetNames is an optional parameter. If we find an item with the name we were about to create in the widget tree, we remove the NamedSlot to avoid the corrupted tree we would get otherwise if (ConflictingWidgetNames == nullptr || !ConflictingWidgetNames->Contains(TemplateSlotContentName)) { // Instance the new widget from the foreign tree, but do it in a way that grafts it onto the tree we're instancing.
				UWidget* Content = NewObject<UWidget>(WidgetTree, TemplateSlotContent->GetClass(), TemplateSlotContentName, RF_Transactional, TemplateSlotContent, false, &NamedSlotInstancingGraph);
				Content->SetFlags(RF_Transient | RF_DuplicateTransient);

				// Insert the newly constructed widget into the named slot that corresponds.  The above creates
				// it as if it was always part of the widget tree, but this actually puts it into a widget's // slot for the named slot. SetContentForSlot(NamedSlotName, Content); } else { SetContentForSlot(NamedSlotName, nullptr); } };
294   Перебор — for (const TPair<FName, UWidget*>& KVP_SlotContent : NamedSlotContentToMerge)
300     Если (!GetContentForSlot(KVP_SlotContent.Key))
302       Если (UWidget* TemplateSlotContent = KVP_SlotContent.Value)
304         Объявляет — TArray<TPair<FName, UWidget*>> NamedSlotContentCreationStack;
305         Объявляет — FName OwningNamedSlot = KVP_SlotContent.Key;
306         Вызывает NamedSlotContentCreationStack.Add(TTuple<FName, UWidget*>(OwningNamedSlot, TemplateSlotContent))
311         Цикл с условием — while (UWidget** FoundContentWidget = AllNamedSlotContentWidgets.FindByPredicate([OwningNamedSlot](const UWidget* Content) {return Content ? Content->GetFName() == OwningNamedSlot : false;}))
313           Объявляет — UWidget* NestedNamedSlotContent = *FoundContentWidget;
314           Записывает в OwningNamedSlot значение *NamedSlotContentToMerge.FindKey(NestedNamedSlotContent)
317           Если (!GetContentForSlot(OwningNamedSlot) && !NamedSlotContentCreationStack.ContainsByPredicate([OwningNamedSlot](const TTuple<FName, UWidget*>& Content) {return Content.Key == OwningNamedSlot;}))
319             Вызывает NamedSlotContentCreationStack.Add(TPair<FName, UWidget*>(OwningNamedSlot, NestedNamedSlotContent))
321           Иначе
323             Выходит из ближайшего цикла или switch — break;
328         Цикл — for (int32 Index = NamedSlotContentCreationStack.Num() - 1; Index >= 0; Index--)
330           Объявляет — TPair<FName, UWidget*>& KVP = NamedSlotContentCreationStack[Index];
331           Вызывает SetContentWidgetForNamedSlot(KVP.Key, KVP.Value)
```

<a id="sym-1586870"></a>

## UUserWidget::DuplicateAndInitializeFromWidgetTree::__anonf14e6dce0202

Source/Runtime/UMG/Private/UserWidget.cpp, строка 240 · function

```
UUserWidget::DuplicateAndInitializeFromWidgetTree::__anonf14e6dce0202(UObject* Instanced)
```

Лямбда AST · строки 240–254

```
240 Захват лямбды — [this]
242 Ветка препроцессора — #if WITH_EDITOR
243   Если (UWidget* InstancedWidget = Cast<UWidget>(Instanced))
245     Вызывает InstancedWidget->SetDesignerFlags(GetDesignerFlags())
249 Если (UUserWidget* InstancedSubUserWidget = Cast<UUserWidget>(Instanced))
251   Вызывает InstancedSubUserWidget->SetPlayerContext(GetPlayerContext())
252   Вызывает InstancedSubUserWidget->Initialize()
```

<a id="sym-1586871"></a>

## UUserWidget::DuplicateAndInitializeFromWidgetTree::__anonf14e6dce0302

Source/Runtime/UMG/Private/UserWidget.cpp, строка 268 · function

```
UUserWidget::DuplicateAndInitializeFromWidgetTree::__anonf14e6dce0302(FName NamedSlotName, UWidget* TemplateSlotContent)
```

Лямбда AST · строки 268–291

```
267 Захват лямбды — [this,&ConflictingWidgetNames]
269 Объявляет — FObjectInstancingGraph NamedSlotInstancingGraph;
272 Вызывает NamedSlotInstancingGraph.AddNewObject(WidgetTree, TemplateSlotContent->GetTypedOuter<UWidgetTree>())
274 Объявляет — FName TemplateSlotContentName = TemplateSlotContent->GetFName();
276 Если (ConflictingWidgetNames == nullptr || !ConflictingWidgetNames->Contains(TemplateSlotContentName))
279   Объявляет — UWidget* Content = NewObject<UWidget>(WidgetTree, TemplateSlotContent->GetClass(), TemplateSlotContentName, RF_Transactional, TemplateSlotContent, false, &NamedSlotInstancingGraph);
280   Вызывает Content->SetFlags(RF_Transient | RF_DuplicateTransient)
285   Вызывает SetContentForSlot(NamedSlotName, Content)
287 Иначе
289   Вызывает SetContentForSlot(NamedSlotName, nullptr)
```

<a id="sym-1586872"></a>

## UUserWidget::DuplicateAndInitializeFromWidgetTree::__anonf14e6dce0402

Source/Runtime/UMG/Private/UserWidget.cpp, строка 311 · function

```
UUserWidget::DuplicateAndInitializeFromWidgetTree::__anonf14e6dce0402(const UWidget* Content)
```

Лямбда AST · строки 311–311

```
311 Захват лямбды — [OwningNamedSlot]
311 Возвращает Content ? Content->GetFName() == OwningNamedSlot : false
```

<a id="sym-1586873"></a>

## UUserWidget::DuplicateAndInitializeFromWidgetTree::__anonf14e6dce0502

Source/Runtime/UMG/Private/UserWidget.cpp, строка 317 · function

```
UUserWidget::DuplicateAndInitializeFromWidgetTree::__anonf14e6dce0502(const TTuple<FName, UWidget*>& Content)
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — [OwningNamedSlot]
317 Возвращает Content.Key == OwningNamedSlot
```

<a id="sym-1586874"></a>

## UUserWidget::BeginDestroy

Source/Runtime/UMG/Private/UserWidget.cpp, строка 339 · function

```
void UUserWidget::BeginDestroy()
```

AST · строки 339–375

```
341 Вызывает Super::BeginDestroy()
346 Вызывает DestroyInputComponent()
349 Вызывает StopListeningForPlayerControllerChanges()
351 Вызывает TearDownAnimations()
353 Если (AnimationTickManager)
355   Вызывает AnimationTickManager->RemoveWidget(this)
356   Записывает в AnimationTickManager значение nullptr
365 Вызывает RemoveFromParent()
370 Объявляет — TSharedPtr<SObjectWidget> SafeGCWidget = MyGCWidget.Pin();
371 Если ( SafeGCWidget.IsValid() )
373   Вызывает SafeGCWidget->ResetWidget()
```

<a id="sym-1586875"></a>

## UUserWidget::PostDuplicate

Source/Runtime/UMG/Private/UserWidget.cpp, строка 377 · function

```
void UUserWidget::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 377–393

```
379 Вызывает Super::PostDuplicate(bDuplicateForPIE)
381 Если ( GetInitializingFromWidgetTree() != 0 )
384   Если (UUserWidget* OwningUserWidget = GetTypedOuter<UUserWidget>())
386     Ветка препроцессора — #if WITH_EDITOR
387       Вызывает SetDesignerFlags(OwningUserWidget->GetDesignerFlags())
389     Вызывает SetPlayerContext(OwningUserWidget->GetPlayerContext())
391   Вызывает Initialize()
```

<a id="sym-1586876"></a>

## UUserWidget::ReleaseSlateResources

Source/Runtime/UMG/Private/UserWidget.cpp, строка 395 · function

```
void UUserWidget::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 395–404

```
397 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
399 Объявляет — UWidget* RootWidget = GetRootWidget();
400 Если ( RootWidget )
402   Вызывает RootWidget->ReleaseSlateResources(bReleaseChildren)
```

<a id="sym-1586877"></a>

## UUserWidget::SynchronizeProperties

Source/Runtime/UMG/Private/UserWidget.cpp, строка 406 · function

```
void UUserWidget::SynchronizeProperties()
```

AST с фрагментами · строки 406–424

```
408 Вызывает Super::SynchronizeProperties()
412 Объявляет — TSharedPtr<SObjectWidget> SafeGCWidget = MyGCWidget.Pin();
413 Если ( SafeGCWidget.IsValid() )
415   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TAttribute<FLinearColor> ColorBinding = PROPERTY_BINDING(FLinearColor, ColorAndOpacity);
417   Объявляет — TAttribute<FSlateColor> ForegroundColorBinding = PROPERTY_BINDING(FSlateColor, ForegroundColor);
419   Вызывает SafeGCWidget->SetColorAndOpacity(ColorBinding)
420   Вызывает SafeGCWidget->SetForegroundColor(ForegroundColorBinding)
421   Вызывает SafeGCWidget->SetPadding(Padding)
422   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586878"></a>

## UUserWidget::SetColorAndOpacity

Source/Runtime/UMG/Private/UserWidget.cpp, строка 427 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UUserWidget::SetColorAndOpacity(FLinearColor InColorAndOpacity)
```

AST · строки 427–436

```
429 Записывает в ColorAndOpacity значение InColorAndOpacity
431 Объявляет — TSharedPtr<SObjectWidget> SafeGCWidget = MyGCWidget.Pin();
432 Если ( SafeGCWidget.IsValid() )
434   Вызывает SafeGCWidget->SetColorAndOpacity(ColorAndOpacity)
```

<a id="sym-1586879"></a>

## UUserWidget::GetColorAndOpacity

Source/Runtime/UMG/Private/UserWidget.cpp, строка 438 · function

```
const FLinearColor & UUserWidget::GetColorAndOpacity() const
```

Границы Ctags · строки 438–441

```
440 Возвращает ColorAndOpacity
```

<a id="sym-1586880"></a>

## UUserWidget::SetForegroundColor

Source/Runtime/UMG/Private/UserWidget.cpp, строка 443 · function

```
void UUserWidget::SetForegroundColor(FSlateColor InForegroundColor)
```

AST · строки 443–452

```
445 Записывает в ForegroundColor значение InForegroundColor
447 Объявляет — TSharedPtr<SObjectWidget> SafeGCWidget = MyGCWidget.Pin();
448 Если ( SafeGCWidget.IsValid() )
450   Вызывает SafeGCWidget->SetForegroundColor(ForegroundColor)
```

<a id="sym-1586881"></a>

## UUserWidget::GetForegroundColor

Source/Runtime/UMG/Private/UserWidget.cpp, строка 454 · function

```
const FSlateColor & UUserWidget::GetForegroundColor() const
```

Границы Ctags · строки 454–457

```
456 Возвращает ForegroundColor
```

<a id="sym-1586882"></a>

## UUserWidget::SetPadding

Source/Runtime/UMG/Private/UserWidget.cpp, строка 459 · function

```
void UUserWidget::SetPadding(FMargin InPadding)
```

AST · строки 459–468

```
461 Записывает в Padding значение InPadding
463 Объявляет — TSharedPtr<SObjectWidget> SafeGCWidget = MyGCWidget.Pin();
464 Если ( SafeGCWidget.IsValid() )
466   Вызывает SafeGCWidget->SetPadding(Padding)
```

<a id="sym-1586883"></a>

## UUserWidget::GetPadding

Source/Runtime/UMG/Private/UserWidget.cpp, строка 470 · function

```
FMargin UUserWidget::GetPadding() const
```

AST · строки 470–473

```
472 Возвращает Padding
```

<a id="sym-1586884"></a>

## UUserWidget::GetWorld

Source/Runtime/UMG/Private/UserWidget.cpp, строка 476 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UWorld * UUserWidget::GetWorld() const
```

AST · строки 476–517

```
478 Если ( UWorld* LastWorld = CachedWorld.Get() )
480   Возвращает LastWorld
483 Если ( HasAllFlags(RF_ClassDefaultObject) )
486   Возвращает nullptr
491 Если ( PlayerContext.IsValid() )
493   Если ( UWorld* World = PlayerContext.GetWorld() )
495     Записывает в CachedWorld значение World
496     Возвращает World
502 Объявляет — UObject* Outer = GetOuter();
504 Цикл с условием — while ( Outer )
506   Объявляет — UWorld* World = Outer->GetWorld();
507   Если ( World )
509     Записывает в CachedWorld значение World
510     Возвращает World
513   Записывает в Outer значение Outer->GetOuter()
516 Возвращает nullptr
```

<a id="sym-1586885"></a>

## UUserWidget::GetAnimationState

Source/Runtime/UMG/Private/UserWidget.cpp, строка 519 · function

```
TSharedPtr<const FWidgetAnimationState> UUserWidget::GetAnimationState(const UWidgetAnimation * InAnimation) const
```

AST · строки 519–530

```
521 Цикл — for (auto It = ActiveAnimations.CreateConstIterator(); It; ++It)
523   Объявляет — TSharedRef<FWidgetAnimationState> State(*It);
524   Если (State->GetAnimation() == InAnimation && State->IsValid())
526     Возвращает State
528 Операция — ;
529 Возвращает nullptr
```

<a id="sym-1586886"></a>

## UUserWidget::GetAnimationState

Source/Runtime/UMG/Private/UserWidget.cpp, строка 532 · function

```
TSharedPtr<FWidgetAnimationState> UUserWidget::GetAnimationState(const UWidgetAnimation * InAnimation)
```

AST · строки 532–543

```
534 Цикл — for (auto It = ActiveAnimations.CreateConstIterator(); It; ++It)
536   Объявляет — TSharedRef<FWidgetAnimationState> State(*It);
537   Если (State->GetAnimation() == InAnimation && State->IsValid())
539     Возвращает State
541 Операция — ;
542 Возвращает nullptr
```

<a id="sym-1586887"></a>

## UUserWidget::GetOrAddAnimationState

Source/Runtime/UMG/Private/UserWidget.cpp, строка 545 · function

```
TSharedPtr<FWidgetAnimationState> UUserWidget::GetOrAddAnimationState(UWidgetAnimation * InAnimation)
```

AST · строки 545–575

```
547 Если (InAnimation && !bStoppingAllAnimations)
549   Если (!AnimationTickManager)
551     Записывает в AnimationTickManager значение UUMGSequenceTickManager::Get(this)
556   Вызывает AnimationTickManager->AddWidget(this)
558   Объявляет — TSharedPtr<FWidgetAnimationState> FoundState = GetAnimationState(InAnimation);
559   Если (!FoundState || FoundState->IsPendingDelete())
562     Объявляет — TSharedRef<FWidgetAnimationState> NewState = MakeShared<FWidgetAnimationState>();
563     Вызывает ActiveAnimations.Add(NewState)
564     Вызывает NewState->Initialize(InAnimation, this)
566     Возвращает NewState
568   Иначе
570     Возвращает FoundState
574 Возвращает nullptr
```

<a id="sym-1586888"></a>

## UUserWidget::ExecuteQueuedAnimationTransitions

Source/Runtime/UMG/Private/UserWidget.cpp, строка 577 · function

```
void UUserWidget::ExecuteQueuedAnimationTransitions()
```

AST · строки 577–627

```
580 Объявляет — TArray<FQueuedWidgetAnimationTransition, TInlineAllocator<8>> CurrentWidgetAnimationTransitions(QueuedWidgetAnimationTransitions);
582 Перебор — for (FQueuedWidgetAnimationTransition& QueuedWidgetAnimationTransition : CurrentWidgetAnimationTransitions)
584   Выбор ветви — switch (QueuedWidgetAnimationTransition.TransitionMode)
586     Ветка EQueuedWidgetAnimationMode::Play
587       Вызывает PlayAnimation(QueuedWidgetAnimationTransition.WidgetAnimation , QueuedWidgetAnimationTransition.StartAtTime.GetValue() , QueuedWidgetAnimationTransition.NumLoopsToPlay.GetValue() , QueuedWidgetAnimationTransition.PlayMode.GetValue() , QueuedWidgetAnimationTransition.PlaybackSpeed.GetValue() , QueuedWidgetAnimationTransition.bRestoreState.GetValue())
593       Выходит из ближайшего цикла или switch — break;
594     Ветка EQueuedWidgetAnimationMode::PlayTo
595       Вызывает PlayAnimationTimeRange(QueuedWidgetAnimationTransition.WidgetAnimation , QueuedWidgetAnimationTransition.StartAtTime.GetValue() , QueuedWidgetAnimationTransition.EndAtTime.GetValue() , QueuedWidgetAnimationTransition.NumLoopsToPlay.GetValue() , QueuedWidgetAnimationTransition.PlayMode.GetValue() , QueuedWidgetAnimationTransition.PlaybackSpeed.GetValue() , QueuedWidgetAnimationTransition.bRestoreState.GetValue())
602       Выходит из ближайшего цикла или switch — break;
603     Ветка EQueuedWidgetAnimationMode::Forward
604       Вызывает PlayAnimationForward(QueuedWidgetAnimationTransition.WidgetAnimation , QueuedWidgetAnimationTransition.PlaybackSpeed.GetValue() , QueuedWidgetAnimationTransition.bRestoreState.GetValue())
607       Выходит из ближайшего цикла или switch — break;
608     Ветка EQueuedWidgetAnimationMode::Reverse
609       Вызывает PlayAnimationReverse(QueuedWidgetAnimationTransition.WidgetAnimation , QueuedWidgetAnimationTransition.PlaybackSpeed.GetValue() , QueuedWidgetAnimationTransition.bRestoreState.GetValue())
612       Выходит из ближайшего цикла или switch — break;
613     Ветка EQueuedWidgetAnimationMode::Stop
614       Вызывает StopAnimation(QueuedWidgetAnimationTransition.WidgetAnimation)
615       Выходит из ближайшего цикла или switch — break;
616     Ветка EQueuedWidgetAnimationMode::Pause
617       Вызывает PauseAnimation(QueuedWidgetAnimationTransition.WidgetAnimation)
618       Выходит из ближайшего цикла или switch — break;
622 Если (QueuedWidgetAnimationTransitions.Num() > 0)
624   Вызывает QueuedWidgetAnimationTransitions.Empty()
625   Вызывает UpdateCanTick()
```

<a id="sym-1586889"></a>

## UUserWidget::ConditionalTearDownAnimations

Source/Runtime/UMG/Private/UserWidget.cpp, строка 629 · function

```
void UUserWidget::ConditionalTearDownAnimations()
```

AST · строки 629–645

```
631 Вызывает ensureMsgf(!bIsTickingAnimations, TEXT("When active animations are ticked, animations can only be added, not removed"))
633 Цикл — for (auto It = ActiveAnimations.CreateIterator(); It; ++It)
635   Объявляет — TSharedRef<FWidgetAnimationState> State(*It);
636   Если (!State->IsValid())
638     Вызывает It.RemoveCurrent()
640   Иначе
640     Если (!State->IsStopping())
642       Вызывает State->TearDown()
```

<a id="sym-1586890"></a>

## UUserWidget::TearDownAnimations

Source/Runtime/UMG/Private/UserWidget.cpp, строка 647 · function

```
void UUserWidget::TearDownAnimations()
```

AST · строки 647–658

```
649 Вызывает ensureMsgf(!bIsTickingAnimations, TEXT("When active animations are ticked, animations can only be added, not removed"))
651 Цикл — for (auto It = ActiveAnimations.CreateIterator(); It; ++It)
653   Объявляет — TSharedRef<FWidgetAnimationState> State(*It);
654   Вызывает State->TearDown()
657 Вызывает ActiveAnimations.Reset()
```

<a id="sym-1586891"></a>

## UUserWidget::DisableAnimations

Source/Runtime/UMG/Private/UserWidget.cpp, строка 660 · function

```
void UUserWidget::DisableAnimations()
```

AST · строки 660–667

```
662 Цикл — for (auto It = ActiveAnimations.CreateIterator(); It; ++It)
664   Объявляет — TSharedRef<FWidgetAnimationState> State(*It);
665   Вызывает State->RemoveEvaluationData()
```

<a id="sym-1586892"></a>

## UUserWidget::Invalidate

Source/Runtime/UMG/Private/UserWidget.cpp, строка 669 · function

```
void UUserWidget::Invalidate(EInvalidateWidgetReason InvalidateReason)
```

AST · строки 669–676

```
671 Если (TSharedPtr<SWidget> CachedWidget = GetCachedWidget())
673   Вызывает UpdateCanTick()
674   Вызывает CachedWidget->Invalidate(InvalidateReason)
```

<a id="sym-1586893"></a>

## UUserWidget::IsPlayingAnimation

Source/Runtime/UMG/Private/UserWidget.cpp, строка 678 · function

```
bool UUserWidget::IsPlayingAnimation() const
```

AST · строки 678–681

```
680 Возвращает ActiveAnimations.Num() > 0
```

<a id="sym-1586894"></a>

## UUserWidget::QueuePlayAnimation

Source/Runtime/UMG/Private/UserWidget.cpp, строка 683 · function

```
void UUserWidget::QueuePlayAnimation(UWidgetAnimation * InAnimation,float StartAtTime,int32 NumLoopsToPlay,EUMGSequencePlayMode::Type PlayMode,float PlaybackSpeed,bool bRestoreState)
```

AST · строки 683–709

```
685 Если (!InAnimation)
687   Завершает вызов без значения
690 Объявляет — FQueuedWidgetAnimationTransition* QueuedTransitionPtr = QueuedWidgetAnimationTransitions.FindByPredicate([&](const FQueuedWidgetAnimationTransition& QueuedTransition) { return QueuedTransition.WidgetAnimation == InAnimation; });
691 Объявляет — FQueuedWidgetAnimationTransition& QueuedTransition = QueuedTransitionPtr ? *QueuedTransitionPtr : QueuedWidgetAnimationTransitions.AddDefaulted_GetRef();
693 Записывает в QueuedTransition значение FQueuedWidgetAnimationTransition()
694 Записывает в QueuedTransition.WidgetAnimation значение InAnimation
695 Записывает в QueuedTransition.TransitionMode значение EQueuedWidgetAnimationMode::Play
696 Записывает в QueuedTransition.StartAtTime значение StartAtTime
697 Записывает в QueuedTransition.NumLoopsToPlay значение NumLoopsToPlay
698 Записывает в QueuedTransition.PlayMode значение PlayMode
699 Записывает в QueuedTransition.PlaybackSpeed значение PlaybackSpeed
700 Записывает в QueuedTransition.bRestoreState значение bRestoreState
702 Если (!AnimationTickManager)
704   Записывает в AnimationTickManager значение UUMGSequenceTickManager::Get(this)
705   Вызывает AnimationTickManager->AddWidget(this)
708 Вызывает UpdateCanTick()
```

<a id="sym-1586895"></a>

## UUserWidget::QueuePlayAnimation::__anonf14e6dce0602

Source/Runtime/UMG/Private/UserWidget.cpp, строка 690 · function

```
UUserWidget::QueuePlayAnimation::__anonf14e6dce0602(const FQueuedWidgetAnimationTransition& QueuedTransition)
```

Лямбда AST · строки 690–690

```
690 Захват лямбды — [&]
690 Возвращает QueuedTransition.WidgetAnimation == InAnimation
```

<a id="sym-1586896"></a>

## UUserWidget::QueuePlayAnimationTimeRange

Source/Runtime/UMG/Private/UserWidget.cpp, строка 711 · function

```
void UUserWidget::QueuePlayAnimationTimeRange(UWidgetAnimation * InAnimation,float StartAtTime,float EndAtTime,int32 NumLoopsToPlay,EUMGSequencePlayMode::Type PlayMode,float PlaybackSpeed,bool bRestoreState)
```

AST · строки 711–737

```
713 Если (!InAnimation)
715   Завершает вызов без значения
718 Объявляет — FQueuedWidgetAnimationTransition* QueuedTransitionPtr = QueuedWidgetAnimationTransitions.FindByPredicate([&](const FQueuedWidgetAnimationTransition& QueuedTransition) { return QueuedTransition.WidgetAnimation == InAnimation; });
719 Объявляет — FQueuedWidgetAnimationTransition& QueuedTransition = QueuedTransitionPtr ? *QueuedTransitionPtr : QueuedWidgetAnimationTransitions.AddDefaulted_GetRef();
721 Записывает в QueuedTransition.WidgetAnimation значение InAnimation
722 Записывает в QueuedTransition.TransitionMode значение EQueuedWidgetAnimationMode::PlayTo
723 Записывает в QueuedTransition.StartAtTime значение StartAtTime
724 Записывает в QueuedTransition.EndAtTime значение EndAtTime
725 Записывает в QueuedTransition.NumLoopsToPlay значение NumLoopsToPlay
726 Записывает в QueuedTransition.PlayMode значение PlayMode
727 Записывает в QueuedTransition.PlaybackSpeed значение PlaybackSpeed
728 Записывает в QueuedTransition.bRestoreState значение bRestoreState
730 Если (!AnimationTickManager)
732   Записывает в AnimationTickManager значение UUMGSequenceTickManager::Get(this)
733   Вызывает AnimationTickManager->AddWidget(this)
736 Вызывает UpdateCanTick()
```

<a id="sym-1586897"></a>

## UUserWidget::QueuePlayAnimationTimeRange::__anonf14e6dce0702

Source/Runtime/UMG/Private/UserWidget.cpp, строка 718 · function

```
UUserWidget::QueuePlayAnimationTimeRange::__anonf14e6dce0702(const FQueuedWidgetAnimationTransition& QueuedTransition)
```

Лямбда AST · строки 718–718

```
718 Захват лямбды — [&]
718 Возвращает QueuedTransition.WidgetAnimation == InAnimation
```

<a id="sym-1586898"></a>

## UUserWidget::QueuePlayAnimationForward

Source/Runtime/UMG/Private/UserWidget.cpp, строка 739 · function

```
void UUserWidget::QueuePlayAnimationForward(UWidgetAnimation * InAnimation,float PlaybackSpeed,bool bRestoreState)
```

AST · строки 739–761

```
741 Если (!InAnimation)
743   Завершает вызов без значения
746 Объявляет — FQueuedWidgetAnimationTransition* QueuedTransitionPtr = QueuedWidgetAnimationTransitions.FindByPredicate([&](const FQueuedWidgetAnimationTransition& QueuedTransition) { return QueuedTransition.WidgetAnimation == InAnimation; });
747 Объявляет — FQueuedWidgetAnimationTransition& QueuedTransition = QueuedTransitionPtr ? *QueuedTransitionPtr : QueuedWidgetAnimationTransitions.AddDefaulted_GetRef();
749 Записывает в QueuedTransition.WidgetAnimation значение InAnimation
750 Записывает в QueuedTransition.TransitionMode значение EQueuedWidgetAnimationMode::Forward
751 Записывает в QueuedTransition.PlaybackSpeed значение PlaybackSpeed
752 Записывает в QueuedTransition.bRestoreState значение bRestoreState
754 Если (!AnimationTickManager)
756   Записывает в AnimationTickManager значение UUMGSequenceTickManager::Get(this)
757   Вызывает AnimationTickManager->AddWidget(this)
760 Вызывает UpdateCanTick()
```

<a id="sym-1586899"></a>

## UUserWidget::QueuePlayAnimationForward::__anonf14e6dce0802

Source/Runtime/UMG/Private/UserWidget.cpp, строка 746 · function

```
UUserWidget::QueuePlayAnimationForward::__anonf14e6dce0802(const FQueuedWidgetAnimationTransition& QueuedTransition)
```

Лямбда AST · строки 746–746

```
746 Захват лямбды — [&]
746 Возвращает QueuedTransition.WidgetAnimation == InAnimation
```

<a id="sym-1586900"></a>

## UUserWidget::QueuePlayAnimationReverse

Source/Runtime/UMG/Private/UserWidget.cpp, строка 763 · function

```
void UUserWidget::QueuePlayAnimationReverse(UWidgetAnimation * InAnimation,float PlaybackSpeed,bool bRestoreState)
```

AST · строки 763–785

```
765 Если (!InAnimation)
767   Завершает вызов без значения
770 Объявляет — FQueuedWidgetAnimationTransition* QueuedTransitionPtr = QueuedWidgetAnimationTransitions.FindByPredicate([&](const FQueuedWidgetAnimationTransition& QueuedTransition) { return QueuedTransition.WidgetAnimation == InAnimation; });
771 Объявляет — FQueuedWidgetAnimationTransition& QueuedTransition = QueuedTransitionPtr ? *QueuedTransitionPtr : QueuedWidgetAnimationTransitions.AddDefaulted_GetRef();
773 Записывает в QueuedTransition.WidgetAnimation значение InAnimation
774 Записывает в QueuedTransition.TransitionMode значение EQueuedWidgetAnimationMode::Reverse
775 Записывает в QueuedTransition.PlaybackSpeed значение PlaybackSpeed
776 Записывает в QueuedTransition.bRestoreState значение bRestoreState
778 Если (!AnimationTickManager)
780   Записывает в AnimationTickManager значение UUMGSequenceTickManager::Get(this)
781   Вызывает AnimationTickManager->AddWidget(this)
784 Вызывает UpdateCanTick()
```

<a id="sym-1586901"></a>

## UUserWidget::QueuePlayAnimationReverse::__anonf14e6dce0902

Source/Runtime/UMG/Private/UserWidget.cpp, строка 770 · function

```
UUserWidget::QueuePlayAnimationReverse::__anonf14e6dce0902(const FQueuedWidgetAnimationTransition& QueuedTransition)
```

Лямбда AST · строки 770–770

```
770 Захват лямбды — [&]
770 Возвращает QueuedTransition.WidgetAnimation == InAnimation
```

<a id="sym-1586902"></a>

## UUserWidget::QueueStopAnimation

Source/Runtime/UMG/Private/UserWidget.cpp, строка 787 · function

```
void UUserWidget::QueueStopAnimation(const UWidgetAnimation * InAnimation)
```

AST · строки 787–801

```
789 Если (!InAnimation)
791   Завершает вызов без значения
794 Объявляет — FQueuedWidgetAnimationTransition* QueuedTransitionPtr = QueuedWidgetAnimationTransitions.FindByPredicate([&](const FQueuedWidgetAnimationTransition& QueuedTransition) { return QueuedTransition.WidgetAnimation == InAnimation; });
795 Объявляет — FQueuedWidgetAnimationTransition& QueuedTransition = QueuedTransitionPtr ? *QueuedTransitionPtr : QueuedWidgetAnimationTransitions.AddDefaulted_GetRef();
797 Записывает в QueuedTransition.WidgetAnimation значение const_cast<UWidgetAnimation*>(InAnimation)
798 Записывает в QueuedTransition.TransitionMode значение EQueuedWidgetAnimationMode::Stop
800 Вызывает UpdateCanTick()
```

<a id="sym-1586903"></a>

## UUserWidget::QueueStopAnimation::__anonf14e6dce0a02

Source/Runtime/UMG/Private/UserWidget.cpp, строка 794 · function

```
UUserWidget::QueueStopAnimation::__anonf14e6dce0a02(const FQueuedWidgetAnimationTransition& QueuedTransition)
```

Лямбда AST · строки 794–794

```
794 Захват лямбды — [&]
794 Возвращает QueuedTransition.WidgetAnimation == InAnimation
```

<a id="sym-1586904"></a>

## UUserWidget::QueueStopAllAnimations

Source/Runtime/UMG/Private/UserWidget.cpp, строка 803 · function

```
void UUserWidget::QueueStopAllAnimations()
```

AST · строки 803–819

```
805 Перебор — for (FQueuedWidgetAnimationTransition& QueuedWidgetAnimationTransition : QueuedWidgetAnimationTransitions)
807   Записывает в QueuedWidgetAnimationTransition.TransitionMode значение EQueuedWidgetAnimationMode::Stop
810 Перебор — for (TSharedRef<FWidgetAnimationState> State : ActiveAnimations)
812   Если (State->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing)
814     Вызывает QueueStopAnimation(State->GetAnimation())
818 Вызывает UpdateCanTick()
```

<a id="sym-1586905"></a>

## UUserWidget::QueuePauseAnimation

Source/Runtime/UMG/Private/UserWidget.cpp, строка 821 · function

```
float UUserWidget::QueuePauseAnimation(const UWidgetAnimation * InAnimation)
```

AST · строки 821–840

```
823 Если (InAnimation)
825   Объявляет — FQueuedWidgetAnimationTransition* QueuedTransitionPtr = QueuedWidgetAnimationTransitions.FindByPredicate([&](const FQueuedWidgetAnimationTransition& QueuedTransition) { return QueuedTransition.WidgetAnimation == InAnimation; });
826   Объявляет — FQueuedWidgetAnimationTransition& QueuedTransition = QueuedTransitionPtr ? *QueuedTransitionPtr : QueuedWidgetAnimationTransitions.AddDefaulted_GetRef();
828   Записывает в QueuedTransition.WidgetAnimation значение const_cast<UWidgetAnimation*>(InAnimation)
829   Записывает в QueuedTransition.TransitionMode значение EQueuedWidgetAnimationMode::Pause
831   Вызывает UpdateCanTick()
833   Если (TSharedPtr<FWidgetAnimationState> FoundState = GetAnimationState(InAnimation))
835     Возвращает (float)FoundState->GetCurrentTime().AsSeconds()
839 Возвращает 0
```

<a id="sym-1586906"></a>

## UUserWidget::QueuePauseAnimation::__anonf14e6dce0b02

Source/Runtime/UMG/Private/UserWidget.cpp, строка 825 · function

```
UUserWidget::QueuePauseAnimation::__anonf14e6dce0b02(const FQueuedWidgetAnimationTransition& QueuedTransition)
```

Лямбда AST · строки 825–825

```
825 Захват лямбды — [&]
825 Возвращает QueuedTransition.WidgetAnimation == InAnimation
```

<a id="sym-1586907"></a>

## UUserWidget::PlayAnimation

Source/Runtime/UMG/Private/UserWidget.cpp, строка 842 · function

```
FWidgetAnimationHandle UUserWidget::PlayAnimation(UWidgetAnimation * InAnimation,float StartAtTime,int32 NumberOfLoops,EUMGSequencePlayMode::Type PlayMode,float PlaybackSpeed,bool bRestoreState)
```

AST · строки 842–865

```
844 Вызывает SCOPED_NAMED_EVENT_TEXT("Widget::PlayAnimation", FColor::Emerald)
846 Если (TSharedPtr<FWidgetAnimationState> AnimationState = GetOrAddAnimationState(InAnimation))
848   Объявляет — FWidgetAnimationStatePlayParams PlayParams;
849   Записывает в PlayParams.StartAtTime значение StartAtTime
850   Записывает в PlayParams.NumLoopsToPlay значение NumberOfLoops
851   Записывает в PlayParams.PlayMode значение PlayMode
852   Записывает в PlayParams.PlaybackSpeed значение PlaybackSpeed
853   Записывает в PlayParams.bRestoreState значение bRestoreState
855   Вызывает AnimationState->Play(PlayParams)
857   Вызывает BroadcastAnimationStartedPlaying(*AnimationState)
859   Вызывает UpdateCanTick()
861   Возвращает FWidgetAnimationHandle(AnimationState)
864 Возвращает FWidgetAnimationHandle()
```

<a id="sym-1586908"></a>

## UUserWidget::PlayAnimationTimeRange

Source/Runtime/UMG/Private/UserWidget.cpp, строка 867 · function

```
FWidgetAnimationHandle UUserWidget::PlayAnimationTimeRange(UWidgetAnimation * InAnimation,float StartAtTime,float EndAtTime,int32 NumberOfLoops,EUMGSequencePlayMode::Type PlayMode,float PlaybackSpeed,bool bRestoreState)
```

AST · строки 867–891

```
869 Вызывает SCOPED_NAMED_EVENT_TEXT("Widget::PlayAnimationTimeRange", FColor::Emerald)
871 Если (TSharedPtr<FWidgetAnimationState> AnimationState = GetOrAddAnimationState(InAnimation))
873   Объявляет — FWidgetAnimationStatePlayParams PlayParams;
874   Записывает в PlayParams.StartAtTime значение StartAtTime
875   Записывает в PlayParams.EndAtTime значение EndAtTime
876   Записывает в PlayParams.NumLoopsToPlay значение NumberOfLoops
877   Записывает в PlayParams.PlayMode значение PlayMode
878   Записывает в PlayParams.PlaybackSpeed значение PlaybackSpeed
879   Записывает в PlayParams.bRestoreState значение bRestoreState
881   Вызывает AnimationState->Play(PlayParams)
883   Вызывает BroadcastAnimationStartedPlaying(*AnimationState)
885   Вызывает UpdateCanTick()
887   Возвращает FWidgetAnimationHandle(AnimationState)
890 Возвращает FWidgetAnimationHandle()
```

<a id="sym-1586909"></a>

## UUserWidget::PlayAnimationForward

Source/Runtime/UMG/Private/UserWidget.cpp, строка 893 · function

```
FWidgetAnimationHandle UUserWidget::PlayAnimationForward(UWidgetAnimation * InAnimation,float PlaybackSpeed,bool bRestoreState)
```

AST · строки 893–908

```
895 Объявляет — TSharedPtr<FWidgetAnimationState> AnimationState = GetAnimationState(InAnimation);
897 Если (AnimationState && AnimationState->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing)
899   Если (!AnimationState->IsPlayingForward())
901     Вызывает AnimationState->Reverse()
904   Возвращает FWidgetAnimationHandle(AnimationState)
907 Возвращает PlayAnimation(InAnimation, 0.0f, 1, EUMGSequencePlayMode::Forward, PlaybackSpeed, bRestoreState)
```

<a id="sym-1586910"></a>

## UUserWidget::PlayAnimationReverse

Source/Runtime/UMG/Private/UserWidget.cpp, строка 910 · function

```
FWidgetAnimationHandle UUserWidget::PlayAnimationReverse(UWidgetAnimation * InAnimation,float PlaybackSpeed,bool bRestoreState)
```

AST · строки 910–925

```
912 Объявляет — TSharedPtr<FWidgetAnimationState> AnimationState = GetAnimationState(InAnimation);
914 Если (AnimationState && AnimationState->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing)
916   Если (AnimationState->IsPlayingForward())
918     Вызывает AnimationState->Reverse()
921   Возвращает FWidgetAnimationHandle(AnimationState)
924 Возвращает PlayAnimation(InAnimation, 0.0f, 1, EUMGSequencePlayMode::Reverse, PlaybackSpeed, bRestoreState)
```

<a id="sym-1586911"></a>

## UUserWidget::StopAnimation

Source/Runtime/UMG/Private/UserWidget.cpp, строка 927 · function

```
void UUserWidget::StopAnimation(const UWidgetAnimation * InAnimation)
```

AST · строки 927–938

```
929 Если (InAnimation)
931   Если (TSharedPtr<FWidgetAnimationState> FoundState = GetAnimationState(InAnimation))
933     Вызывает FoundState->Stop()
935     Вызывает UpdateCanTick()
```

<a id="sym-1586912"></a>

## UUserWidget::StopAllAnimations

Source/Runtime/UMG/Private/UserWidget.cpp, строка 940 · function

```
void UUserWidget::StopAllAnimations()
```

AST · строки 940–955

```
942 Записывает в bStoppingAllAnimations значение true
944 Перебор — for (TSharedRef<FWidgetAnimationState> State : ActiveAnimations)
946   Если (State->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing)
948     Вызывает State->Stop()
952 Записывает в bStoppingAllAnimations значение false
954 Вызывает UpdateCanTick()
```

<a id="sym-1586913"></a>

## UUserWidget::PauseAnimation

Source/Runtime/UMG/Private/UserWidget.cpp, строка 957 · function

```
float UUserWidget::PauseAnimation(const UWidgetAnimation * InAnimation)
```

AST · строки 957–970

```
959 Если (InAnimation)
962   Если (TSharedPtr<FWidgetAnimationState> FoundState = GetAnimationState(InAnimation))
964     Вызывает FoundState->Pause()
965     Возвращает (float)FoundState->GetCurrentTime().AsSeconds()
969 Возвращает 0
```

<a id="sym-1586914"></a>

## UUserWidget::GetAnimationCurrentTime

Source/Runtime/UMG/Private/UserWidget.cpp, строка 972 · function

```
float UUserWidget::GetAnimationCurrentTime(const UWidgetAnimation * InAnimation) const
```

AST · строки 972–983

```
974 Если (InAnimation)
976   Если (TSharedPtr<const FWidgetAnimationState> FoundState = GetAnimationState(InAnimation))
978     Возвращает (float)FoundState->GetCurrentTime().AsSeconds()
982 Возвращает 0
```

<a id="sym-1586915"></a>

## UUserWidget::SetAnimationCurrentTime

Source/Runtime/UMG/Private/UserWidget.cpp, строка 985 · function

```
void UUserWidget::SetAnimationCurrentTime(const UWidgetAnimation * InAnimation,float InTime)
```

AST · строки 985–994

```
987 Если (InAnimation)
989   Если (TSharedPtr<FWidgetAnimationState> FoundState = GetAnimationState(InAnimation))
991     Вызывает FoundState->SetCurrentTime(InTime)
```

<a id="sym-1586916"></a>

## UUserWidget::IsAnimationPlaying

Source/Runtime/UMG/Private/UserWidget.cpp, строка 996 · function

```
bool UUserWidget::IsAnimationPlaying(const UWidgetAnimation * InAnimation) const
```

AST · строки 996–1007

```
998 Если (InAnimation)
1000   Если (TSharedPtr<const FWidgetAnimationState> FoundState = GetAnimationState(InAnimation))
1002     Возвращает FoundState->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing
1006 Возвращает false
```

<a id="sym-1586917"></a>

## UUserWidget::IsAnyAnimationPlaying

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1009 · function

```
bool UUserWidget::IsAnyAnimationPlaying() const
```

AST · строки 1009–1012

```
1011 Возвращает ActiveAnimations.Num() > 0
```

<a id="sym-1586918"></a>

## UUserWidget::SetNumLoopsToPlay

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1014 · function

```
void UUserWidget::SetNumLoopsToPlay(const UWidgetAnimation * InAnimation,int32 InNumLoopsToPlay)
```

AST · строки 1014–1020

```
1016 Если (TSharedPtr<FWidgetAnimationState> FoundState = GetAnimationState(InAnimation))
1018   Вызывает FoundState->SetNumLoopsToPlay(InNumLoopsToPlay)
```

<a id="sym-1586919"></a>

## UUserWidget::SetPlaybackSpeed

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1022 · function

```
void UUserWidget::SetPlaybackSpeed(const UWidgetAnimation * InAnimation,float PlaybackSpeed)
```

AST · строки 1022–1028

```
1024 Если (TSharedPtr<FWidgetAnimationState> FoundState = GetAnimationState(InAnimation))
1026   Вызывает FoundState->SetPlaybackSpeed(PlaybackSpeed)
```

<a id="sym-1586920"></a>

## UUserWidget::ReverseAnimation

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1030 · function

```
void UUserWidget::ReverseAnimation(const UWidgetAnimation * InAnimation)
```

AST · строки 1030–1036

```
1032 Если (TSharedPtr<FWidgetAnimationState> FoundState = GetAnimationState(InAnimation))
1034   Вызывает FoundState->Reverse()
```

<a id="sym-1586921"></a>

## UUserWidget::BroadcastAnimationStartedPlaying

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1038 · function

```
void UUserWidget::BroadcastAnimationStartedPlaying(FWidgetAnimationState & State)
```

AST с фрагментами · строки 1038–1052

```
1040 Вызывает OnAnimationStartedPlayingEvent.Broadcast(State)
1042 Вызывает OnAnimationStarted(State.GetAnimation())
1044 Вызывает BroadcastAnimationStateChange(State, EWidgetAnimationEvent::Started)
1046 Если (UUMGSequencePlayer* LegacyPlayer = State.GetLegacyPlayer())
1048   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnAnimationStartedPlaying(*LegacyPlayer);
1050   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586922"></a>

## UUserWidget::IsAnimationPlayingForward

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1054 · function

```
bool UUserWidget::IsAnimationPlayingForward(const UWidgetAnimation * InAnimation)
```

AST · строки 1054–1065

```
1056 Если (InAnimation)
1058   Если (TSharedPtr<FWidgetAnimationState> FoundState = GetAnimationState(InAnimation))
1060     Возвращает FoundState->IsPlayingForward()
1064 Возвращает false
```

<a id="sym-1586923"></a>

## UUserWidget::BroadcastAnimationFinishedPlaying

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1067 · function

```
void UUserWidget::BroadcastAnimationFinishedPlaying(FWidgetAnimationState & State)
```

AST с фрагментами · строки 1067–1097

```
1069 Объявляет — const FName UserTag = State.GetUserTag();
1070 Объявляет — const UWidgetAnimation* Animation = State.GetAnimation();
1071 Объявляет — const EMovieScenePlayerStatus::Type PlayerStatus = State.GetPlaybackStatus();
1072 Объявляет — UUMGSequencePlayer* LegacyPlayer = State.GetLegacyPlayer();
1074 Вызывает OnAnimationFinishedPlayingEvent.Broadcast(State)
1079 Вызывает OnAnimationFinished(Animation)
1081 Вызывает BroadcastAnimationStateChange(Animation, UserTag, EWidgetAnimationEvent::Finished)
1083 Если (LegacyPlayer)
1085   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnAnimationFinishedPlaying(*LegacyPlayer);
1087   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1090 Если (PlayerStatus == EMovieScenePlayerStatus::Stopped && AnimationTickManager)
1092   Вызывает AnimationTickManager->AddLatentAction( FMovieSceneSequenceLatentActionDelegate::CreateUObject(this, &UUserWidget::ClearStoppedAnimationStates))
1096 Вызывает UpdateCanTick()
```

<a id="sym-1586924"></a>

## UUserWidget::BroadcastAnimationStateChange

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1099 · function

```
void UUserWidget::BroadcastAnimationStateChange(const UUMGSequencePlayer & Player,EWidgetAnimationEvent AnimationEvent)
```

AST с фрагментами · строки 1099–1106

```
1101 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BroadcastAnimationStateChange(Player.GetAnimation(), Player.GetUserTag(), AnimationEvent);
1105 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1586925"></a>

## UUserWidget::BroadcastAnimationStateChange

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1108 · function

```
void UUserWidget::BroadcastAnimationStateChange(const FWidgetAnimationState & State,EWidgetAnimationEvent AnimationEvent)
```

AST · строки 1108–1111

```
1110 Вызывает BroadcastAnimationStateChange(State.GetAnimation(), State.GetUserTag(), AnimationEvent)
```

<a id="sym-1586926"></a>

## UUserWidget::BroadcastAnimationStateChange

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1113 · function

```
void UUserWidget::BroadcastAnimationStateChange(const UWidgetAnimation * Animation,FName UserTag,EWidgetAnimationEvent AnimationEvent)
```

AST · строки 1113–1129

```
1117 Объявляет — TArray<FAnimationEventBinding> TempAnimationCallbacks = AnimationCallbacks;
1119 Перебор — for (const FAnimationEventBinding& Binding : TempAnimationCallbacks)
1121   Если (Binding.Animation == Animation && Binding.AnimationEvent == AnimationEvent)
1123     Если (Binding.UserTag == NAME_None || Binding.UserTag == UserTag)
1125       Вызывает Binding.Delegate.ExecuteIfBound()
```

<a id="sym-1586927"></a>

## UUserWidget::PlaySound

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1131 · function

```
void UUserWidget::PlaySound(USoundBase * SoundToPlay)
```

AST · строки 1131–1139

```
1133 Если (SoundToPlay)
1135   Объявляет — FSlateSound NewSound;
1136   Вызывает NewSound.SetResourceObject(SoundToPlay)
1137   Вызывает FSlateApplication::Get().PlaySound(NewSound)
```

<a id="sym-1586928"></a>

## UUserWidget::SetDesiredFocusWidget

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1141 · function

```
bool UUserWidget::SetDesiredFocusWidget(FName WidgetName)
```

AST · строки 1141–1145

```
1143 Записывает в DesiredFocusWidget значение FWidgetChild(this, WidgetName)
1144 Возвращает DesiredFocusWidget.GetWidget() != nullptr
```

<a id="sym-1586929"></a>

## UUserWidget::SetDesiredFocusWidget

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1147 · function

```
bool UUserWidget::SetDesiredFocusWidget(UWidget * Widget)
```

AST · строки 1147–1167

```
1150 Если (!Widget)
1152   Возвращает false
1155 Если (WidgetTree)
1157   Объявляет — TArray<UWidget*> AllWidgets;
1158   Вызывает WidgetTree->GetAllWidgets(AllWidgets)
1160   Если (!AllWidgets.Contains(Widget))
1162     Возвращает false
1166 Возвращает SetDesiredFocusWidget(Widget->GetFName())
```

<a id="sym-1586930"></a>

## UUserWidget::GetDesiredFocusWidgetName

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1170 · function

```
FName UUserWidget::GetDesiredFocusWidgetName() const
```

Возвращает результат DesiredFocusWidget.GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1170–1173

```
1172 Возвращает DesiredFocusWidget.GetFName()
```

<a id="sym-1586931"></a>

## UUserWidget::GetDesiredFocusWidget

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1175 · function

```
UWidget * UUserWidget::GetDesiredFocusWidget() const
```

AST · строки 1175–1183

```
1177 Если (WidgetTree)
1180   Возвращает const_cast<FWidgetChild&>(DesiredFocusWidget).Resolve(WidgetTree)
1182 Возвращает nullptr
```

<a id="sym-1586932"></a>

## UUserWidget::GetWidgetHandle

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1185 · function

```
UWidget * UUserWidget::GetWidgetHandle(TSharedRef<SWidget> InWidget)
```

Возвращает результат WidgetTree->FindWidget с аргументами InWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1185–1188

```
1187 Возвращает WidgetTree->FindWidget(InWidget)
```

<a id="sym-1586933"></a>

## UUserWidget::RebuildWidget

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1190 · function

```
TSharedRef<SWidget> UUserWidget::RebuildWidget()
```

AST · строки 1190–1217

```
1192 Вызывает check(!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
1197 Если ( !bInitialized )
1199   Вызывает Initialize()
1203 Если (PlayerContext.IsValid())
1205   Вызывает WidgetTree->ForEachWidget([&] (UWidget* Widget) { if ( UUserWidget* UserWidget = Cast<UUserWidget>(Widget) ) { UserWidget->UpdatePlayerContextIfInvalid(PlayerContext); } })
1214 Объявляет — TSharedRef<SWidget> UserRootWidget = WidgetTree->RootWidget ? WidgetTree->RootWidget->TakeWidget() : TSharedRef<SWidget>(SNew(SSpacer));
1216 Возвращает UserRootWidget
```

<a id="sym-1586934"></a>

## UUserWidget::RebuildWidget::__anonf14e6dce0c02

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1205 · function

```
UUserWidget::RebuildWidget::__anonf14e6dce0c02(UWidget* Widget)
```

Лямбда AST · строки 1205–1210

```
1205 Захват лямбды — [&]
1206 Если ( UUserWidget* UserWidget = Cast<UUserWidget>(Widget) )
1208   Вызывает UserWidget->UpdatePlayerContextIfInvalid(PlayerContext)
```

<a id="sym-1586935"></a>

## UUserWidget::OnWidgetRebuilt

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1219 · function

```
void UUserWidget::OnWidgetRebuilt()
```

AST · строки 1219–1251

```
1223 Вызывает BuildNavigation()
1224 Вызывает WidgetTree->ForEachWidget([&] (UWidget* Widget) { Widget->BuildNavigation(); })
1228 Если (!IsDesignTime())
1231   Вызывает NativePreConstruct()
1234   Вызывает NativeConstruct()
1236 Ветка препроцессора — #if WITH_EDITOR
1237   Вложенное определение — else if ( HasAnyDesignerFlags(EWidgetDesignFlags::ExecutePreConstruct) )
```

<a id="sym-1586936"></a>

## UUserWidget::OnWidgetRebuilt::__anonf14e6dce0d02

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1224 · function

```
UUserWidget::OnWidgetRebuilt::__anonf14e6dce0d02(UWidget* Widget)
```

Лямбда AST · строки 1224–1226

```
1224 Захват лямбды — [&]
1225 Вызывает Widget->BuildNavigation()
```

<a id="sym-1586937"></a>

## UUserWidget::GetSlateWidgetFromName

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1253 · function

```
TSharedPtr<SWidget> UUserWidget::GetSlateWidgetFromName(const FName & Name) const
```

AST · строки 1253–1257

```
1255 Объявляет — UWidget* WidgetObject = GetWidgetFromName(Name);
1256 Возвращает WidgetObject ? WidgetObject->GetCachedWidget() : TSharedPtr<SWidget>()
```

<a id="sym-1586938"></a>

## UUserWidget::GetWidgetFromName

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1259 · function

```
UWidget * UUserWidget::GetWidgetFromName(const FName & Name) const
```

AST · строки 1259–1262

```
1261 Возвращает WidgetTree ? WidgetTree->FindWidget(Name) : nullptr
```

<a id="sym-1586939"></a>

## UUserWidget::GetSlotNames

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1264 · function

```
void UUserWidget::GetSlotNames(TArray<FName> & SlotNames) const
```

AST · строки 1264–1282

```
1267 Если (const UWidgetBlueprintGeneratedClass* BGClass = Cast<UWidgetBlueprintGeneratedClass>(GetClass()))
1269   Вызывает SlotNames.Append(BGClass->InstanceNamedSlots)
1271 Иначе
1271   Если (WidgetTree)
1275     Вызывает WidgetTree->ForEachWidget([&SlotNames] (UWidget* Widget) { if ( Widget && Widget->IsA<UNamedSlot>() ) { SlotNames.Add(Widget->GetFName()); } })
```

<a id="sym-1586940"></a>

## UUserWidget::GetSlotNames::__anonf14e6dce0e02

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1275 · function

```
UUserWidget::GetSlotNames::__anonf14e6dce0e02(UWidget* Widget)
```

Лямбда AST · строки 1275–1280

```
1275 Захват лямбды — [&SlotNames]
1276 Если ( Widget && Widget->IsA<UNamedSlot>() )
1278   Вызывает SlotNames.Add(Widget->GetFName())
```

<a id="sym-1586941"></a>

## UUserWidget::GetContentForSlot

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1284 · function

```
UWidget * UUserWidget::GetContentForSlot(FName SlotName) const
```

AST · строки 1284–1295

```
1286 Перебор — for ( const FNamedSlotBinding& Binding : NamedSlotBindings )
1288   Если ( Binding.Name == SlotName )
1290     Возвращает Binding.Content
1294 Возвращает nullptr
```

<a id="sym-1586942"></a>

## UUserWidget::SetContentForSlot

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1297 · function

```
void UUserWidget::SetContentForSlot(FName SlotName,UWidget * Content)
```

AST · строки 1297–1354

```
1299 Объявляет — bool bFoundExistingSlot = false;
1301 Объявляет — bool bIsMissingSlot = false;
1303 Если (WidgetTree)
1305   Вызывает ensureMsgf(!HasAnyFlags(RF_ClassDefaultObject), TEXT("The Widget CDO is not expected to ever have a valid widget tree."))
1307   Если (UNamedSlot* NamedSlot = Cast<UNamedSlot>(WidgetTree->FindWidget(SlotName)))
1309     Вызывает NamedSlot->ClearChildren()
1311     Если (Content)
1313       Вызывает NamedSlot->AddChild(Content)
1316   Иначе
1318     Записывает в bIsMissingSlot значение true
1323 Цикл — for ( int32 BindingIndex = 0; BindingIndex < NamedSlotBindings.Num(); BindingIndex++ )
1325   Объявляет — FNamedSlotBinding& Binding = NamedSlotBindings[BindingIndex];
1327   Если ( Binding.Name == SlotName )
1329     Записывает в bFoundExistingSlot значение true
1331     Если ( Content && !bIsMissingSlot)
1333       Записывает в Binding.Content значение Content
1335     Иначе
1337       Вызывает NamedSlotBindings.RemoveAt(BindingIndex)
1340     Выходит из ближайшего цикла или switch — break;
1344 Если ( !bFoundExistingSlot && Content && !bIsMissingSlot)
1347   Объявляет — FNamedSlotBinding NewBinding;
1348   Записывает в NewBinding.Name значение SlotName
1349   Записывает в NewBinding.Content значение Content
1351   Вызывает NamedSlotBindings.Add(NewBinding)
```

<a id="sym-1586943"></a>

## UUserWidget::GetRootWidget

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1356 · function

```
UWidget * UUserWidget::GetRootWidget() const
```

AST · строки 1356–1364

```
1358 Если ( WidgetTree )
1360   Возвращает WidgetTree->RootWidget
1363 Возвращает nullptr
```

<a id="sym-1586944"></a>

## UUserWidget::AddToViewport

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1366 · function

```
void UUserWidget::AddToViewport(int32 ZOrder)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

AST · строки 1366–1378

```
1368 Если (UGameViewportSubsystem* Subsystem = UGameViewportSubsystem::Get())
1370   Объявляет — FGameViewportWidgetSlot ViewportSlot;
1371   Если (bIsManagedByGameViewportSubsystem)
1373     Записывает в ViewportSlot значение Subsystem->GetWidgetSlot(this)
1375   Записывает в ViewportSlot.ZOrder значение ZOrder
1376   Вызывает Subsystem->AddWidget(this, ViewportSlot)
```

<a id="sym-1586945"></a>

## UUserWidget::AddToPlayerScreen

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1380 · function

```
bool UUserWidget::AddToPlayerScreen(int32 ZOrder)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

AST · строки 1380–1401

```
1382 Если (UGameViewportSubsystem* Subsystem = UGameViewportSubsystem::Get())
1384   Если (ULocalPlayer* LocalPlayer = GetOwningLocalPlayer())
1386     Объявляет — FGameViewportWidgetSlot ViewportSlot;
1387     Если (bIsManagedByGameViewportSubsystem)
1389       Записывает в ViewportSlot значение Subsystem->GetWidgetSlot(this)
1391     Записывает в ViewportSlot.ZOrder значение ZOrder
1392     Вызывает Subsystem->AddWidgetForPlayer(this, GetOwningLocalPlayer(), ViewportSlot)
1393     Возвращает true
1395   Иначе
1397     Вызывает FMessageLog("PIE").Error(LOCTEXT("AddToPlayerScreen_NoPlayer", "AddToPlayerScreen Failed.  No Owning Player!"))
1400 Возвращает false
```

<a id="sym-1586946"></a>

## UUserWidget::RemoveFromViewport

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1403 · function

```
void UUserWidget::RemoveFromViewport()
```

Передаёт управление RemoveFromParent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1403–1406

```
1405 Вызывает RemoveFromParent()
```

<a id="sym-1586947"></a>

## UUserWidget::GetIsVisible

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1408 · function

```
bool UUserWidget::GetIsVisible() const
```

Возвращает результат IsInViewport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1408–1411

```
1410 Возвращает IsInViewport()
```

<a id="sym-1586948"></a>

## UUserWidget::SetVisibility

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1413 · function

```
void UUserWidget::SetVisibility(ESlateVisibility InVisibility)
```

AST · строки 1413–1424

```
1415 Объявляет — ESlateVisibility OldVisibility = GetVisibility();
1417 Вызывает Super::SetVisibility(InVisibility)
1419 Если (OldVisibility != GetVisibility())
1421   Вызывает OnNativeVisibilityChanged.Broadcast(InVisibility)
1422   Вызывает OnVisibilityChanged.Broadcast(InVisibility)
```

<a id="sym-1586949"></a>

## UUserWidget::SetPlayerContext

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1426 · function

```
void UUserWidget::SetPlayerContext(const FLocalPlayerContext & InPlayerContext)
```

AST · строки 1426–1450

```
1429 Вызывает StopProcessingInputScriptDelegates()
1430 Вызывает StopListeningForPlayerControllerChanges()
1432 Записывает в PlayerContext значение InPlayerContext
1433 Вызывает CachedWorld.Reset()
1435 Если (WidgetTree)
1437   Вызывает WidgetTree->ForEachWidget( [&InPlayerContext] (UWidget* Widget) { if (UUserWidget* UserWidget = Cast<UUserWidget>(Widget)) { UserWidget->SetPlayerContext(InPlayerContext); } })
1448 Вызывает StartListeningForPlayerControllerChanges()
1449 Вызывает StartProcessingInputScriptDelegates()
```

<a id="sym-1586950"></a>

## UUserWidget::SetPlayerContext::__anonf14e6dce0f02

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1439 · function

```
UUserWidget::SetPlayerContext::__anonf14e6dce0f02(UWidget* Widget)
```

Лямбда AST · строки 1439–1444

```
1438 Захват лямбды — [&InPlayerContext]
1440 Если (UUserWidget* UserWidget = Cast<UUserWidget>(Widget))
1442   Вызывает UserWidget->SetPlayerContext(InPlayerContext)
```

<a id="sym-1586951"></a>

## UUserWidget::GetPlayerContext

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1452 · function

```
const FLocalPlayerContext & UUserWidget::GetPlayerContext() const
```

Границы Ctags · строки 1452–1455

```
1454 Возвращает PlayerContext
```

<a id="sym-1586952"></a>

## UUserWidget::GetOwningLocalPlayer

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1457 · function

```
ULocalPlayer * UUserWidget::GetOwningLocalPlayer() const
```

AST · строки 1457–1464

```
1459 Если (PlayerContext.IsValid())
1461   Возвращает PlayerContext.GetLocalPlayer()
1463 Возвращает nullptr
```

<a id="sym-1586953"></a>

## UUserWidget::SetOwningLocalPlayer

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1466 · function

```
void UUserWidget::SetOwningLocalPlayer(ULocalPlayer * LocalPlayer)
```

AST · строки 1466–1485

```
1468 Если (LocalPlayer)
1471   Вызывает StopProcessingInputScriptDelegates()
1474   Вызывает StopListeningForPlayerControllerChanges()
1476   Записывает в PlayerContext значение FLocalPlayerContext(LocalPlayer, GetWorld())
1477   Вызывает CachedWorld.Reset()
1480   Вызывает StartListeningForPlayerControllerChanges()
1483   Вызывает StartProcessingInputScriptDelegates()
```

<a id="sym-1586954"></a>

## UUserWidget::GetOwningPlayer

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1487 · function

```
APlayerController * UUserWidget::GetOwningPlayer() const
```

AST · строки 1487–1490

```
1489 Возвращает PlayerContext.IsValid() ? PlayerContext.GetPlayerController() : nullptr
```

<a id="sym-1586955"></a>

## UUserWidget::SetOwningPlayer

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1492 · function

```
void UUserWidget::SetOwningPlayer(APlayerController * LocalPlayerController)
```

AST · строки 1492–1505

```
1494 Если (LocalPlayerController && LocalPlayerController->IsLocalController())
1497   Вызывает StopProcessingInputScriptDelegates()
1499   Записывает в PlayerContext значение FLocalPlayerContext(LocalPlayerController)
1500   Вызывает CachedWorld.Reset()
1503   Вызывает StartProcessingInputScriptDelegates()
```

<a id="sym-1586956"></a>

## UUserWidget::GetOwningPlayerPawn

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1507 · function

```
APawn * UUserWidget::GetOwningPlayerPawn() const
```

AST · строки 1507–1515

```
1509 Если (APlayerController* PC = GetOwningPlayer())
1511   Возвращает PC->GetPawn()
1514 Возвращает nullptr
```

<a id="sym-1586957"></a>

## UUserWidget::GetOwningPlayerCameraManager

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1517 · function

```
APlayerCameraManager * UUserWidget::GetOwningPlayerCameraManager() const
```

AST · строки 1517–1525

```
1519 Если (APlayerController* PC = GetOwningPlayer())
1521   Возвращает PC->PlayerCameraManager
1524 Возвращает nullptr
```

<a id="sym-1586958"></a>

## UUserWidget::SetPositionInViewport

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1527 · function

```
void UUserWidget::SetPositionInViewport(FVector2D Position,bool bRemoveDPIScale)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

AST · строки 1527–1543

```
1529 Если (UGameViewportSubsystem* Subsystem = UGameViewportSubsystem::Get())
1531   Если (bIsManagedByGameViewportSubsystem)
1533     Объявляет — FGameViewportWidgetSlot ViewportSlot = Subsystem->GetWidgetSlot(this);
1534     Записывает в ViewportSlot значение UGameViewportSubsystem::SetWidgetSlotPosition(ViewportSlot, this, Position, bRemoveDPIScale)
1535     Вызывает Subsystem->SetWidgetSlot(this, ViewportSlot)
1537   Иначе
1539     Объявляет — FGameViewportWidgetSlot ViewportSlot = UGameViewportSubsystem::SetWidgetSlotPosition(FGameViewportWidgetSlot(), this, Position, bRemoveDPIScale);
1540     Вызывает Subsystem->SetWidgetSlot(this, ViewportSlot)
```

<a id="sym-1586959"></a>

## UUserWidget::SetDesiredSizeInViewport

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1545 · function

```
void UUserWidget::SetDesiredSizeInViewport(FVector2D DesiredSize)
```

AST · строки 1545–1561

```
1547 Если (UGameViewportSubsystem* Subsystem = UGameViewportSubsystem::Get())
1549   Если (bIsManagedByGameViewportSubsystem)
1551     Объявляет — FGameViewportWidgetSlot ViewportSlot = Subsystem->GetWidgetSlot(this);
1552     Записывает в ViewportSlot значение UGameViewportSubsystem::SetWidgetSlotDesiredSize(ViewportSlot, DesiredSize)
1553     Вызывает Subsystem->SetWidgetSlot(this, ViewportSlot)
1555   Иначе
1557     Объявляет — FGameViewportWidgetSlot ViewportSlot = UGameViewportSubsystem::SetWidgetSlotDesiredSize(FGameViewportWidgetSlot(), DesiredSize);
1558     Вызывает Subsystem->SetWidgetSlot(this, ViewportSlot)
```

<a id="sym-1586960"></a>

## UUserWidget::SetAnchorsInViewport

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1563 · function

```
void UUserWidget::SetAnchorsInViewport(FAnchors Anchors)
```

AST · строки 1563–1583

```
1565 Если (UGameViewportSubsystem* Subsystem = UGameViewportSubsystem::Get())
1567   Если (bIsManagedByGameViewportSubsystem)
1569     Объявляет — FGameViewportWidgetSlot ViewportSlot = Subsystem->GetWidgetSlot(this);
1570     Если (ViewportSlot.Anchors != Anchors)
1572       Записывает в ViewportSlot.Anchors значение Anchors
1573       Вызывает Subsystem->SetWidgetSlot(this, ViewportSlot)
1576   Иначе
1578     Объявляет — FGameViewportWidgetSlot ViewportSlot;
1579     Записывает в ViewportSlot.Anchors значение Anchors
1580     Вызывает Subsystem->SetWidgetSlot(this, ViewportSlot)
```

<a id="sym-1586961"></a>

## UUserWidget::SetAlignmentInViewport

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1585 · function

```
void UUserWidget::SetAlignmentInViewport(FVector2D Alignment)
```

AST · строки 1585–1605

```
1587 Если (UGameViewportSubsystem* Subsystem = UGameViewportSubsystem::Get())
1589   Если (bIsManagedByGameViewportSubsystem)
1591     Объявляет — FGameViewportWidgetSlot ViewportSlot = Subsystem->GetWidgetSlot(this);
1592     Если (ViewportSlot.Alignment != Alignment)
1594       Записывает в ViewportSlot.Alignment значение Alignment
1595       Вызывает Subsystem->SetWidgetSlot(this, ViewportSlot)
1598   Иначе
1600     Объявляет — FGameViewportWidgetSlot ViewportSlot;
1601     Записывает в ViewportSlot.Alignment значение Alignment
1602     Вызывает Subsystem->SetWidgetSlot(this, ViewportSlot)
```

<a id="sym-1586962"></a>

## UUserWidget::GetFullScreenOffset

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1607 · function

```
FMargin UUserWidget::GetFullScreenOffset() const
```

AST · строки 1607–1617

```
1609 Если (bIsManagedByGameViewportSubsystem)
1611   Если (UGameViewportSubsystem* Subsystem = UGameViewportSubsystem::Get())
1613     Возвращает Subsystem->GetWidgetSlot(this).Offsets
1616 Возвращает FGameViewportWidgetSlot().Offsets
```

<a id="sym-1586963"></a>

## UUserWidget::GetAnchorsInViewport

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1619 · function

```
FAnchors UUserWidget::GetAnchorsInViewport() const
```

AST · строки 1619–1629

```
1621 Если (bIsManagedByGameViewportSubsystem)
1623   Если (UGameViewportSubsystem* Subsystem = UGameViewportSubsystem::Get())
1625     Возвращает Subsystem->GetWidgetSlot(this).Anchors
1628 Возвращает FGameViewportWidgetSlot().Anchors
```

<a id="sym-1586964"></a>

## UUserWidget::GetAlignmentInViewport

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1631 · function

```
FVector2D UUserWidget::GetAlignmentInViewport() const
```

AST · строки 1631–1641

```
1633 Если (bIsManagedByGameViewportSubsystem)
1635   Если (UGameViewportSubsystem* Subsystem = UGameViewportSubsystem::Get())
1637     Возвращает Subsystem->GetWidgetSlot(this).Alignment
1640 Возвращает FGameViewportWidgetSlot().Alignment
```

<a id="sym-1586965"></a>

## UUserWidget::RemoveObsoleteBindings

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1643 · function

```
void UUserWidget::RemoveObsoleteBindings(const TArray<FName> & NamedSlots)
```

AST · строки 1643–1655

```
1645 Цикл — for (int32 BindingIndex = 0; BindingIndex < NamedSlotBindings.Num(); BindingIndex++)
1647   Объявляет — const FNamedSlotBinding& Binding = NamedSlotBindings[BindingIndex];
1649   Если (!NamedSlots.Contains(Binding.Name))
1651     Вызывает NamedSlotBindings.RemoveAt(BindingIndex)
1652     Операция — BindingIndex--
```

<a id="sym-1586966"></a>

## UUserWidget::GetPaletteCategory

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1659 · function

```
const FText UUserWidget::GetPaletteCategory()
```

AST · строки 1659–1662

```
1661 Возвращает PaletteCategory
```

<a id="sym-1586967"></a>

## UUserWidget::SetDesignerFlags

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1664 · function

```
void UUserWidget::SetDesignerFlags(EWidgetDesignFlags NewFlags)
```

AST · строки 1664–1675

```
1666 Вызывает UWidget::SetDesignerFlags(NewFlags)
1668 Если (WidgetTree)
1670   Если (WidgetTree->RootWidget)
1672     Вызывает WidgetTree->RootWidget->SetDesignerFlags(NewFlags)
```

<a id="sym-1586968"></a>

## UUserWidget::OnDesignerChanged

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1677 · function

```
void UUserWidget::OnDesignerChanged(const FDesignerChangedEventArgs & EventArgs)
```

AST · строки 1677–1687

```
1679 Вызывает Super::OnDesignerChanged(EventArgs)
1681 Если ( ensure(WidgetTree) )
1683   Вызывает WidgetTree->ForEachWidget([&EventArgs] (UWidget* Widget) { Widget->OnDesignerChanged(EventArgs); })
```

<a id="sym-1586969"></a>

## UUserWidget::OnDesignerChanged::__anonf14e6dce1002

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1683 · function

```
UUserWidget::OnDesignerChanged::__anonf14e6dce1002(UWidget* Widget)
```

Лямбда AST · строки 1683–1685

```
1683 Захват лямбды — [&EventArgs]
1684 Вызывает Widget->OnDesignerChanged(EventArgs)
```

<a id="sym-1586970"></a>

## UUserWidget::ValidateBlueprint

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1689 · function

```
void UUserWidget::ValidateBlueprint(const UWidgetTree & BlueprintWidgetTree,IWidgetCompilerLog & CompileLog) const
```

AST · строки 1689–1698

```
1691 Вызывает ValidateCompiledDefaults(CompileLog)
1692 Вызывает ValidateCompiledWidgetTree(BlueprintWidgetTree, CompileLog)
1693 Вызывает BlueprintWidgetTree.ForEachWidget( [&CompileLog] (UWidget* Widget) { Widget->ValidateCompiledDefaults(CompileLog); })
```

<a id="sym-1586971"></a>

## UUserWidget::ValidateBlueprint::__anonf14e6dce1102

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1695 · function

```
UUserWidget::ValidateBlueprint::__anonf14e6dce1102(UWidget* Widget)
```

Лямбда AST · строки 1695–1697

```
1694 Захват лямбды — [&CompileLog]
1696 Вызывает Widget->ValidateCompiledDefaults(CompileLog)
```

<a id="sym-1586972"></a>

## UUserWidget::PostEditChangeProperty

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1700 · function

```
void UUserWidget::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1700–1729

```
1702 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1704 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
1706 Объявляет — static FName DesiredFocusWidgetPropertyName(GET_MEMBER_NAME_CHECKED(UUserWidget, DesiredFocusWidget));
1707 Если (PropertyName == DesiredFocusWidgetPropertyName)
1709   Если (UWidgetBlueprintGeneratedClass* BGClass = GetWidgetTreeOwningClass())
1711     Если (UUserWidget* UserWidgetCDO = BGClass->GetDefaultObject<UUserWidget>())
1714       Вызывает UserWidgetCDO->SetDesiredFocusWidget(DesiredFocusWidget.GetFName())
1719 Если ( PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive )
1721   Объявляет — TSharedPtr<SWidget> SafeWidget = GetCachedWidget();
1722   Если ( SafeWidget.IsValid() )
1726     Вызывает NativePreConstruct()
```

<a id="sym-1586973"></a>

## UUserWidget::AssignGUIDToBindings

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1731 · function

```
void UUserWidget::AssignGUIDToBindings()
```

AST · строки 1731–1744

```
1733 Если (UWidgetBlueprintGeneratedClass* BGClass = GetWidgetTreeOwningClass())
1735   Цикл — for (int32 BindingIndex = 0; BindingIndex < NamedSlotBindings.Num(); BindingIndex++)
1737     Объявляет — FNamedSlotBinding& Binding = NamedSlotBindings[BindingIndex];
1738     Если (BGClass->NamedSlotsWithID.Contains(Binding.Name))
1740       Записывает в Binding.Guid значение BGClass->NamedSlotsWithID[Binding.Name]
```

<a id="sym-1586974"></a>

## UUserWidget::UpdateBindingForSlot

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1746 · function

```
void UUserWidget::UpdateBindingForSlot(FName SlotName)
```

AST · строки 1746–1761

```
1748 Если (UWidgetBlueprintGeneratedClass* BGClass = GetWidgetTreeOwningClass())
1750   Если (BGClass->NamedSlotsWithID.Contains(SlotName))
1752     Перебор — for (FNamedSlotBinding& Binding : NamedSlotBindings)
1754       Если (BGClass->NamedSlotsWithID[SlotName] == Binding.Guid && !BGClass->NamedSlotsWithID.Contains(Binding.Name))
1756         Записывает в Binding.Name значение SlotName
```

<a id="sym-1586975"></a>

## UUserWidget::OnAnimationStarted_Implementation

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1764 · function

```
void UUserWidget::OnAnimationStarted_Implementation(const UWidgetAnimation * Animation)
```

AST · строки 1764–1767

```
1765 Пустое тело функции.
```

<a id="sym-1586976"></a>

## UUserWidget::OnAnimationFinished_Implementation

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1769 · function

```
void UUserWidget::OnAnimationFinished_Implementation(const UWidgetAnimation * Animation)
```

AST · строки 1769–1772

```
1770 Пустое тело функции.
```

<a id="sym-1586977"></a>

## UUserWidget::BindToAnimationStarted

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1774 · function

```
void UUserWidget::BindToAnimationStarted(UWidgetAnimation * InAnimation,FWidgetAnimationDynamicEvent InDelegate)
```

AST · строки 1774–1782

```
1776 Объявляет — FAnimationEventBinding Binding;
1777 Записывает в Binding.Animation значение InAnimation
1778 Записывает в Binding.Delegate значение InDelegate
1779 Записывает в Binding.AnimationEvent значение EWidgetAnimationEvent::Started
1781 Вызывает AnimationCallbacks.Add(Binding)
```

<a id="sym-1586978"></a>

## UUserWidget::UnbindFromAnimationStarted

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1784 · function

```
void UUserWidget::UnbindFromAnimationStarted(UWidgetAnimation * InAnimation,FWidgetAnimationDynamicEvent InDelegate)
```

AST · строки 1784–1789

```
1786 Вызывает AnimationCallbacks.RemoveAll([InAnimation, &InDelegate](FAnimationEventBinding& InBinding) { return InBinding.Animation == InAnimation && InBinding.Delegate == InDelegate && InBinding.AnimationEvent == EWidgetAnimationEvent::Started; })
```

<a id="sym-1586979"></a>

## UUserWidget::UnbindFromAnimationStarted::__anonf14e6dce1202

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1786 · function

```
UUserWidget::UnbindFromAnimationStarted::__anonf14e6dce1202(FAnimationEventBinding& InBinding)
```

Лямбда AST · строки 1786–1788

```
1786 Захват лямбды — [InAnimation, &InDelegate]
1787 Возвращает InBinding.Animation == InAnimation && InBinding.Delegate == InDelegate && InBinding.AnimationEvent == EWidgetAnimationEvent::Started
```

<a id="sym-1586980"></a>

## UUserWidget::UnbindAllFromAnimationStarted

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1791 · function

```
void UUserWidget::UnbindAllFromAnimationStarted(UWidgetAnimation * InAnimation)
```

AST · строки 1791–1796

```
1793 Вызывает AnimationCallbacks.RemoveAll([InAnimation](FAnimationEventBinding& InBinding) { return InBinding.Animation == InAnimation && InBinding.AnimationEvent == EWidgetAnimationEvent::Started; })
```

<a id="sym-1586981"></a>

## UUserWidget::UnbindAllFromAnimationStarted::__anonf14e6dce1302

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1793 · function

```
UUserWidget::UnbindAllFromAnimationStarted::__anonf14e6dce1302(FAnimationEventBinding& InBinding)
```

Лямбда AST · строки 1793–1795

```
1793 Захват лямбды — [InAnimation]
1794 Возвращает InBinding.Animation == InAnimation && InBinding.AnimationEvent == EWidgetAnimationEvent::Started
```

<a id="sym-1586982"></a>

## UUserWidget::UnbindAllFromAnimationFinished

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1798 · function

```
void UUserWidget::UnbindAllFromAnimationFinished(UWidgetAnimation * InAnimation)
```

AST · строки 1798–1803

```
1800 Вызывает AnimationCallbacks.RemoveAll([InAnimation](FAnimationEventBinding& InBinding) { return InBinding.Animation == InAnimation && InBinding.AnimationEvent == EWidgetAnimationEvent::Finished; })
```

<a id="sym-1586983"></a>

## UUserWidget::UnbindAllFromAnimationFinished::__anonf14e6dce1402

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1800 · function

```
UUserWidget::UnbindAllFromAnimationFinished::__anonf14e6dce1402(FAnimationEventBinding& InBinding)
```

Лямбда AST · строки 1800–1802

```
1800 Захват лямбды — [InAnimation]
1801 Возвращает InBinding.Animation == InAnimation && InBinding.AnimationEvent == EWidgetAnimationEvent::Finished
```

<a id="sym-1586984"></a>

## UUserWidget::BindToAnimationFinished

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1805 · function

```
void UUserWidget::BindToAnimationFinished(UWidgetAnimation * InAnimation,FWidgetAnimationDynamicEvent InDelegate)
```

AST · строки 1805–1813

```
1807 Объявляет — FAnimationEventBinding Binding;
1808 Записывает в Binding.Animation значение InAnimation
1809 Записывает в Binding.Delegate значение InDelegate
1810 Записывает в Binding.AnimationEvent значение EWidgetAnimationEvent::Finished
1812 Вызывает AnimationCallbacks.Add(Binding)
```

<a id="sym-1586985"></a>

## UUserWidget::UnbindFromAnimationFinished

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1815 · function

```
void UUserWidget::UnbindFromAnimationFinished(UWidgetAnimation * InAnimation,FWidgetAnimationDynamicEvent InDelegate)
```

AST · строки 1815–1820

```
1817 Вызывает AnimationCallbacks.RemoveAll([InAnimation, &InDelegate](FAnimationEventBinding& InBinding) { return InBinding.Animation == InAnimation && InBinding.Delegate == InDelegate && InBinding.AnimationEvent == EWidgetAnimationEvent::Finished; })
```

<a id="sym-1586986"></a>

## UUserWidget::UnbindFromAnimationFinished::__anonf14e6dce1502

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1817 · function

```
UUserWidget::UnbindFromAnimationFinished::__anonf14e6dce1502(FAnimationEventBinding& InBinding)
```

Лямбда AST · строки 1817–1819

```
1817 Захват лямбды — [InAnimation, &InDelegate]
1818 Возвращает InBinding.Animation == InAnimation && InBinding.Delegate == InDelegate && InBinding.AnimationEvent == EWidgetAnimationEvent::Finished
```

<a id="sym-1586987"></a>

## UUserWidget::BindToAnimationEvent

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1822 · function

```
void UUserWidget::BindToAnimationEvent(UWidgetAnimation * InAnimation,FWidgetAnimationDynamicEvent InDelegate,EWidgetAnimationEvent AnimationEvent,FName UserTag)
```

AST · строки 1822–1831

```
1824 Объявляет — FAnimationEventBinding Binding;
1825 Записывает в Binding.Animation значение InAnimation
1826 Записывает в Binding.Delegate значение InDelegate
1827 Записывает в Binding.AnimationEvent значение AnimationEvent
1828 Записывает в Binding.UserTag значение UserTag
1830 Вызывает AnimationCallbacks.Add(Binding)
```

<a id="sym-1586988"></a>

## UUserWidget::NativeOnInitialized

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1835 · function

```
void UUserWidget::NativeOnInitialized()
```

AST · строки 1835–1856

```
1837 Вызывает CreateInputComponent()
1839 Если (UWidgetBlueprintGeneratedClass* BPClass = Cast<UWidgetBlueprintGeneratedClass>(GetClass()))
1841   Вызывает BPClass->ForEachExtension([this](UWidgetBlueprintGeneratedClassExtension* Extension) { Extension->Initialize(this); })
1848 Цикл — for (int32 Index = 0; Index < Extensions.Num(); ++Index)
1850   Объявляет — UUserWidgetExtension* Extension = Extensions[Index];
1851   Вызывает check(Extension)
1852   Вызывает Extension->Initialize()
1855 Вызывает OnInitialized()
```

<a id="sym-1586989"></a>

## UUserWidget::NativeOnInitialized::__anonf14e6dce1602

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1842 · function

```
UUserWidget::NativeOnInitialized::__anonf14e6dce1602(UWidgetBlueprintGeneratedClassExtension* Extension)
```

Лямбда AST · строки 1842–1844

```
1841 Захват лямбды — [this]
1843 Вызывает Extension->Initialize(this)
```

<a id="sym-1586990"></a>

## UUserWidget::NativePreConstruct

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1858 · function

```
void UUserWidget::NativePreConstruct()
```

AST · строки 1858–1883

```
1860 Вызывает LLM_SCOPE_BYTAG(UI_UMG)
1861 Объявляет — const bool bIsDesignTime = IsDesignTime();
1862 Если (UWidgetBlueprintGeneratedClass* BPClass = Cast<UWidgetBlueprintGeneratedClass>(GetClass()))
1864   Вызывает BPClass->ForEachExtension([this, bIsDesignTime](UWidgetBlueprintGeneratedClassExtension* Extension) { Extension->PreConstruct(this, bIsDesignTime); })
1870 Записывает в bAreExtensionsPreConstructed значение true
1872 Объявляет — TArray<UUserWidgetExtension*, TInlineAllocator<32>> LocalExtensions;
1873 Вызывает LocalExtensions.Append(Extensions)
1874 Перебор — for (UUserWidgetExtension* Extension : LocalExtensions)
1876   Вызывает check(Extension)
1877   Вызывает Extension->PreConstruct(bIsDesignTime)
1880 Вызывает DesiredFocusWidget.Resolve(WidgetTree)
1882 Вызывает PreConstruct(bIsDesignTime)
```

<a id="sym-1586991"></a>

## UUserWidget::NativePreConstruct::__anonf14e6dce1702

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1865 · function

```
UUserWidget::NativePreConstruct::__anonf14e6dce1702(UWidgetBlueprintGeneratedClassExtension* Extension)
```

Лямбда AST · строки 1865–1867

```
1864 Захват лямбды — [this, bIsDesignTime]
1866 Вызывает Extension->PreConstruct(this, bIsDesignTime)
```

<a id="sym-1586992"></a>

## UUserWidget::NativeConstruct

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1885 · function

```
void UUserWidget::NativeConstruct()
```

AST · строки 1885–1917

```
1887 Вызывает LLM_SCOPE_BYTAG(UI_UMG)
1890 Вызывает StartProcessingInputScriptDelegates()
1891 Вызывает StartListeningForPlayerControllerChanges()
1893 Если (UWidgetBlueprintGeneratedClass* BPClass = Cast<UWidgetBlueprintGeneratedClass>(GetClass()))
1895   Вызывает BPClass->ForEachExtension([this](UWidgetBlueprintGeneratedClassExtension* Extension) { Extension->Construct(this); })
1903 Записывает в bAreExtensionsConstructed значение true
1904 Если (Extensions.Num() > 0)
1906   Объявляет — TArray<UUserWidgetExtension*, TInlineAllocator<32>> LocalExtensions;
1907   Вызывает LocalExtensions.Append(Extensions)
1908   Перебор — for (UUserWidgetExtension* Extension : LocalExtensions)
1910     Вызывает check(Extension)
1911     Вызывает Extension->Construct()
1915 Вызывает Construct()
1916 Вызывает UpdateCanTick()
```

<a id="sym-1586993"></a>

## UUserWidget::NativeConstruct::__anonf14e6dce1802

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1896 · function

```
UUserWidget::NativeConstruct::__anonf14e6dce1802(UWidgetBlueprintGeneratedClassExtension* Extension)
```

Лямбда AST · строки 1896–1898

```
1895 Захват лямбды — [this]
1897 Вызывает Extension->Construct(this)
```

<a id="sym-1586994"></a>

## UUserWidget::NativeDestruct

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1919 · function

```
void UUserWidget::NativeDestruct()
```

AST · строки 1919–1952

```
1924 Вызывает StopProcessingInputScriptDelegates()
1925 Вызывает StopListeningForPlayerControllerChanges()
1927 Вызывает OnNativeDestruct.Broadcast(this)
1929 Вызывает Destruct()
1932 Записывает в bAreExtensionsConstructed значение false
1933 Записывает в bAreExtensionsPreConstructed значение false
1934 Если (Extensions.Num() > 0)
1936   Объявляет — TArray<UUserWidgetExtension*, TInlineAllocator<32>> LocalExtensions;
1937   Вызывает LocalExtensions.Append(Extensions)
1938   Перебор — for (UUserWidgetExtension* Extension : LocalExtensions)
1940     Вызывает check(Extension)
1941     Вызывает Extension->Destruct()
1945 Если (UWidgetBlueprintGeneratedClass* BPClass = Cast<UWidgetBlueprintGeneratedClass>(GetClass()))
1947   Вызывает BPClass->ForEachExtension([this](UWidgetBlueprintGeneratedClassExtension* Extension) { Extension->Destruct(this); })
```

<a id="sym-1586995"></a>

## UUserWidget::NativeDestruct::__anonf14e6dce1902

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1948 · function

```
UUserWidget::NativeDestruct::__anonf14e6dce1902(UWidgetBlueprintGeneratedClassExtension* Extension)
```

Лямбда AST · строки 1948–1950

```
1947 Захват лямбды — [this]
1949 Вызывает Extension->Destruct(this)
```

<a id="sym-1586996"></a>

## UUserWidget::CreateInputComponent

Source/Runtime/UMG/Private/UserWidget.cpp, строка 1954 · function

```
void UUserWidget::CreateInputComponent()
```

AST с фрагментами · строки 1954–2004

```
1957 Если (IsDesignTime())
1959   Завершает вызов без значения
1966 Ветка препроцессора — #if WITH_EDITOR
1967   Если (!HasAnyFlags(RF_ClassDefaultObject))
1969     Объявляет — const UUserWidget* DefaultWidget = CastChecked<UUserWidget>(GetClass()->GetDefaultObject());
1970     Вызывает ensure(bAutomaticallyRegisterInputOnConstruction == DefaultWidget->bAutomaticallyRegisterInputOnConstruction)
1976 Если (!bAutomaticallyRegisterInputOnConstruction)
1978   Завершает вызов без значения
1981 Если (const APlayerController* Controller = GetOwningPlayer())
1986   Объявляет — const UClass* InputClass = Controller->InputComponent ? Controller->InputComponent->GetClass() : UInputSettings::GetDefaultInputComponentClass();
1987   Записывает в InputComponent значение NewObject<UInputComponent>( this, InputClass, NAME_None, RF_Transient )
1993   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InputComponent->bBlockInput = bStopAction;
1995   Записывает в InputComponent->Priority значение Priority
1996   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS UInputDelegateBinding::BindInputDelegates(GetClass(), InputComponent, this);
2000 Иначе
2002   Вызывает FMessageLog("PIE").Info(FText::Format(LOCTEXT("NoInputListeningWithoutPlayerController", "Unable to listen to input actions without a player controller in {0}."), FText::FromName(GetClass()->GetFName())))
```

<a id="sym-1586997"></a>

## UUserWidget::StartProcessingInputScriptDelegates

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2006 · function

```
void UUserWidget::StartProcessingInputScriptDelegates()
```

AST · строки 2006–2025

```
2010 Если (!InputComponent)
2012   Завершает вызов без значения
2016 Объявляет — APlayerController* Controller = GetOwningPlayer();
2017 Если (!ensure(Controller))
2019   Завершает вызов без значения
2024 Вызывает Controller->PushInputComponent(InputComponent)
```

<a id="sym-1586998"></a>

## UUserWidget::StopProcessingInputScriptDelegates

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2027 · function

```
void UUserWidget::StopProcessingInputScriptDelegates()
```

AST · строки 2027–2046

```
2031 Если (!InputComponent)
2033   Завершает вызов без значения
2037 Объявляет — APlayerController* Controller = GetOwningPlayer();
2038 Если (!Controller)
2040   Завершает вызов без значения
2045 Вызывает Controller->PopInputComponent(InputComponent)
```

<a id="sym-1586999"></a>

## UUserWidget::DestroyInputComponent

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2048 · function

```
void UUserWidget::DestroyInputComponent()
```

AST · строки 2048–2071

```
2050 Если (!InputComponent)
2052   Завершает вызов без значения
2056 Если (APlayerController* Controller = GetOwningPlayer())
2058   Вызывает Controller->PopInputComponent(InputComponent)
2062 Цикл — for (int32 ExistingIndex = InputComponent->GetNumActionBindings() - 1; ExistingIndex >= 0; --ExistingIndex)
2064   Вызывает InputComponent->RemoveActionBinding(ExistingIndex)
2066 Вызывает InputComponent->ClearActionBindings()
2069 Вызывает InputComponent->MarkAsGarbage()
2070 Записывает в InputComponent значение nullptr
```

<a id="sym-1587000"></a>

## UUserWidget::StartListeningForPlayerControllerChanges

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2073 · function

```
void UUserWidget::StartListeningForPlayerControllerChanges()
```

AST · строки 2073–2079

```
2075 Если (ULocalPlayer* LP = GetOwningLocalPlayer())
2077   Вызывает LP->OnPlayerControllerChanged().AddUObject(this, &UUserWidget::HandleOwningLocalPlayerControllerChanged)
```

