# Записи 1585001–1586000

[По модулям](README.md) · [Предыдущий том](symbols-1585.md) · [Следующий том](symbols-1587.md)

<a id="sym-1585001"></a>

## UEditableText::SetIsPassword

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 174 · function

```
void UEditableText::SetIsPassword(bool InbIsPassword)
```

AST · строки 174–181

```
176 Записывает в IsPassword значение InbIsPassword
177 Если ( MyEditableText.IsValid() )
179   Вызывает MyEditableText->SetIsPassword(IsPassword)
```

<a id="sym-1585002"></a>

## UEditableText::GetHintText

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 183 · function

```
FText UEditableText::GetHintText() const
```

AST · строки 183–191

```
185 Если (MyEditableText.IsValid())
187   Возвращает MyEditableText->GetHintText()
190 Возвращает HintText
```

<a id="sym-1585003"></a>

## UEditableText::SetHintText

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 193 · function

```
void UEditableText::SetHintText(FText InHintText)
```

AST · строки 193–200

```
195 Записывает в HintText значение InHintText
196 Если ( MyEditableText.IsValid() )
198   Вызывает MyEditableText->SetHintText(HintText)
```

<a id="sym-1585004"></a>

## UEditableText::GetMinimumDesiredWidth

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 202 · function

```
float UEditableText::GetMinimumDesiredWidth() const
```

AST · строки 202–205

```
204 Возвращает MinimumDesiredWidth
```

<a id="sym-1585005"></a>

## UEditableText::SetMinimumDesiredWidth

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 207 · function

```
void UEditableText::SetMinimumDesiredWidth(float InMinDesiredWidth)
```

AST · строки 207–214

```
209 Записывает в MinimumDesiredWidth значение InMinDesiredWidth
210 Если (MyEditableText.IsValid())
212   Вызывает MyEditableText->SetMinDesiredWidth(MinimumDesiredWidth)
```

<a id="sym-1585006"></a>

## UEditableText::SetIsCaretMovedWhenGainFocus

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 216 · function

```
void UEditableText::SetIsCaretMovedWhenGainFocus(bool bIsCaretMovedWhenGainFocus)
```

AST · строки 216–223

```
218 Записывает в IsCaretMovedWhenGainFocus значение bIsCaretMovedWhenGainFocus
219 Если (MyEditableText.IsValid())
221   Вызывает MyEditableText->SetIsCaretMovedWhenGainFocus(bIsCaretMovedWhenGainFocus)
```

<a id="sym-1585007"></a>

## UEditableText::GetIsCaretMovedWhenGainFocus

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 225 · function

```
bool UEditableText::GetIsCaretMovedWhenGainFocus() const
```

AST · строки 225–228

```
227 Возвращает IsCaretMovedWhenGainFocus
```

<a id="sym-1585008"></a>

## UEditableText::SetSelectAllTextWhenFocused

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 230 · function

```
void UEditableText::SetSelectAllTextWhenFocused(bool bSelectAllTextWhenFocused)
```

AST · строки 230–237

```
232 Записывает в SelectAllTextWhenFocused значение bSelectAllTextWhenFocused
233 Если (MyEditableText.IsValid())
235   Вызывает MyEditableText->SetSelectAllTextWhenFocused(bSelectAllTextWhenFocused)
```

<a id="sym-1585009"></a>

## UEditableText::GetSelectAllTextWhenFocused

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 239 · function

```
bool UEditableText::GetSelectAllTextWhenFocused() const
```

AST · строки 239–242

```
241 Возвращает SelectAllTextWhenFocused
```

<a id="sym-1585010"></a>

## UEditableText::SetRevertTextOnEscape

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 244 · function

```
void UEditableText::SetRevertTextOnEscape(bool bRevertTextOnEscape)
```

AST · строки 244–251

```
246 Записывает в RevertTextOnEscape значение bRevertTextOnEscape
247 Если (MyEditableText.IsValid())
249   Вызывает MyEditableText->SetRevertTextOnEscape(bRevertTextOnEscape)
```

<a id="sym-1585011"></a>

## UEditableText::GetRevertTextOnEscape

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 253 · function

```
bool UEditableText::GetRevertTextOnEscape() const
```

AST · строки 253–256

```
255 Возвращает RevertTextOnEscape
```

<a id="sym-1585012"></a>

## UEditableText::GetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 258 · function

```
bool UEditableText::GetClearKeyboardFocusOnCommit() const
```

AST · строки 258–261

```
260 Возвращает ClearKeyboardFocusOnCommit
```

<a id="sym-1585013"></a>

## UEditableText::SetSelectAllTextOnCommit

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 263 · function

```
void UEditableText::SetSelectAllTextOnCommit(bool bSelectAllTextOnCommit)
```

AST · строки 263–270

```
265 Записывает в SelectAllTextOnCommit значение bSelectAllTextOnCommit
266 Если (MyEditableText.IsValid())
268   Вызывает MyEditableText->SetSelectAllTextOnCommit(bSelectAllTextOnCommit)
```

<a id="sym-1585014"></a>

## UEditableText::GetSelectAllTextOnCommit

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 272 · function

```
bool UEditableText::GetSelectAllTextOnCommit() const
```

AST · строки 272–275

```
274 Возвращает SelectAllTextOnCommit
```

<a id="sym-1585015"></a>

## UEditableText::SetWidgetStyle

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 277 · function

```
void UEditableText::SetWidgetStyle(const FEditableTextStyle & InEditableTextStyle)
```

AST · строки 277–284

```
279 Записывает в WidgetStyle значение InEditableTextStyle
280 Если (MyEditableText.IsValid())
282   Вызывает MyEditableText->SetTextStyle(WidgetStyle)
```

<a id="sym-1585016"></a>

## UEditableText::GetIsReadOnly

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 286 · function

```
bool UEditableText::GetIsReadOnly() const
```

AST · строки 286–289

```
288 Возвращает IsReadOnly
```

<a id="sym-1585017"></a>

## UEditableText::SetIsReadOnly

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 291 · function

```
void UEditableText::SetIsReadOnly(bool InbIsReadyOnly)
```

AST · строки 291–298

```
293 Записывает в IsReadOnly значение InbIsReadyOnly
294 Если ( MyEditableText.IsValid() )
296   Вызывает MyEditableText->SetIsReadOnly(IsReadOnly)
```

<a id="sym-1585018"></a>

## UEditableText::GetIsPassword

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 301 · function

```
bool UEditableText::GetIsPassword() const
```

AST · строки 301–304

```
303 Возвращает IsPassword
```

<a id="sym-1585019"></a>

## UEditableText::GetJustification

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 307 · function

```
ETextJustify::Type UEditableText::GetJustification() const
```

AST · строки 307–310

```
309 Возвращает Justification
```

<a id="sym-1585020"></a>

## UEditableText::SetJustification

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 312 · function

```
void UEditableText::SetJustification(ETextJustify::Type InJustification)
```

AST · строки 312–319

```
314 Записывает в Justification значение InJustification
315 Если (MyEditableText.IsValid())
317   Вызывает MyEditableText->SetJustification(InJustification)
```

<a id="sym-1585021"></a>

## UEditableText::GetTextOverflowPolicy

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 321 · function

```
ETextOverflowPolicy UEditableText::GetTextOverflowPolicy() const
```

AST · строки 321–324

```
323 Возвращает OverflowPolicy
```

<a id="sym-1585022"></a>

## UEditableText::SetTextOverflowPolicy

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 326 · function

```
void UEditableText::SetTextOverflowPolicy(ETextOverflowPolicy InOverflowPolicy)
```

AST · строки 326–333

```
328 Записывает в OverflowPolicy значение InOverflowPolicy
329 Если (MyEditableText.IsValid())
331   Вызывает MyEditableText->SetOverflowPolicy(InOverflowPolicy)
```

<a id="sym-1585023"></a>

## UEditableText::SetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 335 · function

```
void UEditableText::SetClearKeyboardFocusOnCommit(bool bClearKeyboardFocusOnCommit)
```

AST · строки 335–342

```
337 Записывает в ClearKeyboardFocusOnCommit значение bClearKeyboardFocusOnCommit
338 Если (MyEditableText.IsValid())
340   Вызывает MyEditableText->SetClearKeyboardFocusOnCommit(ClearKeyboardFocusOnCommit)
```

<a id="sym-1585024"></a>

## UEditableText::SetKeyboardType

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 345 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UEditableText::SetKeyboardType(EVirtualKeyboardType::Type Type)
```

Выполняет присваивание KeyboardType из Type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 345–348

```
347 Записывает в KeyboardType значение Type
```

<a id="sym-1585025"></a>

## UEditableText::GetFont

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 350 · function

```
const FSlateFontInfo & UEditableText::GetFont() const
```

Границы Ctags · строки 350–353

```
352 Возвращает WidgetStyle.Font
```

<a id="sym-1585026"></a>

## UEditableText::SetFont

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 355 · function

```
void UEditableText::SetFont(FSlateFontInfo InFontInfo)
```

AST · строки 355–363

```
357 Вызывает WidgetStyle.SetFont(InFontInfo)
359 Если (MyEditableText.IsValid())
361   Вызывает MyEditableText->SetTextStyle(WidgetStyle)
```

<a id="sym-1585027"></a>

## UEditableText::SetFontMaterial

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 365 · function

```
void UEditableText::SetFontMaterial(UMaterialInterface * InMaterial)
```

AST · строки 365–373

```
367 Вызывает WidgetStyle.SetFontMaterial(InMaterial)
369 Если (MyEditableText.IsValid())
371   Вызывает MyEditableText->SetTextStyle(WidgetStyle)
```

<a id="sym-1585028"></a>

## UEditableText::SetFontOutlineMaterial

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 375 · function

```
void UEditableText::SetFontOutlineMaterial(UMaterialInterface * InMaterial)
```

AST · строки 375–383

```
377 Вызывает WidgetStyle.SetFontOutlineMaterial(InMaterial)
379 Если (MyEditableText.IsValid())
381   Вызывает MyEditableText->SetTextStyle(WidgetStyle)
```

<a id="sym-1585029"></a>

## UEditableText::GetEnableIntegratedKeyboard

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 385 · function

```
bool UEditableText::GetEnableIntegratedKeyboard() const
```

AST · строки 385–388

```
387 Возвращает EnableIntegratedKeyboard
```

<a id="sym-1585030"></a>

## UEditableText::SetEnableIntegratedKeyboard

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 390 · function

```
void UEditableText::SetEnableIntegratedKeyboard(bool InEnableIntegratedKeyboard)
```

AST · строки 390–398

```
392 Записывает в EnableIntegratedKeyboard значение InEnableIntegratedKeyboard
394 Если (MyEditableText.IsValid())
396   Вызывает MyEditableText->SetEnableIntegratedKeyboard(EnableIntegratedKeyboard)
```

<a id="sym-1585031"></a>

## UEditableText::HandleOnTextChanged

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 400 · function

```
void UEditableText::HandleOnTextChanged(const FText & InText)
```

AST · строки 400–407

```
402 Если (SetTextInternal(InText))
404   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Text)
405   Вызывает OnTextChanged.Broadcast(InText)
```

<a id="sym-1585032"></a>

## UEditableText::HandleOnTextCommitted

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 409 · function

```
void UEditableText::HandleOnTextCommitted(const FText & InText,ETextCommit::Type CommitMethod)
```

AST · строки 409–416

```
411 Если (SetTextInternal(InText))
413   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Text)
415 Вызывает OnTextCommitted.Broadcast(InText, CommitMethod)
```

<a id="sym-1585033"></a>

## UEditableText::GetAccessibleWidget

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 419 · function

```
TSharedPtr<SWidget> UEditableText::GetAccessibleWidget() const
```

AST · строки 419–422

```
421 Возвращает MyEditableText
```

<a id="sym-1585034"></a>

## UEditableText::GetPaletteCategory

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 427 · function

```
const FText UEditableText::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Input", "Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает LOCTEXT("Input", "Input")
```

<a id="sym-1585035"></a>

## UEditableText::ToggleVirtualKeyboard

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 434 · function

```
void UEditableText::ToggleVirtualKeyboard(bool bShow)
```

AST · строки 434–444

```
436 Если (MyEditableText.IsValid())
438   Если (ULocalPlayer* LocalPlayer = GetOwningLocalPlayer())
440     Объявляет — const int32 UserIndex = FSlateApplication::Get().GetUserIndexForController(LocalPlayer->GetControllerId());
441     Вызывает MyEditableText->ToggleVirtualKeyboard(bShow, UserIndex)
```

<a id="sym-1585036"></a>

## UEditableText::SetFontFacesLoadingPaintPolicy

Source/Runtime/UMG/Private/Components/EditableText.cpp, строка 446 · function

```
void UEditableText::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

AST · строки 446–454

```
448 Записывает в FontFacesLoadingPaintPolicy значение InFontFacesLoadingPaintPolicy
450 Если (MyEditableText)
452   Вызывает MyEditableText->SetFontFacesLoadingPaintPolicy(InFontFacesLoadingPaintPolicy)
```

<a id="sym-1585037"></a>

## UEditableTextBox::UEditableTextBox

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 21 · function

```
UEditableTextBox::UEditableTextBox(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 21–66

```
22 Инициализирует — : Super(ObjectInitializer)
24 Ветка препроцессора — #if WITH_EDITOR
25   Записывает в bIsFontDeprecationDone значение false
27 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS IsReadOnly = false;
29 Записывает в IsPassword значение false
30 Записывает в MinimumDesiredWidth значение 0.0f
31 Записывает в IsCaretMovedWhenGainFocus значение true
32 Записывает в SelectAllTextWhenFocused значение false
33 Записывает в RevertTextOnEscape значение false
34 Записывает в ClearKeyboardFocusOnCommit значение true
35 Записывает в SelectAllTextOnCommit значение false
36 Записывает в AllowContextMenu значение true
37 Записывает в VirtualKeyboardDismissAction значение EVirtualKeyboardDismissAction::TextChangeOnDismiss
38 Записывает в OverflowPolicy значение ETextOverflowPolicy::Clip
39 Записывает в FontFacesLoadingPaintPolicy значение EFontFacesLoadingPaintPolicy::DoNotPaint
41 Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetEditableTextBoxStyle()
43 Если (!IsRunningDedicatedServer())
45   Объявляет — static ConstructorHelpers::FObjectFinder<UFont> DefaultFontObj(*UWidget::GetDefaultFontName());
46   Объявляет — FSlateFontInfo Font(DefaultFontObj.Object, 24, FName("Regular"));
49   Записывает в Font.CompositeFont значение WidgetStyle.TextStyle.Font.CompositeFont
51   Вызывает WidgetStyle.SetFont(Font)
54 Ветка препроцессора — #if WITH_EDITOR
55   Если (IsEditorWidget())
57     Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetEditableTextBoxStyle()
60 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
62 Ветка препроцессора — #if WITH_EDITORONLY_DATA
63   Записывает в AccessibleBehavior значение ESlateAccessibleBehavior::Auto
64   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-1585038"></a>

## UEditableTextBox::Serialize

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 68 · function

```
void UEditableTextBox::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 68–84

```
70 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
72 Вызывает Super::Serialize(Ar)
74 Ветка препроцессора — #if WITH_EDITOR
75   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Ar.IsLoading() && !bIsFontDeprecationDone && GetLinkerCustomVersion(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::RemoveDuplicatedStyleInfo)
78   Объявляет — FTextBlockStyle& TextStyle = WidgetStyle.TextStyle;
79   Вызывает TextStyle.SetFont(WidgetStyle.Font_DEPRECATED)
80   Записывает в bIsFontDeprecationDone значение true
82   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585039"></a>

## UEditableTextBox::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 86 · function

```
void UEditableTextBox::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 86–91

```
88 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
90 Вызывает MyEditableTextBlock.Reset()
```

<a id="sym-1585040"></a>

## UEditableTextBox::RebuildWidget

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 94 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedRef<SWidget> UEditableTextBox::RebuildWidget()
```

AST · строки 94–119

```
96 Записывает в MyEditableTextBlock значение SNew(SEditableTextBox) .Style(&WidgetStyle) .IsReadOnly(IsReadOnly) .IsPassword(IsPassword) .MinDesiredWidth(MinimumDesiredWidth) .IsCaretMovedWhenGainFocus(IsCaretMovedWhenGainFocus) .SelectAllTextWhenFocused(SelectAllTextWhenFocused) .RevertTextOnEscape(RevertTextOnEscape) .ClearKeyboardFocusOnCommit(ClearKeyboardFocusOnCommit) .SelectAllTextOnCommit(SelectAllTextOnCommit) .AllowContextMenu(AllowContextMenu) .OnTextChanged(BIND_UOBJECT_DELEGATE(FOnTextChanged, HandleOnTextChanged)) .OnTextCommitted(BIND_UOBJECT_DELEGATE(FOnTextCommitted, HandleOnTextCommitted)) .OnCursorMovedWithSelection(BIND_UOBJECT_DELEGATE(FOnCursorMovedWithSelection, HandleOnCursorMovedWithSelection)) .VirtualKeyboardType(EVirtualKeyboardType::AsKeyboardType(KeyboardType.GetValue())) .VirtualKeyboardOptions(VirtualKeyboardOptions) .VirtualKeyboardTrigger(VirtualKeyboardTrigger) .VirtualKeyboardDismissAction(VirtualKeyboardDismissAction) .Justification(Justification) .OverflowPolicy(OverflowPolicy) .OnAllFontFacesFinishLoading(OnAllFontFacesFinishLoading.IsBound() ? BIND_UOBJECT_DELEGATE(FSimpleDelegate, SlateHandleAllFontFacesFinishLoading) : FSimpleDelegate())
118 Возвращает MyEditableTextBlock.ToSharedRef()
```

<a id="sym-1585041"></a>

## UEditableTextBox::SynchronizeProperties

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 121 · function

```
void UEditableTextBox::SynchronizeProperties()
```

AST · строки 121–151

```
123 Вызывает Super::SynchronizeProperties()
125 Если (!MyEditableTextBlock.IsValid())
127   Завершает вызов без значения
130 Объявляет — TAttribute<FText> TextBinding = PROPERTY_BINDING(FText, Text);
131 Объявляет — TAttribute<FText> HintTextBinding = PROPERTY_BINDING(FText, HintText);
133 Вызывает MyEditableTextBlock->SetStyle(&WidgetStyle)
134 Вызывает MyEditableTextBlock->SetText(TextBinding)
135 Вызывает MyEditableTextBlock->SetHintText(HintTextBinding)
136 Вызывает MyEditableTextBlock->SetIsReadOnly(IsReadOnly)
137 Вызывает MyEditableTextBlock->SetIsPassword(IsPassword)
138 Вызывает MyEditableTextBlock->SetMinimumDesiredWidth(MinimumDesiredWidth)
139 Вызывает MyEditableTextBlock->SetIsCaretMovedWhenGainFocus(IsCaretMovedWhenGainFocus)
140 Вызывает MyEditableTextBlock->SetSelectAllTextWhenFocused(SelectAllTextWhenFocused)
141 Вызывает MyEditableTextBlock->SetRevertTextOnEscape(RevertTextOnEscape)
142 Вызывает MyEditableTextBlock->SetClearKeyboardFocusOnCommit(ClearKeyboardFocusOnCommit)
143 Вызывает MyEditableTextBlock->SetSelectAllTextOnCommit(SelectAllTextOnCommit)
144 Вызывает MyEditableTextBlock->SetAllowContextMenu(AllowContextMenu)
145 Вызывает MyEditableTextBlock->SetVirtualKeyboardDismissAction(VirtualKeyboardDismissAction)
146 Вызывает MyEditableTextBlock->SetJustification(Justification)
147 Вызывает MyEditableTextBlock->SetOverflowPolicy(OverflowPolicy)
148 Вызывает MyEditableTextBlock->SetFontFacesLoadingPaintPolicy(FontFacesLoadingPaintPolicy)
150 Вызывает ShapedTextOptions.SynchronizeShapedTextProperties(*MyEditableTextBlock)
```

<a id="sym-1585042"></a>

## UEditableTextBox::GetText

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 153 · function

```
FText UEditableTextBox::GetText() const
```

AST · строки 153–161

```
155 Если ( MyEditableTextBlock.IsValid() )
157   Возвращает MyEditableTextBlock->GetText()
160 Возвращает Text
```

<a id="sym-1585043"></a>

## UEditableTextBox::SetText

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 163 · function

```
void UEditableTextBox::SetText(FText InText)
```

AST · строки 163–173

```
165 Если (SetTextInternal(InText))
167   Если (MyEditableTextBlock.IsValid())
169     Вызывает MyEditableTextBlock->SetText(Text)
171   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Text)
```

<a id="sym-1585044"></a>

## UEditableTextBox::SetTextInternal

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 175 · function

```
bool UEditableTextBox::SetTextInternal(const FText & InText)
```

AST · строки 175–184

```
177 Если (!Text.IdenticalTo(InText, ETextIdenticalModeFlags::DeepCompare | ETextIdenticalModeFlags::LexicalCompareInvariants))
179   Записывает в Text значение InText
180   Возвращает true
183 Возвращает false
```

<a id="sym-1585045"></a>

## UEditableTextBox::GetHintText

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 186 · function

```
FText UEditableTextBox::GetHintText() const
```

AST · строки 186–194

```
188 Если (MyEditableTextBlock.IsValid())
190   Возвращает MyEditableTextBlock->GetHintText()
193 Возвращает HintText
```

<a id="sym-1585046"></a>

## UEditableTextBox::SetHintText

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 196 · function

```
void UEditableTextBox::SetHintText(FText InText)
```

AST · строки 196–203

```
198 Записывает в HintText значение InText
199 Если (MyEditableTextBlock.IsValid())
201   Вызывает MyEditableTextBlock->SetHintText(HintText)
```

<a id="sym-1585047"></a>

## UEditableTextBox::GetMinimumDesiredWidth

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 205 · function

```
float UEditableTextBox::GetMinimumDesiredWidth() const
```

AST · строки 205–208

```
207 Возвращает MinimumDesiredWidth
```

<a id="sym-1585048"></a>

## UEditableTextBox::SetMinDesiredWidth

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 210 · function

```
void UEditableTextBox::SetMinDesiredWidth(float InMinDesiredWidth)
```

AST · строки 210–217

```
212 Записывает в MinimumDesiredWidth значение InMinDesiredWidth
213 Если (MyEditableTextBlock.IsValid())
215   Вызывает MyEditableTextBlock->SetMinimumDesiredWidth(MinimumDesiredWidth)
```

<a id="sym-1585049"></a>

## UEditableTextBox::SetIsCaretMovedWhenGainFocus

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 219 · function

```
void UEditableTextBox::SetIsCaretMovedWhenGainFocus(bool bIsCaretMovedWhenGainFocus)
```

AST · строки 219–226

```
221 Записывает в IsCaretMovedWhenGainFocus значение bIsCaretMovedWhenGainFocus
222 Если (MyEditableTextBlock.IsValid())
224   Вызывает MyEditableTextBlock->SetIsCaretMovedWhenGainFocus(bIsCaretMovedWhenGainFocus)
```

<a id="sym-1585050"></a>

## UEditableTextBox::GetIsCaretMovedWhenGainFocus

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 228 · function

```
bool UEditableTextBox::GetIsCaretMovedWhenGainFocus() const
```

AST · строки 228–231

```
230 Возвращает IsCaretMovedWhenGainFocus
```

<a id="sym-1585051"></a>

## UEditableTextBox::SetSelectAllTextWhenFocused

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 233 · function

```
void UEditableTextBox::SetSelectAllTextWhenFocused(bool bSelectAllTextWhenFocused)
```

AST · строки 233–240

```
235 Записывает в SelectAllTextWhenFocused значение bSelectAllTextWhenFocused
236 Если (MyEditableTextBlock.IsValid())
238   Вызывает MyEditableTextBlock->SetSelectAllTextWhenFocused(bSelectAllTextWhenFocused)
```

<a id="sym-1585052"></a>

## UEditableTextBox::GetSelectAllTextWhenFocused

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 242 · function

```
bool UEditableTextBox::GetSelectAllTextWhenFocused() const
```

AST · строки 242–245

```
244 Возвращает SelectAllTextWhenFocused
```

<a id="sym-1585053"></a>

## UEditableTextBox::SetRevertTextOnEscape

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 247 · function

```
void UEditableTextBox::SetRevertTextOnEscape(bool bRevertTextOnEscape)
```

AST · строки 247–254

```
249 Записывает в RevertTextOnEscape значение bRevertTextOnEscape
250 Если (MyEditableTextBlock.IsValid())
252   Вызывает MyEditableTextBlock->SetRevertTextOnEscape(bRevertTextOnEscape)
```

<a id="sym-1585054"></a>

## UEditableTextBox::GetRevertTextOnEscape

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 256 · function

```
bool UEditableTextBox::GetRevertTextOnEscape() const
```

AST · строки 256–259

```
258 Возвращает RevertTextOnEscape
```

<a id="sym-1585055"></a>

## UEditableTextBox::SetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 261 · function

```
void UEditableTextBox::SetClearKeyboardFocusOnCommit(bool bClearKeyboardFocusOnCommit)
```

AST · строки 261–268

```
263 Записывает в ClearKeyboardFocusOnCommit значение bClearKeyboardFocusOnCommit
264 Если (MyEditableTextBlock.IsValid())
266   Вызывает MyEditableTextBlock->SetClearKeyboardFocusOnCommit(bClearKeyboardFocusOnCommit)
```

<a id="sym-1585056"></a>

## UEditableTextBox::GetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 270 · function

```
bool UEditableTextBox::GetClearKeyboardFocusOnCommit() const
```

AST · строки 270–273

```
272 Возвращает ClearKeyboardFocusOnCommit
```

<a id="sym-1585057"></a>

## UEditableTextBox::SetSelectAllTextOnCommit

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 275 · function

```
void UEditableTextBox::SetSelectAllTextOnCommit(bool bSelectAllTextOnCommit)
```

AST · строки 275–283

```
277 Записывает в SelectAllTextOnCommit значение bSelectAllTextOnCommit
278 Если (MyEditableTextBlock.IsValid())
280   Вызывает MyEditableTextBlock->SetSelectAllTextOnCommit(bSelectAllTextOnCommit)
```

<a id="sym-1585058"></a>

## UEditableTextBox::GetSelectAllTextOnCommit

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 285 · function

```
bool UEditableTextBox::GetSelectAllTextOnCommit() const
```

AST · строки 285–288

```
287 Возвращает SelectAllTextOnCommit
```

<a id="sym-1585059"></a>

## UEditableTextBox::IsAnyTextSelected

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 290 · function

```
bool UEditableTextBox::IsAnyTextSelected() const
```

AST · строки 290–298

```
292 Если ( MyEditableTextBlock.IsValid() )
294   Возвращает MyEditableTextBlock->AnyTextSelected()
297 Возвращает false
```

<a id="sym-1585060"></a>

## UEditableTextBox::SetForegroundColor

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 300 · function

```
void UEditableTextBox::SetForegroundColor(FLinearColor color)
```

AST · строки 300–307

```
302 Записывает в WidgetStyle.ForegroundColor значение color
303 Если ( MyEditableTextBlock.IsValid() )
305   Вызывает MyEditableTextBlock->SetForegroundColor(color)
```

<a id="sym-1585061"></a>

## UEditableTextBox::SetError

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 309 · function

```
void UEditableTextBox::SetError(FText InError)
```

AST · строки 309–315

```
311 Если ( MyEditableTextBlock.IsValid() )
313   Вызывает MyEditableTextBlock->SetError(InError)
```

<a id="sym-1585062"></a>

## UEditableTextBox::GetIsReadOnly

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 317 · function

```
bool UEditableTextBox::GetIsReadOnly() const
```

AST · строки 317–320

```
319 Возвращает IsReadOnly
```

<a id="sym-1585063"></a>

## UEditableTextBox::SetIsReadOnly

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 322 · function

```
void UEditableTextBox::SetIsReadOnly(bool bIsReadOnly)
```

AST · строки 322–329

```
324 Записывает в IsReadOnly значение bIsReadOnly
325 Если ( MyEditableTextBlock.IsValid() )
327   Вызывает MyEditableTextBlock->SetIsReadOnly(IsReadOnly)
```

<a id="sym-1585064"></a>

## UEditableTextBox::GetIsPassword

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 331 · function

```
bool UEditableTextBox::GetIsPassword() const
```

AST · строки 331–334

```
333 Возвращает IsPassword
```

<a id="sym-1585065"></a>

## UEditableTextBox::SetIsPassword

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 336 · function

```
void UEditableTextBox::SetIsPassword(bool bIsPassword)
```

AST · строки 336–343

```
338 Записывает в IsPassword значение bIsPassword
339 Если (MyEditableTextBlock.IsValid())
341   Вызывает MyEditableTextBlock->SetIsPassword(IsPassword)
```

<a id="sym-1585066"></a>

## UEditableTextBox::ClearError

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 345 · function

```
void UEditableTextBox::ClearError()
```

AST · строки 345–351

```
347 Если ( MyEditableTextBlock.IsValid() )
349   Вызывает MyEditableTextBlock->SetError(FText::GetEmpty())
```

<a id="sym-1585067"></a>

## UEditableTextBox::HasError

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 353 · function

```
bool UEditableTextBox::HasError() const
```

AST · строки 353–361

```
355 Если ( MyEditableTextBlock.IsValid() )
357   Возвращает MyEditableTextBlock->HasError()
360 Возвращает false
```

<a id="sym-1585068"></a>

## UEditableTextBox::GetJustification

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 364 · function

```
ETextJustify::Type UEditableTextBox::GetJustification() const
```

AST · строки 364–367

```
366 Возвращает Justification
```

<a id="sym-1585069"></a>

## UEditableTextBox::SetJustification

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 369 · function

```
void UEditableTextBox::SetJustification(ETextJustify::Type InJustification)
```

AST · строки 369–376

```
371 Записывает в Justification значение InJustification
372 Если (MyEditableTextBlock.IsValid())
374   Вызывает MyEditableTextBlock->SetJustification(InJustification)
```

<a id="sym-1585070"></a>

## UEditableTextBox::GetTextOverflowPolicy

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 378 · function

```
ETextOverflowPolicy UEditableTextBox::GetTextOverflowPolicy() const
```

AST · строки 378–381

```
380 Возвращает OverflowPolicy
```

<a id="sym-1585071"></a>

## UEditableTextBox::SetTextOverflowPolicy

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 383 · function

```
void UEditableTextBox::SetTextOverflowPolicy(ETextOverflowPolicy InOverflowPolicy)
```

AST · строки 383–390

```
385 Записывает в OverflowPolicy значение InOverflowPolicy
386 Если (MyEditableTextBlock.IsValid())
388   Вызывает MyEditableTextBlock->SetOverflowPolicy(InOverflowPolicy)
```

<a id="sym-1585072"></a>

## UEditableTextBox::SetWidgetStyle

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 392 · function

```
void UEditableTextBox::SetWidgetStyle(const FEditableTextBoxStyle & InStyle)
```

AST · строки 392–399

```
394 Записывает в WidgetStyle значение InStyle
395 Если (MyEditableTextBlock.IsValid())
397   Вызывает MyEditableTextBlock->SetStyle(&InStyle)
```

<a id="sym-1585073"></a>

## UEditableTextBox::GetWidgetStyle

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 401 · function

```
const FEditableTextBoxStyle & UEditableTextBox::GetWidgetStyle() const
```

Границы Ctags · строки 401–404

```
403 Возвращает WidgetStyle
```

<a id="sym-1585074"></a>

## UEditableTextBox::HandleOnTextChanged

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 406 · function

```
void UEditableTextBox::HandleOnTextChanged(const FText & InText)
```

AST · строки 406–413

```
408 Если (SetTextInternal(InText))
410   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Text)
411   Вызывает OnTextChanged.Broadcast(InText)
```

<a id="sym-1585075"></a>

## UEditableTextBox::HandleOnCursorMovedWithSelection

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 415 · function

```
void UEditableTextBox::HandleOnCursorMovedWithSelection(const FTextLocation & InLocation,const FTextSelection & Selection)
```

Передаёт управление OnCursorMovedWithSelectionEvent.Broadcast с аргументами InLocation, Selection. Сам вызов записан как отдельная инструкция.

AST · строки 415–418

```
417 Вызывает OnCursorMovedWithSelectionEvent.Broadcast(InLocation, Selection)
```

<a id="sym-1585076"></a>

## UEditableTextBox::HandleOnTextCommitted

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 420 · function

```
void UEditableTextBox::HandleOnTextCommitted(const FText & InText,ETextCommit::Type CommitMethod)
```

AST · строки 420–427

```
422 Если (SetTextInternal(InText))
424   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Text)
426 Вызывает OnTextCommitted.Broadcast(InText, CommitMethod)
```

<a id="sym-1585077"></a>

## UEditableTextBox::GetAccessibleWidget

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 431 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedPtr<SWidget> UEditableTextBox::GetAccessibleWidget() const
```

AST · строки 431–434

```
433 Возвращает MyEditableTextBlock
```

<a id="sym-1585078"></a>

## UEditableTextBox::GetPaletteCategory

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 439 · function

```
const FText UEditableTextBox::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Input", "Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–442

```
441 Возвращает LOCTEXT("Input", "Input")
```

<a id="sym-1585079"></a>

## UEditableTextBox::SetFontFacesLoadingPaintPolicy

Source/Runtime/UMG/Private/Components/EditableTextBox.cpp, строка 445 · function

```
void UEditableTextBox::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

AST · строки 445–453

```
447 Записывает в FontFacesLoadingPaintPolicy значение InFontFacesLoadingPaintPolicy
449 Если (MyEditableTextBlock)
451   Вызывает MyEditableTextBlock->SetFontFacesLoadingPaintPolicy(InFontFacesLoadingPaintPolicy)
```

<a id="sym-1585080"></a>

## UExpandableArea::UExpandableArea

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 21 · function

```
UExpandableArea::UExpandableArea(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 21–43

```
22 Инициализирует — : Super(ObjectInitializer) , bIsExpanded(false)
25 Записывает в bIsVariable значение true
27 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Style = UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetExpandableAreaStyle();
29 Записывает в BorderBrush значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetExpandableAreaBorderBrush()
31 Ветка препроцессора — #if WITH_EDITOR
32   Если (IsEditorWidget())
34     Записывает в Style значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetExpandableAreaStyle()
35     Записывает в BorderBrush значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetExpandableAreaBorderBrush()
39 Записывает в BorderColor значение FLinearColor::White
40 Записывает в AreaPadding значение FMargin(1)
41 Записывает в HeaderPadding значение FMargin(4.0f, 2.0f)
42 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585081"></a>

## UExpandableArea::GetIsExpanded

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 46 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UExpandableArea::GetIsExpanded() const
```

AST · строки 46–49

```
48 Возвращает bIsExpanded
```

<a id="sym-1585082"></a>

## UExpandableArea::SetIsExpanded

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 51 · function

```
void UExpandableArea::SetIsExpanded(bool IsExpanded)
```

AST · строки 51–62

```
53 Если (bIsExpanded != IsExpanded)
55   Записывает в bIsExpanded значение IsExpanded
56   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::bIsExpanded)
58 Если ( MyExpandableArea.IsValid() )
60   Вызывает MyExpandableArea->SetExpanded(IsExpanded)
```

<a id="sym-1585083"></a>

## UExpandableArea::SetIsExpanded_Animated

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 64 · function

```
void UExpandableArea::SetIsExpanded_Animated(bool IsExpanded)
```

AST · строки 64–75

```
66 Если (bIsExpanded != IsExpanded)
68   Записывает в bIsExpanded значение IsExpanded
69   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::bIsExpanded)
71 Если (MyExpandableArea.IsValid())
73   Вызывает MyExpandableArea->SetExpanded_Animated(IsExpanded)
```

<a id="sym-1585084"></a>

## UExpandableArea::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 77 · function

```
void UExpandableArea::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 77–83

```
79 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
80 Вызывает ReleaseNamedSlotSlateResources(bReleaseChildren)
82 Вызывает MyExpandableArea.Reset()
```

<a id="sym-1585085"></a>

## UExpandableArea::GetSlotNames

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 85 · function

```
void UExpandableArea::GetSlotNames(TArray<FName> & SlotNames) const
```

AST · строки 85–89

```
87 Вызывает SlotNames.Add(HeaderName)
88 Вызывает SlotNames.Add(BodyName)
```

<a id="sym-1585086"></a>

## UExpandableArea::GetContentForSlot

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 91 · function

```
UWidget * UExpandableArea::GetContentForSlot(FName SlotName) const
```

AST · строки 91–103

```
93 Если ( SlotName == HeaderName )
95   Возвращает HeaderContent
97 Иначе
97   Если ( SlotName == BodyName )
99     Возвращает BodyContent
102 Возвращает nullptr
```

<a id="sym-1585087"></a>

## UExpandableArea::SetContentForSlot

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 105 · function

```
void UExpandableArea::SetContentForSlot(FName SlotName,UWidget * Content)
```

AST · строки 105–127

```
107 Если ( SlotName == HeaderName )
109   Если ( HeaderContent )
111     Объявляет — const bool bReleaseChildren = true;
112     Вызывает HeaderContent->ReleaseSlateResources(bReleaseChildren)
115   Записывает в HeaderContent значение Content
117 Иначе
117   Если ( SlotName == BodyName )
119     Если ( BodyContent )
121       Объявляет — const bool bReleaseChildren = true;
122       Вызывает BodyContent->ReleaseSlateResources(bReleaseChildren)
125     Записывает в BodyContent значение Content
```

<a id="sym-1585088"></a>

## UExpandableArea::GetStyle

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 129 · function

```
const FExpandableAreaStyle & UExpandableArea::GetStyle() const
```

Границы Ctags · строки 129–132

```
131 Возвращает Style
```

<a id="sym-1585089"></a>

## UExpandableArea::SetStyle

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 134 · function

```
void UExpandableArea::SetStyle(const FExpandableAreaStyle & InStyle)
```

AST · строки 134–141

```
136 Записывает в Style значение InStyle
137 Если (MyExpandableArea.IsValid())
139   Вызывает MyExpandableArea->SetStyle(&Style)
```

<a id="sym-1585090"></a>

## UExpandableArea::GetBorderBrush

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 143 · function

```
const FSlateBrush & UExpandableArea::GetBorderBrush() const
```

Границы Ctags · строки 143–146

```
145 Возвращает BorderBrush
```

<a id="sym-1585091"></a>

## UExpandableArea::SetBorderBrush

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 148 · function

```
void UExpandableArea::SetBorderBrush(const FSlateBrush & InBorderBrush)
```

AST · строки 148–159

```
150 Если (BorderBrush != InBorderBrush)
152   Записывает в BorderBrush значение InBorderBrush
153   Если (MyExpandableArea.IsValid())
155     Вызывает MyExpandableArea->SetBorderBrush(&InBorderBrush)
156     Вызывает MyExpandableArea->InvalidateBorderBrush()
```

<a id="sym-1585092"></a>

## UExpandableArea::GetBorderColor

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 161 · function

```
const FSlateColor & UExpandableArea::GetBorderColor() const
```

Границы Ctags · строки 161–164

```
163 Возвращает BorderColor
```

<a id="sym-1585093"></a>

## UExpandableArea::SetBorderColor

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 166 · function

```
void UExpandableArea::SetBorderColor(const FSlateColor & InBorderColor)
```

AST · строки 166–173

```
168 Записывает в BorderColor значение InBorderColor
169 Если (MyExpandableArea.IsValid())
171   Вызывает MyExpandableArea->SetBorderBackgroundColor(InBorderColor)
```

<a id="sym-1585094"></a>

## UExpandableArea::GetMaxHeight

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 175 · function

```
float UExpandableArea::GetMaxHeight() const
```

AST · строки 175–178

```
177 Возвращает MaxHeight
```

<a id="sym-1585095"></a>

## UExpandableArea::SetMaxHeight

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 180 · function

```
void UExpandableArea::SetMaxHeight(float InMaxHeight)
```

AST · строки 180–187

```
182 Записывает в MaxHeight значение InMaxHeight
183 Если (MyExpandableArea.IsValid())
185   Вызывает MyExpandableArea->SetMaxHeight(MaxHeight)
```

<a id="sym-1585096"></a>

## UExpandableArea::GetHeaderPadding

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 189 · function

```
FMargin UExpandableArea::GetHeaderPadding() const
```

AST · строки 189–192

```
191 Возвращает HeaderPadding
```

<a id="sym-1585097"></a>

## UExpandableArea::SetHeaderPadding

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 194 · function

```
void UExpandableArea::SetHeaderPadding(FMargin InHeaderPadding)
```

AST · строки 194–201

```
196 Записывает в HeaderPadding значение InHeaderPadding
197 Если (MyExpandableArea.IsValid())
199   Вызывает MyExpandableArea->SetHeaderPadding(HeaderPadding)
```

<a id="sym-1585098"></a>

## UExpandableArea::GetAreaPadding

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 203 · function

```
FMargin UExpandableArea::GetAreaPadding() const
```

AST · строки 203–206

```
205 Возвращает AreaPadding
```

<a id="sym-1585099"></a>

## UExpandableArea::SetAreaPadding

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 208 · function

```
void UExpandableArea::SetAreaPadding(FMargin InAreaPadding)
```

AST · строки 208–215

```
210 Записывает в AreaPadding значение InAreaPadding
211 Если (MyExpandableArea.IsValid())
213   Вызывает MyExpandableArea->SetAreaPadding(AreaPadding)
```

<a id="sym-1585100"></a>

## UExpandableArea::RebuildWidget

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 217 · function

```
TSharedRef<SWidget> UExpandableArea::RebuildWidget()
```

AST · строки 217–240

```
219 Объявляет — TSharedRef<SWidget> HeaderWidget = HeaderContent ? HeaderContent->TakeWidget() : SNullWidget::NullWidget;
220 Объявляет — TSharedRef<SWidget> BodyWidget = BodyContent ? BodyContent->TakeWidget() : SNullWidget::NullWidget;
222 Записывает в MyExpandableArea значение SNew(SExpandableArea) .Style(&Style) .BorderImage(&BorderBrush) .BorderBackgroundColor(BorderColor) .MaxHeight(MaxHeight) .Padding(AreaPadding) .HeaderPadding(HeaderPadding) .OnAreaExpansionChanged(BIND_UOBJECT_DELEGATE(FOnBooleanValueChanged, SlateExpansionChanged)) .HeaderContent() [ HeaderWidget ] .BodyContent() [ BodyWidget ]
239 Возвращает MyExpandableArea.ToSharedRef()
```

<a id="sym-1585101"></a>

## UExpandableArea::SynchronizeProperties

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 242 · function

```
void UExpandableArea::SynchronizeProperties()
```

AST · строки 242–259

```
244 Вызывает Super::SynchronizeProperties()
246 Если (!MyExpandableArea.IsValid())
248   Завершает вызов без значения
251 Вызывает MyExpandableArea->SetStyle(&Style)
252 Вызывает MyExpandableArea->SetExpanded(bIsExpanded)
253 Вызывает MyExpandableArea->SetAreaPadding(AreaPadding)
254 Вызывает MyExpandableArea->SetHeaderPadding(HeaderPadding)
255 Вызывает MyExpandableArea->SetBorderBrush(&BorderBrush)
256 Вызывает MyExpandableArea->SetBorderBackgroundColor(BorderColor)
257 Вызывает MyExpandableArea->SetMaxHeight(MaxHeight)
```

<a id="sym-1585102"></a>

## UExpandableArea::SlateExpansionChanged

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 262 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UExpandableArea::SlateExpansionChanged(bool NewState)
```

AST с фрагментами · строки 262–275

```
264 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (bIsExpanded != NewState)
267 Записывает в bIsExpanded значение NewState
268 Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::bIsExpanded)
270 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if ( OnExpansionChanged.IsBound() )
273 Вызывает OnExpansionChanged.Broadcast(this, NewState)
```

<a id="sym-1585103"></a>

## UExpandableArea::GetPaletteCategory

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 279 · function

```
const FText UExpandableArea::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Misc", "Misc". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает LOCTEXT("Misc", "Misc")
```

<a id="sym-1585104"></a>

## UExpandableArea::OnDescendantSelectedByDesigner

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 284 · function

```
void UExpandableArea::OnDescendantSelectedByDesigner(UWidget * DescendantWidget)
```

AST · строки 284–293

```
288 Объявляет — UWidget* SelectedChild = UWidget::FindChildContainingDescendant(BodyContent, DescendantWidget);
289 Если ( SelectedChild )
291   Вызывает MyExpandableArea->SetExpanded(true)
```

<a id="sym-1585105"></a>

## UExpandableArea::OnDescendantDeselectedByDesigner

Source/Runtime/UMG/Private/Components/ExpandableArea.cpp, строка 295 · function

```
void UExpandableArea::OnDescendantDeselectedByDesigner(UWidget * DescendantWidget)
```

AST с фрагментами · строки 295–303

```
297 Если ( MyExpandableArea.IsValid() )
299   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyExpandableArea->SetExpanded(bIsExpanded);
301   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585106"></a>

## UGridPanel::UGridPanel

Source/Runtime/UMG/Private/Components/GridPanel.cpp, строка 16 · function

```
UGridPanel::UGridPanel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–21

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в bIsVariable значение false
20 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-1585107"></a>

## UGridPanel::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/GridPanel.cpp, строка 23 · function

```
void UGridPanel::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 23–28

```
25 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
27 Вызывает MyGridPanel.Reset()
```

<a id="sym-1585108"></a>

## UGridPanel::GetSlotClass

Source/Runtime/UMG/Private/Components/GridPanel.cpp, строка 30 · function

```
UClass * UGridPanel::GetSlotClass() const
```

Возвращает результат UGridSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает UGridSlot::StaticClass()
```

<a id="sym-1585109"></a>

## UGridPanel::OnSlotAdded

Source/Runtime/UMG/Private/Components/GridPanel.cpp, строка 35 · function

```
void UGridPanel::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 35–42

```
38 Если ( MyGridPanel.IsValid() )
40   Вызывает CastChecked<UGridSlot>(InSlot)->BuildSlot(MyGridPanel.ToSharedRef())
```

<a id="sym-1585110"></a>

## UGridPanel::OnSlotRemoved

Source/Runtime/UMG/Private/Components/GridPanel.cpp, строка 44 · function

```
void UGridPanel::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 44–55

```
47 Если ( MyGridPanel.IsValid() && InSlot->Content)
49   Объявляет — TSharedPtr<SWidget> Widget = InSlot->Content->GetCachedWidget();
50   Если ( Widget.IsValid() )
52     Вызывает MyGridPanel->RemoveSlot(Widget.ToSharedRef())
```

<a id="sym-1585111"></a>

## UGridPanel::RebuildWidget

Source/Runtime/UMG/Private/Components/GridPanel.cpp, строка 57 · function

```
TSharedRef<SWidget> UGridPanel::RebuildWidget()
```

AST · строки 57–71

```
59 Записывает в MyGridPanel значение SNew(SGridPanel)
61 Перебор — for ( UPanelSlot* PanelSlot : Slots )
63   Если ( UGridSlot* TypedSlot = Cast<UGridSlot>(PanelSlot) )
65     Записывает в TypedSlot->Parent значение this
66     Вызывает TypedSlot->BuildSlot( MyGridPanel.ToSharedRef() )
70 Возвращает MyGridPanel.ToSharedRef()
```

<a id="sym-1585112"></a>

## UGridPanel::AddChildToGrid

Source/Runtime/UMG/Private/Components/GridPanel.cpp, строка 73 · function

```
UGridSlot * UGridPanel::AddChildToGrid(UWidget * Content,int32 InRow,int32 InColumn)
```

AST · строки 73–84

```
75 Объявляет — UGridSlot* GridSlot = Cast<UGridSlot>(Super::AddChild(Content));
77 Если (GridSlot != nullptr)
79   Вызывает GridSlot->SetRow(InRow)
80   Вызывает GridSlot->SetColumn(InColumn)
83 Возвращает GridSlot
```

<a id="sym-1585113"></a>

## UGridPanel::SynchronizeProperties

Source/Runtime/UMG/Private/Components/GridPanel.cpp, строка 86 · function

```
void UGridPanel::SynchronizeProperties()
```

AST · строки 86–106

```
88 Вызывает Super::SynchronizeProperties()
90 Если (!MyGridPanel.IsValid())
92   Завершает вызов без значения
95 Вызывает MyGridPanel->ClearFill()
97 Цикл — for ( int ColumnIndex = 0; ColumnIndex < ColumnFill.Num(); ColumnIndex++ )
99   Вызывает MyGridPanel->SetColumnFill(ColumnIndex, ColumnFill[ColumnIndex])
102 Цикл — for ( int RowIndex = 0; RowIndex < RowFill.Num(); RowIndex++ )
104   Вызывает MyGridPanel->SetRowFill(RowIndex, RowFill[RowIndex])
```

<a id="sym-1585114"></a>

## UGridPanel::SetColumnFill

Source/Runtime/UMG/Private/Components/GridPanel.cpp, строка 108 · function

```
void UGridPanel::SetColumnFill(int32 ColumnIndex,float Coefficient)
```

AST · строки 108–120

```
110 Цикл с условием — while (ColumnFill.Num() <= ColumnIndex)
112   Вызывает ColumnFill.Emplace(0.0f)
114 Записывает в ColumnFill[ColumnIndex] значение Coefficient
116 Если (MyGridPanel.IsValid())
118   Вызывает MyGridPanel->SetColumnFill(ColumnIndex, Coefficient)
```

<a id="sym-1585115"></a>

## UGridPanel::SetRowFill

Source/Runtime/UMG/Private/Components/GridPanel.cpp, строка 122 · function

```
void UGridPanel::SetRowFill(int32 RowIndex,float Coefficient)
```

AST · строки 122–134

```
124 Цикл с условием — while (RowFill.Num() <= RowIndex)
126   Вызывает RowFill.Emplace(0.0f)
128 Записывает в RowFill[RowIndex] значение Coefficient
130 Если (MyGridPanel.IsValid())
132   Вызывает MyGridPanel->SetRowFill(RowIndex, Coefficient)
```

<a id="sym-1585116"></a>

## UGridPanel::ClearFill

Source/Runtime/UMG/Private/Components/GridPanel.cpp, строка 136 · function

```
void UGridPanel::ClearFill()
```

AST · строки 136–145

```
138 Вызывает ColumnFill.Reset()
139 Вызывает RowFill.Reset()
141 Если (MyGridPanel.IsValid())
143   Вызывает MyGridPanel->ClearFill()
```

<a id="sym-1585117"></a>

## UGridPanel::GetPaletteCategory

Source/Runtime/UMG/Private/Components/GridPanel.cpp, строка 149 · function

```
const FText UGridPanel::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Panel", "Panel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает LOCTEXT("Panel", "Panel")
```

<a id="sym-1585118"></a>

## UGridSlot::UGridSlot

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 11 · function

```
UGridSlot::UGridSlot(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 11–22

```
12 Инициализирует — : Super(ObjectInitializer) , Slot(nullptr)
15 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS HorizontalAlignment = HAlign_Fill;
17 Записывает в VerticalAlignment значение VAlign_Fill
19 Записывает в Layer значение 0
20 Записывает в Nudge значение FVector2D(0, 0)
21 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585119"></a>

## UGridSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 24 · function

```
void UGridSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 24–29

```
26 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
28 Записывает в Slot значение nullptr
```

<a id="sym-1585120"></a>

## UGridSlot::BuildSlot

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 31 · function

```
void UGridSlot::BuildSlot(TSharedRef<SGridPanel> GridPanel)
```

AST с фрагментами · строки 31–46

```
33 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GridPanel->AddSlot(Column, Row, SGridPanel::Layer(Layer)) .Expose(Slot) .Padding(Padding) .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) .RowSpan(RowSpan) .ColumnSpan(ColumnSpan) .Nudge(Nudge) [ Content == nullptr ? SNullWidget::NullWidget : Content->TakeWidget() ];
45 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585121"></a>

## UGridSlot::GetPadding

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 49 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMargin UGridSlot::GetPadding() const
```

AST · строки 49–52

```
51 Возвращает Slot ? Slot->GetPadding() : Padding
```

<a id="sym-1585122"></a>

## UGridSlot::SetPadding

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 54 · function

```
void UGridSlot::SetPadding(FMargin InPadding)
```

AST · строки 54–61

```
56 Записывает в Padding значение InPadding
57 Если ( Slot )
59   Вызывает Slot->SetPadding(InPadding)
```

<a id="sym-1585123"></a>

## UGridSlot::GetRow

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 63 · function

```
int32 UGridSlot::GetRow() const
```

AST · строки 63–66

```
65 Возвращает Slot ? Slot->GetRow() : Row
```

<a id="sym-1585124"></a>

## UGridSlot::SetRow

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 68 · function

```
void UGridSlot::SetRow(int32 InRow)
```

AST · строки 68–75

```
70 Записывает в Row значение InRow
71 Если ( Slot )
73   Вызывает Slot->SetRow(InRow)
```

<a id="sym-1585125"></a>

## UGridSlot::GetRowSpan

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 77 · function

```
int32 UGridSlot::GetRowSpan() const
```

AST · строки 77–80

```
79 Возвращает Slot ? Slot->GetRowSpan() : RowSpan
```

<a id="sym-1585126"></a>

## UGridSlot::SetRowSpan

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 82 · function

```
void UGridSlot::SetRowSpan(int32 InRowSpan)
```

AST · строки 82–89

```
84 Записывает в RowSpan значение InRowSpan
85 Если ( Slot )
87   Вызывает Slot->SetRowSpan(InRowSpan)
```

<a id="sym-1585127"></a>

## UGridSlot::GetColumn

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 91 · function

```
int32 UGridSlot::GetColumn() const
```

AST · строки 91–94

```
93 Возвращает Slot ? Slot->GetColumn() : Column
```

<a id="sym-1585128"></a>

## UGridSlot::SetColumn

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 97 · function

```
void UGridSlot::SetColumn(int32 InColumn)
```

AST · строки 97–104

```
99 Записывает в Column значение InColumn
100 Если ( Slot )
102   Вызывает Slot->SetColumn(InColumn)
```

<a id="sym-1585129"></a>

## UGridSlot::GetColumnSpan

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 106 · function

```
int32 UGridSlot::GetColumnSpan() const
```

AST · строки 106–109

```
108 Возвращает Slot ? Slot->GetColumnSpan() : ColumnSpan
```

<a id="sym-1585130"></a>

## UGridSlot::SetColumnSpan

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 111 · function

```
void UGridSlot::SetColumnSpan(int32 InColumnSpan)
```

AST · строки 111–118

```
113 Записывает в ColumnSpan значение InColumnSpan
114 Если ( Slot )
116   Вызывает Slot->SetColumnSpan(InColumnSpan)
```

<a id="sym-1585131"></a>

## UGridSlot::GetLayer

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 120 · function

```
int32 UGridSlot::GetLayer() const
```

AST · строки 120–123

```
122 Возвращает Slot ? Slot->GetLayer() : Layer
```

<a id="sym-1585132"></a>

## UGridSlot::SetLayer

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 125 · function

```
void UGridSlot::SetLayer(int32 InLayer)
```

AST · строки 125–132

```
127 Записывает в Layer значение InLayer
128 Если (Slot)
130   Вызывает Slot->SetLayer(InLayer)
```

<a id="sym-1585133"></a>

## UGridSlot::GetNudge

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 134 · function

```
FVector2D UGridSlot::GetNudge() const
```

AST · строки 134–137

```
136 Возвращает Slot ? Slot->GetNudge() : Nudge
```

<a id="sym-1585134"></a>

## UGridSlot::SetNudge

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 139 · function

```
void UGridSlot::SetNudge(FVector2D InNudge)
```

AST · строки 139–146

```
141 Записывает в Nudge значение InNudge
142 Если ( Slot )
144   Вызывает Slot->SetNudge(InNudge)
```

<a id="sym-1585135"></a>

## UGridSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 148 · function

```
EHorizontalAlignment UGridSlot::GetHorizontalAlignment() const
```

AST · строки 148–151

```
150 Возвращает Slot ? Slot->GetHorizontalAlignment() : HorizontalAlignment.GetValue()
```

<a id="sym-1585136"></a>

## UGridSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 153 · function

```
void UGridSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 153–160

```
155 Записывает в HorizontalAlignment значение InHorizontalAlignment
156 Если ( Slot )
158   Вызывает Slot->SetHorizontalAlignment(InHorizontalAlignment)
```

<a id="sym-1585137"></a>

## UGridSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 162 · function

```
EVerticalAlignment UGridSlot::GetVerticalAlignment() const
```

AST · строки 162–165

```
164 Возвращает Slot ? Slot->GetVerticalAlignment() : VerticalAlignment.GetValue()
```

<a id="sym-1585138"></a>

## UGridSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 167 · function

```
void UGridSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 167–174

```
169 Записывает в VerticalAlignment значение InVerticalAlignment
170 Если ( Slot )
172   Вызывает Slot->SetVerticalAlignment(InVerticalAlignment)
```

<a id="sym-1585139"></a>

## UGridSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 177 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UGridSlot::SynchronizeProperties()
```

AST с фрагментами · строки 177–192

```
179 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetHorizontalAlignment(HorizontalAlignment);
181 Вызывает SetVerticalAlignment(VerticalAlignment)
182 Вызывает SetPadding(Padding)
184 Вызывает SetRow(Row)
185 Вызывает SetRowSpan(RowSpan)
186 Вызывает SetColumn(Column)
187 Вызывает SetColumnSpan(ColumnSpan)
188 Вызывает SetNudge(Nudge)
190 Вызывает SetLayer(Layer)
191 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585140"></a>

## UGridSlot::NudgeByDesigner

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 196 · function

```
bool UGridSlot::NudgeByDesigner(const FVector2D & NudgeDirection,const TOptional<int32> & GridSnapSize)
```

AST · строки 196–213

```
198 Объявляет — const FVector2D ClampedDirection = NudgeDirection.ClampAxes(-1.0f, 1.0f);
199 Объявляет — const int32 NewColumn = GetColumn() + FMath::TruncToInt32(ClampedDirection.X);
200 Объявляет — const int32 NewRow = GetRow() + FMath::TruncToInt32(ClampedDirection.Y);
202 Если (NewColumn < 0 || NewRow < 0 || (NewColumn == GetColumn() && NewRow == GetRow()))
204   Возвращает false
207 Вызывает Modify()
209 Вызывает SetRow(NewRow)
210 Вызывает SetColumn(NewColumn)
212 Возвращает true
```

<a id="sym-1585141"></a>

## UGridSlot::SynchronizeFromTemplate

Source/Runtime/UMG/Private/Components/GridSlot.cpp, строка 215 · function

```
void UGridSlot::SynchronizeFromTemplate(const UPanelSlot * const TemplateSlot)
```

AST · строки 215–220

```
217 Объявляет — const ThisClass* const TemplateGridSlot = CastChecked<ThisClass>(TemplateSlot);
218 Вызывает SetRow(TemplateGridSlot->GetRow())
219 Вызывает SetColumn(TemplateGridSlot->GetColumn())
```

<a id="sym-1585142"></a>

## UHorizontalBox::UHorizontalBox

Source/Runtime/UMG/Private/Components/HorizontalBox.cpp, строка 13 · function

```
UHorizontalBox::UHorizontalBox(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в bIsVariable значение false
17 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-1585143"></a>

## UHorizontalBox::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/HorizontalBox.cpp, строка 20 · function

```
void UHorizontalBox::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 20–25

```
22 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
24 Вызывает MyHorizontalBox.Reset()
```

<a id="sym-1585144"></a>

## UHorizontalBox::GetSlotClass

Source/Runtime/UMG/Private/Components/HorizontalBox.cpp, строка 27 · function

```
UClass * UHorizontalBox::GetSlotClass() const
```

Возвращает результат UHorizontalBoxSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UHorizontalBoxSlot::StaticClass()
```

<a id="sym-1585145"></a>

## UHorizontalBox::OnSlotAdded

Source/Runtime/UMG/Private/Components/HorizontalBox.cpp, строка 32 · function

```
void UHorizontalBox::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 32–39

```
35 Если ( MyHorizontalBox.IsValid() )
37   Вызывает CastChecked<UHorizontalBoxSlot>(InSlot)->BuildSlot(MyHorizontalBox.ToSharedRef())
```

<a id="sym-1585146"></a>

## UHorizontalBox::OnSlotRemoved

Source/Runtime/UMG/Private/Components/HorizontalBox.cpp, строка 41 · function

```
void UHorizontalBox::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 41–52

```
44 Если ( MyHorizontalBox.IsValid() && InSlot->Content)
46   Объявляет — TSharedPtr<SWidget> Widget = InSlot->Content->GetCachedWidget();
47   Если ( Widget.IsValid() )
49     Вызывает MyHorizontalBox->RemoveSlot(Widget.ToSharedRef())
```

<a id="sym-1585147"></a>

## UHorizontalBox::AddChildToHorizontalBox

Source/Runtime/UMG/Private/Components/HorizontalBox.cpp, строка 54 · function

```
UHorizontalBoxSlot * UHorizontalBox::AddChildToHorizontalBox(UWidget * Content)
```

AST · строки 54–57

```
56 Возвращает Cast<UHorizontalBoxSlot>( Super::AddChild(Content) )
```

<a id="sym-1585148"></a>

## UHorizontalBox::RebuildWidget

Source/Runtime/UMG/Private/Components/HorizontalBox.cpp, строка 59 · function

```
TSharedRef<SWidget> UHorizontalBox::RebuildWidget()
```

AST · строки 59–73

```
61 Записывает в MyHorizontalBox значение SNew(SHorizontalBox)
63 Перебор — for ( UPanelSlot* PanelSlot : Slots )
65   Если ( UHorizontalBoxSlot* TypedSlot = Cast<UHorizontalBoxSlot>(PanelSlot) )
67     Записывает в TypedSlot->Parent значение this
68     Вызывает TypedSlot->BuildSlot(MyHorizontalBox.ToSharedRef())
72 Возвращает MyHorizontalBox.ToSharedRef()
```

<a id="sym-1585149"></a>

## UHorizontalBox::GetPaletteCategory

Source/Runtime/UMG/Private/Components/HorizontalBox.cpp, строка 77 · function

```
const FText UHorizontalBox::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Panel", "Panel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает LOCTEXT("Panel", "Panel")
```

<a id="sym-1585150"></a>

## UHorizontalBoxSlot::UHorizontalBoxSlot

Source/Runtime/UMG/Private/Components/HorizontalBoxSlot.cpp, строка 12 · function

```
UHorizontalBoxSlot::UHorizontalBoxSlot(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 12–21

```
13 Инициализирует — : Super(ObjectInitializer) , Slot(nullptr)
16 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS HorizontalAlignment = HAlign_Fill;
18 Записывает в VerticalAlignment значение VAlign_Fill
19 Записывает в Size значение FSlateChildSize(ESlateSizeRule::Automatic)
20 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585151"></a>

## UHorizontalBoxSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/HorizontalBoxSlot.cpp, строка 23 · function

```
void UHorizontalBoxSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 23–28

```
25 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
27 Записывает в Slot значение nullptr
```

<a id="sym-1585152"></a>

## UHorizontalBoxSlot::BuildSlot

Source/Runtime/UMG/Private/Components/HorizontalBoxSlot.cpp, строка 30 · function

```
void UHorizontalBoxSlot::BuildSlot(TSharedRef<SHorizontalBox> HorizontalBox)
```

AST с фрагментами · строки 30–43

```
32 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS HorizontalBox->AddSlot() .Expose(Slot) .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) .Padding(Padding) .SizeParam(UWidget::ConvertSerializedSizeParamToRuntime(Size)) [ Content == NULL ? SNullWidget::NullWidget : Content->TakeWidget() ];
42 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585153"></a>

## UHorizontalBoxSlot::GetPadding

Source/Runtime/UMG/Private/Components/HorizontalBoxSlot.cpp, строка 46 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMargin UHorizontalBoxSlot::GetPadding() const
```

AST · строки 46–49

```
48 Возвращает Padding
```

<a id="sym-1585154"></a>

## UHorizontalBoxSlot::SetPadding

Source/Runtime/UMG/Private/Components/HorizontalBoxSlot.cpp, строка 51 · function

```
void UHorizontalBoxSlot::SetPadding(FMargin InPadding)
```

AST · строки 51–58

```
53 Записывает в Padding значение InPadding
54 Если ( Slot )
56   Вызывает Slot->SetPadding(InPadding)
```

<a id="sym-1585155"></a>

## UHorizontalBoxSlot::GetSize

Source/Runtime/UMG/Private/Components/HorizontalBoxSlot.cpp, строка 60 · function

```
FSlateChildSize UHorizontalBoxSlot::GetSize() const
```

AST · строки 60–63

```
62 Возвращает Size
```

<a id="sym-1585156"></a>

## UHorizontalBoxSlot::SetSize

Source/Runtime/UMG/Private/Components/HorizontalBoxSlot.cpp, строка 65 · function

```
void UHorizontalBoxSlot::SetSize(FSlateChildSize InSize)
```

AST · строки 65–72

```
67 Записывает в Size значение InSize
68 Если ( Slot )
70   Вызывает Slot->SetSizeParam(UWidget::ConvertSerializedSizeParamToRuntime(InSize))
```

<a id="sym-1585157"></a>

## UHorizontalBoxSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/HorizontalBoxSlot.cpp, строка 74 · function

```
EHorizontalAlignment UHorizontalBoxSlot::GetHorizontalAlignment() const
```

AST · строки 74–77

```
76 Возвращает HorizontalAlignment
```

<a id="sym-1585158"></a>

## UHorizontalBoxSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/HorizontalBoxSlot.cpp, строка 79 · function

```
void UHorizontalBoxSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 79–86

```
81 Записывает в HorizontalAlignment значение InHorizontalAlignment
82 Если ( Slot )
84   Вызывает Slot->SetHorizontalAlignment(InHorizontalAlignment)
```

<a id="sym-1585159"></a>

## UHorizontalBoxSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/HorizontalBoxSlot.cpp, строка 88 · function

```
EVerticalAlignment UHorizontalBoxSlot::GetVerticalAlignment() const
```

AST · строки 88–91

```
90 Возвращает VerticalAlignment
```

<a id="sym-1585160"></a>

## UHorizontalBoxSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/HorizontalBoxSlot.cpp, строка 93 · function

```
void UHorizontalBoxSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 93–100

```
95 Записывает в VerticalAlignment значение InVerticalAlignment
96 Если ( Slot )
98   Вызывает Slot->SetVerticalAlignment(InVerticalAlignment)
```

<a id="sym-1585161"></a>

## UHorizontalBoxSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/HorizontalBoxSlot.cpp, строка 103 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UHorizontalBoxSlot::SynchronizeProperties()
```

AST с фрагментами · строки 103–111

```
105 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetPadding(Padding);
107 Вызывает SetSize(Size)
108 Вызывает SetHorizontalAlignment(HorizontalAlignment)
109 Вызывает SetVerticalAlignment(VerticalAlignment)
110 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585162"></a>

## UHorizontalBoxSlot::NudgeByDesigner

Source/Runtime/UMG/Private/Components/HorizontalBoxSlot.cpp, строка 115 · function

```
bool UHorizontalBoxSlot::NudgeByDesigner(const FVector2D & NudgeDirection,const TOptional<int32> & GridSnapSize)
```

AST · строки 115–137

```
117 Если (NudgeDirection.X == 0.0f)
119   Возвращает false
122 Объявляет — const FVector2D ClampedDirection = NudgeDirection.ClampAxes(-1, 1);
123 Объявляет — UHorizontalBox* ParentHorizontalBox = CastChecked<UHorizontalBox>(Parent);
125 Объявляет — const int32 CurrentIndex = ParentHorizontalBox->GetChildIndex(Content);
127 Если ((CurrentIndex == 0 && ClampedDirection.X < 0.0f) || (CurrentIndex + 1 >= ParentHorizontalBox->GetChildrenCount() && ClampedDirection.X > 0.0f))
130   Возвращает false
133 Вызывает ParentHorizontalBox->Modify()
134 Вызывает ParentHorizontalBox->ShiftChild(CurrentIndex + FMath::TruncToInt32(ClampedDirection.X), Content)
136 Возвращает true
```

<a id="sym-1585163"></a>

## UHorizontalBoxSlot::SynchronizeFromTemplate

Source/Runtime/UMG/Private/Components/HorizontalBoxSlot.cpp, строка 139 · function

```
void UHorizontalBoxSlot::SynchronizeFromTemplate(const UPanelSlot * const TemplateSlot)
```

AST · строки 139–146

```
141 Объявляет — const ThisClass* const TemplateHorizontalBoxSlot = CastChecked<ThisClass>(TemplateSlot);
142 Объявляет — const int32 CurrentIndex = TemplateHorizontalBoxSlot->Parent->GetChildIndex(TemplateHorizontalBoxSlot->Content);
144 Объявляет — UHorizontalBox* ParentHorizontalBox = CastChecked<UHorizontalBox>(Parent);
145 Вызывает ParentHorizontalBox->ShiftChild(CurrentIndex, Content)
```

<a id="sym-1585164"></a>

## UImage::UImage

Source/Runtime/UMG/Private/Components/Image.cpp, строка 25 · function

```
UImage::UImage(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–29

```
26 Инициализирует — : Super(ObjectInitializer) , ColorAndOpacity(FLinearColor::White)
28 Пустое тело функции.
```

<a id="sym-1585165"></a>

## UImage::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/Image.cpp, строка 31 · function

```
void UImage::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 31–36

```
33 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
35 Вызывает MyImage.Reset()
```

<a id="sym-1585166"></a>

## UImage::RebuildWidget

Source/Runtime/UMG/Private/Components/Image.cpp, строка 38 · function

```
TSharedRef<SWidget> UImage::RebuildWidget()
```

AST с фрагментами · строки 38–45

```
40 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyImage = SNew(SImage) .FlipForRightToLeftFlowDirection(bFlipForRightToLeftFlowDirection);
43 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return MyImage.ToSharedRef();
```

<a id="sym-1585167"></a>

## UImage::SynchronizeProperties

Source/Runtime/UMG/Private/Components/Image.cpp, строка 47 · function

```
void UImage::SynchronizeProperties()
```

AST с фрагментами · строки 47–62

```
49 Вызывает Super::SynchronizeProperties()
51 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TAttribute<FSlateColor> ColorAndOpacityBinding = PROPERTY_BINDING(FSlateColor, ColorAndOpacity);
53 Объявляет — TAttribute<const FSlateBrush*> ImageBinding = OPTIONAL_BINDING_CONVERT(FSlateBrush, Brush, const FSlateBrush*, ConvertImage);
54 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (MyImage.IsValid())
57 Вызывает MyImage->SetImage(ImageBinding)
58 Вызывает MyImage->InvalidateImage()
59 Вызывает MyImage->SetColorAndOpacity(ColorAndOpacityBinding)
60 Вызывает MyImage->SetOnMouseButtonDown(BIND_UOBJECT_DELEGATE(FPointerEventHandler, HandleMouseButtonDown))
```

<a id="sym-1585168"></a>

## UImage::SetColorAndOpacity

Source/Runtime/UMG/Private/Components/Image.cpp, строка 65 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UImage::SetColorAndOpacity(FLinearColor InColorAndOpacity)
```

AST · строки 65–72

```
67 Записывает в ColorAndOpacity значение InColorAndOpacity
68 Если ( MyImage.IsValid() )
70   Вызывает MyImage->SetColorAndOpacity(ColorAndOpacity)
```

<a id="sym-1585169"></a>

## UImage::GetColorAndOpacity

Source/Runtime/UMG/Private/Components/Image.cpp, строка 75 · function

```
const FLinearColor & UImage::GetColorAndOpacity() const
```

Границы Ctags · строки 75–78

```
77 Возвращает ColorAndOpacity
```

<a id="sym-1585170"></a>

## UImage::SetOpacity

Source/Runtime/UMG/Private/Components/Image.cpp, строка 80 · function

```
void UImage::SetOpacity(float InOpacity)
```

AST · строки 80–87

```
82 Записывает в ColorAndOpacity.A значение InOpacity
83 Если ( MyImage.IsValid() )
85   Вызывает MyImage->SetColorAndOpacity(ColorAndOpacity)
```

<a id="sym-1585171"></a>

## UImage::ConvertImage

Source/Runtime/UMG/Private/Components/Image.cpp, строка 89 · function

```
const FSlateBrush * UImage::ConvertImage(TAttribute<FSlateBrush> InImageAsset) const
```

AST · строки 89–95

```
91 Объявляет — UImage* MutableThis = const_cast<UImage*>( this );
92 Вызывает MutableThis->UImage::SetBrush(InImageAsset.Get())
94 Возвращает &Brush
```

<a id="sym-1585172"></a>

## UImage::SetBrush

Source/Runtime/UMG/Private/Components/Image.cpp, строка 97 · function

```
void UImage::SetBrush(const FSlateBrush & InBrush)
```

AST · строки 97–108

```
99 Если (Brush != InBrush)
101   Записывает в Brush значение InBrush
102   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Brush)
103   Если (MyImage.IsValid())
105     Вызывает MyImage->InvalidateImage()
```

<a id="sym-1585173"></a>

## UImage::GetBrush

Source/Runtime/UMG/Private/Components/Image.cpp, строка 110 · function

```
const FSlateBrush & UImage::GetBrush() const
```

Границы Ctags · строки 110–114

```
112 Возвращает Brush
```

<a id="sym-1585174"></a>

## UImage::SetBrushSize

Source/Runtime/UMG/Private/Components/Image.cpp, строка 117 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UImage::SetBrushSize(FVector2D DesiredSize)
```

Передаёт управление SetDesiredSizeOverride с аргументами DesiredSize. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает SetDesiredSizeOverride(DesiredSize)
```

<a id="sym-1585175"></a>

## UImage::SetDesiredSizeOverride

Source/Runtime/UMG/Private/Components/Image.cpp, строка 122 · function

```
void UImage::SetDesiredSizeOverride(FVector2D DesiredSize)
```

AST · строки 122–128

```
124 Если (MyImage.IsValid())
126   Вызывает MyImage->SetDesiredSizeOverride(DesiredSize)
```

<a id="sym-1585176"></a>

## UImage::SetBrushTintColor

Source/Runtime/UMG/Private/Components/Image.cpp, строка 131 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UImage::SetBrushTintColor(FSlateColor TintColor)
```

AST · строки 131–143

```
133 Если (Brush.TintColor != TintColor)
135   Записывает в Brush.TintColor значение TintColor
136   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Brush)
138   Если (MyImage.IsValid())
140     Вызывает MyImage->InvalidateImage()
```

<a id="sym-1585177"></a>

## UImage::SetBrushResourceObject

Source/Runtime/UMG/Private/Components/Image.cpp, строка 145 · function

```
void UImage::SetBrushResourceObject(UObject * ResourceObject)
```

AST · строки 145–157

```
147 Если (Brush.GetResourceObject() != ResourceObject)
149   Вызывает Brush.SetResourceObject(ResourceObject)
150   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Brush)
152   Если (MyImage.IsValid())
154     Вызывает MyImage->InvalidateImage()
```

<a id="sym-1585178"></a>

## UImage::SetBrushFromAsset

Source/Runtime/UMG/Private/Components/Image.cpp, строка 159 · function

```
void UImage::SetBrushFromAsset(USlateBrushAsset * Asset)
```

AST · строки 159–173

```
161 Если (!Asset || Brush != Asset->Brush)
163   Вызывает CancelImageStreaming()
164   Если (Asset)
166     Вызывает UImage::SetBrush(Asset->Brush)
168   Иначе
170     Вызывает UImage::SetBrush(FSlateBrush())
```

<a id="sym-1585179"></a>

## UImage::SetBrushFromTexture

Source/Runtime/UMG/Private/Components/Image.cpp, строка 175 · function

```
void UImage::SetBrushFromTexture(UTexture2D * Texture,bool bMatchSize)
```

AST · строки 175–211

```
177 Вызывает CancelImageStreaming()
179 Если (Brush.GetResourceObject() != Texture)
181   Вызывает Brush.SetResourceObject(Texture)
182   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Brush)
184   Если (Texture)
186     Записывает в Texture->bForceMiplevelsToBeResident значение true
187     Записывает в Texture->bIgnoreStreamingMipBias значение true
190   Если (bMatchSize)
192     Если (Texture)
194       Ветка препроцессора — #if WITH_EDITOR
195         Вызывает FTextureCompilingManager::Get().FinishCompilation({ Texture })
197       Записывает в Brush.ImageSize.X значение static_cast<float>(Texture->GetSizeX())
198       Записывает в Brush.ImageSize.Y значение static_cast<float>(Texture->GetSizeY())
200     Иначе
202       Записывает в Brush.ImageSize значение FVector2D(0, 0)
206   Если (MyImage.IsValid())
208     Вызывает MyImage->InvalidateImage()
```

<a id="sym-1585180"></a>

## UImage::SetBrushFromAtlasInterface

Source/Runtime/UMG/Private/Components/Image.cpp, строка 213 · function

```
void UImage::SetBrushFromAtlasInterface(TScriptInterface<ISlateTextureAtlasInterface> AtlasRegion,bool bMatchSize)
```

AST · строки 213–239

```
215 Если (Brush.GetResourceObject() != AtlasRegion.GetObject())
217   Вызывает CancelImageStreaming()
218   Вызывает Brush.SetResourceObject(AtlasRegion.GetObject())
219   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Brush)
221   Если (bMatchSize)
223     Если (AtlasRegion)
225       Объявляет — FSlateAtlasData AtlasData = AtlasRegion->GetSlateAtlasData();
226       Записывает в Brush.ImageSize значение AtlasData.GetSourceDimensions()
228     Иначе
230       Записывает в Brush.ImageSize значение FVector2D(0, 0)
234   Если (MyImage.IsValid())
236     Вызывает MyImage->InvalidateImage()
```

<a id="sym-1585181"></a>

## UImage::SetBrushFromTextureDynamic

Source/Runtime/UMG/Private/Components/Image.cpp, строка 241 · function

```
void UImage::SetBrushFromTextureDynamic(UTexture2DDynamic * Texture,bool bMatchSize)
```

AST · строки 241–260

```
243 Если (Brush.GetResourceObject() != Texture)
245   Вызывает CancelImageStreaming()
246   Вызывает Brush.SetResourceObject(Texture)
247   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Brush)
249   Если (bMatchSize && Texture)
251     Записывает в Brush.ImageSize.X значение static_cast<float>(Texture->SizeX)
252     Записывает в Brush.ImageSize.Y значение static_cast<float>(Texture->SizeY)
255   Если (MyImage.IsValid())
257     Вызывает MyImage->InvalidateImage()
```

<a id="sym-1585182"></a>

## UImage::SetBrushFromMaterial

Source/Runtime/UMG/Private/Components/Image.cpp, строка 262 · function

```
void UImage::SetBrushFromMaterial(UMaterialInterface * Material)
```

AST · строки 262–277

```
264 Если (Brush.GetResourceObject() != Material)
266   Вызывает CancelImageStreaming()
267   Вызывает Brush.SetResourceObject(Material)
268   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Brush)
272   Если (MyImage.IsValid())
274     Вызывает MyImage->InvalidateImage()
```

<a id="sym-1585183"></a>

## UImage::SetFlipForRightToLeftFlowDirection

Source/Runtime/UMG/Private/Components/Image.cpp, строка 279 · function

```
void UImage::SetFlipForRightToLeftFlowDirection(bool InbFlipForRightToLeftFlowDirection)
```

AST · строки 279–290

```
281 Если (bFlipForRightToLeftFlowDirection != InbFlipForRightToLeftFlowDirection)
283   Записывает в bFlipForRightToLeftFlowDirection значение InbFlipForRightToLeftFlowDirection
285   Если (MyImage.IsValid())
287     Вызывает MyImage->FlipForRightToLeftFlowDirection(InbFlipForRightToLeftFlowDirection)
```

<a id="sym-1585184"></a>

## UImage::ShouldFlipForRightToLeftFlowDirection

Source/Runtime/UMG/Private/Components/Image.cpp, строка 292 · function

```
bool UImage::ShouldFlipForRightToLeftFlowDirection() const
```

AST · строки 292–296

```
294 Возвращает bFlipForRightToLeftFlowDirection
```

<a id="sym-1585185"></a>

## UImage::CancelImageStreaming

Source/Runtime/UMG/Private/Components/Image.cpp, строка 299 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UImage::CancelImageStreaming()
```

AST · строки 299–308

```
301 Если (StreamingHandle.IsValid())
303   Вызывает StreamingHandle->CancelHandle()
304   Вызывает StreamingHandle.Reset()
307 Вызывает StreamingObjectPath.Reset()
```

<a id="sym-1585186"></a>

## UImage::RequestAsyncLoad

Source/Runtime/UMG/Private/Components/Image.cpp, строка 310 · function

```
void UImage::RequestAsyncLoad(TSoftObjectPtr<UObject> SoftObject,TFunction<void ()> && Callback)
```

AST · строки 310–313

```
312 Вызывает RequestAsyncLoad(SoftObject, FStreamableDelegate::CreateLambda(MoveTemp(Callback)))
```

<a id="sym-1585187"></a>

## UImage::RequestAsyncLoad

Source/Runtime/UMG/Private/Components/Image.cpp, строка 315 · function

```
void UImage::RequestAsyncLoad(TSoftObjectPtr<UObject> SoftObject,FStreamableDelegate DelegateToCall)
```

AST · строки 315–349

```
317 Вызывает CancelImageStreaming()
319 Если (UObject* StrongObject = SoftObject.Get())
321   Вызывает DelegateToCall.ExecuteIfBound()
322   Завершает вызов без значения
325 Вызывает OnImageStreamingStarted(SoftObject)
327 Объявляет — TWeakObjectPtr<UImage> WeakThis(this);
328 Записывает в StreamingObjectPath значение SoftObject.ToSoftObjectPath()
329 Записывает в StreamingHandle значение UAssetManager::GetStreamableManager().RequestAsyncLoad( StreamingObjectPath, [WeakThis, DelegateToCall, SoftObject]() { if (UImage* StrongThis = WeakThis.Get()) { // If the object paths don't match, then this delegate was interrupted, but had already been queued for a callback // so ignore everything and abort. if (StrongThis->StreamingObjectPath != SoftObject.ToSoftObjectPath()) { return; // Abort! } // Call the delegate to do whatever is needed, probably set the new image. DelegateToCall.ExecuteIfBound(); // Note that the streaming has completed. StrongThis->OnImageStreamingComplete(SoftObject); } }, FStreamableManager::AsyncLoadHighPriority)
```

<a id="sym-1585188"></a>

## UImage::RequestAsyncLoad::__anond2756d230102

Source/Runtime/UMG/Private/Components/Image.cpp, строка 331 · function

```
UImage::RequestAsyncLoad::__anond2756d230102()
```

Лямбда AST · строки 331–347

```
331 Захват лямбды — [WeakThis, DelegateToCall, SoftObject]
332 Если (UImage* StrongThis = WeakThis.Get())
336   Если (StrongThis->StreamingObjectPath != SoftObject.ToSoftObjectPath())
338     Завершает вызов без значения
342   Вызывает DelegateToCall.ExecuteIfBound()
345   Вызывает StrongThis->OnImageStreamingComplete(SoftObject)
```

<a id="sym-1585189"></a>

## UImage::OnImageStreamingStarted

Source/Runtime/UMG/Private/Components/Image.cpp, строка 351 · function

```
void UImage::OnImageStreamingStarted(TSoftObjectPtr<UObject> SoftObject)
```

AST · строки 351–354

```
352 Пустое тело функции.
```

<a id="sym-1585190"></a>

## UImage::OnImageStreamingComplete

Source/Runtime/UMG/Private/Components/Image.cpp, строка 356 · function

```
void UImage::OnImageStreamingComplete(TSoftObjectPtr<UObject> LoadedSoftObject)
```

AST · строки 356–359

```
357 Пустое тело функции.
```

<a id="sym-1585191"></a>

## UImage::SetBrushFromSoftTexture

Source/Runtime/UMG/Private/Components/Image.cpp, строка 361 · function

```
void UImage::SetBrushFromSoftTexture(TSoftObjectPtr<UTexture2D> SoftTexture,bool bMatchSize)
```

AST · строки 361–374

```
363 Объявляет — TWeakObjectPtr<UImage> WeakThis(this);
365 Вызывает RequestAsyncLoad(SoftTexture, [WeakThis, SoftTexture, bMatchSize]() { if (UImage* StrongThis = WeakThis.Get()) { ensureMsgf(SoftTexture.Get(), TEXT("Failed to load %s"), *SoftTexture.ToSoftObjectPath().ToString()); StrongThis->SetBrushFromTexture(SoftTexture.Get(), bMatchSize); } } )
```

<a id="sym-1585192"></a>

## UImage::SetBrushFromSoftTexture::__anond2756d230202

Source/Runtime/UMG/Private/Components/Image.cpp, строка 366 · function

```
UImage::SetBrushFromSoftTexture::__anond2756d230202()
```

Лямбда AST · строки 366–372

```
366 Захват лямбды — [WeakThis, SoftTexture, bMatchSize]
367 Если (UImage* StrongThis = WeakThis.Get())
369   Вызывает ensureMsgf(SoftTexture.Get(), TEXT("Failed to load %s"), *SoftTexture.ToSoftObjectPath().ToString())
370   Вызывает StrongThis->SetBrushFromTexture(SoftTexture.Get(), bMatchSize)
```

<a id="sym-1585193"></a>

## UImage::SetBrushFromSoftMaterial

Source/Runtime/UMG/Private/Components/Image.cpp, строка 376 · function

```
void UImage::SetBrushFromSoftMaterial(TSoftObjectPtr<UMaterialInterface> SoftMaterial)
```

AST · строки 376–389

```
378 Объявляет — TWeakObjectPtr<UImage> WeakThis(this);
380 Вызывает RequestAsyncLoad(SoftMaterial, [WeakThis, SoftMaterial]() { if (UImage* StrongThis = WeakThis.Get()) { ensureMsgf(SoftMaterial.Get(), TEXT("Failed to load %s"), *SoftMaterial.ToSoftObjectPath().ToString()); StrongThis->SetBrushFromMaterial(SoftMaterial.Get()); } } )
```

<a id="sym-1585194"></a>

## UImage::SetBrushFromSoftMaterial::__anond2756d230302

Source/Runtime/UMG/Private/Components/Image.cpp, строка 381 · function

```
UImage::SetBrushFromSoftMaterial::__anond2756d230302()
```

Лямбда AST · строки 381–387

```
381 Захват лямбды — [WeakThis, SoftMaterial]
382 Если (UImage* StrongThis = WeakThis.Get())
384   Вызывает ensureMsgf(SoftMaterial.Get(), TEXT("Failed to load %s"), *SoftMaterial.ToSoftObjectPath().ToString())
385   Вызывает StrongThis->SetBrushFromMaterial(SoftMaterial.Get())
```

<a id="sym-1585195"></a>

## UImage::GetDynamicMaterial

Source/Runtime/UMG/Private/Components/Image.cpp, строка 392 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UMaterialInstanceDynamic * UImage::GetDynamicMaterial()
```

AST · строки 392–419

```
394 Объявляет — UMaterialInterface* Material = NULL;
396 Объявляет — UObject* Resource = Brush.GetResourceObject();
397 Записывает в Material значение Cast<UMaterialInterface>(Resource)
399 Если ( Material )
401   Объявляет — UMaterialInstanceDynamic* DynamicMaterial = Cast<UMaterialInstanceDynamic>(Material);
403   Если ( !DynamicMaterial )
405     Записывает в DynamicMaterial значение UMaterialInstanceDynamic::Create(Material, this)
406     Вызывает SetBrushResourceObject(DynamicMaterial)
408     Если ( MyImage.IsValid() )
410       Вызывает MyImage->InvalidateImage()
413   Возвращает DynamicMaterial
418 Возвращает NULL
```

<a id="sym-1585196"></a>

## UImage::HandleMouseButtonDown

Source/Runtime/UMG/Private/Components/Image.cpp, строка 422 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FReply UImage::HandleMouseButtonDown(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

AST · строки 422–430

```
424 Если ( OnMouseButtonDownEvent.IsBound() )
426   Возвращает OnMouseButtonDownEvent.Execute(Geometry, MouseEvent).NativeReply
429 Возвращает FReply::Unhandled()
```

<a id="sym-1585197"></a>

## UImage::GetAccessibleWidget

Source/Runtime/UMG/Private/Components/Image.cpp, строка 433 · function

```
TSharedPtr<SWidget> UImage::GetAccessibleWidget() const
```

AST · строки 433–436

```
435 Возвращает MyImage
```

<a id="sym-1585198"></a>

## UImage::GetPaletteCategory

Source/Runtime/UMG/Private/Components/Image.cpp, строка 441 · function

```
const FText UImage::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Common", "Common". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–444

```
443 Возвращает LOCTEXT("Common", "Common")
```

<a id="sym-1585199"></a>

## UInputKeySelector::UInputKeySelector

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 17 · function

```
UInputKeySelector::UInputKeySelector(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 17–47

```
18 Инициализирует — : Super(ObjectInitializer)
20 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WidgetStyle = UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetButtonStyle();
22 Записывает в TextStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetTextBlockStyle()
24 Ветка препроцессора — #if WITH_EDITOR
25   Если (IsEditorWidget())
27     Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetButtonStyle()
28     Записывает в TextStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetTextBlockStyle()
32 Записывает в KeySelectionText значение NSLOCTEXT("InputKeySelector", "DefaultKeySelectionText", "...")
33 Записывает в NoKeySpecifiedText значение NSLOCTEXT("InputKeySelector", "DefaultEmptyText", "Empty")
34 Записывает в SelectedKey значение FInputChord(EKeys::Invalid)
35 Записывает в bAllowModifierKeys значение true
36 Записывает в bAllowGamepadKeys значение false
37 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS EscapeKeys.AddUnique(EKeys::Gamepad_Special_Right);
40 Если (!IsRunningDedicatedServer())
42   Объявляет — static ConstructorHelpers::FObjectFinder<UFont> RobotoFontObj(*UWidget::GetDefaultFontName());
43   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TextStyle.Font = FSlateFontInfo(RobotoFontObj.Object, 24, FName("Bold"));
45   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585200"></a>

## UInputKeySelector::Serialize

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 49 · function

```
void UInputKeySelector::Serialize(FArchive & Ar)
```

AST · строки 49–54

```
51 Вызывает Super::Serialize(Ar)
53 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
```

<a id="sym-1585201"></a>

## UInputKeySelector::SetSelectedKey

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 57 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UInputKeySelector::SetSelectedKey(const FInputChord & InSelectedKey)
```

AST · строки 57–68

```
59 Если (SelectedKey != InSelectedKey)
61   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::SelectedKey)
62   Если (MyInputKeySelector.IsValid())
64     Вызывает MyInputKeySelector->SetSelectedKey(InSelectedKey)
66   Записывает в SelectedKey значение InSelectedKey
```

<a id="sym-1585202"></a>

## UInputKeySelector::GetSelectedKey

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 70 · function

```
FInputChord UInputKeySelector::GetSelectedKey() const
```

AST · строки 70–73

```
72 Возвращает SelectedKey
```

<a id="sym-1585203"></a>

## UInputKeySelector::SetKeySelectionText

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 75 · function

```
void UInputKeySelector::SetKeySelectionText(FText InKeySelectionText)
```

AST · строки 75–82

```
77 Если ( MyInputKeySelector.IsValid() )
79   Вызывает MyInputKeySelector->SetKeySelectionText( InKeySelectionText )
81 Записывает в KeySelectionText значение MoveTemp(InKeySelectionText)
```

<a id="sym-1585204"></a>

## UInputKeySelector::GetNoKeySpecifiedText

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 84 · function

```
const FText & UInputKeySelector::GetNoKeySpecifiedText() const
```

Границы Ctags · строки 84–87

```
86 Возвращает NoKeySpecifiedText
```

<a id="sym-1585205"></a>

## UInputKeySelector::GetKeySelectionText

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 89 · function

```
const FText & UInputKeySelector::GetKeySelectionText() const
```

Границы Ctags · строки 89–92

```
91 Возвращает KeySelectionText
```

<a id="sym-1585206"></a>

## UInputKeySelector::SetNoKeySpecifiedText

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 94 · function

```
void UInputKeySelector::SetNoKeySpecifiedText(FText InNoKeySpecifiedText)
```

AST · строки 94–101

```
96 Если (MyInputKeySelector.IsValid())
98   Вызывает MyInputKeySelector->SetNoKeySpecifiedText(InNoKeySpecifiedText)
100 Записывает в NoKeySpecifiedText значение MoveTemp(InNoKeySpecifiedText)
```

<a id="sym-1585207"></a>

## UInputKeySelector::SetAllowModifierKeys

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 103 · function

```
void UInputKeySelector::SetAllowModifierKeys(const bool bInAllowModifierKeys)
```

AST · строки 103–110

```
105 Если ( MyInputKeySelector.IsValid() )
107   Вызывает MyInputKeySelector->SetAllowModifierKeys( bInAllowModifierKeys )
109 Записывает в bAllowModifierKeys значение bInAllowModifierKeys
```

<a id="sym-1585208"></a>

## UInputKeySelector::AllowModifierKeys

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 112 · function

```
bool UInputKeySelector::AllowModifierKeys() const
```

AST · строки 112–115

```
114 Возвращает bAllowModifierKeys
```

<a id="sym-1585209"></a>

## UInputKeySelector::SetAllowGamepadKeys

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 117 · function

```
void UInputKeySelector::SetAllowGamepadKeys(const bool bInAllowGamepadKeys)
```

AST · строки 117–124

```
119 Если (MyInputKeySelector.IsValid())
121   Вызывает MyInputKeySelector->SetAllowGamepadKeys(bInAllowGamepadKeys)
123 Записывает в bAllowGamepadKeys значение bInAllowGamepadKeys
```

<a id="sym-1585210"></a>

## UInputKeySelector::AllowGamepadKeys

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 126 · function

```
bool UInputKeySelector::AllowGamepadKeys() const
```

AST · строки 126–129

```
128 Возвращает bAllowGamepadKeys
```

<a id="sym-1585211"></a>

## UInputKeySelector::GetIsSelectingKey

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 132 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UInputKeySelector::GetIsSelectingKey() const
```

AST · строки 132–135

```
134 Возвращает MyInputKeySelector.IsValid() ? MyInputKeySelector->GetIsSelectingKey() : false
```

<a id="sym-1585212"></a>

## UInputKeySelector::SetButtonStyle

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 137 · function

```
void UInputKeySelector::SetButtonStyle(const FButtonStyle * InButtonStyle)
```

Передаёт управление SetButtonStyle с аргументами *InButtonStyle. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает SetButtonStyle(*InButtonStyle)
```

<a id="sym-1585213"></a>

## UInputKeySelector::SetButtonStyle

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 143 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UInputKeySelector::SetButtonStyle(const FButtonStyle & InButtonStyle)
```

AST · строки 143–150

```
145 Если (MyInputKeySelector.IsValid())
147   Вызывает MyInputKeySelector->SetButtonStyle(&InButtonStyle)
149 Записывает в WidgetStyle значение InButtonStyle
```

<a id="sym-1585214"></a>

## UInputKeySelector::GetButtonStyle

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 152 · function

```
const FButtonStyle & UInputKeySelector::GetButtonStyle() const
```

Границы Ctags · строки 152–155

```
154 Возвращает WidgetStyle
```

<a id="sym-1585215"></a>

## UInputKeySelector::SetTextStyle

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 157 · function

```
void UInputKeySelector::SetTextStyle(const FTextBlockStyle & InTextStyle)
```

AST · строки 157–164

```
159 Если (MyInputKeySelector.IsValid())
161   Вызывает MyInputKeySelector->SetTextStyle(&InTextStyle)
163 Записывает в TextStyle значение InTextStyle
```

<a id="sym-1585216"></a>

## UInputKeySelector::GetTextStyle

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 166 · function

```
const FTextBlockStyle & UInputKeySelector::GetTextStyle() const
```

Границы Ctags · строки 166–169

```
168 Возвращает TextStyle
```

<a id="sym-1585217"></a>

## UInputKeySelector::SetEscapeKeys

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 171 · function

```
void UInputKeySelector::SetEscapeKeys(const TArray<FKey> & InKeys)
```

AST · строки 171–178

```
173 Если (MyInputKeySelector.IsValid())
175   Вызывает MyInputKeySelector->SetEscapeKeys(InKeys)
177 Записывает в EscapeKeys значение InKeys
```

<a id="sym-1585218"></a>

## UInputKeySelector::SetMargin

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 180 · function

```
void UInputKeySelector::SetMargin(const FMargin & InMargin)
```

AST · строки 180–187

```
182 Если (MyInputKeySelector.IsValid())
184   Вызывает MyInputKeySelector->SetMargin(InMargin)
186 Записывает в Margin значение InMargin
```

<a id="sym-1585219"></a>

## UInputKeySelector::GetMargin

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 189 · function

```
const FMargin & UInputKeySelector::GetMargin() const
```

Границы Ctags · строки 189–192

```
191 Возвращает Margin
```

<a id="sym-1585220"></a>

## UInputKeySelector::GetPaletteCategory

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 196 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FText UInputKeySelector::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Advanced", "Advanced". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает LOCTEXT("Advanced", "Advanced")
```

<a id="sym-1585221"></a>

## UInputKeySelector::SynchronizeProperties

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 203 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UInputKeySelector::SynchronizeProperties()
```

AST · строки 203–221

```
205 Вызывает Super::SynchronizeProperties()
207 Если (!MyInputKeySelector.IsValid())
209   Завершает вызов без значения
212 Вызывает MyInputKeySelector->SetSelectedKey( SelectedKey )
213 Вызывает MyInputKeySelector->SetMargin( Margin )
214 Вызывает MyInputKeySelector->SetButtonStyle( &WidgetStyle )
215 Вызывает MyInputKeySelector->SetTextStyle( &TextStyle )
216 Вызывает MyInputKeySelector->SetKeySelectionText( KeySelectionText )
217 Вызывает MyInputKeySelector->SetNoKeySpecifiedText(NoKeySpecifiedText)
218 Вызывает MyInputKeySelector->SetAllowModifierKeys( bAllowModifierKeys )
219 Вызывает MyInputKeySelector->SetAllowGamepadKeys(bAllowGamepadKeys)
220 Вызывает MyInputKeySelector->SetEscapeKeys(EscapeKeys)
```

<a id="sym-1585222"></a>

## UInputKeySelector::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 223 · function

```
void UInputKeySelector::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 223–228

```
225 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
227 Вызывает MyInputKeySelector.Reset()
```

<a id="sym-1585223"></a>

## UInputKeySelector::RebuildWidget

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 230 · function

```
TSharedRef<SWidget> UInputKeySelector::RebuildWidget()
```

AST · строки 230–245

```
232 Записывает в MyInputKeySelector значение SNew(SInputKeySelector) .SelectedKey(SelectedKey) .Margin(Margin) .ButtonStyle(&WidgetStyle) .TextStyle(&TextStyle) .KeySelectionText(KeySelectionText) .NoKeySpecifiedText(NoKeySpecifiedText) .AllowModifierKeys(bAllowModifierKeys) .AllowGamepadKeys(bAllowGamepadKeys) .EscapeKeys(EscapeKeys) .OnKeySelected( BIND_UOBJECT_DELEGATE( SInputKeySelector::FOnKeySelected, HandleKeySelected ) ) .OnIsSelectingKeyChanged( BIND_UOBJECT_DELEGATE( SInputKeySelector::FOnIsSelectingKeyChanged, HandleIsSelectingKeyChanged ) )
244 Возвращает MyInputKeySelector.ToSharedRef()
```

<a id="sym-1585224"></a>

## UInputKeySelector::HandleKeySelected

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 247 · function

```
void UInputKeySelector::HandleKeySelected(const FInputChord & InSelectedKey)
```

AST · строки 247–252

```
249 Записывает в SelectedKey значение InSelectedKey
250 Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::SelectedKey)
251 Вызывает OnKeySelected.Broadcast(SelectedKey)
```

<a id="sym-1585225"></a>

## UInputKeySelector::HandleIsSelectingKeyChanged

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 255 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UInputKeySelector::HandleIsSelectingKeyChanged()
```

Передаёт управление OnIsSelectingKeyChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает OnIsSelectingKeyChanged.Broadcast()
```

<a id="sym-1585226"></a>

## UInputKeySelector::SetTextBlockVisibility

Source/Runtime/UMG/Private/Components/InputKeySelector.cpp, строка 260 · function

```
void UInputKeySelector::SetTextBlockVisibility(const ESlateVisibility InVisibility)
```

AST · строки 260–267

```
262 Если (MyInputKeySelector.IsValid())
264   Объявляет — EVisibility SlateVisibility = UWidget::ConvertSerializedVisibilityToRuntime(InVisibility);
265   Вызывает MyInputKeySelector->SetTextBlockVisibility(SlateVisibility)
```

<a id="sym-1585227"></a>

## UInvalidationBox::UInvalidationBox

Source/Runtime/UMG/Private/Components/InvalidationBox.cpp, строка 15 · function

```
UInvalidationBox::UInvalidationBox(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–22

```
16 Инициализирует — : Super(ObjectInitializer)
18 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bCanCache = true;
20 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible);
```

<a id="sym-1585228"></a>

## UInvalidationBox::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/InvalidationBox.cpp, строка 24 · function

```
void UInvalidationBox::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 24–29

```
26 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
28 Вызывает MyInvalidationPanel.Reset()
```

<a id="sym-1585229"></a>

## UInvalidationBox::RebuildWidget

Source/Runtime/UMG/Private/Components/InvalidationBox.cpp, строка 31 · function

```
TSharedRef<SWidget> UInvalidationBox::RebuildWidget()
```

AST с фрагментами · строки 31–48

```
33 Обновляет MyInvalidationPanel операцией = SNew(SInvalidationPanel) #if с !UE_BUILD_SHIPPING .DebugName(GetPathName())
39 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyInvalidationPanel->SetCanCache(IsDesignTime() ? false : bCanCache);
41 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if ( GetChildrenCount() > 0 )
44 Вызывает MyInvalidationPanel->SetContent(GetContentSlot()->Content ? GetContentSlot()->Content->TakeWidget() : SNullWidget::NullWidget)
47 Возвращает MyInvalidationPanel.ToSharedRef()
```

<a id="sym-1585230"></a>

## UInvalidationBox::OnSlotAdded

Source/Runtime/UMG/Private/Components/InvalidationBox.cpp, строка 50 · function

```
void UInvalidationBox::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 50–57

```
53 Если ( MyInvalidationPanel.IsValid() )
55   Вызывает MyInvalidationPanel->SetContent(InSlot->Content ? InSlot->Content->TakeWidget() : SNullWidget::NullWidget)
```

<a id="sym-1585231"></a>

## UInvalidationBox::OnSlotRemoved

Source/Runtime/UMG/Private/Components/InvalidationBox.cpp, строка 59 · function

```
void UInvalidationBox::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 59–66

```
62 Если ( MyInvalidationPanel.IsValid() )
64   Вызывает MyInvalidationPanel->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1585232"></a>

## UInvalidationBox::InvalidateCache

Source/Runtime/UMG/Private/Components/InvalidationBox.cpp, строка 68 · function

```
void UInvalidationBox::InvalidateCache()
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-1585233"></a>

## UInvalidationBox::GetCanCache

Source/Runtime/UMG/Private/Components/InvalidationBox.cpp, строка 73 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UInvalidationBox::GetCanCache() const
```

AST · строки 73–81

```
75 Если ( MyInvalidationPanel.IsValid() )
77   Возвращает MyInvalidationPanel->GetCanCache()
80 Возвращает bCanCache
```

<a id="sym-1585234"></a>

## UInvalidationBox::SetCanCache

Source/Runtime/UMG/Private/Components/InvalidationBox.cpp, строка 83 · function

```
void UInvalidationBox::SetCanCache(bool CanCache)
```

AST · строки 83–90

```
85 Записывает в bCanCache значение CanCache
86 Если ( MyInvalidationPanel.IsValid() )
88   Возвращает MyInvalidationPanel->SetCanCache(bCanCache)
```

<a id="sym-1585235"></a>

## UInvalidationBox::GetPaletteCategory

Source/Runtime/UMG/Private/Components/InvalidationBox.cpp, строка 95 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FText UInvalidationBox::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Optimization", "Optimization". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает LOCTEXT("Optimization", "Optimization")
```

<a id="sym-1585236"></a>

## UListView::UListView

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 21 · function

```
UListView::UListView(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–35

```
22 Инициализирует — : Super(ObjectInitializer) , Orientation(EOrientation::Orient_Vertical)
25 Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetListViewStyle()
26 Записывает в ScrollBarStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetScrollBarStyle()
28 Ветка препроцессора — #if WITH_EDITOR
29   Если (IsEditorWidget())
31     Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetListViewStyle()
32     Записывает в ScrollBarStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetScrollBarStyle()
```

<a id="sym-1585237"></a>

## UListView::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 37 · function

```
void UListView::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 37–42

```
39 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
41 Вызывает MyListView.Reset()
```

<a id="sym-1585238"></a>

## UListView::OnRefreshDesignerItems

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 45 · function

```
void UListView::OnRefreshDesignerItems()
```

AST · строки 45–48

```
47 Вызывает RefreshDesignerItems<TObjectPtr<UObject>>(ListItems, [this] () {return NewObject<UListViewDesignerPreviewItem>(this); })
```

<a id="sym-1585239"></a>

## UListView::OnRefreshDesignerItems::__anon917bb9d70102

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 47 · function

```
UListView::OnRefreshDesignerItems::__anon917bb9d70102()
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — [this]
47 Возвращает NewObject<UListViewDesignerPreviewItem>(this)
```

<a id="sym-1585240"></a>

## UListView::AddItem

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 51 · function

```
void UListView::AddItem(UObject * Item)
```

AST · строки 51–70

```
53 Если (Item == nullptr)
55   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot add null item into ListView."), ELogVerbosity::Warning, "NullListViewItem")
56   Завершает вызов без значения
59 Если (ListItems.Contains(Item))
61   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot add duplicate item into ListView."), ELogVerbosity::Warning, "DuplicateListViewItem")
62   Завершает вызов без значения
65 Вызывает ListItems.Add(Item)
67 Вызывает OnItemsChanged({ Item }, {})
69 Вызывает RequestRefresh()
```

<a id="sym-1585241"></a>

## UListView::AddItemAt

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 72 · function

```
void UListView::AddItemAt(UObject * Item,int32 Index)
```

AST · строки 72–93

```
74 Если (Item == nullptr)
76   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot add null item into ListView."), ELogVerbosity::Warning, "NullListViewItem")
77   Завершает вызов без значения
80 Если (ListItems.Contains(Item))
82   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot add duplicate item into ListView."), ELogVerbosity::Warning, "DuplicateListViewItem")
83   Завершает вызов без значения
87 Записывает в Index значение FMath::Clamp(Index, 0, ListItems.Num())
88 Вызывает ListItems.Insert(Item, Index)
90 Вызывает OnItemsChanged({ Item }, {})
92 Вызывает RequestRefresh()
```

<a id="sym-1585242"></a>

## UListView::AddItems

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 95 · function

```
void UListView::AddItems(const TArray<UObject * > & Items)
```

AST · строки 95–110

```
97 Вызывает ListItems.Reserve(ListItems.Num() + Items.Num())
99 Перебор — for (UObject* Item : Items)
101   Если (Item != nullptr)
103     Вызывает ListItems.Add(Item)
107 Вызывает OnItemsChanged(Items, {})
109 Вызывает RequestRefresh()
```

<a id="sym-1585243"></a>

## UListView::AddItemsAt

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 112 · function

```
void UListView::AddItemsAt(const TArray<UObject * > & Items,int32 Index)
```

AST · строки 112–132

```
114 Вызывает ListItems.Reserve(ListItems.Num() + Items.Num())
117 Записывает в Index значение FMath::Clamp(Index, 0, ListItems.Num())
119 Объявляет — int32 Offset = 0;
120 Перебор — for (UObject* Item : Items)
122   Если (Item != nullptr)
124     Вызывает ListItems.Insert(Item, Index + Offset)
125     Операция — ++Offset
129 Вызывает OnItemsChanged(Items, {})
131 Вызывает RequestRefresh()
```

<a id="sym-1585244"></a>

## UListView::RemoveItem

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 134 · function

```
void UListView::RemoveItem(UObject * Item)
```

AST · строки 134–146

```
136 Если (Item == nullptr)
138   Завершает вызов без значения
141 Вызывает ListItems.Remove(Item)
143 Вызывает OnItemsChanged({}, { Item })
145 Вызывает RequestRefresh()
```

<a id="sym-1585245"></a>

## UListView::RemoveItems

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 148 · function

```
void UListView::RemoveItems(const TArray<UObject * > & Items)
```

AST · строки 148–161

```
150 Перебор — for (UObject* Item : Items)
152   Если (Item)
154     Вызывает ListItems.Remove(Item)
158 Вызывает OnItemsChanged({}, Items)
160 Вызывает RequestRefresh()
```

<a id="sym-1585246"></a>

## UListView::GetItemAt

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 163 · function

```
UObject * UListView::GetItemAt(int32 Index) const
```

AST · строки 163–166

```
165 Возвращает ListItems.IsValidIndex(Index) ? ListItems[Index] : nullptr
```

<a id="sym-1585247"></a>

## UListView::GetNumItems

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 168 · function

```
int32 UListView::GetNumItems() const
```

Возвращает результат ListItems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает ListItems.Num()
```

<a id="sym-1585248"></a>

## UListView::GetIndexForItem

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 173 · function

```
int32 UListView::GetIndexForItem(const UObject * Item) const
```

Возвращает результат ListItems.IndexOfByKey с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает ListItems.IndexOfByKey(Item)
```

<a id="sym-1585249"></a>

## UListView::ClearListItems

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 178 · function

```
void UListView::ClearListItems()
```

AST · строки 178–188

```
180 Объявляет — const TArray<UObject*> Added;
181 Объявляет — const TArray<UObject*> Removed = MoveTemp(ListItems);
183 Вызывает ListItems.Reset()
185 Вызывает OnItemsChanged(Added, Removed)
187 Вызывает RequestRefresh()
```

<a id="sym-1585250"></a>

## UListView::SetSelectionMode

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 190 · function

```
void UListView::SetSelectionMode(TEnumAsByte<ESelectionMode::Type> InSelectionMode)
```

AST · строки 190–197

```
192 Записывает в SelectionMode значение InSelectionMode
193 Если (MyListView)
195   Вызывает MyListView->SetSelectionMode(InSelectionMode)
```

<a id="sym-1585251"></a>

## UListView::SetScrollIntoViewAlignment

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 199 · function

```
void UListView::SetScrollIntoViewAlignment(EScrollIntoViewAlignment NewScrollIntoViewAlignment)
```

AST · строки 199–206

```
201 Записывает в ScrollIntoViewAlignment значение NewScrollIntoViewAlignment
202 Если (MyListView)
204   Вызывает MyListView->SetScrollIntoViewAlignment(NewScrollIntoViewAlignment)
```

<a id="sym-1585252"></a>

## UListView::SetEnableProximateEntryNavigation

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 208 · function

```
void UListView::SetEnableProximateEntryNavigation(bool bNewValue)
```

AST · строки 208–215

```
210 Записывает в bEnableProximateEntryNavigation значение bNewValue
211 Если (MyListView.IsValid())
213   Вызывает MyListView->SetEnableProximateEntryNavigation(bNewValue)
```

<a id="sym-1585253"></a>

## UListView::SetScrollBarPadding

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 217 · function

```
void UListView::SetScrollBarPadding(const FMargin & InScrollBarPadding)
```

AST · строки 217–224

```
219 Записывает в ScrollBarPadding значение InScrollBarPadding
220 Если (MyListView.IsValid())
222   Вызывает MyListView->SetScrollbarPadding(ScrollBarPadding)
```

<a id="sym-1585254"></a>

## UListView::BP_GetNumItemsSelected

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 226 · function

```
int32 UListView::BP_GetNumItemsSelected() const
```

Возвращает результат GetNumItemsSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает GetNumItemsSelected()
```

<a id="sym-1585255"></a>

## UListView::BP_SetListItems

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 231 · function

```
void UListView::BP_SetListItems(const TArray<UObject * > & InListItems)
```

Передаёт управление SetListItems с аргументами InListItems. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает SetListItems(InListItems)
```

<a id="sym-1585256"></a>

## UListView::BP_GetSelectedItem

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 236 · function

```
UObject * UListView::BP_GetSelectedItem() const
```

Возвращает результат GetSelectedItem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает GetSelectedItem()
```

<a id="sym-1585257"></a>

## UListView::HandleOnEntryInitializedInternal

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 241 · function

```
void UListView::HandleOnEntryInitializedInternal(UObject * Item,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 241–244

```
243 Вызывает BP_OnEntryInitialized.Broadcast(Item, GetEntryWidgetFromItem(Item))
```

<a id="sym-1585258"></a>

## UListView::BP_GetSelectedItems

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 246 · function

```
bool UListView::BP_GetSelectedItems(TArray<UObject * > & Items) const
```

AST · строки 246–249

```
248 Возвращает GetSelectedItems(Items) > 0
```

<a id="sym-1585259"></a>

## UListView::BP_IsItemVisible

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 251 · function

```
bool UListView::BP_IsItemVisible(UObject * Item) const
```

Возвращает результат IsItemVisible с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает IsItemVisible(Item)
```

<a id="sym-1585260"></a>

## UListView::BP_NavigateToItem

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 256 · function

```
void UListView::BP_NavigateToItem(UObject * Item)
```

AST · строки 256–262

```
258 Если (Item)
260   Вызывает RequestNavigateToItem(Item)
```

<a id="sym-1585261"></a>

## UListView::NavigateToIndex

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 264 · function

```
void UListView::NavigateToIndex(int32 Index)
```

AST · строки 264–267

```
266 Вызывает RequestNavigateToItem(GetItemAt(Index))
```

<a id="sym-1585262"></a>

## UListView::BP_ScrollItemIntoView

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 269 · function

```
void UListView::BP_ScrollItemIntoView(UObject * Item)
```

AST · строки 269–275

```
271 Если (Item)
273   Вызывает RequestScrollItemIntoView(Item)
```

<a id="sym-1585263"></a>

## UListView::ScrollIndexIntoView

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 277 · function

```
void UListView::ScrollIndexIntoView(int32 Index)
```

AST · строки 277–280

```
279 Вызывает BP_ScrollItemIntoView(GetItemAt(Index))
```

<a id="sym-1585264"></a>

## UListView::BP_CancelScrollIntoView

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 282 · function

```
void UListView::BP_CancelScrollIntoView()
```

AST · строки 282–288

```
284 Если (MyListView.IsValid())
286   Вызывает MyListView->CancelScrollIntoView()
```

<a id="sym-1585265"></a>

## UListView::IsRefreshPending

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 290 · function

```
bool UListView::IsRefreshPending() const
```

AST · строки 290–297

```
292 Если (MyListView.IsValid())
294   Возвращает MyListView->IsPendingRefresh()
296 Возвращает false
```

<a id="sym-1585266"></a>

## UListView::BP_SetSelectedItem

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 299 · function

```
void UListView::BP_SetSelectedItem(UObject * Item)
```

AST · строки 299–305

```
301 Если (MyListView.IsValid())
303   Вызывает MyListView->SetSelection(Item, ESelectInfo::Direct)
```

<a id="sym-1585267"></a>

## UListView::SetSelectedItem

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 307 · function

```
void UListView::SetSelectedItem(const UObject * Item)
```

AST · строки 307–310

```
309 Вызывает ITypedUMGListView<UObject*>::SetSelectedItem(const_cast<UObject*>(Item))
```

<a id="sym-1585268"></a>

## UListView::SetSelectedIndex

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 312 · function

```
void UListView::SetSelectedIndex(int32 Index)
```

AST · строки 312–315

```
314 Вызывает SetSelectedItem(GetItemAt(Index))
```

<a id="sym-1585269"></a>

## UListView::BP_SetItemSelection

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 317 · function

```
void UListView::BP_SetItemSelection(UObject * Item,bool bSelected)
```

Передаёт управление SetItemSelection с аргументами Item, bSelected. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает SetItemSelection(Item, bSelected)
```

<a id="sym-1585270"></a>

## UListView::BP_ClearSelection

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 322 · function

```
void UListView::BP_ClearSelection()
```

Передаёт управление ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает ClearSelection()
```

<a id="sym-1585271"></a>

## UListView::OnItemsChanged

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 327 · function

```
void UListView::OnItemsChanged(const TArray<UObject * > & AddedItems,const TArray<UObject * > & RemovedItems)
```

AST · строки 327–352

```
332 Перебор — for (UObject* AddedItem : AddedItems)
334   Если (AActor* AddedActor = Cast<AActor>(AddedItem))
336     Вызывает AddedActor->OnEndPlay.AddDynamic(this, &UListView::OnListItemEndPlayed)
338   Иначе
338     Если (AActor* AddedItemOuterActor = AddedItem ? AddedItem->GetTypedOuter<AActor>() : nullptr)
342       Вызывает AddedItemOuterActor->OnEndPlay.AddUniqueDynamic(this, &UListView::OnListItemOuterEndPlayed)
345 Перебор — for (UObject* RemovedItem : RemovedItems)
347   Если (AActor* RemovedActor = Cast<AActor>(RemovedItem))
349     Вызывает RemovedActor->OnEndPlay.RemoveDynamic(this, &UListView::OnListItemEndPlayed)
```

<a id="sym-1585272"></a>

## UListView::OnListItemEndPlayed

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 354 · function

```
void UListView::OnListItemEndPlayed(AActor * Item,EEndPlayReason::Type EndPlayReason)
```

Передаёт управление RemoveItem с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает RemoveItem(Item)
```

<a id="sym-1585273"></a>

## UListView::OnListItemOuterEndPlayed

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 359 · function

```
void UListView::OnListItemOuterEndPlayed(AActor * ItemOuter,EEndPlayReason::Type EndPlayReason)
```

AST · строки 359–369

```
361 Цикл — for (int32 ItemIndex = ListItems.Num() - 1; ItemIndex >= 0; --ItemIndex)
363   Объявляет — UObject* Item = ListItems[ItemIndex];
364   Если (Item->IsIn(ItemOuter))
366     Вызывает RemoveItem(Item)
```

<a id="sym-1585274"></a>

## UListView::RebuildListWidget

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 371 · function

```
TSharedRef<STableViewBase> UListView::RebuildListWidget()
```

AST · строки 371–374

```
373 Возвращает ConstructListView<SListView>()
```

<a id="sym-1585275"></a>

## UListView::HandleListEntryHovered

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 376 · function

```
void UListView::HandleListEntryHovered(UUserWidget & EntryWidget)
```

AST · строки 376–383

```
378 Если (const TObjectPtrWrapTypeOf<UObject*>* ListItem = ItemFromEntryWidget(EntryWidget))
380   Вызывает OnItemIsHoveredChanged().Broadcast(*ListItem, true)
381   Вызывает BP_OnItemIsHoveredChanged.Broadcast(*ListItem, true)
```

<a id="sym-1585276"></a>

## UListView::HandleListEntryUnhovered

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 385 · function

```
void UListView::HandleListEntryUnhovered(UUserWidget & EntryWidget)
```

AST · строки 385–392

```
387 Если (const TObjectPtrWrapTypeOf<UObject*>* ListItem = ItemFromEntryWidget(EntryWidget))
389   Вызывает OnItemIsHoveredChanged().Broadcast(*ListItem, false)
390   Вызывает BP_OnItemIsHoveredChanged.Broadcast(*ListItem, false)
```

<a id="sym-1585277"></a>

## UListView::HandleListEntryDragDetected

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 394 · function

```
UDragDropOperation * UListView::HandleListEntryDragDetected(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent,UUserWidget & EntryWidget)
```

AST · строки 394–410

```
396 Если (bAllowDragging)
398   Если (const TObjectPtrWrapTypeOf<UObject*>* ListItem = ItemFromEntryWidget(EntryWidget))
400     Вызывает OnItemDragDetected().Broadcast(*ListItem)
401     Вызывает BP_OnItemDragDetected.Broadcast(*ListItem, MyGeometry)
403     Записывает в bIsDragging значение true
404     Вызывает BP_OnListViewDraggingStateChanged.Broadcast(bIsDragging)
405     Возвращает CreateDragDropOperation(*ListItem)
409 Возвращает nullptr
```

<a id="sym-1585278"></a>

## UListView::HandleListEntryCanAcceptDrop

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 412 · function

```
TOptional<EItemDropZone> UListView::HandleListEntryCanAcceptDrop(const FDragDropEvent & DropEvent,EItemDropZone DropZone,UUserWidget & EntryWidget)
```

AST · строки 412–427

```
414 Объявляет — TSharedPtr<FUMGDragDropOp> NativeOp = DropEvent.GetOperationAs<FUMGDragDropOp>();
415 Если (NativeOp.IsValid())
417   Если (OnItemCanAcceptDrop().IsBound())
419     Если (const TObjectPtrWrapTypeOf<UObject*>* ListItem = ItemFromEntryWidget(EntryWidget))
421       Вызывает OnItemCanAcceptDrop().Broadcast(*ListItem, true)
424   Возвращает DropZone
426 Возвращает NullOpt
```

<a id="sym-1585279"></a>

## UListView::HandleListEntryAcceptDrop

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 429 · function

```
FReply UListView::HandleListEntryAcceptDrop(const FDragDropEvent & DropEvent,EItemDropZone DropZone,UUserWidget & EntryWidget)
```

AST · строки 429–446

```
431 Записывает в bIsDragging значение false
432 Вызывает BP_OnListViewDraggingStateChanged.Broadcast(bIsDragging)
434 Объявляет — TSharedPtr<FUMGDragDropOp> NativeOp = DropEvent.GetOperationAs<FUMGDragDropOp>();
435 Объявляет — const TObjectPtrWrapTypeOf<UObject*>* ListItem = ItemFromEntryWidget(EntryWidget);
436 Если (NativeOp.IsValid())
438   Если (ListItem)
440     Вызывает BP_OnItemAcceptDrop.Broadcast(*ListItem, UDragDropOperation::ConvertSlateDropZoneToUMG(DropZone), NativeOp.Get()->GetOperation())
441     Вызывает OnItemAcceptDrop().Broadcast(*ListItem)
443   Возвращает FReply::Handled().EndDragDrop()
445 Возвращает FReply::Unhandled()
```

<a id="sym-1585280"></a>

## UListView::HandleListEntryDragEnter

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 448 · function

```
void UListView::HandleListEntryDragEnter(const FDragDropEvent & DragDropEvent,UUserWidget & EntryWidget)
```

AST · строки 448–459

```
450 Объявляет — TSharedPtr<FUMGDragDropOp> NativeOp = DragDropEvent.GetOperationAs<FUMGDragDropOp>();
451 Если (NativeOp.IsValid())
453   Если (const TObjectPtrWrapTypeOf<UObject*>* ListItem = ItemFromEntryWidget(EntryWidget))
455     Вызывает BP_OnItemDragEnter.Broadcast(*ListItem, NativeOp->GetOperation())
456     Вызывает OnItemDragEnter().Broadcast(*ListItem)
```

<a id="sym-1585281"></a>

## UListView::HandleListEntryDragLeave

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 461 · function

```
void UListView::HandleListEntryDragLeave(const FDragDropEvent & DragDropEvent,UUserWidget & EntryWidget)
```

AST · строки 461–472

```
463 Объявляет — TSharedPtr<FUMGDragDropOp> NativeOp = DragDropEvent.GetOperationAs<FUMGDragDropOp>();
464 Если (NativeOp.IsValid())
466   Если (const TObjectPtrWrapTypeOf<UObject*>* ListItem = ItemFromEntryWidget(EntryWidget))
468     Вызывает BP_OnItemDragLeave.Broadcast(*ListItem, NativeOp->GetOperation())
469     Вызывает OnItemDragLeave().Broadcast(*ListItem)
```

<a id="sym-1585282"></a>

## UListView::HandleListEntryDragCancelled

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 474 · function

```
void UListView::HandleListEntryDragCancelled(const FDragDropEvent & DragDropEvent)
```

AST · строки 474–485

```
476 Записывает в bIsDragging значение false
477 Вызывает BP_OnListViewDraggingStateChanged.Broadcast(bIsDragging)
479 Объявляет — TSharedPtr<FUMGDragDropOp> NativeOp = DragDropEvent.GetOperationAs<FUMGDragDropOp>();
480 Если (NativeOp.IsValid())
482   Вызывает OnItemDragCancelled().Broadcast(DragDropEvent)
483   Вызывает BP_OnItemDragCancelled.Broadcast(NativeOp->GetOperation())
```

<a id="sym-1585283"></a>

## UListView::GetDesiredEntryPadding

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 487 · function

```
FMargin UListView::GetDesiredEntryPadding(UObject * Item) const
```

AST · строки 487–504

```
489 Если (ListItems.Num() > 0 && ListItems[0] != Item)
491   Если (Orientation == EOrientation::Orient_Horizontal)
494     Возвращает FMargin(HorizontalEntrySpacing, 0.f, 0.0f, 0.f)
496   Иначе
499     Возвращает FMargin(0.f, VerticalEntrySpacing, 0.f, 0.f)
503 Возвращает FMargin(0.f)
```

<a id="sym-1585284"></a>

## UListView::OnGenerateEntryWidgetInternal

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 506 · function

```
UUserWidget & UListView::OnGenerateEntryWidgetInternal(UObject * Item,TSubclassOf<UUserWidget> DesiredEntryClass,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат GenerateTypedEntry с аргументами DesiredEntryClass, OwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 506–509

```
508 Возвращает GenerateTypedEntry(DesiredEntryClass, OwnerTable)
```

<a id="sym-1585285"></a>

## UListView::GetListObjectFromEntry

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 511 · function

```
UObject * UListView::GetListObjectFromEntry(UUserWidget & EntryWidget)
```

AST · строки 511–515

```
513 Объявляет — const TObjectPtrWrapTypeOf<UObject*>* Item = ITypedUMGListView::ItemFromEntryWidget(EntryWidget);
514 Возвращает Item ? *Item : nullptr
```

<a id="sym-1585286"></a>

## UListView::OnItemClickedInternal

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 517 · function

```
void UListView::OnItemClickedInternal(UObject * ListItem)
```

AST · строки 517–521

```
519 Вызывает ITypedUMGListView::OnItemClickedInternal(ListItem)
520 Вызывает BP_OnItemClicked.Broadcast(ListItem)
```

<a id="sym-1585287"></a>

## UListView::OnItemDoubleClickedInternal

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 523 · function

```
void UListView::OnItemDoubleClickedInternal(UObject * ListItem)
```

AST · строки 523–527

```
525 Вызывает ITypedUMGListView::OnItemDoubleClickedInternal(ListItem)
526 Вызывает BP_OnItemDoubleClicked.Broadcast(ListItem)
```

<a id="sym-1585288"></a>

## UListView::OnSelectionChangedInternal

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 529 · function

```
void UListView::OnSelectionChangedInternal(UObject * FirstSelectedItem)
```

AST · строки 529–533

```
531 Вызывает ITypedUMGListView::OnSelectionChangedInternal(FirstSelectedItem)
532 Вызывает BP_OnItemSelectionChanged.Broadcast(FirstSelectedItem, FirstSelectedItem != nullptr)
```

<a id="sym-1585289"></a>

## UListView::OnItemScrolledIntoViewInternal

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 535 · function

```
void UListView::OnItemScrolledIntoViewInternal(UObject * ListItem,UUserWidget & EntryWidget)
```

AST · строки 535–539

```
537 Вызывает ITypedUMGListView::OnItemScrolledIntoViewInternal(ListItem, EntryWidget)
538 Вызывает BP_OnItemScrolledIntoView.Broadcast(ListItem, &EntryWidget)
```

<a id="sym-1585290"></a>

## UListView::OnListViewScrolledInternal

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 541 · function

```
void UListView::OnListViewScrolledInternal(float ItemOffset,float DistanceRemaining)
```

AST · строки 541–545

```
543 Вызывает ITypedUMGListView::OnListViewScrolledInternal(ItemOffset, DistanceRemaining)
544 Вызывает BP_OnListViewScrolled.Broadcast(ItemOffset, DistanceRemaining)
```

<a id="sym-1585291"></a>

## UListView::OnListViewFinishedScrollingInternal

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 547 · function

```
void UListView::OnListViewFinishedScrollingInternal()
```

AST · строки 547–551

```
549 Вызывает ITypedUMGListView::OnListViewFinishedScrollingInternal()
550 Вызывает BP_OnListViewFinishedScrolling.Broadcast()
```

<a id="sym-1585292"></a>

## UListView::OnListViewTouchStartInternal

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 553 · function

```
void UListView::OnListViewTouchStartInternal()
```

AST · строки 553–557

```
555 Вызывает ITypedUMGListView::OnListViewTouchStartInternal()
556 Вызывает BP_OnListViewTouchStart.Broadcast()
```

<a id="sym-1585293"></a>

## UListView::OnListViewTouchMoveInternal

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 559 · function

```
void UListView::OnListViewTouchMoveInternal()
```

AST · строки 559–563

```
561 Вызывает ITypedUMGListView::OnListViewTouchMoveInternal()
562 Вызывает BP_OnListViewTouchMove.Broadcast()
```

<a id="sym-1585294"></a>

## UListView::OnListViewTouchEndInternal

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 565 · function

```
void UListView::OnListViewTouchEndInternal()
```

AST · строки 565–569

```
567 Вызывает ITypedUMGListView::OnListViewTouchEndInternal()
568 Вызывает BP_OnListViewTouchEnd.Broadcast()
```

<a id="sym-1585295"></a>

## UListView::OnIsSelectableOrNavigableInternal

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 571 · function

```
bool UListView::OnIsSelectableOrNavigableInternal(UObject * FirstSelectedItem)
```

AST · строки 571–574

```
573 Возвращает BP_OnIsItemSelectableOrNavigable.IsBound() ? BP_OnIsItemSelectableOrNavigable.Execute(FirstSelectedItem) : ITypedUMGListView::OnIsSelectableOrNavigableInternal(FirstSelectedItem)
```

<a id="sym-1585296"></a>

## UListView::SetReturnFocusToSelection

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 576 · function

```
void UListView::SetReturnFocusToSelection(bool bEnabled)
```

AST · строки 576–583

```
578 Записывает в bReturnFocusToSelection значение bEnabled
579 Если (MyListView.IsValid())
581   Вызывает MyListView->SetReturnFocusToSelection(bEnabled)
```

<a id="sym-1585297"></a>

## UListView::SetVerticalEntrySpacing

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 585 · function

```
void UListView::SetVerticalEntrySpacing(float InVerticalEntrySpacing)
```

AST · строки 585–592

```
587 Если (VerticalEntrySpacing != InVerticalEntrySpacing)
589   Записывает в VerticalEntrySpacing значение InVerticalEntrySpacing
590   Вызывает RequestRefresh()
```

<a id="sym-1585298"></a>

## UListView::SetHorizontalEntrySpacing

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 594 · function

```
void UListView::SetHorizontalEntrySpacing(float InHorizontalEntrySpacing)
```

AST · строки 594–601

```
596 Если (HorizontalEntrySpacing != InHorizontalEntrySpacing)
598   Записывает в HorizontalEntrySpacing значение InHorizontalEntrySpacing
599   Вызывает RequestRefresh()
```

<a id="sym-1585299"></a>

## UListView::SetShadowBrushStyle

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 603 · function

```
void UListView::SetShadowBrushStyle(const FScrollBoxStyle & NewScrollBoxStyle)
```

Выполняет присваивание ShadowBrushStyle из NewScrollBoxStyle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 603–606

```
605 Записывает в ShadowBrushStyle значение NewScrollBoxStyle
```

<a id="sym-1585300"></a>

## UListView::GetShadowBrushStyle

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 608 · function

```
const FScrollBoxStyle & UListView::GetShadowBrushStyle() const
```

Границы Ctags · строки 608–611

```
610 Возвращает ShadowBrushStyle
```

<a id="sym-1585301"></a>

## UListView::InitHorizontalEntrySpacing

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 613 · function

```
void UListView::InitHorizontalEntrySpacing(float InHorizontalEntrySpacing)
```

Передаёт управление SetHorizontalEntrySpacing с аргументами InHorizontalEntrySpacing. Сам вызов записан как отдельная инструкция.

AST · строки 613–616

```
615 Вызывает SetHorizontalEntrySpacing(InHorizontalEntrySpacing)
```

<a id="sym-1585302"></a>

## UListView::InitVerticalEntrySpacing

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 618 · function

```
void UListView::InitVerticalEntrySpacing(float InVerticalEntrySpacing)
```

Передаёт управление SetVerticalEntrySpacing с аргументами InVerticalEntrySpacing. Сам вызов записан как отдельная инструкция.

AST · строки 618–621

```
620 Вызывает SetVerticalEntrySpacing(InVerticalEntrySpacing)
```

<a id="sym-1585303"></a>

## UListView::PostLoad

Source/Runtime/UMG/Private/Components/ListView.cpp, строка 623 · function

```
void UListView::PostLoad()
```

AST с фрагментами · строки 623–639

```
625 Вызывает Super::PostLoad()
627 Ветка препроцессора — #if WITH_EDITOR
628   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (EntrySpacing != 0.f)
632   Записывает в HorizontalEntrySpacing значение EntrySpacing
633   Записывает в VerticalEntrySpacing значение EntrySpacing
634   Записывает в EntrySpacing значение 0.f
637   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585304"></a>

## UListViewBase::UListViewBase

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 15 · function

```
UListViewBase::UListViewBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
16 Инициализирует — : Super(ObjectInitializer) , EntryWidgetPool(*this)
19 Записывает в bIsVariable значение true
20 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
```

<a id="sym-1585305"></a>

## UListViewBase::GetPaletteCategory

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 24 · function

```
const FText UListViewBase::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Lists", "Lists". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("Lists", "Lists")
```

<a id="sym-1585306"></a>

## UListViewBase::ValidateCompiledDefaults

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 29 · function

```
void UListViewBase::ValidateCompiledDefaults(IWidgetCompilerLog & CompileLog) const
```

AST · строки 29–39

```
31 Если (!EntryWidgetClass)
33   Вызывает CompileLog.Error(FText::Format(LOCTEXT("Error_ListViewBase_MissingEntryClass", "{0} has no EntryWidgetClass specified - required for any UListViewBase to function."), FText::FromString(GetName())))
35 Иначе
35   Если (!EntryWidgetClass->ImplementsInterface(UUserListEntry::StaticClass()))
37     Вызывает CompileLog.Error(FText::Format(LOCTEXT("Error_ListViewBase_EntryClassNotImplementingInterface", "'{0}' has EntryWidgetClass property set to'{1}' and that Class doesn't implement User List Entry Interface - required for any UListViewBase to function."), FText::FromString(GetName()), FText::FromString(EntryWidgetClass->GetName())))
```

<a id="sym-1585307"></a>

## UListViewBase::RegenerateAllEntries

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 42 · function

```
void UListViewBase::RegenerateAllEntries()
```

AST · строки 42–53

```
44 Вызывает EntryWidgetPool.ReleaseAll()
45 Вызывает GeneratedEntriesToAnnounce.Reset()
47 Если (MyTableViewBase.IsValid())
49   Вызывает MyTableViewBase->RebuildList()
52 Вызывает CancelListViewDragDrop()
```

<a id="sym-1585308"></a>

## UListViewBase::ScrollToTop

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 55 · function

```
void UListViewBase::ScrollToTop()
```

AST · строки 55–61

```
57 Если (MyTableViewBase.IsValid())
59   Вызывает MyTableViewBase->ScrollToTop()
```

<a id="sym-1585309"></a>

## UListViewBase::ScrollToBottom

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 63 · function

```
void UListViewBase::ScrollToBottom()
```

AST · строки 63–69

```
65 Если (MyTableViewBase.IsValid())
67   Вызывает MyTableViewBase->ScrollToBottom()
```

<a id="sym-1585310"></a>

## UListViewBase::SetScrollOffset

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 71 · function

```
void UListViewBase::SetScrollOffset(const float InScrollOffset)
```

AST · строки 71–77

```
73 Если (MyTableViewBase.IsValid())
75   Вызывает MyTableViewBase->SetScrollOffset(InScrollOffset)
```

<a id="sym-1585311"></a>

## UListViewBase::EndInertialScrolling

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 79 · function

```
void UListViewBase::EndInertialScrolling()
```

AST · строки 79–85

```
81 Если (MyTableViewBase.IsValid())
83   Вызывает MyTableViewBase->EndInertialScrolling()
```

<a id="sym-1585312"></a>

## UListViewBase::SetWheelScrollMultiplier

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 87 · function

```
void UListViewBase::SetWheelScrollMultiplier(float NewWheelScrollMultiplier)
```

AST · строки 87–94

```
89 Записывает в WheelScrollMultiplier значение NewWheelScrollMultiplier
90 Если (MyTableViewBase)
92   Вызывает MyTableViewBase->SetWheelScrollMultiplier(GetGlobalScrollAmount() * NewWheelScrollMultiplier)
```

<a id="sym-1585313"></a>

## UListViewBase::SetScrollbarVisibility

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 96 · function

```
void UListViewBase::SetScrollbarVisibility(ESlateVisibility InVisibility)
```

AST · строки 96–102

```
98 Если (MyTableViewBase)
100   Вызывает MyTableViewBase->SetScrollbarVisibility(UWidget::ConvertSerializedVisibilityToRuntime(InVisibility))
```

<a id="sym-1585314"></a>

## UListViewBase::GetScrollbarVisibility

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 104 · function

```
ESlateVisibility UListViewBase::GetScrollbarVisibility() const
```

AST · строки 104–112

```
106 Если (MyTableViewBase)
108   Возвращает UWidget::ConvertRuntimeToSerializedVisibility(MyTableViewBase->GetScrollbarVisibility())
111 Возвращает ESlateVisibility::Collapsed
```

<a id="sym-1585315"></a>

## UListViewBase::SetAllowOverScroll

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 114 · function

```
void UListViewBase::SetAllowOverScroll(bool NewAllowOverscroll)
```

AST · строки 114–121

```
116 Если (MyTableViewBase)
118   Записывает в AllowOverscroll значение NewAllowOverscroll
119   Вызывает MyTableViewBase->SetAllowOverscroll(AllowOverscroll ? EAllowOverscroll::Yes : EAllowOverscroll::No)
```

<a id="sym-1585316"></a>

## UListViewBase::SetIsPointerScrollingEnabled

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 123 · function

```
void UListViewBase::SetIsPointerScrollingEnabled(bool bInIsPointerScrollingEnabled)
```

AST · строки 123–130

```
125 Записывает в bIsPointerScrollingEnabled значение bInIsPointerScrollingEnabled
126 Если (MyTableViewBase)
128   Вызывает MyTableViewBase->SetIsPointerScrollingEnabled(bInIsPointerScrollingEnabled)
```

<a id="sym-1585317"></a>

## UListViewBase::SetIsTouchScrollingEnabled

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 132 · function

```
void UListViewBase::SetIsTouchScrollingEnabled(bool bInIsTouchScrollingEnabled)
```

AST · строки 132–139

```
134 Записывает в bEnableTouchScrolling значение bInIsTouchScrollingEnabled
135 Если (MyTableViewBase)
137   Вызывает MyTableViewBase->SetIsTouchScrollingEnabled(bInIsTouchScrollingEnabled)
```

<a id="sym-1585318"></a>

## UListViewBase::SetIsGamepadScrollingEnabled

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 141 · function

```
void UListViewBase::SetIsGamepadScrollingEnabled(bool bInIsGamepadScrollingEnabled)
```

AST · строки 141–148

```
143 Записывает в bIsGamepadScrollingEnabled значение bInIsGamepadScrollingEnabled
144 Если (MyTableViewBase)
146   Вызывает MyTableViewBase->SetIsGamepadScrollingEnabled(bInIsGamepadScrollingEnabled)
```

<a id="sym-1585319"></a>

## UListViewBase::CancelListViewDragDrop

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 150 · function

```
void UListViewBase::CancelListViewDragDrop()
```

AST · строки 150–160

```
152 Если (bIsDragging)
154   Записывает в bIsDragging значение false
155   Если (FSlateApplication::Get().IsDragDropping())
157     Вызывает FSlateApplication::Get().CancelDragDrop()
```

<a id="sym-1585320"></a>

## UListViewBase::CreateDragDropOperation

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 162 · function

```
UDragDropOperation * UListViewBase::CreateDragDropOperation(UObject * Item)
```

AST · строки 162–184

```
164 Если (DragDropOperationClass)
166   Объявляет — UDragDropOperation* Operation = UWidgetBlueprintLibrary::CreateDragDropOperation(DragDropOperationClass);
167   Записывает в Operation->Pivot значение DragDropVisualPivot
168   Записывает в Operation->Offset значение DragDropVisualOffset
169   Записывает в Operation->Payload значение Item
171   Если (DragVisualWidget)
173     Записывает в Operation->DefaultDragVisual значение DragVisualWidget
175   Иначе
177     Объявляет — TSubclassOf<UUserWidget> DragVisualClass = (DragDropVisualEntryClass) ? DragDropVisualEntryClass : EntryWidgetClass;
178     Записывает в Operation->DefaultDragVisual значение CreateWidget<UUserWidget>(GetWorld(), DragVisualClass)
180   Возвращает Operation
183 Возвращает nullptr
```

<a id="sym-1585321"></a>

## UListViewBase::GetDisplayedEntryWidgets

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 186 · function

```
const TArray<UUserWidget * > & UListViewBase::GetDisplayedEntryWidgets() const
```

Возвращает результат EntryWidgetPool.GetActiveWidgets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186–189

```
188 Возвращает EntryWidgetPool.GetActiveWidgets()
```

<a id="sym-1585322"></a>

## UListViewBase::GetScrollOffset

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 191 · function

```
float UListViewBase::GetScrollOffset() const
```

AST · строки 191–199

```
193 Если (MyTableViewBase.IsValid())
195   Возвращает MyTableViewBase->GetScrollOffset()
198 Возвращает 0.0f
```

<a id="sym-1585323"></a>

## UListViewBase::RebuildWidget

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 201 · function

```
TSharedRef<SWidget> UListViewBase::RebuildWidget()
```

AST с фрагментами · строки 201–241

```
203 Объявляет — FText ErrorText;
204 Если (!EntryWidgetClass)
206   Записывает в ErrorText значение LOCTEXT("Error_MissingEntryWidgetClass", "No EntryWidgetClass specified on this list.\nEven if doing custom stuff, this is always required as a fallback.")
208 Ветка препроцессора — #if WITH_EDITOR
210   Объявляет — else if (!EntryWidgetClass->bCooked)
212   Объявляет — UBlueprint* EntryWidgetBP = Cast<UBlueprint>(EntryWidgetClass->ClassGeneratedBy);
213   Если (!EntryWidgetBP)
215     Записывает в ErrorText значение FText::Format(LOCTEXT("Error_NonBPEntryWidget", "EntryWidgetClass [{0}] is not a Blueprint class"), FText::FromString(EntryWidgetClass->GetName()))
217   Иначе
217     Если (EntryWidgetBP->Status == BS_Error)
219       Записывает в ErrorText значение FText::Format(LOCTEXT("Error_CompilationError", "EntryWidget BP [{0}] has not compiled successfully"), FText::FromString(EntryWidgetBP->GetName()))
224 Если (!ErrorText.IsEmpty())
226   Возвращает SNew(STextBlock) .Text(ErrorText)
230 Записывает в MyTableViewBase значение RebuildListWidget()
231 Вызывает MyTableViewBase->SetIsScrollAnimationEnabled(bEnableScrollAnimation)
232 Вызывает MyTableViewBase->SetScrollingAnimationInterpolationSpeed(ScrollingAnimationInterpolationSpeed)
233 Вызывает MyTableViewBase->SetEnableTouchAnimatedScrolling(bInEnableTouchAnimatedScrolling)
234 Вызывает MyTableViewBase->SetIsRightClickScrollingEnabled(bEnableRightClickScrolling)
235 Вызывает MyTableViewBase->SetIsTouchScrollingEnabled(bEnableTouchScrolling)
236 Вызывает MyTableViewBase->SetIsPointerScrollingEnabled(bIsPointerScrollingEnabled)
237 Вызывает MyTableViewBase->SetFixedLineScrollOffset(bEnableFixedLineOffset ? TOptional<double>(FixedLineScrollOffset) : TOptional<double>())
238 Вызывает MyTableViewBase->SetWheelScrollMultiplier(GetGlobalScrollAmount() * WheelScrollMultiplier)
240 Возвращает MyTableViewBase.ToSharedRef()
```

<a id="sym-1585324"></a>

## UListViewBase::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 243 · function

```
void UListViewBase::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 243–250

```
245 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
247 Вызывает MyTableViewBase.Reset()
248 Вызывает EntryWidgetPool.ResetPool()
249 Вызывает GeneratedEntriesToAnnounce.Reset()
```

<a id="sym-1585325"></a>

## UListViewBase::SynchronizeProperties

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 252 · function

```
void UListViewBase::SynchronizeProperties()
```

AST · строки 252–282

```
254 Вызывает Super::SynchronizeProperties()
256 Если (MyTableViewBase)
258   Вызывает MyTableViewBase->SetIsScrollAnimationEnabled(bEnableScrollAnimation)
259   Вызывает MyTableViewBase->SetScrollingAnimationInterpolationSpeed(ScrollingAnimationInterpolationSpeed)
260   Вызывает MyTableViewBase->SetEnableTouchAnimatedScrolling(bInEnableTouchAnimatedScrolling)
261   Вызывает MyTableViewBase->SetIsRightClickScrollingEnabled(bEnableRightClickScrolling)
262   Вызывает MyTableViewBase->SetIsTouchScrollingEnabled(bEnableTouchScrolling)
263   Вызывает MyTableViewBase->SetIsPointerScrollingEnabled(bIsPointerScrollingEnabled)
264   Вызывает MyTableViewBase->SetAllowOverscroll(AllowOverscroll ? EAllowOverscroll::Yes : EAllowOverscroll::No)
265   Вызывает MyTableViewBase->SetFixedLineScrollOffset(bEnableFixedLineOffset ? TOptional<double>(FixedLineScrollOffset) : TOptional<double>())
266   Вызывает MyTableViewBase->SetWheelScrollMultiplier(GetGlobalScrollAmount() * WheelScrollMultiplier)
267   Вызывает MyTableViewBase->SetSelectItemOnNavigation(bSelectItemOnNavigation)
270 Ветка препроцессора — #if WITH_EDITORONLY_DATA
271   Если (IsDesignTime() && MyTableViewBase.IsValid())
273     Записывает в bNeedsToCallRefreshDesignerItems значение true
274     Вызывает OnRefreshDesignerItems()
276     Если (!ensureMsgf(!bNeedsToCallRefreshDesignerItems, TEXT("[%s] does not call RefreshDesignerItems<T> from within OnRefreshDesignerItems. Please do so to support design-time previewing of list entries."), *GetClass()->GetName()))
278       Записывает в bNeedsToCallRefreshDesignerItems значение false
```

<a id="sym-1585326"></a>

## UListViewBase::RebuildListWidget

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 284 · function

```
TSharedRef<STableViewBase> UListViewBase::RebuildListWidget()
```

AST · строки 284–288

```
286 Вызывает ensureMsgf(false, TEXT("All children of UListViewBase must implement RebuildListWidget using one of the static ITypedUMGListView<T>::ConstructX functions"))
287 Возвращает SNew(SListView<TSharedPtr<FString>>)
```

<a id="sym-1585327"></a>

## UListViewBase::RequestRefresh

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 290 · function

```
void UListViewBase::RequestRefresh()
```

AST · строки 290–298

```
292 Если (MyTableViewBase.IsValid())
294   Вызывает MyTableViewBase->RequestListRefresh()
297 Вызывает CancelListViewDragDrop()
```

<a id="sym-1585328"></a>

## UListViewBase::HandleRowReleased

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 300 · function

```
void UListViewBase::HandleRowReleased(const TSharedRef<ITableRow> & Row)
```

AST · строки 300–315

```
302 Объявляет — UUserWidget* EntryWidget = StaticCastSharedRef<IObjectTableRow>(Row)->GetUserWidget();
303 Если (ensure(EntryWidget))
305   Вызывает EntryWidgetPool.Release(EntryWidget)
307   Если (!IsDesignTime())
309     Вызывает GeneratedEntriesToAnnounce.Remove(EntryWidget)
310     Вызывает OnEntryWidgetReleased().Broadcast(*EntryWidget)
311     Вызывает NativeOnEntryReleased(EntryWidget)
312     Вызывает BP_OnEntryReleased.Broadcast(EntryWidget)
```

<a id="sym-1585329"></a>

## UListViewBase::FinishGeneratingEntry

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 317 · function

```
void UListViewBase::FinishGeneratingEntry(UUserWidget & GeneratedEntry)
```

AST · строки 317–336

```
319 Если (!IsDesignTime())
323   Вызывает GeneratedEntriesToAnnounce.AddUnique(&GeneratedEntry)
324   Если (!EntryGenAnnouncementDelegateHandle.IsValid())
326     Если (UWorld* World = GetWorld())
328       Записывает в EntryGenAnnouncementDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [this](float InDelta) { HandleAnnounceGeneratedEntries(); return false; }))
```

<a id="sym-1585330"></a>

## UListViewBase::FinishGeneratingEntry::__anondb664f320102

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 329 · function

```
UListViewBase::FinishGeneratingEntry::__anondb664f320102(float InDelta)
```

Лямбда AST · строки 329–332

```
328 Захват лямбды — [this]
330 Вызывает HandleAnnounceGeneratedEntries()
331 Возвращает false
```

<a id="sym-1585331"></a>

## UListViewBase::HandleAnnounceGeneratedEntries

Source/Runtime/UMG/Private/Components/ListViewBase.cpp, строка 338 · function

```
void UListViewBase::HandleAnnounceGeneratedEntries()
```

AST · строки 338–354

```
340 Вызывает EntryGenAnnouncementDelegateHandle.Reset()
341 Перебор — for (TWeakObjectPtr<UUserWidget> EntryWidget : GeneratedEntriesToAnnounce)
343   Если (EntryWidget.IsValid())
345     Вызывает OnEntryWidgetGenerated().Broadcast(*EntryWidget)
346     Вызывает NativeOnEntryGenerated(EntryWidget.Get())
347     Вызывает BP_OnEntryGenerated.Broadcast(EntryWidget.Get())
350 Вызывает GeneratedEntriesToAnnounce.Empty()
352 Вызывает NativeOnEntriesGenerated()
353 Вызывает BP_OnEntriesGenerated.Broadcast(GetDisplayedEntryWidgets().Num())
```

<a id="sym-1585332"></a>

## UMenuAnchor::UMenuAnchor

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 16 · function

```
UMenuAnchor::UMenuAnchor(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 16–26

```
17 Инициализирует — : Super(ObjectInitializer) , ShouldDeferPaintingAfterWindowContent(true) , UseApplicationMenuStack(true) , ShowMenuBackground(true)
22 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Placement = MenuPlacement_ComboBox;
24 Записывает в bFitInWindow значение true
25 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585333"></a>

## UMenuAnchor::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 28 · function

```
void UMenuAnchor::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 28–33

```
30 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
32 Вызывает MyMenuAnchor.Reset()
```

<a id="sym-1585334"></a>

## UMenuAnchor::RebuildWidget

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 35 · function

```
TSharedRef<SWidget> UMenuAnchor::RebuildWidget()
```

AST с фрагментами · строки 35–53

```
37 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyMenuAnchor = SNew(SMenuAnchor) .Placement(Placement) .FitInWindow(bFitInWindow) .OnGetMenuContent(BIND_UOBJECT_DELEGATE(FOnGetContent, HandleGetMenuContent)) .OnMenuOpenChanged(BIND_UOBJECT_DELEGATE(FOnIsOpenChanged, HandleMenuOpenChanged)) .ShouldDeferPaintingAfterWindowContent(ShouldDeferPaintingAfterWindowContent) .UseApplicationMenuStack(UseApplicationMenuStack) .ShowMenuBackground(ShowMenuBackground);
46 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if ( GetChildrenCount() > 0 )
49 Вызывает MyMenuAnchor->SetContent(GetContentSlot()->Content ? GetContentSlot()->Content->TakeWidget() : SNullWidget::NullWidget)
52 Возвращает MyMenuAnchor.ToSharedRef()
```

<a id="sym-1585335"></a>

## UMenuAnchor::OnSlotAdded

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 55 · function

```
void UMenuAnchor::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 55–62

```
58 Если ( MyMenuAnchor.IsValid() )
60   Вызывает MyMenuAnchor->SetContent(InSlot->Content ? InSlot->Content->TakeWidget() : SNullWidget::NullWidget)
```

<a id="sym-1585336"></a>

## UMenuAnchor::OnSlotRemoved

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 64 · function

```
void UMenuAnchor::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 64–71

```
67 Если ( MyMenuAnchor.IsValid() )
69   Вызывает MyMenuAnchor->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1585337"></a>

## UMenuAnchor::HandleMenuOpenChanged

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 73 · function

```
void UMenuAnchor::HandleMenuOpenChanged(bool bIsOpen)
```

Передаёт управление OnMenuOpenChanged.Broadcast с аргументами bIsOpen. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает OnMenuOpenChanged.Broadcast(bIsOpen)
```

<a id="sym-1585338"></a>

## UMenuAnchor::HandleGetMenuContent

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 78 · function

```
TSharedRef<SWidget> UMenuAnchor::HandleGetMenuContent()
```

AST с фрагментами · строки 78–116

```
80 Объявляет — TSharedPtr<SWidget> SlateMenuWidget;
82 Если ( OnGetUserMenuContentEvent.IsBound() )
84   Объявляет — UWidget* MenuWidget = OnGetUserMenuContentEvent.Execute();
85   Если ( MenuWidget )
87     Записывает в SlateMenuWidget значение MenuWidget->TakeWidget()
90 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS else if ( OnGetMenuContentEvent.IsBound() )
94 Объявляет — UWidget* MenuWidget = OnGetMenuContentEvent.Execute();
95 Если ( MenuWidget )
97   Записывает в SlateMenuWidget значение MenuWidget->TakeWidget()
100 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
115 Возвращает SlateMenuWidget.IsValid() ? SlateMenuWidget.ToSharedRef() : SNullWidget::NullWidget
```

<a id="sym-1585339"></a>

## UMenuAnchor::ToggleOpen

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 118 · function

```
void UMenuAnchor::ToggleOpen(bool bFocusOnOpen)
```

AST · строки 118–124

```
120 Если ( MyMenuAnchor.IsValid() )
122   Вызывает MyMenuAnchor->SetIsOpen(!MyMenuAnchor->IsOpen(), bFocusOnOpen)
```

<a id="sym-1585340"></a>

## UMenuAnchor::Open

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 126 · function

```
void UMenuAnchor::Open(bool bFocusMenu)
```

AST · строки 126–133

```
128 Если ( MyMenuAnchor.IsValid() && !MyMenuAnchor->IsOpen() )
130   Объявляет — const int32 Index = GetOwningLocalPlayer() ? GetOwningLocalPlayer()->GetLocalPlayerIndex() : 0;
131   Вызывает MyMenuAnchor->SetIsOpen(true, bFocusMenu, Index)
```

<a id="sym-1585341"></a>

## UMenuAnchor::Close

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 135 · function

```
void UMenuAnchor::Close()
```

AST · строки 135–142

```
137 Если ( MyMenuAnchor.IsValid() )
139   Объявляет — const int32 Index = GetOwningLocalPlayer() ? GetOwningLocalPlayer()->GetLocalPlayerIndex() : 0;
140   Возвращает MyMenuAnchor->SetIsOpen(false, false, Index)
```

<a id="sym-1585342"></a>

## UMenuAnchor::IsOpen

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 144 · function

```
bool UMenuAnchor::IsOpen() const
```

AST · строки 144–152

```
146 Если ( MyMenuAnchor.IsValid() )
148   Возвращает MyMenuAnchor->IsOpen()
151 Возвращает false
```

<a id="sym-1585343"></a>

## UMenuAnchor::SetPlacement

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 156 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UMenuAnchor::SetPlacement(EMenuPlacement InPlacement)
```

AST · строки 156–163

```
158 Записывает в Placement значение InPlacement
159 Если (MyMenuAnchor.IsValid())
161   Возвращает MyMenuAnchor->SetMenuPlacement(Placement)
```

<a id="sym-1585344"></a>

## UMenuAnchor::GetPlacement

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 165 · function

```
EMenuPlacement UMenuAnchor::GetPlacement() const
```

AST · строки 165–168

```
167 Возвращает Placement
```

<a id="sym-1585345"></a>

## UMenuAnchor::FitInWindow

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 170 · function

```
void UMenuAnchor::FitInWindow(bool bFit)
```

AST · строки 170–177

```
172 Записывает в bFitInWindow значение bFit
173 Если (MyMenuAnchor.IsValid())
175   Возвращает MyMenuAnchor->SetFitInWindow(bFitInWindow)
```

<a id="sym-1585346"></a>

## UMenuAnchor::IsFitInWindow

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 179 · function

```
bool UMenuAnchor::IsFitInWindow() const
```

AST · строки 179–182

```
181 Возвращает bFitInWindow
```

<a id="sym-1585347"></a>

## UMenuAnchor::IsDeferPaintingAfterWindowContent

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 184 · function

```
bool UMenuAnchor::IsDeferPaintingAfterWindowContent() const
```

AST · строки 184–187

```
186 Возвращает ShouldDeferPaintingAfterWindowContent
```

<a id="sym-1585348"></a>

## UMenuAnchor::IsUseApplicationMenuStack

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 189 · function

```
bool UMenuAnchor::IsUseApplicationMenuStack() const
```

AST · строки 189–192

```
191 Возвращает UseApplicationMenuStack
```

<a id="sym-1585349"></a>

## UMenuAnchor::IsShowMenuBackground

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 194 · function

```
bool UMenuAnchor::IsShowMenuBackground() const
```

AST · строки 194–197

```
196 Возвращает ShowMenuBackground
```

<a id="sym-1585350"></a>

## UMenuAnchor::InitShouldDeferPaintingAfterWindowContent

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 199 · function

```
void UMenuAnchor::InitShouldDeferPaintingAfterWindowContent(bool InShouldDeferPaintingAfterWindowContent)
```

AST · строки 199–203

```
201 Вызывает ensureMsgf(!MyMenuAnchor.IsValid(), TEXT("The widget is already created."))
202 Записывает в ShouldDeferPaintingAfterWindowContent значение InShouldDeferPaintingAfterWindowContent
```

<a id="sym-1585351"></a>

## UMenuAnchor::InitUseApplicationMenuStack

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 205 · function

```
void UMenuAnchor::InitUseApplicationMenuStack(bool InUseApplicationMenuStack)
```

AST · строки 205–209

```
207 Вызывает ensureMsgf(!MyMenuAnchor.IsValid(), TEXT("The widget is already created."))
208 Записывает в UseApplicationMenuStack значение InUseApplicationMenuStack
```

<a id="sym-1585352"></a>

## UMenuAnchor::InitShowMenuBackground

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 211 · function

```
void UMenuAnchor::InitShowMenuBackground(bool InShowMenuBackground)
```

AST · строки 211–215

```
213 Вызывает ensureMsgf(!MyMenuAnchor.IsValid(), TEXT("The widget is already created."))
214 Записывает в ShowMenuBackground значение InShowMenuBackground
```

<a id="sym-1585353"></a>

## UMenuAnchor::ShouldOpenDueToClick

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 219 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UMenuAnchor::ShouldOpenDueToClick() const
```

AST · строки 219–227

```
221 Если ( MyMenuAnchor.IsValid() )
223   Возвращает MyMenuAnchor->ShouldOpenDueToClick()
226 Возвращает false
```

<a id="sym-1585354"></a>

## UMenuAnchor::GetMenuPosition

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 229 · function

```
FVector2D UMenuAnchor::GetMenuPosition() const
```

AST · строки 229–237

```
231 Если ( MyMenuAnchor.IsValid() )
233   Возвращает MyMenuAnchor->GetMenuPosition()
236 Возвращает FVector2D(0, 0)
```

<a id="sym-1585355"></a>

## UMenuAnchor::HasOpenSubMenus

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 239 · function

```
bool UMenuAnchor::HasOpenSubMenus() const
```

AST · строки 239–247

```
241 Если ( MyMenuAnchor.IsValid() )
243   Возвращает MyMenuAnchor->HasOpenSubMenus()
246 Возвращает false
```

<a id="sym-1585356"></a>

## UMenuAnchor::GetPaletteCategory

Source/Runtime/UMG/Private/Components/MenuAnchor.cpp, строка 251 · function

```
const FText UMenuAnchor::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Primitive", "Primitive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает LOCTEXT("Primitive", "Primitive")
```

<a id="sym-1585357"></a>

## SMouseHoverWidget::SLATE_BEGIN_ARGS

Source/Runtime/UMG/Private/Components/MouseHoverComponent.cpp, строка 15 · function

```
SMouseHoverWidget::SLATE_BEGIN_ARGS(SMouseHoverWidget)
```

AST · строки 15–18

```
16 Инициализирует — : _Content()
17 Пустое тело функции.
```

<a id="sym-1585358"></a>

## SMouseHoverWidget::SLATE_DEFAULT_SLOT

Source/Runtime/UMG/Private/Components/MouseHoverComponent.cpp, строка 19 · prototype

```
SMouseHoverWidget::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1585359"></a>

## SMouseHoverWidget::OnMouseEnter

Source/Runtime/UMG/Private/Components/MouseHoverComponent.cpp, строка 26 · prototype

```
void SMouseHoverWidget::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585362)

<a id="sym-1585360"></a>

## SMouseHoverWidget::OnMouseLeave

Source/Runtime/UMG/Private/Components/MouseHoverComponent.cpp, строка 27 · prototype

```
void SMouseHoverWidget::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585363)

<a id="sym-1585361"></a>

## SMouseHoverWidget::Construct

Source/Runtime/UMG/Private/Components/MouseHoverComponent.cpp, строка 32 · function

```
void SMouseHoverWidget::Construct(const FArguments & InArgs,UMouseHoverComponent * InMouseHoverComponent)
```

AST · строки 32–39

```
34 Записывает в MouseHoverComponent значение InMouseHoverComponent
35 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1585362"></a>

## SMouseHoverWidget::OnMouseEnter

Source/Runtime/UMG/Private/Components/MouseHoverComponent.cpp, строка 41 · function

```
void SMouseHoverWidget::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 41–55

```
43 Если (MouseHoverComponent.IsValid())
45   Объявляет — const bool bWasHovered = IsHovered();
48   Вызывает SWidget::OnMouseEnter(MyGeometry, MouseEvent)
50   Если (!bWasHovered && IsHovered())
52     Вызывает MouseHoverComponent->OnMouseHoverChanged(true)
```

<a id="sym-1585363"></a>

## SMouseHoverWidget::OnMouseLeave

Source/Runtime/UMG/Private/Components/MouseHoverComponent.cpp, строка 57 · function

```
void SMouseHoverWidget::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 57–71

```
59 Если (MouseHoverComponent.IsValid())
61   Объявляет — const bool bWasHovered = IsHovered();
64   Вызывает SWidget::OnMouseLeave(MouseEvent)
66   Если (bWasHovered && !IsHovered())
68     Вызывает MouseHoverComponent->OnMouseHoverChanged(false)
```

<a id="sym-1585364"></a>

## UMouseHoverComponent::OnMouseHoverChanged

Source/Runtime/UMG/Private/Components/MouseHoverComponent.cpp, строка 73 · function

```
void UMouseHoverComponent::OnMouseHoverChanged(bool InbIsHovered)
```

AST · строки 73–80

```
75 Если (GetIsHovered() != InbIsHovered)
77   Записывает в bIsHovered значение InbIsHovered
78   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::bIsHovered)
```

<a id="sym-1585365"></a>

## UMouseHoverComponent::RebuildWidgetWithContent

Source/Runtime/UMG/Private/Components/MouseHoverComponent.cpp, строка 82 · function

```
TSharedRef<SWidget> UMouseHoverComponent::RebuildWidgetWithContent(TSharedRef<SWidget> OwnerContent)
```

AST · строки 82–91

```
84 Объявляет — TSharedRef<SWidget> WrapperWidget = SNew(SMouseHoverWidget, this) [ OwnerContent ];
90 Возвращает WrapperWidget
```

<a id="sym-1585366"></a>

## UMultiLineEditableText::UMultiLineEditableText

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 20 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UMultiLineEditableText::UMultiLineEditableText(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–51

```
21 Инициализирует — : Super(ObjectInitializer)
23 Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetTextBlockStyle()
25 Ветка препроцессора — #if WITH_EDITOR
26   Если (IsEditorWidget())
28     Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetTextBlockStyle()
32 Записывает в bIsReadOnly значение false
33 Записывает в SelectAllTextWhenFocused значение false
34 Записывает в ClearTextSelectionOnFocusLoss значение true
35 Записывает в RevertTextOnEscape значение false
36 Записывает в ClearKeyboardFocusOnCommit значение true
37 Записывает в AllowContextMenu значение true
38 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
39 Записывает в VirtualKeyboardDismissAction значение EVirtualKeyboardDismissAction::TextChangeOnDismiss
40 Записывает в AutoWrapText значение true
42 Если (!IsRunningDedicatedServer())
44   Объявляет — static ConstructorHelpers::FObjectFinder<UFont> DefaultFontObj(*UWidget::GetDefaultFontName());
45   Объявляет — FSlateFontInfo Font(DefaultFontObj.Object, 12, FName("Bold"));
48   Записывает в Font.CompositeFont значение WidgetStyle.Font.CompositeFont
49   Вызывает WidgetStyle.SetFont(Font)
```

<a id="sym-1585367"></a>

## UMultiLineEditableText::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 53 · function

```
void UMultiLineEditableText::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 53–58

```
55 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
57 Вызывает MyMultiLineEditableText.Reset()
```

<a id="sym-1585368"></a>

## UMultiLineEditableText::RebuildWidget

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 60 · function

```
TSharedRef<SWidget> UMultiLineEditableText::RebuildWidget()
```

AST · строки 60–85

```
62 Записывает в MyMultiLineEditableText значение SNew(SMultiLineEditableText) .TextStyle(&WidgetStyle) .AllowContextMenu(AllowContextMenu) .IsReadOnly(bIsReadOnly) // .MinDesiredWidth(MinimumDesiredWidth) // .IsCaretMovedWhenGainFocus(IsCaretMovedWhenGainFocus) .SelectAllTextWhenFocused(SelectAllTextWhenFocused) .ClearTextSelectionOnFocusLoss(ClearTextSelectionOnFocusLoss) .RevertTextOnEscape(RevertTextOnEscape) .ClearKeyboardFocusOnCommit(ClearKeyboardFocusOnCommit) // .SelectAllTextOnCommit(SelectAllTextOnCommit) // .BackgroundImageSelected(BackgroundImageSelected ? TAttribute<const FSlateBrush*>(&BackgroundImageSelected->Brush) : TAttribute<const FSlateBrush*>()) // .BackgroundImageSelectionTarget(BackgroundImageSelectionTarget ? TAttribute<const FSlateBrush*>(&BackgroundImageSelectionTarget->Brush) : TAttribute<const FSlateBrush*>()) // .BackgroundImageComposing(BackgroundImageComposing ? TAttribute<const FSlateBrush*>(&BackgroundImageComposing->Brush) : TAttribute<const FSlateBrush*>()) // .CaretImage(CaretImage ? TAttribute<const FSlateBrush*>(&CaretImage->Brush) : TAttribute<const FSlateBrush*>()) .VirtualKeyboardOptions(VirtualKeyboardOptions) .VirtualKeyboardDismissAction(VirtualKeyboardDismissAction) .OnTextChanged(BIND_UOBJECT_DELEGATE(FOnTextChanged, HandleOnTextChanged)) .OnTextCommitted(BIND_UOBJECT_DELEGATE(FOnTextCommitted, HandleOnTextCommitted)) .OnAllFontFacesFinishLoading(OnAllFontFacesFinishLoading.IsBound() ? BIND_UOBJECT_DELEGATE(FSimpleDelegate, SlateHandleAllFontFacesFinishLoading) : FSimpleDelegate())
84 Возвращает MyMultiLineEditableText.ToSharedRef()
```

<a id="sym-1585369"></a>

## UMultiLineEditableText::SynchronizeProperties

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 87 · function

```
void UMultiLineEditableText::SynchronizeProperties()
```

AST · строки 87–112

```
89 Вызывает Super::SynchronizeProperties()
91 Если (!MyMultiLineEditableText.IsValid())
93   Завершает вызов без значения
96 Объявляет — TAttribute<FText> HintTextBinding = PROPERTY_BINDING(FText, HintText);
98 Вызывает MyMultiLineEditableText->SetTextStyle(&WidgetStyle)
99 Вызывает MyMultiLineEditableText->SetText(Text)
100 Вызывает MyMultiLineEditableText->SetHintText(HintTextBinding)
101 Вызывает MyMultiLineEditableText->SetAllowContextMenu(AllowContextMenu)
102 Вызывает MyMultiLineEditableText->SetIsReadOnly(bIsReadOnly)
103 Вызывает MyMultiLineEditableText->SetVirtualKeyboardDismissAction(VirtualKeyboardDismissAction)
104 Вызывает MyMultiLineEditableText->SetSelectAllTextWhenFocused(SelectAllTextWhenFocused)
105 Вызывает MyMultiLineEditableText->SetClearTextSelectionOnFocusLoss(ClearTextSelectionOnFocusLoss)
106 Вызывает MyMultiLineEditableText->SetRevertTextOnEscape(RevertTextOnEscape)
107 Вызывает MyMultiLineEditableText->SetClearKeyboardFocusOnCommit(ClearKeyboardFocusOnCommit)
111 Вызывает Super::SynchronizeTextLayoutProperties(*MyMultiLineEditableText)
```

<a id="sym-1585370"></a>

## UMultiLineEditableText::OnShapedTextOptionsChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 115 · function

```
void UMultiLineEditableText::OnShapedTextOptionsChanged(FShapedTextOptions InShapedTextOptions)
```

AST · строки 115–122

```
117 Вызывает Super::OnShapedTextOptionsChanged(InShapedTextOptions)
118 Если (MyMultiLineEditableText.IsValid())
120   Вызывает InShapedTextOptions.SynchronizeShapedTextProperties(*MyMultiLineEditableText)
```

<a id="sym-1585371"></a>

## UMultiLineEditableText::OnJustificationChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 124 · function

```
void UMultiLineEditableText::OnJustificationChanged(ETextJustify::Type InJustification)
```

AST · строки 124–131

```
126 Вызывает Super::OnJustificationChanged(InJustification)
127 Если (MyMultiLineEditableText.IsValid())
129   Вызывает MyMultiLineEditableText->SetJustification(InJustification)
```

<a id="sym-1585372"></a>

## UMultiLineEditableText::OnWrappingPolicyChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 133 · function

```
void UMultiLineEditableText::OnWrappingPolicyChanged(ETextWrappingPolicy InWrappingPolicy)
```

AST · строки 133–140

```
135 Вызывает Super::OnWrappingPolicyChanged(InWrappingPolicy)
136 Если (MyMultiLineEditableText.IsValid())
138   Вызывает MyMultiLineEditableText->SetWrappingPolicy(InWrappingPolicy)
```

<a id="sym-1585373"></a>

## UMultiLineEditableText::OnAutoWrapTextChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 142 · function

```
void UMultiLineEditableText::OnAutoWrapTextChanged(bool InAutoWrapText)
```

AST · строки 142–149

```
144 Вызывает Super::OnAutoWrapTextChanged(InAutoWrapText)
145 Если (MyMultiLineEditableText.IsValid())
147   Вызывает MyMultiLineEditableText->SetAutoWrapText(InAutoWrapText)
```

<a id="sym-1585374"></a>

## UMultiLineEditableText::OnWrapTextAtChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 151 · function

```
void UMultiLineEditableText::OnWrapTextAtChanged(float InWrapTextAt)
```

AST · строки 151–158

```
153 Вызывает Super::OnWrapTextAtChanged(InWrapTextAt)
154 Если (MyMultiLineEditableText.IsValid())
156   Вызывает MyMultiLineEditableText->SetWrapTextAt(InWrapTextAt)
```

<a id="sym-1585375"></a>

## UMultiLineEditableText::OnLineHeightPercentageChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 160 · function

```
void UMultiLineEditableText::OnLineHeightPercentageChanged(float InLineHeightPercentage)
```

AST · строки 160–167

```
162 Вызывает Super::OnLineHeightPercentageChanged(InLineHeightPercentage)
163 Если (MyMultiLineEditableText.IsValid())
165   Вызывает MyMultiLineEditableText->SetLineHeightPercentage(InLineHeightPercentage)
```

<a id="sym-1585376"></a>

## UMultiLineEditableText::OnApplyLineHeightToBottomLineChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 169 · function

```
void UMultiLineEditableText::OnApplyLineHeightToBottomLineChanged(bool InApplyLineHeightToBottomLine)
```

AST · строки 169–176

```
171 Вызывает Super::OnApplyLineHeightToBottomLineChanged(InApplyLineHeightToBottomLine)
172 Если (MyMultiLineEditableText.IsValid())
174   Вызывает MyMultiLineEditableText->SetApplyLineHeightToBottomLine(InApplyLineHeightToBottomLine)
```

<a id="sym-1585377"></a>

## UMultiLineEditableText::OnMarginChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 178 · function

```
void UMultiLineEditableText::OnMarginChanged(const FMargin & InMargin)
```

AST · строки 178–185

```
180 Вызывает Super::OnMarginChanged(InMargin)
181 Если (MyMultiLineEditableText.IsValid())
183   Вызывает MyMultiLineEditableText->SetMargin(InMargin)
```

<a id="sym-1585378"></a>

## UMultiLineEditableText::GetText

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 187 · function

```
FText UMultiLineEditableText::GetText() const
```

AST · строки 187–195

```
189 Если ( MyMultiLineEditableText.IsValid() )
191   Возвращает MyMultiLineEditableText->GetText()
194 Возвращает Text
```

<a id="sym-1585379"></a>

## UMultiLineEditableText::SetText

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 197 · function

```
void UMultiLineEditableText::SetText(FText InText)
```

AST · строки 197–207

```
199 Если (SetTextInternal(InText))
201   Если (MyMultiLineEditableText.IsValid())
203     Вызывает MyMultiLineEditableText->SetText(Text)
205   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Text)
```

<a id="sym-1585380"></a>

## UMultiLineEditableText::SetTextInternal

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 209 · function

```
bool UMultiLineEditableText::SetTextInternal(const FText & InText)
```

AST · строки 209–218

```
211 Если (!Text.IdenticalTo(InText, ETextIdenticalModeFlags::DeepCompare | ETextIdenticalModeFlags::LexicalCompareInvariants))
213   Записывает в Text значение InText
214   Возвращает true
217 Возвращает false
```

<a id="sym-1585381"></a>

## UMultiLineEditableText::GetHintText

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 220 · function

```
FText UMultiLineEditableText::GetHintText() const
```

AST · строки 220–228

```
222 Если (MyMultiLineEditableText.IsValid())
224   Возвращает MyMultiLineEditableText->GetHintText()
227 Возвращает HintText
```

<a id="sym-1585382"></a>

## UMultiLineEditableText::SetHintText

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 230 · function

```
void UMultiLineEditableText::SetHintText(FText InHintText)
```

AST · строки 230–239

```
232 Записывает в HintText значение InHintText
233 Вызывает HintTextDelegate.Clear()
234 Если (MyMultiLineEditableText.IsValid())
236   Объявляет — TAttribute<FText> HintTextBinding = PROPERTY_BINDING(FText, HintText);
237   Вызывает MyMultiLineEditableText->SetHintText(HintTextBinding)
```

<a id="sym-1585383"></a>

## UMultiLineEditableText::SetSelectAllTextWhenFocused

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 241 · function

```
void UMultiLineEditableText::SetSelectAllTextWhenFocused(bool bSelectAllTextWhenFocused)
```

AST · строки 241–249

```
243 Записывает в SelectAllTextWhenFocused значение bSelectAllTextWhenFocused
245 Если (MyMultiLineEditableText.IsValid())
247   Вызывает MyMultiLineEditableText->SetSelectAllTextWhenFocused(bSelectAllTextWhenFocused)
```

<a id="sym-1585384"></a>

## UMultiLineEditableText::GetSelectAllTextWhenFocused

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 251 · function

```
bool UMultiLineEditableText::GetSelectAllTextWhenFocused() const
```

AST · строки 251–254

```
253 Возвращает SelectAllTextWhenFocused
```

<a id="sym-1585385"></a>

## UMultiLineEditableText::SetClearTextSelectionOnFocusLoss

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 256 · function

```
void UMultiLineEditableText::SetClearTextSelectionOnFocusLoss(bool bClearTextSelectionOnFocusLoss)
```

AST · строки 256–264

```
258 Записывает в ClearTextSelectionOnFocusLoss значение bClearTextSelectionOnFocusLoss
260 Если (MyMultiLineEditableText.IsValid())
262   Вызывает MyMultiLineEditableText->SetClearTextSelectionOnFocusLoss(bClearTextSelectionOnFocusLoss)
```

<a id="sym-1585386"></a>

## UMultiLineEditableText::GetClearTextSelectionOnFocusLoss

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 266 · function

```
bool UMultiLineEditableText::GetClearTextSelectionOnFocusLoss() const
```

AST · строки 266–269

```
268 Возвращает ClearTextSelectionOnFocusLoss
```

<a id="sym-1585387"></a>

## UMultiLineEditableText::SetRevertTextOnEscape

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 271 · function

```
void UMultiLineEditableText::SetRevertTextOnEscape(bool bRevertTextOnEscape)
```

AST · строки 271–279

```
273 Записывает в RevertTextOnEscape значение bRevertTextOnEscape
275 Если (MyMultiLineEditableText.IsValid())
277   Вызывает MyMultiLineEditableText->SetRevertTextOnEscape(bRevertTextOnEscape)
```

<a id="sym-1585388"></a>

## UMultiLineEditableText::GetRevertTextOnEscape

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 281 · function

```
bool UMultiLineEditableText::GetRevertTextOnEscape() const
```

AST · строки 281–284

```
283 Возвращает RevertTextOnEscape
```

<a id="sym-1585389"></a>

## UMultiLineEditableText::SetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 286 · function

```
void UMultiLineEditableText::SetClearKeyboardFocusOnCommit(bool bClearKeyboardFocusOnCommit)
```

AST · строки 286–294

```
288 Записывает в ClearKeyboardFocusOnCommit значение bClearKeyboardFocusOnCommit
290 Если (MyMultiLineEditableText.IsValid())
292   Вызывает MyMultiLineEditableText->SetClearKeyboardFocusOnCommit(bClearKeyboardFocusOnCommit)
```

<a id="sym-1585390"></a>

## UMultiLineEditableText::GetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 296 · function

```
bool UMultiLineEditableText::GetClearKeyboardFocusOnCommit() const
```

AST · строки 296–299

```
298 Возвращает ClearKeyboardFocusOnCommit
```

<a id="sym-1585391"></a>

## UMultiLineEditableText::GetIsReadOnly

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 301 · function

```
bool UMultiLineEditableText::GetIsReadOnly() const
```

AST · строки 301–304

```
303 Возвращает bIsReadOnly
```

<a id="sym-1585392"></a>

## UMultiLineEditableText::SetIsReadOnly

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 306 · function

```
void UMultiLineEditableText::SetIsReadOnly(bool bReadOnly)
```

AST · строки 306–314

```
308 Записывает в bIsReadOnly значение bReadOnly
310 Если ( MyMultiLineEditableText.IsValid() )
312   Вызывает MyMultiLineEditableText->SetIsReadOnly(bIsReadOnly)
```

<a id="sym-1585393"></a>

## UMultiLineEditableText::SetWidgetStyle

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 317 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UMultiLineEditableText::SetWidgetStyle(const FTextBlockStyle & InWidgetStyle)
```

AST · строки 317–325

```
319 Записывает в WidgetStyle значение InWidgetStyle
321 Если (MyMultiLineEditableText.IsValid())
323   Вызывает MyMultiLineEditableText->SetTextStyle(&WidgetStyle)
```

<a id="sym-1585394"></a>

## UMultiLineEditableText::GetFont

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 327 · function

```
const FSlateFontInfo & UMultiLineEditableText::GetFont() const
```

Границы Ctags · строки 327–330

```
329 Возвращает WidgetStyle.Font
```

<a id="sym-1585395"></a>

## UMultiLineEditableText::SetFont

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 332 · function

```
void UMultiLineEditableText::SetFont(FSlateFontInfo InFontInfo)
```

AST · строки 332–340

```
334 Вызывает WidgetStyle.SetFont(InFontInfo)
336 Если (MyMultiLineEditableText.IsValid())
338   Вызывает MyMultiLineEditableText->SetTextStyle(&WidgetStyle)
```

<a id="sym-1585396"></a>

## UMultiLineEditableText::SetFontMaterial

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 342 · function

```
void UMultiLineEditableText::SetFontMaterial(UMaterialInterface * InMaterial)
```

AST · строки 342–350

```
344 Вызывает WidgetStyle.SetFontMaterial(InMaterial)
346 Если (MyMultiLineEditableText.IsValid())
348   Вызывает MyMultiLineEditableText->SetTextStyle(&WidgetStyle)
```

<a id="sym-1585397"></a>

## UMultiLineEditableText::SetFontOutlineMaterial

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 352 · function

```
void UMultiLineEditableText::SetFontOutlineMaterial(UMaterialInterface * InMaterial)
```

AST · строки 352–360

```
354 Вызывает WidgetStyle.SetFontOutlineMaterial(InMaterial)
356 Если (MyMultiLineEditableText.IsValid())
358   Вызывает MyMultiLineEditableText->SetTextStyle(&WidgetStyle)
```

<a id="sym-1585398"></a>

## UMultiLineEditableText::HandleOnTextChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 362 · function

```
void UMultiLineEditableText::HandleOnTextChanged(const FText & InText)
```

AST · строки 362–369

```
364 Если (SetTextInternal(InText))
366   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Text)
367   Вызывает OnTextChanged.Broadcast(InText)
```

<a id="sym-1585399"></a>

## UMultiLineEditableText::HandleOnTextCommitted

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 371 · function

```
void UMultiLineEditableText::HandleOnTextCommitted(const FText & InText,ETextCommit::Type CommitMethod)
```

AST · строки 371–378

```
373 Если (SetTextInternal(InText))
375   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Text)
377 Вызывает OnTextCommitted.Broadcast(InText, CommitMethod)
```

<a id="sym-1585400"></a>

## UMultiLineEditableText::GetPaletteCategory

Source/Runtime/UMG/Private/Components/MultiLineEditableText.cpp, строка 382 · function

```
const FText UMultiLineEditableText::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Input", "Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает LOCTEXT("Input", "Input")
```

<a id="sym-1585401"></a>

## UMultiLineEditableTextBox::UMultiLineEditableTextBox

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 21 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UMultiLineEditableTextBox::UMultiLineEditableTextBox(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–52

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetEditableTextBoxStyle()
25 Ветка препроцессора — #if WITH_EDITOR
26   Записывает в TextStyle_DEPRECATED значение WidgetStyle.TextStyle
29 Если (!IsRunningDedicatedServer())
31   Объявляет — static ConstructorHelpers::FObjectFinder<UFont> DefaultFontObj(*UWidget::GetDefaultFontName());
32   Объявляет — FSlateFontInfo Font(DefaultFontObj.Object, 24, FName("Regular"));
35   Записывает в Font.CompositeFont значение WidgetStyle.TextStyle.Font.CompositeFont
38 Ветка препроцессора — #if WITH_EDITOR
39   Если (IsEditorWidget())
41     Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetEditableTextBoxStyle()
42     Записывает в TextStyle_DEPRECATED значение WidgetStyle.TextStyle
45   Записывает в bIsFontDeprecationDone значение false
48 Записывает в bIsReadOnly значение false
49 Записывает в AllowContextMenu значение true
50 Записывает в VirtualKeyboardDismissAction значение EVirtualKeyboardDismissAction::TextChangeOnDismiss
51 Записывает в AutoWrapText значение true
```

<a id="sym-1585402"></a>

## UMultiLineEditableTextBox::Serialize

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 54 · function

```
void UMultiLineEditableTextBox::Serialize(FArchive & Ar)
```

AST · строки 54–68

```
56 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
58 Вызывает Super::Serialize(Ar)
60 Ветка препроцессора — #if WITH_EDITOR
61   Если (Ar.IsLoading() && !bIsFontDeprecationDone && GetLinkerCustomVersion(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::RemoveDuplicatedStyleInfo)
63     Вызывает TextStyle_DEPRECATED.SetFont(WidgetStyle.Font_DEPRECATED)
64     Вызывает WidgetStyle.SetTextStyle(TextStyle_DEPRECATED)
65     Записывает в bIsFontDeprecationDone значение true
```

<a id="sym-1585403"></a>

## UMultiLineEditableTextBox::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 70 · function

```
void UMultiLineEditableTextBox::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 70–75

```
72 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
74 Вызывает MyEditableTextBlock.Reset()
```

<a id="sym-1585404"></a>

## UMultiLineEditableTextBox::RebuildWidget

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 77 · function

```
TSharedRef<SWidget> UMultiLineEditableTextBox::RebuildWidget()
```

AST · строки 77–98

```
79 Записывает в MyEditableTextBlock значение SNew(SMultiLineEditableTextBox) .Style(&WidgetStyle) .AllowContextMenu(AllowContextMenu) .IsReadOnly(bIsReadOnly) // .MinDesiredWidth(MinimumDesiredWidth) // .Padding(Padding) // .IsCaretMovedWhenGainFocus(IsCaretMovedWhenGainFocus) // .SelectAllTextWhenFocused(SelectAllTextWhenFocused) // .RevertTextOnEscape(RevertTextOnEscape) // .ClearKeyboardFocusOnCommit(ClearKeyboardFocusOnCommit) // .SelectAllTextOnCommit(SelectAllTextOnCommit) .VirtualKeyboardOptions(VirtualKeyboardOptions) .VirtualKeyboardDismissAction(VirtualKeyboardDismissAction) .OnTextChanged(BIND_UOBJECT_DELEGATE(FOnTextChanged, HandleOnTextChanged)) .OnTextCommitted(BIND_UOBJECT_DELEGATE(FOnTextCommitted, HandleOnTextCommitted)) .OnAllFontFacesFinishLoading(OnAllFontFacesFinishLoading.IsBound() ? BIND_UOBJECT_DELEGATE(FSimpleDelegate, SlateHandleAllFontFacesFinishLoading) : FSimpleDelegate())
97 Возвращает MyEditableTextBlock.ToSharedRef()
```

<a id="sym-1585405"></a>

## UMultiLineEditableTextBox::SynchronizeProperties

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 100 · function

```
void UMultiLineEditableTextBox::SynchronizeProperties()
```

AST · строки 100–124

```
102 Вызывает Super::SynchronizeProperties()
104 Если (!MyEditableTextBlock.IsValid())
106   Завершает вызов без значения
109 Объявляет — TAttribute<FText> HintTextBinding = PROPERTY_BINDING(FText, HintText);
111 Вызывает MyEditableTextBlock->SetStyle(&WidgetStyle)
112 Вызывает MyEditableTextBlock->SetText(Text)
113 Вызывает MyEditableTextBlock->SetHintText(HintTextBinding)
114 Вызывает MyEditableTextBlock->SetAllowContextMenu(AllowContextMenu)
115 Вызывает MyEditableTextBlock->SetIsReadOnly(bIsReadOnly)
116 Вызывает MyEditableTextBlock->SetVirtualKeyboardDismissAction(VirtualKeyboardDismissAction)
123 Вызывает Super::SynchronizeTextLayoutProperties(*MyEditableTextBlock)
```

<a id="sym-1585406"></a>

## UMultiLineEditableTextBox::OnShapedTextOptionsChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 126 · function

```
void UMultiLineEditableTextBox::OnShapedTextOptionsChanged(FShapedTextOptions InShapedTextOptions)
```

AST · строки 126–133

```
128 Вызывает Super::OnShapedTextOptionsChanged(InShapedTextOptions)
129 Если (MyEditableTextBlock.IsValid())
131   Вызывает InShapedTextOptions.SynchronizeShapedTextProperties(*MyEditableTextBlock)
```

<a id="sym-1585407"></a>

## UMultiLineEditableTextBox::OnJustificationChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 135 · function

```
void UMultiLineEditableTextBox::OnJustificationChanged(ETextJustify::Type InJustification)
```

AST · строки 135–142

```
137 Вызывает Super::OnJustificationChanged(InJustification)
138 Если (MyEditableTextBlock.IsValid())
140   Вызывает MyEditableTextBlock->SetJustification(InJustification)
```

<a id="sym-1585408"></a>

## UMultiLineEditableTextBox::OnWrappingPolicyChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 144 · function

```
void UMultiLineEditableTextBox::OnWrappingPolicyChanged(ETextWrappingPolicy InWrappingPolicy)
```

AST · строки 144–151

```
146 Вызывает Super::OnWrappingPolicyChanged(InWrappingPolicy)
147 Если (MyEditableTextBlock.IsValid())
149   Вызывает MyEditableTextBlock->SetWrappingPolicy(InWrappingPolicy)
```

<a id="sym-1585409"></a>

## UMultiLineEditableTextBox::OnAutoWrapTextChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 153 · function

```
void UMultiLineEditableTextBox::OnAutoWrapTextChanged(bool InAutoWrapText)
```

AST · строки 153–160

```
155 Вызывает Super::OnAutoWrapTextChanged(InAutoWrapText)
156 Если (MyEditableTextBlock.IsValid())
158   Вызывает MyEditableTextBlock->SetAutoWrapText(InAutoWrapText)
```

<a id="sym-1585410"></a>

## UMultiLineEditableTextBox::OnWrapTextAtChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 162 · function

```
void UMultiLineEditableTextBox::OnWrapTextAtChanged(float InWrapTextAt)
```

AST · строки 162–169

```
164 Вызывает Super::OnWrapTextAtChanged(InWrapTextAt)
165 Если (MyEditableTextBlock.IsValid())
167   Вызывает MyEditableTextBlock->SetWrapTextAt(InWrapTextAt)
```

<a id="sym-1585411"></a>

## UMultiLineEditableTextBox::OnLineHeightPercentageChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 171 · function

```
void UMultiLineEditableTextBox::OnLineHeightPercentageChanged(float InLineHeightPercentage)
```

AST · строки 171–178

```
173 Вызывает Super::OnLineHeightPercentageChanged(InLineHeightPercentage)
174 Если (MyEditableTextBlock.IsValid())
176   Вызывает MyEditableTextBlock->SetLineHeightPercentage(InLineHeightPercentage)
```

<a id="sym-1585412"></a>

## UMultiLineEditableTextBox::OnApplyLineHeightToBottomLineChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 180 · function

```
void UMultiLineEditableTextBox::OnApplyLineHeightToBottomLineChanged(bool InApplyLineHeightToBottomLine)
```

AST · строки 180–187

```
182 Вызывает Super::OnApplyLineHeightToBottomLineChanged(InApplyLineHeightToBottomLine)
183 Если (MyEditableTextBlock.IsValid())
185   Вызывает MyEditableTextBlock->SetApplyLineHeightToBottomLine(InApplyLineHeightToBottomLine)
```

<a id="sym-1585413"></a>

## UMultiLineEditableTextBox::OnMarginChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 189 · function

```
void UMultiLineEditableTextBox::OnMarginChanged(const FMargin & InMargin)
```

AST · строки 189–196

```
191 Вызывает Super::OnMarginChanged(InMargin)
192 Если (MyEditableTextBlock.IsValid())
194   Вызывает MyEditableTextBlock->SetMargin(InMargin)
```

<a id="sym-1585414"></a>

## UMultiLineEditableTextBox::GetText

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 198 · function

```
FText UMultiLineEditableTextBox::GetText() const
```

AST · строки 198–206

```
200 Если ( MyEditableTextBlock.IsValid() )
202   Возвращает MyEditableTextBlock->GetText()
205 Возвращает Text
```

<a id="sym-1585415"></a>

## UMultiLineEditableTextBox::SetText

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 208 · function

```
void UMultiLineEditableTextBox::SetText(FText InText)
```

AST · строки 208–218

```
210 Если (SetTextInternal(InText))
212   Если (MyEditableTextBlock.IsValid())
214     Вызывает MyEditableTextBlock->SetText(Text)
216   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Text)
```

<a id="sym-1585416"></a>

## UMultiLineEditableTextBox::SetTextInternal

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 220 · function

```
bool UMultiLineEditableTextBox::SetTextInternal(const FText & InText)
```

AST · строки 220–229

```
222 Если (!Text.IdenticalTo(InText, ETextIdenticalModeFlags::DeepCompare | ETextIdenticalModeFlags::LexicalCompareInvariants))
224   Записывает в Text значение InText
225   Возвращает true
228 Возвращает false
```

<a id="sym-1585417"></a>

## UMultiLineEditableTextBox::GetHintText

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 231 · function

```
FText UMultiLineEditableTextBox::GetHintText() const
```

AST · строки 231–239

```
233 Если (MyEditableTextBlock.IsValid())
235   Возвращает MyEditableTextBlock->GetHintText()
238 Возвращает HintText
```

<a id="sym-1585418"></a>

## UMultiLineEditableTextBox::SetHintText

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 241 · function

```
void UMultiLineEditableTextBox::SetHintText(FText InHintText)
```

AST · строки 241–250

```
243 Записывает в HintText значение InHintText
244 Вызывает HintTextDelegate.Clear()
245 Если ( MyEditableTextBlock.IsValid() )
247   Объявляет — TAttribute<FText> HintTextBinding = PROPERTY_BINDING(FText, HintText);
248   Вызывает MyEditableTextBlock->SetHintText(HintTextBinding)
```

<a id="sym-1585419"></a>

## UMultiLineEditableTextBox::SetError

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 252 · function

```
void UMultiLineEditableTextBox::SetError(FText InError)
```

AST · строки 252–258

```
254 Если ( MyEditableTextBlock.IsValid() )
256   Вызывает MyEditableTextBlock->SetError(InError)
```

<a id="sym-1585420"></a>

## UMultiLineEditableTextBox::GetIsReadOnly

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 260 · function

```
bool UMultiLineEditableTextBox::GetIsReadOnly() const
```

AST · строки 260–263

```
262 Возвращает bIsReadOnly
```

<a id="sym-1585421"></a>

## UMultiLineEditableTextBox::SetIsReadOnly

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 265 · function

```
void UMultiLineEditableTextBox::SetIsReadOnly(bool bReadOnly)
```

AST · строки 265–273

```
267 Записывает в bIsReadOnly значение bReadOnly
269 Если ( MyEditableTextBlock.IsValid() )
271   Вызывает MyEditableTextBlock->SetIsReadOnly(bIsReadOnly)
```

<a id="sym-1585422"></a>

## UMultiLineEditableTextBox::SetTextStyle

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 277 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UMultiLineEditableTextBox::SetTextStyle(const FTextBlockStyle & InTextStyle)
```

AST · строки 277–285

```
279 Вызывает WidgetStyle.SetTextStyle(InTextStyle)
281 Если (MyEditableTextBlock.IsValid())
283   Вызывает MyEditableTextBlock->SetTextStyle(&InTextStyle)
```

<a id="sym-1585423"></a>

## UMultiLineEditableTextBox::SetForegroundColor

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 287 · function

```
void UMultiLineEditableTextBox::SetForegroundColor(FLinearColor color)
```

AST · строки 287–293

```
289 Если (MyEditableTextBlock.IsValid())
291   Вызывает MyEditableTextBlock->SetForegroundColor(color)
```

<a id="sym-1585424"></a>

## UMultiLineEditableTextBox::HandleOnTextChanged

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 295 · function

```
void UMultiLineEditableTextBox::HandleOnTextChanged(const FText & InText)
```

AST · строки 295–302

```
297 Если (SetTextInternal(InText))
299   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Text)
300   Вызывает OnTextChanged.Broadcast(InText)
```

<a id="sym-1585425"></a>

## UMultiLineEditableTextBox::HandleOnTextCommitted

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 304 · function

```
void UMultiLineEditableTextBox::HandleOnTextCommitted(const FText & InText,ETextCommit::Type CommitMethod)
```

AST · строки 304–311

```
306 Если (SetTextInternal(InText))
308   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Text)
310 Вызывает OnTextCommitted.Broadcast(InText, CommitMethod)
```

<a id="sym-1585426"></a>

## UMultiLineEditableTextBox::GetPaletteCategory

Source/Runtime/UMG/Private/Components/MultiLineEditableTextBox.cpp, строка 315 · function

```
const FText UMultiLineEditableTextBox::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Input", "Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает LOCTEXT("Input", "Input")
```

<a id="sym-1585427"></a>

## UNamedSlot::UNamedSlot

Source/Runtime/UMG/Private/Components/NamedSlot.cpp, строка 17 · function

```
UNamedSlot::UNamedSlot(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–22

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в bIsVariable значение true
21 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-1585428"></a>

## UNamedSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/NamedSlot.cpp, строка 24 · function

```
void UNamedSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 24–29

```
26 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
28 Вызывает MyBox.Reset()
```

<a id="sym-1585429"></a>

## UNamedSlot::RebuildWidget

Source/Runtime/UMG/Private/Components/NamedSlot.cpp, строка 31 · function

```
TSharedRef<SWidget> UNamedSlot::RebuildWidget()
```

AST · строки 31–59

```
33 Записывает в MyBox значение SNew(SBox)
35 Если ( IsDesignTime() )
37   Вызывает MyBox->SetContent( SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(GetFName())) ] )
49 Если ( GetChildrenCount() > 0 )
51   Объявляет — UPanelSlot* ContentSlot = GetContentSlot();
52   Если ( ContentSlot->Content )
54     Вызывает MyBox->SetContent(ContentSlot->Content->TakeWidget())
58 Возвращает MyBox.ToSharedRef()
```

<a id="sym-1585430"></a>

## UNamedSlot::OnSlotAdded

Source/Runtime/UMG/Private/Components/NamedSlot.cpp, строка 61 · function

```
void UNamedSlot::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 61–68

```
64 Если ( MyBox.IsValid() && InSlot->Content )
66   Вызывает MyBox->SetContent(InSlot->Content->TakeWidget())
```

<a id="sym-1585431"></a>

## UNamedSlot::OnSlotRemoved

Source/Runtime/UMG/Private/Components/NamedSlot.cpp, строка 70 · function

```
void UNamedSlot::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 70–90

```
73 Если ( MyBox.IsValid() )
75   Вызывает MyBox->SetContent(SNullWidget::NullWidget)
77   Если ( IsDesignTime() )
79     Вызывает MyBox->SetContent( SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(GetFName())) ] )
```

<a id="sym-1585432"></a>

## UNamedSlot::GetPaletteCategory

Source/Runtime/UMG/Private/Components/NamedSlot.cpp, строка 94 · function

```
const FText UNamedSlot::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Common", "Common". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает LOCTEXT("Common", "Common")
```

<a id="sym-1585433"></a>

## UNamedSlot::GetSlotGUID

Source/Runtime/UMG/Private/Components/NamedSlot.cpp, строка 99 · function

```
FGuid UNamedSlot::GetSlotGUID() const
```

AST · строки 99–102

```
101 Возвращает SlotGuid
```

<a id="sym-1585434"></a>

## UNamedSlot::Serialize

Source/Runtime/UMG/Private/Components/NamedSlot.cpp, строка 105 · function

```
void UNamedSlot::Serialize(FArchive & Ar)
```

AST · строки 105–110

```
107 Вызывает Super::Serialize(Ar)
109 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
```

<a id="sym-1585435"></a>

## UNamedSlot::PostLoad

Source/Runtime/UMG/Private/Components/NamedSlot.cpp, строка 112 · function

```
void UNamedSlot::PostLoad()
```

AST · строки 112–124

```
114 Вызывает Super::PostLoad()
116 Ветка препроцессора — #if WITH_EDITORONLY_DATA
117   Объявляет — const int32 FortniteMainBranchObjectVersion = GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID);
119   Если (FortniteMainBranchObjectVersion < FFortniteMainBranchObjectVersion::WidgetInheritedNamedSlots)
121     Записывает в bExposeOnInstanceOnly значение true
```

<a id="sym-1585436"></a>

## UNamedSlotInterface::UNamedSlotInterface

Source/Runtime/UMG/Private/Components/NamedSlotInterface.cpp, строка 8 · function

```
UNamedSlotInterface::UNamedSlotInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1585437"></a>

## INamedSlotInterface::ContainsContent

Source/Runtime/UMG/Private/Components/NamedSlotInterface.cpp, строка 13 · function

```
bool INamedSlotInterface::ContainsContent(UWidget * Content) const
```

AST · строки 13–16

```
15 Возвращает FindSlotForContent(Content) != NAME_None
```

<a id="sym-1585438"></a>

## INamedSlotInterface::FindSlotForContent

Source/Runtime/UMG/Private/Components/NamedSlotInterface.cpp, строка 18 · function

```
FName INamedSlotInterface::FindSlotForContent(UWidget * Content) const
```

AST · строки 18–32

```
20 Объявляет — TArray<FName> SlotNames;
21 Вызывает GetSlotNames(SlotNames)
23 Перебор — for ( const FName& SlotName : SlotNames )
25   Если ( GetContentForSlot(SlotName) == Content )
27     Возвращает SlotName
31 Возвращает NAME_None
```

<a id="sym-1585439"></a>

## INamedSlotInterface::ReleaseNamedSlotSlateResources

Source/Runtime/UMG/Private/Components/NamedSlotInterface.cpp, строка 34 · function

```
void INamedSlotInterface::ReleaseNamedSlotSlateResources(bool bReleaseChildren)
```

AST · строки 34–49

```
36 Если ( bReleaseChildren )
38   Объявляет — TArray<FName> SlotNames;
39   Вызывает GetSlotNames(SlotNames)
41   Перебор — for ( const FName& SlotName : SlotNames )
43     Если ( UWidget* Content = GetContentForSlot(SlotName) )
45       Вызывает Content->ReleaseSlateResources(bReleaseChildren)
```

<a id="sym-1585440"></a>

## INamedSlotInterface::SetNamedSlotDesignerFlags

Source/Runtime/UMG/Private/Components/NamedSlotInterface.cpp, строка 53 · function

```
void INamedSlotInterface::SetNamedSlotDesignerFlags(EWidgetDesignFlags NewFlags)
```

AST · строки 53–65

```
55 Объявляет — TArray<FName> SlotNames;
56 Вызывает GetSlotNames(SlotNames)
58 Перебор — for (const FName& SlotName : SlotNames)
60   Если (UWidget* Content = GetContentForSlot(SlotName))
62     Вызывает Content->SetDesignerFlags(NewFlags)
```

<a id="sym-1585441"></a>

## UNativeWidgetHost::UNativeWidgetHost

Source/Runtime/UMG/Private/Components/NativeWidgetHost.cpp, строка 18 · function

```
UNativeWidgetHost::UNativeWidgetHost(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–22

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bIsVariable значение false
```

<a id="sym-1585442"></a>

## UNativeWidgetHost::SetContent

Source/Runtime/UMG/Private/Components/NativeWidgetHost.cpp, строка 24 · function

```
void UNativeWidgetHost::SetContent(TSharedRef<SWidget> InContent)
```

AST · строки 24–37

```
26 Если (NativeWidget != InContent)
28   Записывает в NativeWidget значение InContent
30   Объявляет — TSharedPtr<SWidget> StableMyWidget = MyWidget.Pin();
31   Если (StableMyWidget.IsValid())
33     Объявляет — TSharedPtr<SBox> MyBox = StaticCastSharedPtr<SBox>(StableMyWidget);
34     Вызывает MyBox->SetContent(InContent)
```

<a id="sym-1585443"></a>

## UNativeWidgetHost::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/NativeWidgetHost.cpp, строка 39 · function

```
void UNativeWidgetHost::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 39–44

```
41 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
43 Вызывает NativeWidget.Reset()
```

<a id="sym-1585444"></a>

## UNativeWidgetHost::RebuildWidget

Source/Runtime/UMG/Private/Components/NativeWidgetHost.cpp, строка 46 · function

```
TSharedRef<SWidget> UNativeWidgetHost::RebuildWidget()
```

AST · строки 46–52

```
48 Возвращает SNew(SBox) [ ( NativeWidget.IsValid() ) ? NativeWidget.ToSharedRef() : GetDefaultContent() ]
```

<a id="sym-1585445"></a>

## UNativeWidgetHost::GetDefaultContent

Source/Runtime/UMG/Private/Components/NativeWidgetHost.cpp, строка 54 · function

```
TSharedRef<SWidget> UNativeWidgetHost::GetDefaultContent()
```

AST · строки 54–72

```
56 Если ( IsDesignTime() )
58   Возвращает SNew(SBorder) .Visibility(EVisibility::HitTestInvisible) .BorderImage(FUMGStyle::Get().GetBrush("MarchingAnts")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NativeWidgetHostText", "Slate Widget Host")) ]
68 Иначе
70   Возвращает SNullWidget::NullWidget
```

<a id="sym-1585446"></a>

## UNativeWidgetHost::GetPaletteCategory

Source/Runtime/UMG/Private/Components/NativeWidgetHost.cpp, строка 76 · function

```
const FText UNativeWidgetHost::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Primitive", "Primitive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает LOCTEXT("Primitive", "Primitive")
```

<a id="sym-1585447"></a>

## UOverlay::UOverlay

Source/Runtime/UMG/Private/Components/Overlay.cpp, строка 13 · function

```
UOverlay::UOverlay(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в bIsVariable значение false
17 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-1585448"></a>

## UOverlay::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/Overlay.cpp, строка 20 · function

```
void UOverlay::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 20–25

```
22 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
24 Вызывает MyOverlay.Reset()
```

<a id="sym-1585449"></a>

## UOverlay::AddChildToOverlay

Source/Runtime/UMG/Private/Components/Overlay.cpp, строка 27 · function

```
UOverlaySlot * UOverlay::AddChildToOverlay(UWidget * Content)
```

AST · строки 27–30

```
29 Возвращает Cast<UOverlaySlot>(Super::AddChild(Content))
```

<a id="sym-1585450"></a>

## UOverlay::GetSlotClass

Source/Runtime/UMG/Private/Components/Overlay.cpp, строка 32 · function

```
UClass * UOverlay::GetSlotClass() const
```

Возвращает результат UOverlaySlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает UOverlaySlot::StaticClass()
```

<a id="sym-1585451"></a>

## UOverlay::OnSlotAdded

Source/Runtime/UMG/Private/Components/Overlay.cpp, строка 37 · function

```
void UOverlay::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 37–44

```
40 Если ( MyOverlay.IsValid() )
42   Вызывает CastChecked<UOverlaySlot>(InSlot)->BuildSlot(MyOverlay.ToSharedRef())
```

<a id="sym-1585452"></a>

## UOverlay::OnSlotRemoved

Source/Runtime/UMG/Private/Components/Overlay.cpp, строка 46 · function

```
void UOverlay::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 46–57

```
49 Если ( MyOverlay.IsValid() && InSlot->Content)
51   Объявляет — TSharedPtr<SWidget> Widget = InSlot->Content->GetCachedWidget();
52   Если ( Widget.IsValid() )
54     Вызывает MyOverlay->RemoveSlot(Widget.ToSharedRef())
```

<a id="sym-1585453"></a>

## UOverlay::ReplaceOverlayChildAt

Source/Runtime/UMG/Private/Components/Overlay.cpp, строка 59 · function

```
bool UOverlay::ReplaceOverlayChildAt(int32 Index,UWidget * Content)
```

AST · строки 59–69

```
61 Если (!Slots.IsValidIndex(Index) || Content == nullptr)
63   Возвращает false
66 Объявляет — UOverlaySlot* OverlaySlot = CastChecked<UOverlaySlot>(Slots[Index]);
67 Вызывает OverlaySlot->ReplaceContent(Content)
68 Возвращает true
```

<a id="sym-1585454"></a>

## UOverlay::RebuildWidget

Source/Runtime/UMG/Private/Components/Overlay.cpp, строка 71 · function

```
TSharedRef<SWidget> UOverlay::RebuildWidget()
```

AST · строки 71–85

```
73 Записывает в MyOverlay значение SNew(SOverlay)
75 Перебор — for ( UPanelSlot* PanelSlot : Slots )
77   Если ( UOverlaySlot* TypedSlot = Cast<UOverlaySlot>(PanelSlot) )
79     Записывает в TypedSlot->Parent значение this
80     Вызывает TypedSlot->BuildSlot(MyOverlay.ToSharedRef())
84 Возвращает MyOverlay.ToSharedRef()
```

<a id="sym-1585455"></a>

## UOverlay::GetPaletteCategory

Source/Runtime/UMG/Private/Components/Overlay.cpp, строка 89 · function

```
const FText UOverlay::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Panel", "Panel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает LOCTEXT("Panel", "Panel")
```

<a id="sym-1585456"></a>

## UOverlaySlot::UOverlaySlot

Source/Runtime/UMG/Private/Components/OverlaySlot.cpp, строка 12 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UOverlaySlot::UOverlaySlot(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–18

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в HorizontalAlignment значение HAlign_Left
16 Записывает в VerticalAlignment значение VAlign_Top
17 Записывает в Slot значение nullptr
```

<a id="sym-1585457"></a>

## UOverlaySlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/OverlaySlot.cpp, строка 20 · function

```
void UOverlaySlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 20–25

```
22 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
24 Записывает в Slot значение nullptr
```

<a id="sym-1585458"></a>

## UOverlaySlot::BuildSlot

Source/Runtime/UMG/Private/Components/OverlaySlot.cpp, строка 27 · function

```
void UOverlaySlot::BuildSlot(TSharedRef<SOverlay> Overlay)
```

AST · строки 27–37

```
29 Операция — Overlay->AddSlot() .Expose(Slot) .Padding(Padding) .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) [ Content == nullptr ? SNullWidget::NullWidget : Content->TakeWidget() ]
```

<a id="sym-1585459"></a>

## UOverlaySlot::ReplaceContent

Source/Runtime/UMG/Private/Components/OverlaySlot.cpp, строка 39 · function

```
void UOverlaySlot::ReplaceContent(UWidget * NewContent)
```

AST · строки 39–67

```
41 Если (Content != NewContent)
43   Если (NewContent)
45     Вызывает NewContent->RemoveFromParent()
48   Если (UWidget* PreviousWidget = Content)
51     Записывает в PreviousWidget->Slot значение nullptr
52     Вызывает PreviousWidget->RemoveFromParent()
55   Записывает в Content значение NewContent
57   Если (Content)
59     Записывает в Content->Slot значение this
62   Если (Slot)
64     Вызывает Slot->AttachWidget(Content == nullptr ? SNullWidget::NullWidget : Content->TakeWidget())
```

<a id="sym-1585460"></a>

## UOverlaySlot::SetPadding

Source/Runtime/UMG/Private/Components/OverlaySlot.cpp, строка 69 · function

```
void UOverlaySlot::SetPadding(FMargin InPadding)
```

AST · строки 69–76

```
71 Записывает в Padding значение InPadding
72 Если ( Slot )
74   Вызывает Slot->SetPadding(InPadding)
```

<a id="sym-1585461"></a>

## UOverlaySlot::GetPadding

Source/Runtime/UMG/Private/Components/OverlaySlot.cpp, строка 78 · function

```
FMargin UOverlaySlot::GetPadding() const
```

AST · строки 78–81

```
80 Возвращает Padding
```

<a id="sym-1585462"></a>

## UOverlaySlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/OverlaySlot.cpp, строка 83 · function

```
void UOverlaySlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 83–90

```
85 Записывает в HorizontalAlignment значение InHorizontalAlignment
86 Если ( Slot )
88   Вызывает Slot->SetHorizontalAlignment(InHorizontalAlignment)
```

<a id="sym-1585463"></a>

## UOverlaySlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/OverlaySlot.cpp, строка 92 · function

```
EHorizontalAlignment UOverlaySlot::GetHorizontalAlignment() const
```

AST · строки 92–95

```
94 Возвращает HorizontalAlignment
```

<a id="sym-1585464"></a>

## UOverlaySlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/OverlaySlot.cpp, строка 97 · function

```
void UOverlaySlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 97–104

```
99 Записывает в VerticalAlignment значение InVerticalAlignment
100 Если ( Slot )
102   Вызывает Slot->SetVerticalAlignment(InVerticalAlignment)
```

<a id="sym-1585465"></a>

## UOverlaySlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/OverlaySlot.cpp, строка 106 · function

```
EVerticalAlignment UOverlaySlot::GetVerticalAlignment() const
```

AST · строки 106–109

```
108 Возвращает VerticalAlignment
```

<a id="sym-1585466"></a>

## UOverlaySlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/OverlaySlot.cpp, строка 111 · function

```
void UOverlaySlot::SynchronizeProperties()
```

AST · строки 111–116

```
113 Вызывает SetPadding(Padding)
114 Вызывает SetHorizontalAlignment(HorizontalAlignment)
115 Вызывает SetVerticalAlignment(VerticalAlignment)
```

<a id="sym-1585467"></a>

## UPanelSlot::UPanelSlot

Source/Runtime/UMG/Private/Components/PanelSlot.cpp, строка 11 · function

```
UPanelSlot::UPanelSlot(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1585468"></a>

## UPanelSlot::GetContent

Source/Runtime/UMG/Private/Components/PanelSlot.cpp, строка 16 · function

```
UWidget * UPanelSlot::GetContent() const
```

AST · строки 16–19

```
18 Возвращает Content
```

<a id="sym-1585469"></a>

## UPanelSlot::IsDesignTime

Source/Runtime/UMG/Private/Components/PanelSlot.cpp, строка 22 · function

```
bool UPanelSlot::IsDesignTime() const
```

Возвращает результат Parent->IsDesignTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Parent->IsDesignTime()
```

<a id="sym-1585470"></a>

## UPanelSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/PanelSlot.cpp, строка 28 · function

```
void UPanelSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 28–37

```
30 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
33 Если (IsValid(Content) && !Content->IsA<UUserWidget>())
35   Вызывает Content->ReleaseSlateResources(bReleaseChildren)
```

<a id="sym-1585471"></a>

## UPanelWidget::UPanelWidget

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 12 · function

```
UPanelWidget::UPanelWidget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer) , bCanHaveMultipleChildren(true)
15 Пустое тело функции.
```

<a id="sym-1585472"></a>

## UPanelWidget::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 18 · function

```
void UPanelWidget::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 18–32

```
20 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
22 Если ( bReleaseChildren )
24   Цикл — for ( int32 SlotIndex = 0; SlotIndex < Slots.Num(); SlotIndex++ )
26     Если ( Slots[SlotIndex] && Slots[SlotIndex]->Content != nullptr )
28       Вызывает Slots[SlotIndex]->ReleaseSlateResources(bReleaseChildren)
```

<a id="sym-1585473"></a>

## UPanelWidget::GetChildrenCount

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 34 · function

```
int32 UPanelWidget::GetChildrenCount() const
```

Возвращает результат Slots.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает Slots.Num()
```

<a id="sym-1585474"></a>

## UPanelWidget::GetChildAt

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 39 · function

```
UWidget * UPanelWidget::GetChildAt(int32 Index) const
```

AST · строки 39–53

```
42 Если (Slots.IsValidIndex(Index))
46   Если (UPanelSlot* ChildSlot = Slots[Index])
48     Возвращает ChildSlot->Content
52 Возвращает nullptr
```

<a id="sym-1585475"></a>

## UPanelWidget::GetAllChildren

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 55 · function

```
TArray<UWidget * > UPanelWidget::GetAllChildren() const
```

AST · строки 55–66

```
57 Объявляет — TArray<UWidget*> Result;
58 Вызывает Result.Reserve(Slots.Num())
60 Перебор — for(UPanelSlot* ChildSlot : Slots)
62   Вызывает Result.Add(ChildSlot->Content)
65 Возвращает Result
```

<a id="sym-1585476"></a>

## UPanelWidget::GetChildIndex

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 68 · function

```
int32 UPanelWidget::GetChildIndex(const UWidget * Content) const
```

AST · строки 68–82

```
70 Если (Content)
72   Объявляет — const int32 ChildCount = GetChildrenCount();
73   Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildCount; ChildIndex++)
75     Если (GetChildAt(ChildIndex) == Content)
77       Возвращает ChildIndex
81 Возвращает INDEX_NONE
```

<a id="sym-1585477"></a>

## UPanelWidget::HasChild

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 84 · function

```
bool UPanelWidget::HasChild(UWidget * Content) const
```

AST · строки 84–91

```
86 Если ( !Content )
88   Возвращает false
90 Возвращает ( Content->GetParent() == this )
```

<a id="sym-1585478"></a>

## UPanelWidget::RemoveChildAt

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 93 · function

```
bool UPanelWidget::RemoveChildAt(int32 Index)
```

AST · строки 93–125

```
95 Если ( Index < 0 || Index >= Slots.Num() )
97   Возвращает false
100 Объявляет — UPanelSlot* PanelSlot = Slots[Index];
101 Вызывает Slots.RemoveAt(Index)
103 Если (PanelSlot)
105   Если (PanelSlot->Content)
107     Записывает в PanelSlot->Content->Slot значение nullptr
110   Вызывает OnSlotRemoved(PanelSlot)
112   Объявляет — const bool bReleaseChildren = true;
113   Вызывает PanelSlot->ReleaseSlateResources(bReleaseChildren)
114   Записывает в PanelSlot->Parent значение nullptr
115   Записывает в PanelSlot->Content значение nullptr
117 Иначе
119   Возвращает false
122 Вызывает InvalidateLayoutAndVolatility()
124 Возвращает true
```

<a id="sym-1585479"></a>

## UPanelWidget::AddChild

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 127 · function

```
UPanelSlot * UPanelWidget::AddChild(UWidget * Content)
```

Возвращает результат AddChild с аргументами Content, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает AddChild(Content, nullptr)
```

<a id="sym-1585480"></a>

## UPanelWidget::AddChild

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 132 · function

```
UPanelSlot * UPanelWidget::AddChild(UWidget * Content,UPanelSlot * SlotTemplate)
```

AST · строки 132–182

```
134 Если (Content == nullptr)
136   Возвращает nullptr
139 Если ( !bCanHaveMultipleChildren && GetChildrenCount() > 0 )
141   Возвращает nullptr
144 Вызывает Content->RemoveFromParent()
146 Объявляет — EObjectFlags NewObjectFlags = RF_Transactional;
147 Если (HasAnyFlags(RF_Transient))
149   Обновляет NewObjectFlags операцией |= с RF_Transient
152 Объявляет — UPanelSlot* PanelSlot;
153 Если (SlotTemplate && GetSlotClass() == SlotTemplate->GetClass())
155   Объявляет — UWidget* TempContent = SlotTemplate->Content;
156   Объявляет — UPanelWidget* TempParent = SlotTemplate->Parent;
157   Записывает в SlotTemplate->Content значение nullptr
158   Записывает в SlotTemplate->Parent значение nullptr
160   Записывает в PanelSlot значение NewObject<UPanelSlot>(this, GetSlotClass(), NAME_None, NewObjectFlags, SlotTemplate)
162   Записывает в SlotTemplate->Content значение TempContent
163   Записывает в SlotTemplate->Parent значение TempParent
165 Иначе
167   Записывает в PanelSlot значение NewObject<UPanelSlot>(this, GetSlotClass(), NAME_None, NewObjectFlags)
170 Записывает в PanelSlot->Content значение Content
171 Записывает в PanelSlot->Parent значение this
173 Записывает в Content->Slot значение PanelSlot
175 Вызывает Slots.Add(PanelSlot)
177 Вызывает OnSlotAdded(PanelSlot)
179 Вызывает InvalidateLayoutAndVolatility()
181 Возвращает PanelSlot
```

<a id="sym-1585481"></a>

## UPanelWidget::InsertChildAt

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 184 · function

```
UPanelSlot * UPanelWidget::InsertChildAt(int32 Index,UWidget * Content)
```

Возвращает результат InsertChildAt с аргументами Index, Content, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает InsertChildAt(Index, Content, nullptr)
```

<a id="sym-1585482"></a>

## UPanelWidget::InsertChildAt

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 189 · function

```
UPanelSlot * UPanelWidget::InsertChildAt(int32 Index,UWidget * Content,UPanelSlot * SlotTemplate)
```

AST · строки 189–198

```
191 Если (Content)
193   Объявляет — UPanelSlot* NewSlot = AddChild(Content, SlotTemplate);
194   Вызывает ShiftChild(Index, Content)
195   Возвращает NewSlot
197 Возвращает nullptr
```

<a id="sym-1585483"></a>

## UPanelWidget::ShiftChild

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 200 · function

```
void UPanelWidget::ShiftChild(int32 Index,UWidget * Child)
```

AST · строки 200–210

```
202 Объявляет — int32 CurrentIndex = GetChildIndex(Child);
203 Если (CurrentIndex != INDEX_NONE)
205   Вызывает Slots.RemoveAt(CurrentIndex)
206   Вызывает Slots.Insert(Child->Slot, FMath::Clamp(Index, 0, Slots.Num()))
208   Вызывает InvalidateLayoutAndVolatility()
```

<a id="sym-1585484"></a>

## UPanelWidget::ReplaceChildAt

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 214 · function

```
bool UPanelWidget::ReplaceChildAt(int32 Index,UWidget * Content)
```

AST · строки 214–228

```
216 Если ( Index < 0 || Index >= Slots.Num() || Content == nullptr)
218   Возвращает false
221 Объявляет — UPanelSlot* PanelSlot = Slots[Index];
222 Записывает в PanelSlot->Content значение Content
223 Записывает в Content->Slot значение PanelSlot
225 Вызывает PanelSlot->SynchronizeProperties()
227 Возвращает true
```

<a id="sym-1585485"></a>

## UPanelWidget::ReplaceChild

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 230 · function

```
bool UPanelWidget::ReplaceChild(UWidget * CurrentChild,UWidget * NewChild)
```

AST · строки 230–242

```
232 Если (NewChild)
234   Объявляет — int32 Index = GetChildIndex(CurrentChild);
235   Если (Index != INDEX_NONE)
237     Возвращает ReplaceChildAt(Index, NewChild)
241 Возвращает false
```

<a id="sym-1585486"></a>

## UPanelWidget::SetDesignerFlags

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 244 · function

```
void UPanelWidget::SetDesignerFlags(EWidgetDesignFlags NewFlags)
```

AST · строки 244–257

```
246 Вызывает Super::SetDesignerFlags(NewFlags)
249 Объявляет — int32 Children = GetChildrenCount();
250 Цикл — for ( int32 SlotIndex = 0; SlotIndex < Children; SlotIndex++ )
252   Если ( Slots[SlotIndex]->Content != nullptr )
254     Вызывает Slots[SlotIndex]->Content->SetDesignerFlags(NewFlags)
```

<a id="sym-1585487"></a>

## UPanelWidget::RemoveChild

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 261 · function

```
bool UPanelWidget::RemoveChild(UWidget * Content)
```

AST · строки 261–270

```
263 Объявляет — int32 ChildIndex = GetChildIndex(Content);
264 Если ( ChildIndex != INDEX_NONE)
266   Возвращает RemoveChildAt(ChildIndex)
269 Возвращает false
```

<a id="sym-1585488"></a>

## UPanelWidget::HasAnyChildren

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 272 · function

```
bool UPanelWidget::HasAnyChildren() const
```

AST · строки 272–275

```
274 Возвращает GetChildrenCount() > 0
```

<a id="sym-1585489"></a>

## UPanelWidget::ClearChildren

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 277 · function

```
void UPanelWidget::ClearChildren()
```

AST · строки 277–283

```
279 Цикл — for ( int32 ChildIndex = GetChildrenCount() - 1; ChildIndex >= 0; ChildIndex-- )
281   Вызывает RemoveChildAt(ChildIndex)
```

<a id="sym-1585490"></a>

## UPanelWidget::RebuildDesignWidget

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 287 · function

```
TSharedRef<SWidget> UPanelWidget::RebuildDesignWidget(TSharedRef<SWidget> Content)
```

Возвращает результат CreateDesignerOutline с аргументами Content. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает CreateDesignerOutline(Content)
```

<a id="sym-1585491"></a>

## UPanelWidget::PostLoad

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 294 · function

```
void UPanelWidget::PostLoad()
```

AST · строки 294–307

```
296 Вызывает Super::PostLoad()
298 Цикл — for ( int32 SlotIndex = 0; SlotIndex < Slots.Num(); SlotIndex++ )
301   Если (!Slots[SlotIndex] || Slots[SlotIndex]->Content == nullptr)
303     Вызывает Slots.RemoveAt(SlotIndex)
304     Операция — SlotIndex--
```

<a id="sym-1585492"></a>

## UPanelWidget::GetSlots

Source/Runtime/UMG/Private/Components/PanelWidget.cpp, строка 309 · function

```
const TArray<UPanelSlot * > & UPanelWidget::GetSlots() const
```

Границы Ctags · строки 309–312

```
311 Возвращает Slots
```

<a id="sym-1585493"></a>

## UPostBufferBlurUpdater::GetRenderThreadProxy

Source/Runtime/UMG/Private/Components/PostBufferBlurUpdater.cpp, строка 26 · function

```
TSharedPtr<FSlatePostProcessorUpdaterProxy> UPostBufferBlurUpdater::GetRenderThreadProxy() const
```

AST · строки 26–35

```
28 Объявляет — TSharedPtr<FSlatePostProcessorUpdaterProxy> Proxy = nullptr;
29 Ветка препроцессора — #if !UE_SERVER
30   Объявляет — TSharedPtr<FPostBufferBlurUpdaterProxy> BlurProxy = MakeShared<FPostBufferBlurUpdaterProxy>();
31   Записывает в BlurProxy->GaussianBlurStrength_RenderThread значение GaussianBlurStrength
32   Записывает в Proxy значение BlurProxy
34 Возвращает Proxy
```

<a id="sym-1585494"></a>

## FPostBufferBlurUpdaterProxy::UpdateProcessor_RenderThread

Source/Runtime/UMG/Private/Components/PostBufferBlurUpdater.cpp, строка 41 · function

```
void FPostBufferBlurUpdaterProxy::UpdateProcessor_RenderThread(TSharedPtr<FSlateRHIPostBufferProcessorProxy> InProcessor) const
```

AST · строки 41–48

```
43 Ветка препроцессора — #if !UE_SERVER
44   Объявляет — TSharedPtr<FSlatePostBufferBlurProxy> BlurRHIProxy = StaticCastSharedPtr<FSlatePostBufferBlurProxy>(InProcessor);
45   Объявляет — const int32 MaxBlurStrength = CVarUmgMaxPostBufferBlurStrength.GetValueOnRenderThread();
46   Записывает в BlurRHIProxy->GaussianBlurStrength_RenderThread значение (MaxBlurStrength >= 0) ? FMath::Min(GaussianBlurStrength_RenderThread, MaxBlurStrength) : GaussianBlurStrength_RenderThread
```

<a id="sym-1585495"></a>

## UPostBufferUpdate::UPostBufferUpdate

Source/Runtime/UMG/Private/Components/PostBufferUpdate.cpp, строка 14 · function

```
UPostBufferUpdate::UPostBufferUpdate()
```

AST · строки 14–22

```
16 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bUpdateOnlyPaintArea = true;
18 Записывает в bPerformDefaultPostBufferUpdate значение false
19 Записывает в BuffersToUpdate значение {}
20 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS UpdateBufferInfos = {};
```

<a id="sym-1585496"></a>

## UPostBufferUpdate::RebuildWidget

Source/Runtime/UMG/Private/Components/PostBufferUpdate.cpp, строка 24 · function

```
TSharedRef<SWidget> UPostBufferUpdate::RebuildWidget()
```

AST с фрагментами · строки 24–67

```
26 Записывает в MyPostBufferUpdate значение SNew(SPostBufferUpdate) .bUsePaintGeometry(true)
29 Объявляет — bool bSetBuffersToUpdate = true;
31 Ветка препроцессора — #if WITH_EDITOR
32   Если (IsDesignTime())
34     Записывает в bSetBuffersToUpdate значение false
38 Если (bSetBuffersToUpdate)
40   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!UpdateBufferInfos.IsEmpty())
43   Объявляет — TArray<ESlatePostRT> TempBuffersToUpdate;
44   Объявляет — TMap<ESlatePostRT, TSharedPtr<FSlatePostProcessorUpdaterProxy>> TempProcessorUpdaters;
46   Перебор — for (const FSlatePostBufferUpdateInfo& UpdateBufferInfo : UpdateBufferInfos)
48     Вызывает TempBuffersToUpdate.Add(UpdateBufferInfo.BufferToUpdate)
49     Если (TObjectPtr<USlatePostBufferProcessorUpdater> PostParamUpdater = UpdateBufferInfo.PostParamUpdater)
51       Объявляет — TSharedPtr<FSlatePostProcessorUpdaterProxy> PostParamUpdaterProxy = PostParamUpdater->GetRenderThreadProxy();
52       Вызывает TempProcessorUpdaters.Add(UpdateBufferInfo.BufferToUpdate, PostParamUpdaterProxy)
56   Вызывает MyPostBufferUpdate->SetBuffersToUpdate(TempBuffersToUpdate)
57   Вызывает MyPostBufferUpdate->SetProcessorUpdaters(TempProcessorUpdaters)
59   Операция — else { MyPostBufferUpdate->SetBuffersToUpdate(BuffersToUpdate)
63 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585497"></a>

## UPostBufferUpdate::SynchronizeProperties

Source/Runtime/UMG/Private/Components/PostBufferUpdate.cpp, строка 69 · function

```
void UPostBufferUpdate::SynchronizeProperties()
```

AST с фрагментами · строки 69–116

```
71 Вызывает Super::SynchronizeProperties()
73 Если (!MyPostBufferUpdate.IsValid())
75   Завершает вызов без значения
78 Вызывает MyPostBufferUpdate->SetUsePaintGeometry(true)
80 Объявляет — bool bSetBuffersToUpdate = true;
82 Ветка препроцессора — #if WITH_EDITOR
83   Если (IsDesignTime())
85     Записывает в bSetBuffersToUpdate значение false
89 Если (bSetBuffersToUpdate)
91   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!UpdateBufferInfos.IsEmpty())
94   Объявляет — TArray<ESlatePostRT> TempBuffersToUpdate;
95   Объявляет — TMap<ESlatePostRT, TSharedPtr<FSlatePostProcessorUpdaterProxy>> TempProcessorUpdaters;
97   Перебор — for (const FSlatePostBufferUpdateInfo& UpdateBufferInfo : UpdateBufferInfos)
99     Вызывает TempBuffersToUpdate.Add(UpdateBufferInfo.BufferToUpdate)
100     Если (TObjectPtr<USlatePostBufferProcessorUpdater> PostParamUpdater = UpdateBufferInfo.PostParamUpdater)
102       Объявляет — TSharedPtr<FSlatePostProcessorUpdaterProxy> PostParamUpdaterProxy = PostParamUpdater->GetRenderThreadProxy();
103       Вызывает TempProcessorUpdaters.Add(UpdateBufferInfo.BufferToUpdate, PostParamUpdaterProxy)
107   Вызывает MyPostBufferUpdate->SetBuffersToUpdate(TempBuffersToUpdate)
108   Вызывает MyPostBufferUpdate->SetProcessorUpdaters(TempProcessorUpdaters)
110   Операция — else { MyPostBufferUpdate->SetBuffersToUpdate(BuffersToUpdate)
114 Фрагмент с неоднозначным синтаксисом — PRAGMA_ENABLE_DEPRECATION_WARNINGS }
```

<a id="sym-1585498"></a>

## UPostBufferUpdate::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/PostBufferUpdate.cpp, строка 118 · function

```
void UPostBufferUpdate::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 118–128

```
120 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
122 Если (MyPostBufferUpdate.IsValid())
124   Вызывает MyPostBufferUpdate->ReleasePostBufferUpdater()
127 Вызывает MyPostBufferUpdate.Reset()
```

<a id="sym-1585499"></a>

## UPostBufferUpdate::DoesUpdateSlatePostRT

Source/Runtime/UMG/Private/Components/PostBufferUpdate.cpp, строка 131 · function

```
bool UPostBufferUpdate::DoesUpdateSlatePostRT(ESlatePostRT SlateBufferBits) const
```

AST · строки 131–142

```
133 Перебор — for (const FSlatePostBufferUpdateInfo& Info : UpdateBufferInfos)
135   Если (static_cast<uint8>(SlateBufferBits) & static_cast<uint8>(Info.BufferToUpdate))
137     Возвращает true
141 Возвращает false
```

<a id="sym-1585500"></a>

## UProgressBar::UProgressBar

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 15 · function

```
UProgressBar::UProgressBar(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 15–37

```
16 Инициализирует — : Super(ObjectInitializer)
18 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WidgetStyle = UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetProgressBarStyle();
21 Ветка препроцессора — #if WITH_EDITOR
22   Если (IsEditorWidget())
24     Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetProgressBarStyle()
28 Записывает в WidgetStyle.FillImage.TintColor значение FLinearColor::White
30 Записывает в BarFillType значение EProgressBarFillType::LeftToRight
31 Записывает в BarFillStyle значение EProgressBarFillStyle::Mask
32 Записывает в bIsMarquee значение false
33 Записывает в Percent значение 0
34 Записывает в FillColorAndOpacity значение FLinearColor::White
35 Записывает в BorderPadding значение FVector2D(0, 0)
36 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585501"></a>

## UProgressBar::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 39 · function

```
void UProgressBar::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 39–44

```
41 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
43 Вызывает MyProgressBar.Reset()
```

<a id="sym-1585502"></a>

## UProgressBar::RebuildWidget

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 46 · function

```
TSharedRef<SWidget> UProgressBar::RebuildWidget()
```

AST · строки 46–51

```
48 Записывает в MyProgressBar значение SNew(SProgressBar)
50 Возвращает MyProgressBar.ToSharedRef()
```

<a id="sym-1585503"></a>

## UProgressBar::SynchronizeProperties

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 54 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UProgressBar::SynchronizeProperties()
```

AST с фрагментами · строки 54–73

```
56 Вызывает Super::SynchronizeProperties()
58 Если (!MyProgressBar.IsValid())
60   Завершает вызов без значения
63 Объявляет — TAttribute< TOptional<float> > PercentBinding = OPTIONAL_BINDING_CONVERT(float, Percent, TOptional<float>, ConvertFloatToOptionalFloat);
64 Объявляет — TAttribute<FSlateColor> FillColorAndOpacityBinding = PROPERTY_BINDING(FSlateColor, FillColorAndOpacity);
66 Вызывает MyProgressBar->SetStyle(&WidgetStyle)
68 Вызывает MyProgressBar->SetBarFillType(BarFillType)
69 Вызывает MyProgressBar->SetBarFillStyle(BarFillStyle)
70 Вызывает MyProgressBar->SetPercent(bIsMarquee ? TOptional<float>() : PercentBinding)
71 Вызывает MyProgressBar->SetFillColorAndOpacity(FillColorAndOpacityBinding)
72 Вызывает MyProgressBar->SetBorderPadding(BorderPadding)
```

<a id="sym-1585504"></a>

## UProgressBar::GetWidgetStyle

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 75 · function

```
const FProgressBarStyle & UProgressBar::GetWidgetStyle() const
```

Границы Ctags · строки 75–78

```
77 Возвращает WidgetStyle
```

<a id="sym-1585505"></a>

## UProgressBar::SetWidgetStyle

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 80 · function

```
void UProgressBar::SetWidgetStyle(const FProgressBarStyle & InStyle)
```

AST · строки 80–87

```
82 Записывает в WidgetStyle значение InStyle
83 Если (MyProgressBar.IsValid())
85   Вызывает MyProgressBar->SetStyle(&WidgetStyle)
```

<a id="sym-1585506"></a>

## UProgressBar::GetPercent

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 89 · function

```
float UProgressBar::GetPercent() const
```

AST · строки 89–92

```
91 Возвращает Percent
```

<a id="sym-1585507"></a>

## UProgressBar::SetPercent

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 94 · function

```
void UProgressBar::SetPercent(float InPercent)
```

AST · строки 94–101

```
96 Записывает в Percent значение InPercent
97 Если (MyProgressBar.IsValid())
99   Вызывает MyProgressBar->SetPercent(InPercent)
```

<a id="sym-1585508"></a>

## UProgressBar::GetBarFillType

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 103 · function

```
EProgressBarFillType::Type UProgressBar::GetBarFillType() const
```

AST · строки 103–106

```
105 Возвращает BarFillType
```

<a id="sym-1585509"></a>

## UProgressBar::SetBarFillType

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 108 · function

```
void UProgressBar::SetBarFillType(EProgressBarFillType::Type InBarFillType)
```

AST · строки 108–115

```
110 Записывает в BarFillType значение InBarFillType
111 Если (MyProgressBar.IsValid())
113   Вызывает MyProgressBar->SetBarFillType(BarFillType)
```

<a id="sym-1585510"></a>

## UProgressBar::GetBarFillStyle

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 117 · function

```
EProgressBarFillStyle::Type UProgressBar::GetBarFillStyle() const
```

AST · строки 117–120

```
119 Возвращает BarFillStyle
```

<a id="sym-1585511"></a>

## UProgressBar::SetBarFillStyle

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 122 · function

```
void UProgressBar::SetBarFillStyle(EProgressBarFillStyle::Type InBarFillStyle)
```

AST · строки 122–129

```
124 Записывает в BarFillStyle значение InBarFillStyle
125 Если (MyProgressBar.IsValid())
127   Вызывает MyProgressBar->SetBarFillStyle(BarFillStyle)
```

<a id="sym-1585512"></a>

## UProgressBar::UseMarquee

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 131 · function

```
bool UProgressBar::UseMarquee() const
```

AST · строки 131–134

```
133 Возвращает bIsMarquee
```

<a id="sym-1585513"></a>

## UProgressBar::SetIsMarquee

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 136 · function

```
void UProgressBar::SetIsMarquee(bool InbIsMarquee)
```

AST · строки 136–143

```
138 Записывает в bIsMarquee значение InbIsMarquee
139 Если (MyProgressBar.IsValid())
141   Вызывает MyProgressBar->SetPercent(bIsMarquee ? TOptional<float>() : Percent)
```

<a id="sym-1585514"></a>

## UProgressBar::GetBorderPadding

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 145 · function

```
FVector2D UProgressBar::GetBorderPadding() const
```

AST · строки 145–148

```
147 Возвращает BorderPadding
```

<a id="sym-1585515"></a>

## UProgressBar::SetBorderPadding

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 150 · function

```
void UProgressBar::SetBorderPadding(FVector2D InBorderPadding)
```

AST · строки 150–157

```
152 Записывает в BorderPadding значение InBorderPadding
153 Если (MyProgressBar.IsValid())
155   Вызывает MyProgressBar->SetBorderPadding(BorderPadding)
```

<a id="sym-1585516"></a>

## UProgressBar::GetFillColorAndOpacity

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 159 · function

```
FLinearColor UProgressBar::GetFillColorAndOpacity() const
```

AST · строки 159–162

```
161 Возвращает FillColorAndOpacity
```

<a id="sym-1585517"></a>

## UProgressBar::SetFillColorAndOpacity

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 164 · function

```
void UProgressBar::SetFillColorAndOpacity(FLinearColor Color)
```

AST · строки 164–171

```
166 Записывает в FillColorAndOpacity значение Color
167 Если (MyProgressBar.IsValid())
169   Вызывает MyProgressBar->SetFillColorAndOpacity(FillColorAndOpacity)
```

<a id="sym-1585518"></a>

## UProgressBar::GetPaletteCategory

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 176 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FText UProgressBar::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Common", "Common". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает LOCTEXT("Common", "Common")
```

<a id="sym-1585519"></a>

## UProgressBar::OnCreationFromPalette

Source/Runtime/UMG/Private/Components/ProgressBar.cpp, строка 181 · function

```
void UProgressBar::OnCreationFromPalette()
```

AST с фрагментами · строки 181–186

```
183 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FillColorAndOpacity = FLinearColor(0.f, 0.5f, 1.0f);
185 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585520"></a>

## URetainerBox::URetainerBox

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 18 · function

```
URetainerBox::URetainerBox(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 18–32

```
19 Инициализирует — : Super(ObjectInitializer)
21 Вызывает SetVisibilityInternal(ESlateVisibility::Visible)
22 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Phase = 0;
24 Записывает в PhaseCount значение 1
25 Записывает в RenderOnPhase значение true
26 Записывает в RenderOnInvalidation значение false
27 Записывает в TextureParameter значение DefaultTextureParameterName
28 Ветка препроцессора — #if WITH_EDITOR
29   Записывает в bShowEffectsInDesigner значение true
31 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585521"></a>

## URetainerBox::SetRenderingPhase

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 35 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void URetainerBox::SetRenderingPhase(int32 PhaseToRenderOn,int32 TotalRenderingPhases)
```

AST · строки 35–49

```
37 Записывает в Phase значение PhaseToRenderOn
38 Записывает в PhaseCount значение TotalRenderingPhases
40 Если ( PhaseCount < 1 )
42   Записывает в PhaseCount значение 1
45 Если (MyRetainerWidget.IsValid())
47   Вызывает MyRetainerWidget->SetRenderingPhase(Phase, PhaseCount)
```

<a id="sym-1585522"></a>

## URetainerBox::RequestRender

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 52 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void URetainerBox::RequestRender()
```

AST · строки 52–58

```
54 Если ( MyRetainerWidget.IsValid() )
56   Вызывает MyRetainerWidget->RequestRender()
```

<a id="sym-1585523"></a>

## URetainerBox::GetEffectMaterialInterface

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 61 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const UMaterialInterface * URetainerBox::GetEffectMaterialInterface() const
```

AST · строки 61–64

```
63 Возвращает EffectMaterial
```

<a id="sym-1585524"></a>

## URetainerBox::GetEffectMaterial

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 67 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UMaterialInstanceDynamic * URetainerBox::GetEffectMaterial() const
```

AST · строки 67–75

```
69 Если ( MyRetainerWidget.IsValid() )
71   Возвращает MyRetainerWidget->GetEffectMaterial()
74 Возвращает nullptr
```

<a id="sym-1585525"></a>

## URetainerBox::SetEffectMaterial

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 78 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void URetainerBox::SetEffectMaterial(UMaterialInterface * InEffectMaterial)
```

AST · строки 78–85

```
80 Записывает в EffectMaterial значение InEffectMaterial
81 Если ( MyRetainerWidget.IsValid() )
83   Вызывает MyRetainerWidget->SetEffectMaterial(EffectMaterial)
```

<a id="sym-1585526"></a>

## URetainerBox::SetTextureParameter

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 87 · function

```
void URetainerBox::SetTextureParameter(FName InTextureParameter)
```

AST · строки 87–94

```
89 Записывает в TextureParameter значение InTextureParameter
90 Если ( MyRetainerWidget.IsValid() )
92   Вызывает MyRetainerWidget->SetTextureParameter(TextureParameter)
```

<a id="sym-1585527"></a>

## URetainerBox::GetTextureParameter

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 96 · function

```
const FName & URetainerBox::GetTextureParameter() const
```

Границы Ctags · строки 96–99

```
98 Возвращает TextureParameter
```

<a id="sym-1585528"></a>

## URetainerBox::SetRetainRendering

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 101 · function

```
void URetainerBox::SetRetainRendering(bool bInRetainRendering)
```

AST · строки 101–109

```
103 Записывает в bRetainRender значение bInRetainRendering
105 Если (MyRetainerWidget.IsValid())
107   Вызывает MyRetainerWidget->SetRetainedRendering(bRetainRender)
```

<a id="sym-1585529"></a>

## URetainerBox::IsRetainRendering

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 111 · function

```
bool URetainerBox::IsRetainRendering() const
```

AST · строки 111–114

```
113 Возвращает bRetainRender
```

<a id="sym-1585530"></a>

## URetainerBox::GetPhase

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 116 · function

```
int32 URetainerBox::GetPhase() const
```

AST · строки 116–119

```
118 Возвращает Phase
```

<a id="sym-1585531"></a>

## URetainerBox::GetPhaseCount

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 121 · function

```
int32 URetainerBox::GetPhaseCount() const
```

AST · строки 121–124

```
123 Возвращает PhaseCount
```

<a id="sym-1585532"></a>

## URetainerBox::IsRenderOnInvalidation

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 126 · function

```
bool URetainerBox::IsRenderOnInvalidation() const
```

AST · строки 126–129

```
128 Возвращает RenderOnInvalidation
```

<a id="sym-1585533"></a>

## URetainerBox::IsRenderOnPhase

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 131 · function

```
bool URetainerBox::IsRenderOnPhase() const
```

AST · строки 131–134

```
133 Возвращает RenderOnPhase
```

<a id="sym-1585534"></a>

## URetainerBox::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 137 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void URetainerBox::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 137–142

```
139 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
141 Вызывает MyRetainerWidget.Reset()
```

<a id="sym-1585535"></a>

## URetainerBox::RebuildWidget

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 144 · function

```
TSharedRef<SWidget> URetainerBox::RebuildWidget()
```

AST с фрагментами · строки 144–170

```
146 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyRetainerWidget = SNew(SRetainerWidget) .RenderOnInvalidation(RenderOnInvalidation) .RenderOnPhase(RenderOnPhase) .Phase(Phase) .PhaseCount(PhaseCount)
153 Ветка препроцессора — #if STATS
154   Фрагмент с неоднозначным синтаксисом — .StatId( FName( *FString::Printf(TEXT("%s [%s]"), *GetFName().ToString(), *GetClass()->GetName() ) ) )
156 Операция — ;
158 Ветка препроцессора — #if WITH_EDITOR
159   Вызывает MyRetainerWidget->SetIsDesignTime(IsDesignTime())
160   Вызывает MyRetainerWidget->SetShowEffectsInDesigner(bShowEffectsInDesigner)
163 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if ( GetChildrenCount() > 0 )
166 Вызывает MyRetainerWidget->SetContent(GetContentSlot()->Content ? GetContentSlot()->Content->TakeWidget() : SNullWidget::NullWidget)
169 Возвращает MyRetainerWidget.ToSharedRef()
```

<a id="sym-1585536"></a>

## URetainerBox::SynchronizeProperties

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 172 · function

```
void URetainerBox::SynchronizeProperties()
```

AST с фрагментами · строки 172–191

```
174 Вызывает Super::SynchronizeProperties()
176 Если (!MyRetainerWidget.IsValid())
178   Завершает вызов без значения
181 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
182 Ветка препроцессора — #if WITH_EDITOR
183   Вызывает MyRetainerWidget->SetIsDesignTime(IsDesignTime())
184   Вызывает MyRetainerWidget->SetShowEffectsInDesigner(bShowEffectsInDesigner)
186 Вызывает MyRetainerWidget->SetRetainedRendering(bRetainRender)
187 Вызывает MyRetainerWidget->SetEffectMaterial(EffectMaterial)
188 Вызывает MyRetainerWidget->SetTextureParameter(TextureParameter)
189 Вызывает MyRetainerWidget->SetWorld(GetWorld())
190 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585537"></a>

## URetainerBox::OnSlotAdded

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 193 · function

```
void URetainerBox::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 193–200

```
196 Если ( MyRetainerWidget.IsValid() )
198   Вызывает MyRetainerWidget->SetContent(InSlot->Content ? InSlot->Content->TakeWidget() : SNullWidget::NullWidget)
```

<a id="sym-1585538"></a>

## URetainerBox::OnSlotRemoved

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 202 · function

```
void URetainerBox::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 202–209

```
205 Если ( MyRetainerWidget.IsValid() )
207   Вызывает MyRetainerWidget->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1585539"></a>

## URetainerBox::GetPaletteCategory

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 213 · function

```
const FText URetainerBox::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Optimization", "Optimization". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает LOCTEXT("Optimization", "Optimization")
```

<a id="sym-1585540"></a>

## URetainerBox::GetCachedAllottedGeometry

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 220 · function

```
FGeometry URetainerBox::GetCachedAllottedGeometry() const
```

AST · строки 220–229

```
222 Если (MyRetainerWidget.IsValid())
224   Возвращает MyRetainerWidget->GetTickSpaceGeometry()
227 Объявляет — static const FGeometry TempGeo;
228 Возвращает TempGeo
```

<a id="sym-1585541"></a>

## URetainerBox::InitRenderOnInvalidation

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 232 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void URetainerBox::InitRenderOnInvalidation(bool InRenderOnInvalidation)
```

AST · строки 232–236

```
234 Вызывает ensureMsgf(!MyRetainerWidget.IsValid(), TEXT("The widget is already created."))
235 Записывает в RenderOnInvalidation значение InRenderOnInvalidation
```

<a id="sym-1585542"></a>

## URetainerBox::InitRenderOnPhase

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 238 · function

```
void URetainerBox::InitRenderOnPhase(bool InRenderOnPhase)
```

AST · строки 238–242

```
240 Вызывает ensureMsgf(!MyRetainerWidget.IsValid(), TEXT("The widget is already created."))
241 Записывает в RenderOnPhase значение InRenderOnPhase
```

<a id="sym-1585543"></a>

## URetainerBox::InitPhase

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 244 · function

```
void URetainerBox::InitPhase(int32 InPhase)
```

AST · строки 244–248

```
246 Вызывает ensureMsgf(!MyRetainerWidget.IsValid(), TEXT("The widget is already created."))
247 Записывает в Phase значение InPhase
```

<a id="sym-1585544"></a>

## URetainerBox::InitPhaseCount

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 250 · function

```
void URetainerBox::InitPhaseCount(int32 InPhaseCount)
```

AST · строки 250–254

```
252 Вызывает ensureMsgf(!MyRetainerWidget.IsValid(), TEXT("The widget is already created."))
253 Записывает в PhaseCount значение InPhaseCount
```

<a id="sym-1585545"></a>

## URetainerBox::CanEditChange

Source/Runtime/UMG/Private/Components/RetainerBox.cpp, строка 258 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool URetainerBox::CanEditChange(const FProperty * InProperty) const
```

AST с фрагментами · строки 258–273

```
260 Если (!Super::CanEditChange(InProperty))
262   Возвращает false
265 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URetainerBox, Phase) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URetainerBox, PhaseCount))
269 Возвращает RenderOnPhase && bRetainRender
270 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
272 Возвращает true
```

<a id="sym-1585546"></a>

## FDeferredDeletor::FDeferredDeletor

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 29 · function

```
FDeferredDeletor::FDeferredDeletor(ObjectType * InInnerObjectToDelete)
```

AST · строки 29–32

```
30 Инициализирует — : InnerObjectToDelete(InInnerObjectToDelete)
31 Пустое тело функции.
```

<a id="sym-1585547"></a>

## FDeferredDeletor::~FDeferredDeletor

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 34 · function

```
FDeferredDeletor::~FDeferredDeletor()
```

AST · строки 34–37

```
36 Операция — delete InnerObjectToDelete
```

<a id="sym-1585548"></a>

## MakeShareableDeferredCleanup

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 44 · function

```
TSharedPtr<ObjectType> MakeShareableDeferredCleanup(ObjectType * InObject)
```

AST · строки 44–47

```
46 Возвращает MakeShareable(InObject, [](ObjectType* ObjectToDelete) { BeginCleanup(new FDeferredDeletor<ObjectType>(ObjectToDelete)); })
```

<a id="sym-1585549"></a>

## MakeShareableDeferredCleanup::__anon277b9af60102

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 46 · function

```
MakeShareableDeferredCleanup::__anon277b9af60102(ObjectType* ObjectToDelete)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Вызывает BeginCleanup(new FDeferredDeletor<ObjectType>(ObjectToDelete))
```

<a id="sym-1585550"></a>

## URichTextBlock::URichTextBlock

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 50 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS URichTextBlock::URichTextBlock(const FObjectInitializer & ObjectInitializer)
```

AST · строки 50–56

```
51 Инициализирует — : Super(ObjectInitializer)
53 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
54 Записывает в TextTransformPolicy значение ETextTransformPolicy::None
55 Записывает в TextOverflowPolicy значение ETextOverflowPolicy::Clip
```

<a id="sym-1585551"></a>

## URichTextBlock::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 59 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void URichTextBlock::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 59–66

```
61 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
63 Вызывает MyRichTextBlock.Reset()
64 Вызывает StyleInstance.Reset()
65 Вызывает InstanceDecorators.Empty()
```

<a id="sym-1585552"></a>

## URichTextBlock::RebuildWidget

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 68 · function

```
TSharedRef<SWidget> URichTextBlock::RebuildWidget()
```

AST с фрагментами · строки 68–83

```
70 Вызывает UpdateStyleData()
72 Объявляет — TArray< TSharedRef< class ITextDecorator > > CreatedDecorators;
73 Вызывает CreateDecorators(CreatedDecorators)
75 Объявляет — TSharedRef<FRichTextLayoutMarshaller> Marshaller = FRichTextLayoutMarshaller::Create(CreateMarkupParser(), CreateMarkupWriter(), CreatedDecorators, StyleInstance.Get());
76 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyRichTextBlock = SNew(SRichTextBlock) .TextStyle(bOverrideDefaultStyle ? &DefaultTextStyleOverride : &DefaultTextStyle) .Marshaller(Marshaller) .OnAllFontFacesFinishLoading(OnAllFontFacesFinishLoading.IsBound() ? BIND_UOBJECT_DELEGATE(FSimpleDelegate, SlateHandleAllFontFacesFinishLoading) : FSimpleDelegate());
81 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return MyRichTextBlock.ToSharedRef();
```

<a id="sym-1585553"></a>

## URichTextBlock::SynchronizeProperties

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 85 · function

```
void URichTextBlock::SynchronizeProperties()
```

AST с фрагментами · строки 85–100

```
87 Вызывает Super::SynchronizeProperties()
89 Если (MyRichTextBlock.IsValid())
91   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyRichTextBlock->SetText(Text);
93   Вызывает MyRichTextBlock->SetTransformPolicy(TextTransformPolicy)
94   Вызывает MyRichTextBlock->SetMinDesiredWidth(MinDesiredWidth)
96   Вызывает MyRichTextBlock->SetOverflowPolicy(TextOverflowPolicy)
97   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Super::SynchronizeTextLayoutProperties(*MyRichTextBlock);
```

<a id="sym-1585554"></a>

## URichTextBlock::UpdateStyleData

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 102 · function

```
void URichTextBlock::UpdateStyleData()
```

AST · строки 102–125

```
104 Если (IsDesignTime())
106   Вызывает InstanceDecorators.Reset()
109 Если (!StyleInstance.IsValid())
111   Вызывает RebuildStyleInstance()
113   Перебор — for (TSubclassOf<URichTextBlockDecorator> DecoratorClass : DecoratorClasses)
115     Если (UClass* ResolvedClass = DecoratorClass.Get())
117       Если (!ResolvedClass->HasAnyClassFlags(CLASS_Abstract))
119         Объявляет — URichTextBlockDecorator* Decorator = NewObject<URichTextBlockDecorator>(this, ResolvedClass);
120         Вызывает InstanceDecorators.Add(Decorator)
```

<a id="sym-1585555"></a>

## URichTextBlock::GetText

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 128 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FText URichTextBlock::GetText() const
```

AST · строки 128–136

```
130 Если (MyRichTextBlock.IsValid())
132   Возвращает MyRichTextBlock->GetText()
135 Возвращает Text
```

<a id="sym-1585556"></a>

## URichTextBlock::SetText

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 138 · function

```
void URichTextBlock::SetText(const FText & InText)
```

AST · строки 138–145

```
140 Записывает в Text значение InText
141 Если (MyRichTextBlock.IsValid())
143   Вызывает MyRichTextBlock->SetText(InText)
```

<a id="sym-1585557"></a>

## URichTextBlock::RebuildStyleInstance

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 147 · function

```
void URichTextBlock::RebuildStyleInstance()
```

AST · строки 147–166

```
149 Записывает в StyleInstance значение MakeShareableDeferredCleanup(new FSlateStyleSet(TEXT("RichTextStyle")))
151 Если (TextStyleSet && TextStyleSet->GetRowStruct()->IsChildOf(FRichTextStyleRow::StaticStruct()))
153   Перебор — for (const auto& Entry : TextStyleSet->GetRowMap())
155     Объявляет — FName SubStyleName = Entry.Key;
156     Объявляет — FRichTextStyleRow* RichTextStyle = (FRichTextStyleRow*)Entry.Value;
158     Если (SubStyleName == FName("Default"))
160       Записывает в DefaultTextStyle значение RichTextStyle->TextStyle
163     Вызывает StyleInstance->Set(SubStyleName, RichTextStyle->TextStyle)
```

<a id="sym-1585558"></a>

## URichTextBlock::GetTextStyleSet

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 168 · function

```
UDataTable * URichTextBlock::GetTextStyleSet() const
```

AST · строки 168–171

```
170 Возвращает TextStyleSet
```

<a id="sym-1585559"></a>

## URichTextBlock::SetTextStyleSet

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 173 · function

```
void URichTextBlock::SetTextStyleSet(UDataTable * NewTextStyleSet)
```

AST · строки 173–187

```
175 Если (TextStyleSet != NewTextStyleSet)
177   Записывает в TextStyleSet значение NewTextStyleSet
179   Вызывает RebuildStyleInstance()
181   Если (MyRichTextBlock.IsValid())
183     Вызывает MyRichTextBlock->SetDecoratorStyleSet(StyleInstance.Get())
184     Вызывает MyRichTextBlock->SetTextStyle(DefaultTextStyle)
```

<a id="sym-1585560"></a>

## URichTextBlock::GetDefaultTextStyle

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 189 · function

```
const FTextBlockStyle & URichTextBlock::GetDefaultTextStyle() const
```

Границы Ctags · строки 189–193

```
191 Вызывает ensure(StyleInstance.IsValid())
192 Возвращает DefaultTextStyle
```

<a id="sym-1585561"></a>

## URichTextBlock::GetCurrentDefaultTextStyle

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 195 · function

```
const FTextBlockStyle & URichTextBlock::GetCurrentDefaultTextStyle() const
```

Границы Ctags · строки 195–206

```
197 Если (bOverrideDefaultStyle)
199   Возвращает DefaultTextStyleOverride
201 Иначе
203   Вызывает ensure(StyleInstance.IsValid())
204   Возвращает DefaultTextStyle
```

<a id="sym-1585562"></a>

## URichTextBlock::GetDecoratorByClass

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 209 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS URichTextBlockDecorator * URichTextBlock::GetDecoratorByClass(TSubclassOf<URichTextBlockDecorator> DecoratorClass)
```

AST · строки 209–220

```
211 Перебор — for (URichTextBlockDecorator* Decorator : InstanceDecorators)
213   Если (Decorator->IsA(DecoratorClass))
215     Возвращает Decorator
219 Возвращает nullptr
```

<a id="sym-1585563"></a>

## URichTextBlock::CreateDecorators

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 222 · function

```
void URichTextBlock::CreateDecorators(TArray<TSharedRef<class ITextDecorator>> & OutDecorators)
```

AST · строки 222–235

```
224 Перебор — for (URichTextBlockDecorator* Decorator : InstanceDecorators)
226   Если (Decorator)
228     Объявляет — TSharedPtr<ITextDecorator> TextDecorator = Decorator->CreateDecorator(this);
229     Если (TextDecorator.IsValid())
231       Вызывает OutDecorators.Add(TextDecorator.ToSharedRef())
```

<a id="sym-1585564"></a>

## URichTextBlock::CreateMarkupParser

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 237 · function

```
TSharedPtr<IRichTextMarkupParser> URichTextBlock::CreateMarkupParser()
```

Возвращает результат FDefaultRichTextMarkupParser::GetStaticInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает FDefaultRichTextMarkupParser::GetStaticInstance()
```

<a id="sym-1585565"></a>

## URichTextBlock::CreateMarkupWriter

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 242 · function

```
TSharedPtr<IRichTextMarkupWriter> URichTextBlock::CreateMarkupWriter()
```

Возвращает результат FDefaultRichTextMarkupWriter::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает FDefaultRichTextMarkupWriter::Create()
```

<a id="sym-1585566"></a>

## URichTextBlock::BeginDefaultStyleOverride

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 248 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void URichTextBlock::BeginDefaultStyleOverride()
```

AST · строки 248–256

```
250 Если (!bOverrideDefaultStyle)
253   Записывает в bOverrideDefaultStyle значение true
254   Записывает в DefaultTextStyleOverride значение DefaultTextStyle
```

<a id="sym-1585567"></a>

## URichTextBlock::GetPaletteCategory

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 261 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FText URichTextBlock::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Common", "Common". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает LOCTEXT("Common", "Common")
```

<a id="sym-1585568"></a>

## URichTextBlock::OnCreationFromPalette

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 266 · function

```
void URichTextBlock::OnCreationFromPalette()
```

AST · строки 266–269

```
267 Пустое тело функции.
```

<a id="sym-1585569"></a>

## URichTextBlock::ValidateCompiledDefaults

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 272 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void URichTextBlock::ValidateCompiledDefaults(IWidgetCompilerLog & CompileLog) const
```

AST · строки 272–283

```
274 Вызывает Super::ValidateCompiledDefaults(CompileLog)
276 Если (TextStyleSet && !TextStyleSet->GetRowStruct()->IsChildOf(FRichTextStyleRow::StaticStruct()))
278   Вызывает CompileLog.Warning(FText::Format( LOCTEXT("RichTextBlock_InvalidTextStyle", "{0} Text Style Set property expects a Data Table with a Rich Text Style Row structure (currently set to {1})."), FText::FromString(GetName()), FText::AsCultureInvariant(TextStyleSet->GetPathName())))
```

<a id="sym-1585570"></a>

## URichTextBlock::SetDefaultTextStyle

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 289 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void URichTextBlock::SetDefaultTextStyle(const FTextBlockStyle & InDefaultTextStyle)
```

AST · строки 289–294

```
291 Вызывает BeginDefaultStyleOverride()
292 Записывает в DefaultTextStyleOverride значение InDefaultTextStyle
293 Вызывает ApplyUpdatedDefaultTextStyle()
```

<a id="sym-1585571"></a>

## URichTextBlock::SetDefaultMaterial

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 296 · function

```
void URichTextBlock::SetDefaultMaterial(UMaterialInterface * InMaterial)
```

AST · строки 296–301

```
298 Вызывает BeginDefaultStyleOverride()
299 Записывает в DefaultTextStyleOverride.Font.FontMaterial значение InMaterial
300 Вызывает ApplyUpdatedDefaultTextStyle()
```

<a id="sym-1585572"></a>

## URichTextBlock::ClearAllDefaultStyleOverrides

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 303 · function

```
void URichTextBlock::ClearAllDefaultStyleOverrides()
```

AST · строки 303–310

```
305 Если (bOverrideDefaultStyle)
307   Записывает в bOverrideDefaultStyle значение false
308   Вызывает ApplyUpdatedDefaultTextStyle()
```

<a id="sym-1585573"></a>

## URichTextBlock::GetDefaultDynamicMaterial

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 313 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UMaterialInstanceDynamic * URichTextBlock::GetDefaultDynamicMaterial()
```

AST с фрагментами · строки 313–339

```
315 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TObjectPtr<UObject>& MaterialObject = bOverrideDefaultStyle ? DefaultTextStyleOverride.Font.FontMaterial : DefaultTextStyle.Font.FontMaterial;
317 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
338 Возвращает nullptr
```

<a id="sym-1585574"></a>

## URichTextBlock::SetDecorators

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 341 · function

```
void URichTextBlock::SetDecorators(const TArray<TSubclassOf<URichTextBlockDecorator>> & InDecoratorClasses)
```

AST · строки 341–356

```
343 Записывает в DecoratorClasses значение InDecoratorClasses
345 Вызывает StyleInstance.Reset()
346 Вызывает UpdateStyleData()
348 Если (MyRichTextBlock.IsValid())
350   Объявляет — TArray<TSharedRef<ITextDecorator>> CreatedDecorators;
351   Вызывает CreateDecorators(CreatedDecorators)
353   Вызывает MyRichTextBlock->SetDecoratorStyleSet(StyleInstance.Get())
354   Вызывает MyRichTextBlock->SetDecorators(CreatedDecorators)
```

<a id="sym-1585575"></a>

## URichTextBlock::SetDefaultColorAndOpacity

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 359 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void URichTextBlock::SetDefaultColorAndOpacity(FSlateColor InColorAndOpacity)
```

AST · строки 359–364

```
361 Вызывает BeginDefaultStyleOverride()
362 Записывает в DefaultTextStyleOverride.ColorAndOpacity значение InColorAndOpacity
363 Вызывает ApplyUpdatedDefaultTextStyle()
```

<a id="sym-1585576"></a>

## URichTextBlock::SetDefaultShadowColorAndOpacity

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 367 · function

```
void URichTextBlock::SetDefaultShadowColorAndOpacity(FLinearColor InShadowColorAndOpacity)
```

AST · строки 367–372

```
369 Вызывает BeginDefaultStyleOverride()
370 Записывает в DefaultTextStyleOverride.ShadowColorAndOpacity значение InShadowColorAndOpacity
371 Вызывает ApplyUpdatedDefaultTextStyle()
```

<a id="sym-1585577"></a>

## URichTextBlock::SetDefaultShadowOffset

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 374 · function

```
void URichTextBlock::SetDefaultShadowOffset(FVector2D InShadowOffset)
```

AST · строки 374–379

```
376 Вызывает BeginDefaultStyleOverride()
377 Записывает в DefaultTextStyleOverride.ShadowOffset значение InShadowOffset
378 Вызывает ApplyUpdatedDefaultTextStyle()
```

<a id="sym-1585578"></a>

## URichTextBlock::SetDefaultFont

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 381 · function

```
void URichTextBlock::SetDefaultFont(FSlateFontInfo InFontInfo)
```

AST · строки 381–386

```
383 Вызывает BeginDefaultStyleOverride()
384 Записывает в DefaultTextStyleOverride.Font значение InFontInfo
385 Вызывает ApplyUpdatedDefaultTextStyle()
```

<a id="sym-1585579"></a>

## URichTextBlock::SetDefaultStrikeBrush

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 388 · function

```
void URichTextBlock::SetDefaultStrikeBrush(const FSlateBrush & InStrikeBrush)
```

AST · строки 388–393

```
390 Вызывает BeginDefaultStyleOverride()
391 Записывает в DefaultTextStyleOverride.StrikeBrush значение InStrikeBrush
392 Вызывает ApplyUpdatedDefaultTextStyle()
```

<a id="sym-1585580"></a>

## URichTextBlock::OnShapedTextOptionsChanged

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 395 · function

```
void URichTextBlock::OnShapedTextOptionsChanged(FShapedTextOptions InShapedTextOptions)
```

AST · строки 395–402

```
397 Вызывает Super::OnShapedTextOptionsChanged(InShapedTextOptions)
398 Если (MyRichTextBlock.IsValid())
400   Вызывает InShapedTextOptions.SynchronizeShapedTextProperties(*MyRichTextBlock)
```

<a id="sym-1585581"></a>

## URichTextBlock::OnJustificationChanged

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 404 · function

```
void URichTextBlock::OnJustificationChanged(ETextJustify::Type InJustification)
```

AST · строки 404–411

```
406 Вызывает Super::OnJustificationChanged(InJustification)
407 Если (MyRichTextBlock.IsValid())
409   Вызывает MyRichTextBlock->SetJustification(InJustification)
```

<a id="sym-1585582"></a>

## URichTextBlock::OnWrappingPolicyChanged

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 413 · function

```
void URichTextBlock::OnWrappingPolicyChanged(ETextWrappingPolicy InWrappingPolicy)
```

AST · строки 413–420

```
415 Вызывает Super::OnWrappingPolicyChanged(InWrappingPolicy)
416 Если (MyRichTextBlock.IsValid())
418   Вызывает MyRichTextBlock->SetWrappingPolicy(InWrappingPolicy)
```

<a id="sym-1585583"></a>

## URichTextBlock::OnAutoWrapTextChanged

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 422 · function

```
void URichTextBlock::OnAutoWrapTextChanged(bool InAutoWrapText)
```

AST · строки 422–429

```
424 Вызывает Super::OnAutoWrapTextChanged(InAutoWrapText)
425 Если (MyRichTextBlock.IsValid())
427   Вызывает MyRichTextBlock->SetAutoWrapText(InAutoWrapText)
```

<a id="sym-1585584"></a>

## URichTextBlock::OnWrapTextAtChanged

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 431 · function

```
void URichTextBlock::OnWrapTextAtChanged(float InWrapTextAt)
```

AST · строки 431–438

```
433 Вызывает Super::OnWrapTextAtChanged(InWrapTextAt)
434 Если (MyRichTextBlock.IsValid())
436   Вызывает MyRichTextBlock->SetWrapTextAt(InWrapTextAt)
```

<a id="sym-1585585"></a>

## URichTextBlock::OnLineHeightPercentageChanged

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 440 · function

```
void URichTextBlock::OnLineHeightPercentageChanged(float InLineHeightPercentage)
```

AST · строки 440–447

```
442 Вызывает Super::OnLineHeightPercentageChanged(InLineHeightPercentage)
443 Если (MyRichTextBlock.IsValid())
445   Вызывает MyRichTextBlock->SetLineHeightPercentage(InLineHeightPercentage)
```

<a id="sym-1585586"></a>

## URichTextBlock::OnApplyLineHeightToBottomLineChanged

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 449 · function

```
void URichTextBlock::OnApplyLineHeightToBottomLineChanged(bool InApplyLineHeightToBottomLine)
```

AST · строки 449–456

```
451 Вызывает Super::OnApplyLineHeightToBottomLineChanged(InApplyLineHeightToBottomLine)
452 Если (MyRichTextBlock.IsValid())
454   Вызывает MyRichTextBlock->SetApplyLineHeightToBottomLine(InApplyLineHeightToBottomLine)
```

<a id="sym-1585587"></a>

## URichTextBlock::OnMarginChanged

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 458 · function

```
void URichTextBlock::OnMarginChanged(const FMargin & InMargin)
```

AST · строки 458–465

```
460 Вызывает Super::OnMarginChanged(InMargin)
461 Если (MyRichTextBlock.IsValid())
463   Вызывает MyRichTextBlock->SetMargin(InMargin)
```

<a id="sym-1585588"></a>

## URichTextBlock::SetMinDesiredWidth

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 467 · function

```
void URichTextBlock::SetMinDesiredWidth(float InMinDesiredWidth)
```

AST · строки 467–474

```
469 Записывает в MinDesiredWidth значение InMinDesiredWidth
470 Если (MyRichTextBlock.IsValid())
472   Вызывает MyRichTextBlock->SetMinDesiredWidth(InMinDesiredWidth)
```

<a id="sym-1585589"></a>

## URichTextBlock::SetAutoWrapText

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 477 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void URichTextBlock::SetAutoWrapText(bool InAutoTextWrap)
```

AST · строки 477–484

```
479 Записывает в AutoWrapText значение InAutoTextWrap
480 Если (MyRichTextBlock.IsValid())
482   Вызывает MyRichTextBlock->SetAutoWrapText(InAutoTextWrap)
```

<a id="sym-1585590"></a>

## URichTextBlock::SetTextTransformPolicy

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 487 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void URichTextBlock::SetTextTransformPolicy(ETextTransformPolicy InTransformPolicy)
```

AST · строки 487–494

```
489 Записывает в TextTransformPolicy значение InTransformPolicy
490 Если (MyRichTextBlock.IsValid())
492   Вызывает MyRichTextBlock->SetTransformPolicy(TextTransformPolicy)
```

<a id="sym-1585591"></a>

## URichTextBlock::SetTextOverflowPolicy

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 496 · function

```
void URichTextBlock::SetTextOverflowPolicy(ETextOverflowPolicy InOverflowPolicy)
```

AST · строки 496–504

```
498 Записывает в TextOverflowPolicy значение InOverflowPolicy
500 Если (MyRichTextBlock.IsValid())
502   Вызывает MyRichTextBlock->SetOverflowPolicy(TextOverflowPolicy)
```

<a id="sym-1585592"></a>

## URichTextBlock::GetDefaultTextStyleOverride

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 506 · function

```
const FTextBlockStyle & URichTextBlock::GetDefaultTextStyleOverride() const
```

Границы Ctags · строки 506–509

```
508 Возвращает DefaultTextStyleOverride
```

<a id="sym-1585593"></a>

## URichTextBlock::GetMinDesiredWidth

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 511 · function

```
float URichTextBlock::GetMinDesiredWidth() const
```

AST · строки 511–514

```
513 Возвращает MinDesiredWidth
```

<a id="sym-1585594"></a>

## URichTextBlock::GetTransformPolicy

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 516 · function

```
ETextTransformPolicy URichTextBlock::GetTransformPolicy() const
```

AST · строки 516–519

```
518 Возвращает TextTransformPolicy
```

<a id="sym-1585595"></a>

## URichTextBlock::GetOverflowPolicy

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 521 · function

```
ETextOverflowPolicy URichTextBlock::GetOverflowPolicy() const
```

AST · строки 521–524

```
523 Возвращает TextOverflowPolicy
```

<a id="sym-1585596"></a>

## URichTextBlock::ApplyUpdatedDefaultTextStyle

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 526 · function

```
void URichTextBlock::ApplyUpdatedDefaultTextStyle()
```

AST · строки 526–532

```
528 Если (MyRichTextBlock.IsValid())
530   Вызывает MyRichTextBlock->SetTextStyle(bOverrideDefaultStyle ? DefaultTextStyleOverride : DefaultTextStyle)
```

<a id="sym-1585597"></a>

## URichTextBlock::RefreshTextLayout

Source/Runtime/UMG/Private/Components/RichTextBlock.cpp, строка 535 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void URichTextBlock::RefreshTextLayout()
```

AST · строки 535–541

```
537 Если (MyRichTextBlock.IsValid())
539   Вызывает MyRichTextBlock->Refresh()
```

<a id="sym-1585598"></a>

## FRichTextDecorator::FRichTextDecorator

Source/Runtime/UMG/Private/Components/RichTextBlockDecorator.cpp, строка 16 · function

```
FRichTextDecorator::FRichTextDecorator(URichTextBlock * InOwner)
```

AST · строки 16–19

```
17 Инициализирует — : Owner(InOwner)
18 Пустое тело функции.
```

<a id="sym-1585599"></a>

## FRichTextDecorator::Create

Source/Runtime/UMG/Private/Components/RichTextBlockDecorator.cpp, строка 21 · function

```
TSharedRef<ISlateRun> FRichTextDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

AST · строки 21–66

```
23 Объявляет — FTextRange ModelRange;
24 Записывает в ModelRange.BeginIndex значение InOutModelText->Len()
26 Объявляет — FTextRunInfo RunInfo(RunParseResult.Name, FText::FromString(OriginalText.Mid(RunParseResult.ContentRange.BeginIndex, RunParseResult.ContentRange.EndIndex - RunParseResult.ContentRange.BeginIndex)));
27 Перебор — for (const TPair<FString, FTextRange>& Pair : RunParseResult.MetaData)
29   Вызывает RunInfo.MetaData.Add(Pair.Key, OriginalText.Mid(Pair.Value.BeginIndex, Pair.Value.EndIndex - Pair.Value.BeginIndex))
32 Объявляет — const FTextBlockStyle& TextStyle = Owner->GetCurrentDefaultTextStyle();
34 Объявляет — TSharedPtr<ISlateRun> SlateRun;
35 Объявляет — TSharedPtr<SWidget> DecoratorWidget = CreateDecoratorWidget(RunInfo, TextStyle);
36 Если (DecoratorWidget.IsValid())
38   Обновляет *InOutModelText операцией += с TEXT('\u200B')
39   Записывает в ModelRange.EndIndex значение InOutModelText->Len()
43   Объявляет — const FSlateFontInfo Font = TextStyle.Font;
44   Объявляет — const float ShadowOffsetY = FMath::Min(0.0f, TextStyle.ShadowOffset.Y);
46   Объявляет — TAttribute<int16> GetBaseline = TAttribute<int16>::CreateLambda([Font, ShadowOffsetY]() { const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService(); return static_cast<int16>(FontMeasure->GetBaseline(Font) - ShadowOffsetY); });
52   Объявляет — FSlateWidgetRun::FWidgetRunInfo WidgetRunInfo(DecoratorWidget.ToSharedRef(), GetBaseline);
53   Записывает в SlateRun значение FSlateWidgetRun::Create(TextLayout, RunInfo, InOutModelText, WidgetRunInfo, ModelRange)
55 Иначе
58   Объявляет — FTextBlockStyle TempStyle = TextStyle;
59   Вызывает CreateDecoratorText(RunInfo, TempStyle, *InOutModelText)
61   Записывает в ModelRange.EndIndex значение InOutModelText->Len()
62   Записывает в SlateRun значение FSlateTextRun::Create(RunInfo, InOutModelText, TempStyle, ModelRange)
65 Возвращает SlateRun.ToSharedRef()
```

<a id="sym-1585600"></a>

## FRichTextDecorator::Create::__anonba780df90102

Source/Runtime/UMG/Private/Components/RichTextBlockDecorator.cpp, строка 47 · function

```
FRichTextDecorator::Create::__anonba780df90102()
```

Лямбда AST · строки 47–50

```
46 Захват лямбды — [Font, ShadowOffsetY]
48 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
49 Возвращает static_cast<int16>(FontMeasure->GetBaseline(Font) - ShadowOffsetY)
```

<a id="sym-1585601"></a>

## FRichTextDecorator::CreateDecoratorWidget

Source/Runtime/UMG/Private/Components/RichTextBlockDecorator.cpp, строка 68 · function

```
TSharedPtr<SWidget> FRichTextDecorator::CreateDecoratorWidget(const FTextRunInfo & RunInfo,const FTextBlockStyle & DefaultTextStyle) const
```

AST · строки 68–71

```
70 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1585602"></a>

## FRichTextDecorator::CreateDecoratorText

Source/Runtime/UMG/Private/Components/RichTextBlockDecorator.cpp, строка 73 · function

```
void FRichTextDecorator::CreateDecoratorText(const FTextRunInfo & RunInfo,FTextBlockStyle & InOutTextStyle,FString & InOutString) const
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-1585603"></a>

## URichTextBlockDecorator::URichTextBlockDecorator

Source/Runtime/UMG/Private/Components/RichTextBlockDecorator.cpp, строка 80 · function

```
URichTextBlockDecorator::URichTextBlockDecorator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 80–83

```
81 Инициализирует — : Super(ObjectInitializer)
82 Пустое тело функции.
```

<a id="sym-1585604"></a>

## URichTextBlockDecorator::CreateDecorator

Source/Runtime/UMG/Private/Components/RichTextBlockDecorator.cpp, строка 85 · function

```
TSharedPtr<ITextDecorator> URichTextBlockDecorator::CreateDecorator(URichTextBlock * InOwner)
```

AST · строки 85–88

```
87 Возвращает TSharedPtr<ITextDecorator>()
```

<a id="sym-1585605"></a>

## SRichInlineImage::SLATE_BEGIN_ARGS

Source/Runtime/UMG/Private/Components/RichTextBlockImageDecorator.cpp, строка 29 · function

```
SRichInlineImage::SLATE_BEGIN_ARGS(SRichInlineImage)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-1585606"></a>

## SRichInlineImage::Construct

Source/Runtime/UMG/Private/Components/RichTextBlockImageDecorator.cpp, строка 34 · function

```
void SRichInlineImage::Construct(const FArguments & InArgs,const FSlateBrush * Brush,const FTextBlockStyle & TextStyle,TOptional<int32> Width,TOptional<int32> Height,EStretch::Type Stretch)
```

AST · строки 34–68

```
36 Вызывает check(Brush)
38 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
39 Объявляет — float IconHeight = FMath::Min((float)FontMeasure->GetMaxCharacterHeight(TextStyle.Font, 1.0f), Brush->ImageSize.Y);
41 Если (Height.IsSet())
43   Записывает в IconHeight значение static_cast<float>(Height.GetValue())
46 Объявляет — float IconWidth = IconHeight;
47 Если (Width.IsSet())
49   Записывает в IconWidth значение static_cast<float>(Width.GetValue())
52 Операция — ChildSlot [ SNew(SBox) .HeightOverride(IconHeight) .WidthOverride(IconWidth) [ SNew(SScaleBox) .Stretch(Stretch) .StretchDirection(EStretchDirection::DownOnly) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Brush) ] ] ]
```

<a id="sym-1585607"></a>

## FRichInlineImage::FRichInlineImage

Source/Runtime/UMG/Private/Components/RichTextBlockImageDecorator.cpp, строка 88 · function

```
FRichInlineImage::FRichInlineImage(URichTextBlock * InOwner,URichTextBlockImageDecorator * InDecorator)
```

AST · строки 88–92

```
89 Инициализирует — : FRichTextDecorator(InOwner) , Decorator(InDecorator)
91 Пустое тело функции.
```

<a id="sym-1585608"></a>

## FRichInlineImage::Supports

Source/Runtime/UMG/Private/Components/RichTextBlockImageDecorator.cpp, строка 94 · function

```
bool FRichInlineImage::Supports(const FTextRunParseResults & RunParseResult,const FString & Text) const
```

AST · строки 94–106

```
96 Если (RunParseResult.Name == TEXT("img") && RunParseResult.MetaData.Contains(TEXT("id")))
98   Объявляет — const FTextRange& IdRange = RunParseResult.MetaData[TEXT("id")];
99   Объявляет — const FString TagId = Text.Mid(IdRange.BeginIndex, IdRange.EndIndex - IdRange.BeginIndex);
101   Объявляет — const bool bWarnIfMissing = false;
102   Возвращает Decorator->FindImageBrush(*TagId, bWarnIfMissing) != nullptr
105 Возвращает false
```

<a id="sym-1585609"></a>

## FRichInlineImage::CreateDecoratorWidget

Source/Runtime/UMG/Private/Components/RichTextBlockImageDecorator.cpp, строка 109 · function

```
TSharedPtr<SWidget> FRichInlineImage::CreateDecoratorWidget(const FTextRunInfo & RunInfo,const FTextBlockStyle & TextStyle) const
```

AST · строки 109–164

```
111 Объявляет — const bool bWarnIfMissing = true;
112 Объявляет — const FSlateBrush* Brush = Decorator->FindImageBrush(*RunInfo.MetaData[TEXT("id")], bWarnIfMissing);
114 Если (ensure(Brush))
116   Объявляет — TOptional<int32> Width;
117   Если (const FString* WidthString = RunInfo.MetaData.Find(TEXT("width")))
119     Объявляет — int32 WidthTemp;
120     Если (FDefaultValueHelper::ParseInt(*WidthString, WidthTemp))
122       Записывает в Width значение WidthTemp
124     Иначе
126       Если (FCString::Stricmp(GetData(*WidthString), TEXT("desired")) == 0)
128         Записывает в Width значение FMath::TruncToInt32(Brush->ImageSize.X)
133   Объявляет — TOptional<int32> Height;
134   Если (const FString* HeightString = RunInfo.MetaData.Find(TEXT("height")))
136     Объявляет — int32 HeightTemp;
137     Если (FDefaultValueHelper::ParseInt(*HeightString, HeightTemp))
139       Записывает в Height значение HeightTemp
141     Иначе
143       Если (FCString::Stricmp(GetData(*HeightString), TEXT("desired")) == 0)
145         Записывает в Height значение FMath::TruncToInt32(Brush->ImageSize.Y)
150   Объявляет — EStretch::Type Stretch = EStretch::ScaleToFit;
151   Если (const FString* SstretchString = RunInfo.MetaData.Find(TEXT("stretch")))
153     Объявляет — const UEnum* StretchEnum = StaticEnum<EStretch::Type>();
154     Объявляет — int64 StretchValue = StretchEnum->GetValueByNameString(*SstretchString);
155     Если (StretchValue != INDEX_NONE)
157       Записывает в Stretch значение static_cast<EStretch::Type>(StretchValue)
161   Возвращает SNew(SRichInlineImage, Brush, TextStyle, Width, Height, Stretch)
163 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1585610"></a>

## URichTextBlockImageDecorator::URichTextBlockImageDecorator

Source/Runtime/UMG/Private/Components/RichTextBlockImageDecorator.cpp, строка 173 · function

```
URichTextBlockImageDecorator::URichTextBlockImageDecorator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 173–176

```
174 Инициализирует — : Super(ObjectInitializer)
175 Пустое тело функции.
```

<a id="sym-1585611"></a>

## URichTextBlockImageDecorator::FindImageBrush

Source/Runtime/UMG/Private/Components/RichTextBlockImageDecorator.cpp, строка 178 · function

```
const FSlateBrush * URichTextBlockImageDecorator::FindImageBrush(FName TagOrId,bool bWarnIfMissing)
```

AST · строки 178–187

```
180 Объявляет — const FRichImageRow* ImageRow = FindImageRow(TagOrId, bWarnIfMissing);
181 Если (ImageRow)
183   Возвращает &ImageRow->Brush
186 Возвращает nullptr
```

<a id="sym-1585612"></a>

## URichTextBlockImageDecorator::FindImageRow

Source/Runtime/UMG/Private/Components/RichTextBlockImageDecorator.cpp, строка 189 · function

```
FRichImageRow * URichTextBlockImageDecorator::FindImageRow(FName TagOrId,bool bWarnIfMissing)
```

AST · строки 189–198

```
191 Если (ImageSet)
193   Объявляет — FString ContextString;
194   Возвращает ImageSet->FindRow<FRichImageRow>(TagOrId, ContextString, bWarnIfMissing)
197 Возвращает nullptr
```

<a id="sym-1585613"></a>

## URichTextBlockImageDecorator::CreateDecorator

Source/Runtime/UMG/Private/Components/RichTextBlockImageDecorator.cpp, строка 200 · function

```
TSharedPtr<ITextDecorator> URichTextBlockImageDecorator::CreateDecorator(URichTextBlock * InOwner)
```

AST · строки 200–203

```
202 Возвращает MakeShareable(new FRichInlineImage(InOwner, this))
```

<a id="sym-1585614"></a>

## USafeZone::USafeZone

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 12 · function

```
USafeZone::USafeZone()
```

AST · строки 12–20

```
13 Инициализирует — : PadLeft(true) , PadRight(true) , PadTop(true) , PadBottom(true)
18 Записывает в bCanHaveMultipleChildren значение false
19 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-1585615"></a>

## USafeZone::GetPaletteCategory

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 24 · function

```
const FText USafeZone::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами  "Panel", "Panel" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT( "Panel", "Panel" )
```

<a id="sym-1585616"></a>

## USafeZone::OnDesignerChanged

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 29 · function

```
void USafeZone::OnDesignerChanged(const FDesignerChangedEventArgs & EventArgs)
```

AST · строки 29–46

```
31 Если ( EventArgs.bScreenPreview )
33   Записывает в DesignerSize значение EventArgs.Size
35 Иначе
37   Записывает в DesignerSize значение FVector2D(0, 0)
40 Записывает в DesignerDpi значение EventArgs.DpiScale
42 Если ( MySafeZone.IsValid() )
44   Вызывает MySafeZone->SetOverrideScreenInformation(DesignerSize, DesignerDpi)
```

<a id="sym-1585617"></a>

## USafeZone::OnSlotAdded

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 50 · function

```
void USafeZone::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 50–58

```
52 Вызывает Super::OnSlotAdded( InSlot )
54 Если (MySafeZone.IsValid())
56   Вызывает CastChecked<USafeZoneSlot>(InSlot)->BuildSlot(MySafeZone.ToSharedRef())
```

<a id="sym-1585618"></a>

## USafeZone::OnSlotRemoved

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 60 · function

```
void USafeZone::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 60–68

```
62 Вызывает Super::OnSlotRemoved( InSlot )
64 Если ( MySafeZone.IsValid() )
66   Вызывает MySafeZone->SetContent( SNullWidget::NullWidget )
```

<a id="sym-1585619"></a>

## USafeZone::GetSlotClass

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 70 · function

```
UClass * USafeZone::GetSlotClass() const
```

Возвращает результат USafeZoneSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает USafeZoneSlot::StaticClass()
```

<a id="sym-1585620"></a>

## USafeZone::UpdateWidgetProperties

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 76 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void USafeZone::UpdateWidgetProperties()
```

AST · строки 76–89

```
78 Если ( MySafeZone.IsValid() && GetChildrenCount() > 0 )
80   Объявляет — USafeZoneSlot* SafeSlot = CastChecked< USafeZoneSlot >( Slots[ 0 ] );
82   Вызывает MySafeZone->SetSafeAreaScale( SafeSlot->SafeAreaScale )
83   Вызывает MySafeZone->SetTitleSafe( SafeSlot->bIsTitleSafe )
84   Вызывает MySafeZone->SetHAlign( SafeSlot->HAlign.GetValue() )
85   Вызывает MySafeZone->SetVAlign( SafeSlot->VAlign.GetValue() )
86   Вызывает MySafeZone->SetPadding( SafeSlot->Padding )
87   Вызывает MySafeZone->SetSidesToPad( PadLeft, PadRight, PadTop, PadBottom )
```

<a id="sym-1585621"></a>

## USafeZone::SetSidesToPad

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 91 · function

```
void USafeZone::SetSidesToPad(bool InPadLeft,bool InPadRight,bool InPadTop,bool InPadBottom)
```

AST · строки 91–102

```
93 Записывает в PadLeft значение InPadLeft
94 Записывает в PadRight значение InPadRight
95 Записывает в PadTop значение InPadTop
96 Записывает в PadBottom значение InPadBottom
98 Если (MySafeZone.IsValid() && GetChildrenCount() > 0)
100   Вызывает MySafeZone->SetSidesToPad(PadLeft, PadRight, PadTop, PadBottom)
```

<a id="sym-1585622"></a>

## USafeZone::RebuildWidget

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 104 · function

```
TSharedRef<SWidget> USafeZone::RebuildWidget()
```

AST с фрагментами · строки 104–136

```
106 Объявляет — USafeZoneSlot* SafeSlot = nullptr;
107 Если (GetChildrenCount() > 0)
109   Записывает в SafeSlot значение Cast<USafeZoneSlot>(GetContentSlot())
109   Операция — ;
112 Записывает в MySafeZone значение SNew( SSafeZone ) .IsTitleSafe(SafeSlot ? SafeSlot->bIsTitleSafe : false) .SafeAreaScale(SafeSlot ? SafeSlot->SafeAreaScale : FMargin(1, 1, 1, 1)) .HAlign(SafeSlot ? SafeSlot->HAlign.GetValue() : HAlign_Fill) .VAlign(SafeSlot ? SafeSlot->VAlign.GetValue() : VAlign_Fill) .Padding(SafeSlot ? SafeSlot->Padding : FMargin()) .PadLeft( PadLeft ) .PadRight( PadRight ) .PadTop( PadTop ) .PadBottom( PadBottom )
122 Ветка препроцессора — #if WITH_EDITOR
123   Фрагмент с неоднозначным синтаксисом — .OverrideScreenSize(DesignerSize) .OverrideDpiScale(DesignerDpi)
126 Фрагмент с неоднозначным синтаксисом — [ GetChildAt
127 Операция — ( 0 ) ? GetChildAt( 0 )->TakeWidget() : SNullWidget::NullWidget
130 Если (SafeSlot)
132   Вызывает SafeSlot->BuildSlot(MySafeZone.ToSharedRef())
135 Возвращает MySafeZone.ToSharedRef()
```

<a id="sym-1585623"></a>

## USafeZone::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 139 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void USafeZone::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 139–144

```
141 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
143 Вызывает MySafeZone.Reset()
```

<a id="sym-1585624"></a>

## USafeZone::SetPadLeft

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 147 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void USafeZone::SetPadLeft(bool InPadLeft)
```

AST · строки 147–153

```
149 Если (PadLeft != InPadLeft)
151   Вызывает SetSidesToPad(InPadLeft, PadRight, PadTop, PadBottom)
```

<a id="sym-1585625"></a>

## USafeZone::GetPadLeft

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 155 · function

```
bool USafeZone::GetPadLeft() const
```

AST · строки 155–158

```
157 Возвращает PadLeft
```

<a id="sym-1585626"></a>

## USafeZone::SetPadRight

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 160 · function

```
void USafeZone::SetPadRight(bool InPadRight)
```

AST · строки 160–166

```
162 Если (PadRight != InPadRight)
164   Вызывает SetSidesToPad(PadLeft, InPadRight, PadTop, PadBottom)
```

<a id="sym-1585627"></a>

## USafeZone::GetPadRight

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 168 · function

```
bool USafeZone::GetPadRight() const
```

AST · строки 168–171

```
170 Возвращает PadRight
```

<a id="sym-1585628"></a>

## USafeZone::SetPadTop

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 173 · function

```
void USafeZone::SetPadTop(bool InPadTop)
```

AST · строки 173–179

```
175 Если (PadTop != InPadTop)
177   Вызывает SetSidesToPad(PadLeft, PadRight, InPadTop, PadBottom)
```

<a id="sym-1585629"></a>

## USafeZone::GetPadTop

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 181 · function

```
bool USafeZone::GetPadTop() const
```

AST · строки 181–184

```
183 Возвращает PadTop
```

<a id="sym-1585630"></a>

## USafeZone::SetPadBottom

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 186 · function

```
void USafeZone::SetPadBottom(bool InPadBottom)
```

AST · строки 186–192

```
188 Если (PadBottom != InPadBottom)
190   Вызывает SetSidesToPad(PadLeft, PadRight, PadTop, InPadBottom)
```

<a id="sym-1585631"></a>

## USafeZone::GetPadBottom

Source/Runtime/UMG/Private/Components/SafeZone.cpp, строка 194 · function

```
bool USafeZone::GetPadBottom() const
```

AST · строки 194–197

```
196 Возвращает PadBottom
```

<a id="sym-1585632"></a>

## USafeZoneSlot::USafeZoneSlot

Source/Runtime/UMG/Private/Components/SafeZoneSlot.cpp, строка 11 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS USafeZoneSlot::USafeZoneSlot()
```

AST · строки 11–15

```
13 Записывает в bIsTitleSafe значение true
14 Записывает в SafeAreaScale значение FMargin(1, 1, 1, 1)
```

<a id="sym-1585633"></a>

## USafeZoneSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/SafeZoneSlot.cpp, строка 18 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void USafeZoneSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 18–23

```
20 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
22 Вызывает SafeZone.Reset()
```

<a id="sym-1585634"></a>

## USafeZoneSlot::BuildSlot

Source/Runtime/UMG/Private/Components/SafeZoneSlot.cpp, строка 25 · function

```
void USafeZoneSlot::BuildSlot(TSharedRef<SSafeZone> InSafeZone)
```

AST с фрагментами · строки 25–38

```
27 Записывает в SafeZone значение InSafeZone
29 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InSafeZone->SetTitleSafe(bIsTitleSafe);
31 Вызывает InSafeZone->SetSafeAreaScale(SafeAreaScale)
32 Вызывает InSafeZone->SetHAlign(HAlign.GetValue())
33 Вызывает InSafeZone->SetVAlign(VAlign.GetValue())
34 Вызывает InSafeZone->SetPadding(Padding)
35 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InSafeZone->SetContent(Content ? Content->TakeWidget() : SNullWidget::NullWidget);
```

<a id="sym-1585635"></a>

## USafeZoneSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/SafeZoneSlot.cpp, строка 40 · function

```
void USafeZoneSlot::SynchronizeProperties()
```

AST · строки 40–48

```
42 Вызывает Super::SynchronizeProperties()
44 Если ( IsValid( Parent ) )
46   Вызывает CastChecked< USafeZone >( Parent )->UpdateWidgetProperties()
```

<a id="sym-1585636"></a>

## USafeZoneSlot::SetIsTitleSafe

Source/Runtime/UMG/Private/Components/SafeZoneSlot.cpp, строка 51 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void USafeZoneSlot::SetIsTitleSafe(bool InIsTitleSafe)
```

AST · строки 51–58

```
53 Записывает в bIsTitleSafe значение InIsTitleSafe
54 Если (SafeZone.IsValid())
56   Вызывает SafeZone.Pin()->SetTitleSafe(InIsTitleSafe)
```

<a id="sym-1585637"></a>

## USafeZoneSlot::IsTitleSafe

Source/Runtime/UMG/Private/Components/SafeZoneSlot.cpp, строка 60 · function

```
bool USafeZoneSlot::IsTitleSafe() const
```

AST · строки 60–63

```
62 Возвращает bIsTitleSafe
```

<a id="sym-1585638"></a>

## USafeZoneSlot::SetSafeAreaScale

Source/Runtime/UMG/Private/Components/SafeZoneSlot.cpp, строка 65 · function

```
void USafeZoneSlot::SetSafeAreaScale(const FMargin & InSafeAreaScale)
```

AST · строки 65–72

```
67 Записывает в SafeAreaScale значение InSafeAreaScale
68 Если (SafeZone.IsValid())
70   Вызывает SafeZone.Pin()->SetSafeAreaScale(SafeAreaScale)
```

<a id="sym-1585639"></a>

## USafeZoneSlot::GetSafeAreaScale

Source/Runtime/UMG/Private/Components/SafeZoneSlot.cpp, строка 74 · function

```
const FMargin & USafeZoneSlot::GetSafeAreaScale() const
```

Границы Ctags · строки 74–77

```
76 Возвращает SafeAreaScale
```

<a id="sym-1585640"></a>

## USafeZoneSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/SafeZoneSlot.cpp, строка 79 · function

```
void USafeZoneSlot::SetHorizontalAlignment(EHorizontalAlignment InHAlign)
```

AST · строки 79–86

```
81 Записывает в HAlign значение InHAlign
82 Если (SafeZone.IsValid())
84   Вызывает SafeZone.Pin()->SetHAlign(HAlign)
```

<a id="sym-1585641"></a>

## USafeZoneSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/SafeZoneSlot.cpp, строка 88 · function

```
const EHorizontalAlignment USafeZoneSlot::GetHorizontalAlignment() const
```

Возвращает результат HAlign.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает HAlign.GetValue()
```

<a id="sym-1585642"></a>

## USafeZoneSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/SafeZoneSlot.cpp, строка 93 · function

```
void USafeZoneSlot::SetVerticalAlignment(EVerticalAlignment InVAlign)
```

AST · строки 93–100

```
95 Записывает в VAlign значение InVAlign
96 Если (SafeZone.IsValid())
98   Вызывает SafeZone.Pin()->SetVAlign(VAlign)
```

<a id="sym-1585643"></a>

## USafeZoneSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/SafeZoneSlot.cpp, строка 102 · function

```
const EVerticalAlignment USafeZoneSlot::GetVerticalAlignment() const
```

Возвращает результат VAlign.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает VAlign.GetValue()
```

<a id="sym-1585644"></a>

## USafeZoneSlot::SetPadding

Source/Runtime/UMG/Private/Components/SafeZoneSlot.cpp, строка 107 · function

```
void USafeZoneSlot::SetPadding(const FMargin & InPadding)
```

AST · строки 107–114

```
109 Записывает в Padding значение InPadding
110 Если (SafeZone.IsValid())
112   Вызывает SafeZone.Pin()->SetPadding(InPadding)
```

<a id="sym-1585645"></a>

## USafeZoneSlot::GetPadding

Source/Runtime/UMG/Private/Components/SafeZoneSlot.cpp, строка 116 · function

```
const FMargin & USafeZoneSlot::GetPadding() const
```

Границы Ctags · строки 116–119

```
118 Возвращает Padding
```

<a id="sym-1585646"></a>

## UScaleBox::UScaleBox

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 14 · function

```
UScaleBox::UScaleBox(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 14–26

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bIsVariable значение false
18 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
20 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS StretchDirection = EStretchDirection::Both;
22 Записывает в Stretch значение EStretch::ScaleToFit
23 Записывает в UserSpecifiedScale значение 1.0f
24 Записывает в IgnoreInheritedScale значение false
25 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585647"></a>

## UScaleBox::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 28 · function

```
void UScaleBox::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 28–33

```
30 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
32 Вызывает MyScaleBox.Reset()
```

<a id="sym-1585648"></a>

## UScaleBox::RebuildWidget

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 35 · function

```
TSharedRef<SWidget> UScaleBox::RebuildWidget()
```

AST с фрагментами · строки 35–49

```
37 Обновляет MyScaleBox операцией = SNew(SScaleBox) #if с WITH_EDITOR .OverrideScreenSize(DesignerSize)
43 Если ( GetChildrenCount() > 0 )
45   Вызывает CastChecked<UScaleBoxSlot>(GetContentSlot())->BuildSlot(MyScaleBox.ToSharedRef())
48 Возвращает MyScaleBox.ToSharedRef()
```

<a id="sym-1585649"></a>

## UScaleBox::SetStretch

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 52 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UScaleBox::SetStretch(EStretch::Type InStretch)
```

AST · строки 52–59

```
54 Записывает в Stretch значение InStretch
55 Если (MyScaleBox.IsValid())
57   Вызывает MyScaleBox->SetStretch(InStretch)
```

<a id="sym-1585650"></a>

## UScaleBox::GetStretch

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 61 · function

```
EStretch::Type UScaleBox::GetStretch() const
```

AST · строки 61–64

```
63 Возвращает Stretch
```

<a id="sym-1585651"></a>

## UScaleBox::SetStretchDirection

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 66 · function

```
void UScaleBox::SetStretchDirection(EStretchDirection::Type InStretchDirection)
```

AST · строки 66–73

```
68 Записывает в StretchDirection значение InStretchDirection
69 Если (MyScaleBox.IsValid())
71   Вызывает MyScaleBox->SetStretchDirection(InStretchDirection)
```

<a id="sym-1585652"></a>

## UScaleBox::GetStretchDirection

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 75 · function

```
EStretchDirection::Type UScaleBox::GetStretchDirection() const
```

AST · строки 75–78

```
77 Возвращает StretchDirection
```

<a id="sym-1585653"></a>

## UScaleBox::SetUserSpecifiedScale

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 80 · function

```
void UScaleBox::SetUserSpecifiedScale(float InUserSpecifiedScale)
```

AST · строки 80–87

```
82 Записывает в UserSpecifiedScale значение InUserSpecifiedScale
83 Если (MyScaleBox.IsValid())
85   Вызывает MyScaleBox->SetUserSpecifiedScale(InUserSpecifiedScale)
```

<a id="sym-1585654"></a>

## UScaleBox::GetUserSpecifiedScale

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 89 · function

```
float UScaleBox::GetUserSpecifiedScale() const
```

AST · строки 89–92

```
91 Возвращает UserSpecifiedScale
```

<a id="sym-1585655"></a>

## UScaleBox::SetIgnoreInheritedScale

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 94 · function

```
void UScaleBox::SetIgnoreInheritedScale(bool bInIgnoreInheritedScale)
```

AST · строки 94–101

```
96 Записывает в IgnoreInheritedScale значение bInIgnoreInheritedScale
97 Если (MyScaleBox.IsValid())
99   Вызывает MyScaleBox->SetIgnoreInheritedScale(bInIgnoreInheritedScale)
```

<a id="sym-1585656"></a>

## UScaleBox::IsIgnoreInheritedScale

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 103 · function

```
bool UScaleBox::IsIgnoreInheritedScale() const
```

AST · строки 103–106

```
105 Возвращает IgnoreInheritedScale
```

<a id="sym-1585657"></a>

## UScaleBox::SynchronizeProperties

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 109 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UScaleBox::SynchronizeProperties()
```

AST с фрагментами · строки 109–124

```
111 Вызывает Super::SynchronizeProperties()
113 Если (!MyScaleBox.IsValid())
115   Завершает вызов без значения
118 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyScaleBox->SetStretchDirection(StretchDirection);
120 Вызывает MyScaleBox->SetStretch(Stretch)
121 Вызывает MyScaleBox->SetUserSpecifiedScale(UserSpecifiedScale)
122 Вызывает MyScaleBox->SetIgnoreInheritedScale(IgnoreInheritedScale)
123 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585658"></a>

## UScaleBox::GetSlotClass

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 126 · function

```
UClass * UScaleBox::GetSlotClass() const
```

Возвращает результат UScaleBoxSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает UScaleBoxSlot::StaticClass()
```

<a id="sym-1585659"></a>

## UScaleBox::OnSlotAdded

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 131 · function

```
void UScaleBox::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 131–138

```
134 Если ( MyScaleBox.IsValid() )
136   Вызывает CastChecked<UScaleBoxSlot>(InSlot)->BuildSlot(MyScaleBox.ToSharedRef())
```

<a id="sym-1585660"></a>

## UScaleBox::OnSlotRemoved

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 140 · function

```
void UScaleBox::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 140–147

```
143 Если ( MyScaleBox.IsValid() )
145   Вызывает MyScaleBox->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1585661"></a>

## UScaleBox::Serialize

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 149 · function

```
void UScaleBox::Serialize(FArchive & Ar)
```

AST · строки 149–154

```
151 Вызывает Super::Serialize(Ar)
153 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
```

<a id="sym-1585662"></a>

## UScaleBox::GetPaletteCategory

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 158 · function

```
const FText UScaleBox::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Panel", "Panel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает LOCTEXT("Panel", "Panel")
```

<a id="sym-1585663"></a>

## UScaleBox::CanEditChange

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 163 · function

```
bool UScaleBox::CanEditChange(const FProperty * InProperty) const
```

AST с фрагментами · строки 163–184

```
165 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
166 Если (bIsEditable && InProperty)
168   Объявляет — const FName PropertyName = InProperty->GetFName();
169   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (PropertyName == GET_MEMBER_NAME_CHECKED(UScaleBox, StretchDirection))
172   Возвращает Stretch != EStretch::None && Stretch != EStretch::ScaleBySafeZone && Stretch != EStretch::UserSpecified && Stretch != EStretch::UserSpecifiedWithClipping
176   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UScaleBox, UserSpecifiedScale))
178     Возвращает Stretch == EStretch::UserSpecified || Stretch == EStretch::UserSpecifiedWithClipping
180   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
183 Возвращает bIsEditable
```

<a id="sym-1585664"></a>

## UScaleBox::OnDesignerChanged

Source/Runtime/UMG/Private/Components/ScaleBox.cpp, строка 187 · function

```
void UScaleBox::OnDesignerChanged(const FDesignerChangedEventArgs & EventArgs)
```

AST · строки 187–202

```
189 Если (EventArgs.bScreenPreview)
191   Записывает в DesignerSize значение EventArgs.Size
193 Иначе
195   Записывает в DesignerSize значение FVector2D(0, 0)
198 Если (MyScaleBox.IsValid())
200   Вызывает MyScaleBox->SetOverrideScreenInformation(DesignerSize)
```

<a id="sym-1585665"></a>

## UScaleBoxComponent::SetStretch

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 15 · function

```
void UScaleBoxComponent::SetStretch(EStretch::Type InStretch)
```

AST · строки 15–22

```
17 Записывает в Stretch значение InStretch
18 Если (const TSharedPtr<SScaleBox> ScaleBox = MyScaleBox.Pin())
20   Вызывает ScaleBox->SetStretch(InStretch)
```

<a id="sym-1585666"></a>

## UScaleBoxComponent::GetStretch

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 24 · function

```
EStretch::Type UScaleBoxComponent::GetStretch() const
```

AST · строки 24–27

```
26 Возвращает Stretch
```

<a id="sym-1585667"></a>

## UScaleBoxComponent::SetStretchDirection

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 29 · function

```
void UScaleBoxComponent::SetStretchDirection(EStretchDirection::Type InStretchDirection)
```

AST · строки 29–36

```
31 Записывает в StretchDirection значение InStretchDirection
32 Если (const TSharedPtr<SScaleBox> ScaleBox = MyScaleBox.Pin())
34   Вызывает ScaleBox->SetStretchDirection(InStretchDirection)
```

<a id="sym-1585668"></a>

## UScaleBoxComponent::GetStretchDirection

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 38 · function

```
EStretchDirection::Type UScaleBoxComponent::GetStretchDirection() const
```

AST · строки 38–41

```
40 Возвращает StretchDirection
```

<a id="sym-1585669"></a>

## UScaleBoxComponent::SetUserSpecifiedScale

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 43 · function

```
void UScaleBoxComponent::SetUserSpecifiedScale(float InUserSpecifiedScale)
```

AST · строки 43–50

```
45 Записывает в UserSpecifiedScale значение InUserSpecifiedScale
46 Если (const TSharedPtr<SScaleBox> ScaleBox = MyScaleBox.Pin())
48   Вызывает ScaleBox->SetUserSpecifiedScale(InUserSpecifiedScale)
```

<a id="sym-1585670"></a>

## UScaleBoxComponent::GetUserSpecifiedScale

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 52 · function

```
float UScaleBoxComponent::GetUserSpecifiedScale() const
```

AST · строки 52–55

```
54 Возвращает UserSpecifiedScale
```

<a id="sym-1585671"></a>

## UScaleBoxComponent::SetIgnoreInheritedScale

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 57 · function

```
void UScaleBoxComponent::SetIgnoreInheritedScale(bool bInIgnoreInheritedScale)
```

AST · строки 57–64

```
59 Записывает в IgnoreInheritedScale значение bInIgnoreInheritedScale
60 Если (const TSharedPtr<SScaleBox> ScaleBox = MyScaleBox.Pin())
62   Вызывает ScaleBox->SetIgnoreInheritedScale(bInIgnoreInheritedScale)
```

<a id="sym-1585672"></a>

## UScaleBoxComponent::IsIgnoreInheritedScale

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 66 · function

```
bool UScaleBoxComponent::IsIgnoreInheritedScale() const
```

AST · строки 66–69

```
68 Возвращает IgnoreInheritedScale
```

<a id="sym-1585673"></a>

## UScaleBoxComponent::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 71 · function

```
EHorizontalAlignment UScaleBoxComponent::GetHorizontalAlignment() const
```

AST · строки 71–74

```
73 Возвращает HorizontalAlignment
```

<a id="sym-1585674"></a>

## UScaleBoxComponent::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 76 · function

```
void UScaleBoxComponent::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 76–83

```
78 Записывает в HorizontalAlignment значение InHorizontalAlignment
79 Если (const TSharedPtr<SScaleBox> ScaleBox = MyScaleBox.Pin())
81   Вызывает ScaleBox->SetHAlign(InHorizontalAlignment)
```

<a id="sym-1585675"></a>

## UScaleBoxComponent::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 85 · function

```
EVerticalAlignment UScaleBoxComponent::GetVerticalAlignment() const
```

AST · строки 85–88

```
87 Возвращает VerticalAlignment
```

<a id="sym-1585676"></a>

## UScaleBoxComponent::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 90 · function

```
void UScaleBoxComponent::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 90–97

```
92 Записывает в VerticalAlignment значение InVerticalAlignment
93 Если (const TSharedPtr<SScaleBox> ScaleBox = MyScaleBox.Pin())
95   Вызывает ScaleBox->SetVAlign(InVerticalAlignment)
```

<a id="sym-1585677"></a>

## UScaleBoxComponent::CanEditChange

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 101 · function

```
bool UScaleBoxComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 101–120

```
103 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
104 Если (bIsEditable && InProperty)
106   Объявляет — const FName PropertyName = InProperty->GetFName();
107   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UScaleBoxComponent, StretchDirection))
109     Возвращает Stretch != EStretch::None && Stretch != EStretch::ScaleBySafeZone && Stretch != EStretch::UserSpecified && Stretch != EStretch::UserSpecifiedWithClipping
113   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UScaleBoxComponent, UserSpecifiedScale))
115     Возвращает Stretch == EStretch::UserSpecified || Stretch == EStretch::UserSpecifiedWithClipping
119 Возвращает bIsEditable
```

<a id="sym-1585678"></a>

## UScaleBoxComponent::PostEditChangeProperty

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 140 · function

```
void UScaleBoxComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 140–148

```
142 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
144 Если (const TSharedPtr<SScaleBox> ScaleBox = MyScaleBox.Pin())
146   Вызывает SynchronizeProperties(ScaleBox.ToSharedRef())
```

<a id="sym-1585679"></a>

## UScaleBoxComponent::SynchronizeProperties

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 151 · function

```
void UScaleBoxComponent::SynchronizeProperties(TSharedRef<SScaleBox> ScaleBox)
```

AST · строки 151–161

```
153 Вызывает ScaleBox->SetStretchDirection(StretchDirection)
154 Вызывает ScaleBox->SetStretch(Stretch)
155 Вызывает ScaleBox->SetUserSpecifiedScale(UserSpecifiedScale)
156 Вызывает ScaleBox->SetIgnoreInheritedScale(IgnoreInheritedScale)
159 Вызывает ScaleBox->SetHAlign(HorizontalAlignment)
160 Вызывает ScaleBox->SetVAlign(VerticalAlignment)
```

<a id="sym-1585680"></a>

## UScaleBoxComponent::RebuildWidgetWithContent

Source/Runtime/UMG/Private/Components/ScaleBoxComponent.cpp, строка 163 · function

```
TSharedRef<SWidget> UScaleBoxComponent::RebuildWidgetWithContent(TSharedRef<SWidget> OwnerContent)
```

AST · строки 163–175

```
165 Объявляет — TSharedRef<SScaleBox> ScaleBox = SNew(SScaleBox) // TODO vinz: Implement OnDesignerChanged to work for Components. This currently is just a virtual function for UWidgets. Also, this probably should be a part of SynchronizeProperties. //#if WITH_EDITOR // .OverrideScreenSize(DesignerSize) //#endif [OwnerContent];
172 Записывает в MyScaleBox значение ScaleBox.ToWeakPtr()
173 Вызывает SynchronizeProperties(ScaleBox)
174 Возвращает ScaleBox
```

<a id="sym-1585681"></a>

## UScaleBoxSlot::UScaleBoxSlot

Source/Runtime/UMG/Private/Components/ScaleBoxSlot.cpp, строка 13 · function

```
UScaleBoxSlot::UScaleBoxSlot(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 13–20

```
14 Инициализирует — : Super(ObjectInitializer)
16 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS HorizontalAlignment = HAlign_Center;
18 Записывает в VerticalAlignment значение VAlign_Center
19 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585682"></a>

## UScaleBoxSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/ScaleBoxSlot.cpp, строка 22 · function

```
void UScaleBoxSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 22–27

```
24 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
26 Вызывает ScaleBox.Reset()
```

<a id="sym-1585683"></a>

## UScaleBoxSlot::BuildSlot

Source/Runtime/UMG/Private/Components/ScaleBoxSlot.cpp, строка 29 · function

```
void UScaleBoxSlot::BuildSlot(TSharedRef<SScaleBox> InScaleBox)
```

AST с фрагментами · строки 29–38

```
31 Записывает в ScaleBox значение InScaleBox
33 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InScaleBox->SetHAlign(HorizontalAlignment);
35 Вызывает InScaleBox->SetVAlign(VerticalAlignment)
36 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InScaleBox->SetContent(Content ? Content->TakeWidget() : SNullWidget::NullWidget);
```

<a id="sym-1585684"></a>

## UScaleBoxSlot::SetPadding

Source/Runtime/UMG/Private/Components/ScaleBoxSlot.cpp, строка 40 · function

```
void UScaleBoxSlot::SetPadding(FMargin InPadding)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1585685"></a>

## UScaleBoxSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/ScaleBoxSlot.cpp, строка 45 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EHorizontalAlignment UScaleBoxSlot::GetHorizontalAlignment() const
```

AST · строки 45–48

```
47 Возвращает HorizontalAlignment
```

<a id="sym-1585686"></a>

## UScaleBoxSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/ScaleBoxSlot.cpp, строка 50 · function

```
void UScaleBoxSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 50–57

```
52 Записывает в HorizontalAlignment значение InHorizontalAlignment
53 Если ( ScaleBox.IsValid() )
55   Вызывает ScaleBox.Pin()->SetHAlign(InHorizontalAlignment)
```

<a id="sym-1585687"></a>

## UScaleBoxSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/ScaleBoxSlot.cpp, строка 59 · function

```
EVerticalAlignment UScaleBoxSlot::GetVerticalAlignment() const
```

AST · строки 59–62

```
61 Возвращает VerticalAlignment
```

<a id="sym-1585688"></a>

## UScaleBoxSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/ScaleBoxSlot.cpp, строка 64 · function

```
void UScaleBoxSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 64–71

```
66 Записывает в VerticalAlignment значение InVerticalAlignment
67 Если ( ScaleBox.IsValid() )
69   Вызывает ScaleBox.Pin()->SetVAlign(InVerticalAlignment)
```

<a id="sym-1585689"></a>

## UScaleBoxSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/ScaleBoxSlot.cpp, строка 74 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UScaleBoxSlot::SynchronizeProperties()
```

AST с фрагментами · строки 74–80

```
76 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetHorizontalAlignment(HorizontalAlignment);
78 Вызывает SetVerticalAlignment(VerticalAlignment)
79 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585690"></a>

## UScrollBar::UScrollBar

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 15 · function

```
UScrollBar::UScrollBar(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 15–36

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в bIsVariable значение false
20 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bAlwaysShowScrollbar = true;
22 Записывает в bAlwaysShowScrollbarTrack значение true
23 Записывает в Orientation значение Orient_Vertical
24 Записывает в Thickness значение FVector2D(16.0f, 16.0f)
25 Записывает в Padding значение FMargin(2.0f)
27 Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetScrollBarStyle()
29 Ветка препроцессора — #if WITH_EDITOR
30   Если (IsEditorWidget())
32     Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetScrollBarStyle()
35 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585691"></a>

## UScrollBar::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 38 · function

```
void UScrollBar::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 38–43

```
40 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
42 Вызывает MyScrollBar.Reset()
```

<a id="sym-1585692"></a>

## UScrollBar::RebuildWidget

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 45 · function

```
TSharedRef<SWidget> UScrollBar::RebuildWidget()
```

AST с фрагментами · строки 45–59

```
47 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyScrollBar = SNew(SScrollBar) .Style(&WidgetStyle) .AlwaysShowScrollbar(bAlwaysShowScrollbar) .AlwaysShowScrollbarTrack(bAlwaysShowScrollbarTrack) .Orientation(Orientation) .Thickness(Thickness) .Padding(Padding);
55 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS //SLATE_EVENT(FOnUserScrolled, OnUserScrolled) return MyScrollBar.ToSharedRef();
```

<a id="sym-1585693"></a>

## UScrollBar::SynchronizeProperties

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 61 · function

```
void UScrollBar::SynchronizeProperties()
```

Передаёт управление Super::SynchronizeProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–66

```
63 Вызывает Super::SynchronizeProperties()
```

<a id="sym-1585694"></a>

## UScrollBar::SetState

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 68 · function

```
void UScrollBar::SetState(float InOffsetFraction,float InThumbSizeFraction)
```

AST · строки 68–74

```
70 Если ( MyScrollBar.IsValid() )
72   Вызывает MyScrollBar->SetState(InOffsetFraction, InThumbSizeFraction)
```

<a id="sym-1585695"></a>

## UScrollBar::Serialize

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 78 · function

```
void UScrollBar::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 78–100

```
80 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
82 Объявляет — const bool bDeprecateThickness = Ar.IsLoading() && Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::ScrollBarThicknessChange;
83 Если (bDeprecateThickness)
85   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Set Thickness property to previous default value. Thickness.Set(12.0f, 12.0f);
88   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS } Super::Serialize(Ar);
93   Если (bDeprecateThickness)
95     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Implicit padding of 2 was removed, so Thickness value must be incremented by 4. Thickness += FVector2D(4.0f, 4.0f);
98     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585696"></a>

## UScrollBar::GetWidgetStyle

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 106 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FScrollBarStyle & UScrollBar::GetWidgetStyle() const
```

Границы Ctags · строки 106–109

```
108 Возвращает WidgetStyle
```

<a id="sym-1585697"></a>

## UScrollBar::SetWidgetStyle

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 110 · function

```
void UScrollBar::SetWidgetStyle(const FScrollBarStyle & InWidgetStyle)
```

AST · строки 110–117

```
112 Записывает в WidgetStyle значение InWidgetStyle
113 Если (MyScrollBar.IsValid())
115   Вызывает MyScrollBar->SetStyle(&InWidgetStyle)
```

<a id="sym-1585698"></a>

## UScrollBar::IsAlwaysShowScrollbar

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 119 · function

```
bool UScrollBar::IsAlwaysShowScrollbar() const
```

AST · строки 119–122

```
121 Возвращает bAlwaysShowScrollbar
```

<a id="sym-1585699"></a>

## UScrollBar::SetAlwaysShowScrollbar

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 124 · function

```
void UScrollBar::SetAlwaysShowScrollbar(bool bNewValue)
```

AST · строки 124–131

```
126 Записывает в bAlwaysShowScrollbar значение bNewValue
127 Если (MyScrollBar.IsValid())
129   Вызывает MyScrollBar->SetScrollBarAlwaysVisible(bAlwaysShowScrollbar)
```

<a id="sym-1585700"></a>

## UScrollBar::IsAlwaysShowScrollbarTrack

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 133 · function

```
bool UScrollBar::IsAlwaysShowScrollbarTrack() const
```

AST · строки 133–136

```
135 Возвращает bAlwaysShowScrollbarTrack
```

<a id="sym-1585701"></a>

## UScrollBar::SetAlwaysShowScrollbarTrack

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 138 · function

```
void UScrollBar::SetAlwaysShowScrollbarTrack(bool bNewValue)
```

AST · строки 138–145

```
140 Записывает в bAlwaysShowScrollbarTrack значение bNewValue
141 Если (MyScrollBar.IsValid())
143   Вызывает MyScrollBar->SetScrollBarTrackAlwaysVisible(bAlwaysShowScrollbarTrack)
```

<a id="sym-1585702"></a>

## UScrollBar::GetOrientation

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 147 · function

```
EOrientation UScrollBar::GetOrientation() const
```

AST · строки 147–150

```
149 Возвращает Orientation
```

<a id="sym-1585703"></a>

## UScrollBar::GetThickness

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 152 · function

```
FVector2D UScrollBar::GetThickness() const
```

AST · строки 152–155

```
154 Возвращает Thickness
```

<a id="sym-1585704"></a>

## UScrollBar::SetThickness

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 157 · function

```
void UScrollBar::SetThickness(const FVector2D & InThickness)
```

AST · строки 157–164

```
159 Записывает в Thickness значение InThickness
160 Если (MyScrollBar.IsValid())
162   Вызывает MyScrollBar->SetThickness(Thickness)
```

<a id="sym-1585705"></a>

## UScrollBar::GetPadding

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 166 · function

```
FMargin UScrollBar::GetPadding() const
```

AST · строки 166–169

```
168 Возвращает Padding
```

<a id="sym-1585706"></a>

## UScrollBar::SetPadding

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 171 · function

```
void UScrollBar::SetPadding(const FMargin & InPadding)
```

AST · строки 171–178

```
173 Записывает в Padding значение InPadding
174 Если (MyScrollBar.IsValid())
176   Вызывает MyScrollBar->SetPadding(InPadding)
```

<a id="sym-1585707"></a>

## UScrollBar::InitOrientation

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 180 · function

```
void UScrollBar::InitOrientation(EOrientation InOrientation)
```

AST · строки 180–184

```
182 Вызывает ensureMsgf(!MyScrollBar.IsValid(), TEXT("The widget is already created."))
183 Записывает в Orientation значение InOrientation
```

<a id="sym-1585708"></a>

## UScrollBar::GetPaletteCategory

Source/Runtime/UMG/Private/Components/ScrollBar.cpp, строка 189 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FText UScrollBar::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Primitive", "Primitive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает LOCTEXT("Primitive", "Primitive")
```

<a id="sym-1585709"></a>

## UScrollBox::UScrollBox

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 17 · function

```
UScrollBox::UScrollBox(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 17–55

```
18 Инициализирует — : Super(ObjectInitializer) , Orientation(Orient_Vertical) , ScrollBarVisibility(ESlateVisibility::Visible) , ConsumeMouseWheel(EConsumeMouseWheel::WhenScrollingPossible) , ScrollbarThickness(9.0f, 9.0f) , ScrollbarPadding(2.0f) , AlwaysShowScrollbar(false) , AlwaysShowScrollbarTrack(false) , AllowOverscroll(true) , BackPadScrolling(false) , FrontPadScrolling(false) , NavigationDestination(EDescendantScrollDestination::IntoView) , NavigationScrollPadding(0.0f) , ScrollWhenFocusChanges(EScrollWhenFocusChanges::NoScroll)
33 Записывает в bIsVariable значение false
35 Вызывает SetVisibilityInternal(ESlateVisibility::Visible)
36 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
38 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WidgetStyle = UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetScrollBoxStyle();
40 Записывает в WidgetBarStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetScrollBarStyle()
41 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
43 Ветка препроцессора — #if WITH_EDITOR
44   Если (IsEditorWidget())
46     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WidgetStyle = UE::Slate::Private::FDefaultStyleCache::GetEditor().GetScrollBoxStyle();
48     Записывает в WidgetBarStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetScrollBarStyle()
49     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
52 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bAllowRightClickDragScrolling = true;
54 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585710"></a>

## UScrollBox::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 57 · function

```
void UScrollBox::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 57–62

```
59 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
61 Вызывает MyScrollBox.Reset()
```

<a id="sym-1585711"></a>

## UScrollBox::GetSlotClass

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 64 · function

```
UClass * UScrollBox::GetSlotClass() const
```

Возвращает результат UScrollBoxSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает UScrollBoxSlot::StaticClass()
```

<a id="sym-1585712"></a>

## UScrollBox::OnSlotAdded

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 69 · function

```
void UScrollBox::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 69–76

```
72 Если ( MyScrollBox.IsValid() )
74   Вызывает CastChecked<UScrollBoxSlot>(InSlot)->BuildSlot(MyScrollBox.ToSharedRef())
```

<a id="sym-1585713"></a>

## UScrollBox::OnSlotRemoved

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 78 · function

```
void UScrollBox::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 78–89

```
81 Если ( MyScrollBox.IsValid() && InSlot->Content)
83   Объявляет — const TSharedPtr<SWidget> Widget = InSlot->Content->GetCachedWidget();
84   Если ( Widget.IsValid() )
86     Вызывает MyScrollBox->RemoveSlot(Widget.ToSharedRef())
```

<a id="sym-1585714"></a>

## UScrollBox::RebuildWidget

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 91 · function

```
TSharedRef<SWidget> UScrollBox::RebuildWidget()
```

AST с фрагментами · строки 91–125

```
93 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyScrollBox = SNew(SScrollBox) .Style(&WidgetStyle) .ScrollBarStyle(&WidgetBarStyle) .Orientation(Orientation) .ConsumeMouseWheel(ConsumeMouseWheel) .NavigationDestination(NavigationDestination) .NavigationScrollPadding(NavigationScrollPadding) .ScrollWhenFocusChanges(ScrollWhenFocusChanges) .BackPadScrolling(BackPadScrolling) .FrontPadScrolling(FrontPadScrolling) .AnimateWheelScrolling(bAnimateWheelScrolling) .ScrollAnimationInterpSpeed(ScrollAnimationInterpolationSpeed) .WheelScrollMultiplier(WheelScrollMultiplier) .EnableTouchScrolling(bEnableTouchScrolling) .ConsumePointerInput(bConsumePointerInput) .OnUserScrolled(BIND_UOBJECT_DELEGATE(FOnUserScrolled, SlateHandleUserScrolled)) .OnScrollBarVisibilityChanged(BIND_UOBJECT_DELEGATE(FOnScrollBarVisibilityChanged, SlateHandleScrollBarVisibilityChanged)) .OnFocusReceived(BIND_UOBJECT_DELEGATE(FOnScrollBoxFocusReceived, SlateHandleFocusReceived)) .OnFocusLost(BIND_UOBJECT_DELEGATE(FOnScrollBoxFocusLost, SlateHandleFocusLost)) .OnFocusChanging(BIND_UOBJECT_DELEGATE(FOnScrollBoxFocusChanging, SlateHandleFocusChanging));
114 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for ( UPanelSlot* PanelSlot : Slots )
117 Если ( UScrollBoxSlot* TypedSlot = Cast<UScrollBoxSlot>(PanelSlot) )
119   Записывает в TypedSlot->Parent значение this
120   Вызывает TypedSlot->BuildSlot(MyScrollBox.ToSharedRef())
124 Возвращает MyScrollBox.ToSharedRef()
```

<a id="sym-1585715"></a>

## UScrollBox::SynchronizeProperties

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 127 · function

```
void UScrollBox::SynchronizeProperties()
```

AST с фрагментами · строки 127–160

```
129 Вызывает Super::SynchronizeProperties()
131 Если (!MyScrollBox.IsValid())
133   Завершает вызов без значения
136 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MyScrollBox->SetScrollOffset(DesiredScrollOffset);
138 Вызывает MyScrollBox->SetOrientation(Orientation)
139 Вызывает MyScrollBox->SetScrollBarVisibility(UWidget::ConvertSerializedVisibilityToRuntime(ScrollBarVisibility))
140 Вызывает MyScrollBox->SetScrollBarThickness(ScrollbarThickness)
141 Вызывает MyScrollBox->SetScrollBarPadding(ScrollbarPadding)
142 Вызывает MyScrollBox->SetScrollBarAlwaysVisible(AlwaysShowScrollbar)
143 Вызывает MyScrollBox->SetScrollBarTrackAlwaysVisible(AlwaysShowScrollbarTrack)
144 Вызывает MyScrollBox->SetAllowOverscroll(AllowOverscroll ? EAllowOverscroll::Yes : EAllowOverscroll::No)
145 Вызывает MyScrollBox->SetScrollBarRightClickDragAllowed(bAllowRightClickDragScrolling)
146 Вызывает MyScrollBox->SetConsumeMouseWheel(ConsumeMouseWheel)
147 Вызывает MyScrollBox->SetAnalogMouseWheelKey(AnalogMouseWheelKey)
148 Вызывает MyScrollBox->SetIsFocusable(bIsFocusable)
149 Вызывает MyScrollBox->SetAnimateWheelScrolling(bAnimateWheelScrolling)
150 Вызывает MyScrollBox->SetScrollingAnimationInterpolationSpeed(ScrollAnimationInterpolationSpeed)
151 Вызывает MyScrollBox->SetWheelScrollMultiplier(WheelScrollMultiplier)
152 Вызывает MyScrollBox->SetIsTouchScrollingEnabled(bEnableTouchScrolling)
153 Вызывает MyScrollBox->SetConsumePointerInput(bConsumePointerInput)
154 Вызывает MyScrollBox->SetStyle(&WidgetStyle)
155 Вызывает MyScrollBox->InvalidateStyle()
156 Вызывает MyScrollBox->SetScrollBarStyle(&WidgetBarStyle)
157 Вызывает MyScrollBox->InvalidateScrollBarStyle()
159 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585716"></a>

## UScrollBox::GetScrollOffset

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 162 · function

```
float UScrollBox::GetScrollOffset() const
```

AST · строки 162–170

```
164 Если ( MyScrollBox.IsValid() )
166   Возвращает MyScrollBox->GetScrollOffset()
169 Возвращает 0
```

<a id="sym-1585717"></a>

## UScrollBox::GetOverscrollOffset

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 172 · function

```
float UScrollBox::GetOverscrollOffset() const
```

AST · строки 172–180

```
174 Если ( MyScrollBox.IsValid() )
176   Возвращает MyScrollBox->GetOverscrollOffset()
179 Возвращает 0
```

<a id="sym-1585718"></a>

## UScrollBox::GetOverscrollPercentage

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 182 · function

```
float UScrollBox::GetOverscrollPercentage() const
```

AST · строки 182–190

```
184 Если ( MyScrollBox.IsValid() )
186   Возвращает MyScrollBox->GetOverscrollPercentage()
189 Возвращает 0
```

<a id="sym-1585719"></a>

## UScrollBox::GetScrollOffsetOfEnd

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 192 · function

```
float UScrollBox::GetScrollOffsetOfEnd() const
```

AST · строки 192–200

```
194 Если (MyScrollBox.IsValid())
196   Возвращает MyScrollBox->GetScrollOffsetOfEnd()
199 Возвращает 0
```

<a id="sym-1585720"></a>

## UScrollBox::GetViewFraction

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 202 · function

```
float UScrollBox::GetViewFraction() const
```

AST · строки 202–210

```
204 Если ( MyScrollBox.IsValid() )
206   Возвращает MyScrollBox->GetViewFraction()
209 Возвращает 0
```

<a id="sym-1585721"></a>

## UScrollBox::GetViewOffsetFraction

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 212 · function

```
float UScrollBox::GetViewOffsetFraction() const
```

AST · строки 212–220

```
214 Если ( MyScrollBox.IsValid() )
216   Возвращает MyScrollBox->GetViewOffsetFraction()
219 Возвращает 0
```

<a id="sym-1585722"></a>

## UScrollBox::SetScrollOffset

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 222 · function

```
void UScrollBox::SetScrollOffset(float NewScrollOffset)
```

AST · строки 222–230

```
224 Записывает в DesiredScrollOffset значение NewScrollOffset
226 Если ( MyScrollBox.IsValid() )
228   Вызывает MyScrollBox->SetScrollOffset(NewScrollOffset)
```

<a id="sym-1585723"></a>

## UScrollBox::ScrollToStart

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 232 · function

```
void UScrollBox::ScrollToStart()
```

AST · строки 232–238

```
234 Если ( MyScrollBox.IsValid() )
236   Вызывает MyScrollBox->ScrollToStart()
```

<a id="sym-1585724"></a>

## UScrollBox::ScrollToEnd

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 240 · function

```
void UScrollBox::ScrollToEnd()
```

AST · строки 240–246

```
242 Если ( MyScrollBox.IsValid() )
244   Вызывает MyScrollBox->ScrollToEnd()
```

<a id="sym-1585725"></a>

## UScrollBox::ScrollWidgetIntoView

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 248 · function

```
void UScrollBox::ScrollWidgetIntoView(UWidget * WidgetToFind,bool AnimateScroll,EDescendantScrollDestination InScrollDestination,float Padding)
```

AST · строки 248–262

```
250 Объявляет — TSharedPtr<SWidget> SlateWidgetToFind;
251 Если (WidgetToFind)
253   Записывает в SlateWidgetToFind значение WidgetToFind->GetCachedWidget()
256 Если (MyScrollBox.IsValid())
260   Вызывает MyScrollBox->ScrollDescendantIntoView(SlateWidgetToFind, AnimateScroll, InScrollDestination, Padding)
```

<a id="sym-1585726"></a>

## UScrollBox::GetIsScrolling

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 264 · function

```
bool UScrollBox::GetIsScrolling() const
```

AST · строки 264–267

```
266 Возвращает MyScrollBox.IsValid() && MyScrollBox->GetIsScrolling()
```

<a id="sym-1585727"></a>

## UScrollBox::Serialize

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 271 · function

```
void UScrollBox::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 271–293

```
273 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
275 Объявляет — const bool bDeprecateThickness = Ar.IsLoading() && Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::ScrollBarThicknessChange;
276 Если (bDeprecateThickness)
278   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Set ScrollbarThickness property to previous default value. ScrollbarThickness.Set(5.0f, 5.0f);
281   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS } Super::Serialize(Ar);
286   Если (bDeprecateThickness)
288     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Implicit padding of 2 was removed, so ScrollbarThickness value must be incremented by 4. ScrollbarThickness += FVector2D(4.0f, 4.0f);
291     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585728"></a>

## UScrollBox::SetWidgetStyle

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 298 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UScrollBox::SetWidgetStyle(const FScrollBoxStyle & NewWidgetStyle)
```

AST · строки 298–306

```
300 Записывает в WidgetStyle значение NewWidgetStyle
302 Если (MyScrollBox.IsValid())
304   Вызывает MyScrollBox->InvalidateStyle()
```

<a id="sym-1585729"></a>

## UScrollBox::GetWidgetStyle

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 308 · function

```
const FScrollBoxStyle & UScrollBox::GetWidgetStyle() const
```

Границы Ctags · строки 308–311

```
310 Возвращает WidgetStyle
```

<a id="sym-1585730"></a>

## UScrollBox::SetWidgetBarStyle

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 313 · function

```
void UScrollBox::SetWidgetBarStyle(const FScrollBarStyle & NewWidgetBarStyle)
```

AST · строки 313–321

```
315 Записывает в WidgetBarStyle значение NewWidgetBarStyle
317 Если (MyScrollBox.IsValid())
319   Вызывает MyScrollBox->InvalidateScrollBarStyle()
```

<a id="sym-1585731"></a>

## UScrollBox::GetWidgetBarStyle

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 323 · function

```
const FScrollBarStyle & UScrollBox::GetWidgetBarStyle() const
```

Границы Ctags · строки 323–326

```
325 Возвращает WidgetBarStyle
```

<a id="sym-1585732"></a>

## UScrollBox::SetNavigationDestination

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 328 · function

```
void UScrollBox::SetNavigationDestination(const EDescendantScrollDestination NewNavigationDestination)
```

AST · строки 328–336

```
330 Записывает в NavigationDestination значение NewNavigationDestination
332 Если (MyScrollBox.IsValid())
334   Вызывает MyScrollBox->SetNavigationDestination(NewNavigationDestination)
```

<a id="sym-1585733"></a>

## UScrollBox::GetNavigationDestination

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 338 · function

```
EDescendantScrollDestination UScrollBox::GetNavigationDestination() const
```

AST · строки 338–341

```
340 Возвращает NavigationDestination
```

<a id="sym-1585734"></a>

## UScrollBox::SetConsumeMouseWheel

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 343 · function

```
void UScrollBox::SetConsumeMouseWheel(EConsumeMouseWheel NewConsumeMouseWheel)
```

AST · строки 343–351

```
345 Записывает в ConsumeMouseWheel значение NewConsumeMouseWheel
347 Если (MyScrollBox.IsValid())
349   Вызывает MyScrollBox->SetConsumeMouseWheel(NewConsumeMouseWheel)
```

<a id="sym-1585735"></a>

## UScrollBox::GetConsumeMouseWheel

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 353 · function

```
EConsumeMouseWheel UScrollBox::GetConsumeMouseWheel() const
```

AST · строки 353–356

```
355 Возвращает ConsumeMouseWheel
```

<a id="sym-1585736"></a>

## UScrollBox::SetOrientation

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 358 · function

```
void UScrollBox::SetOrientation(EOrientation NewOrientation)
```

AST · строки 358–366

```
360 Записывает в Orientation значение NewOrientation
362 Если (MyScrollBox.IsValid())
364   Вызывает MyScrollBox->SetOrientation(Orientation)
```

<a id="sym-1585737"></a>

## UScrollBox::GetOrientation

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 368 · function

```
EOrientation UScrollBox::GetOrientation() const
```

AST · строки 368–371

```
370 Возвращает Orientation
```

<a id="sym-1585738"></a>

## UScrollBox::SetScrollBarVisibility

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 373 · function

```
void UScrollBox::SetScrollBarVisibility(ESlateVisibility NewScrollBarVisibility)
```

AST · строки 373–388

```
375 Записывает в ScrollBarVisibility значение NewScrollBarVisibility
377 Если (MyScrollBox.IsValid())
379   Выбор ветви — switch (ScrollBarVisibility)
381     Ветка ESlateVisibility::Collapsed
381       Вызывает MyScrollBox->SetScrollBarVisibility(EVisibility::Collapsed)
381       Выходит из ближайшего цикла или switch — break;
382     Ветка ESlateVisibility::Hidden
382       Вызывает MyScrollBox->SetScrollBarVisibility(EVisibility::Hidden)
382       Выходит из ближайшего цикла или switch — break;
383     Ветка ESlateVisibility::HitTestInvisible
383       Вызывает MyScrollBox->SetScrollBarVisibility(EVisibility::HitTestInvisible)
383       Выходит из ближайшего цикла или switch — break;
384     Ветка ESlateVisibility::SelfHitTestInvisible
384       Вызывает MyScrollBox->SetScrollBarVisibility(EVisibility::SelfHitTestInvisible)
384       Выходит из ближайшего цикла или switch — break;
385     Ветка ESlateVisibility::Visible
385       Вызывает MyScrollBox->SetScrollBarVisibility(EVisibility::Visible)
385       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1585739"></a>

## UScrollBox::GetScrollBarVisibility

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 390 · function

```
ESlateVisibility UScrollBox::GetScrollBarVisibility() const
```

AST · строки 390–393

```
392 Возвращает ScrollBarVisibility
```

<a id="sym-1585740"></a>

## UScrollBox::SetScrollbarThickness

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 395 · function

```
void UScrollBox::SetScrollbarThickness(const FVector2D & NewScrollbarThickness)
```

AST · строки 395–403

```
397 Записывает в ScrollbarThickness значение NewScrollbarThickness
399 Если (MyScrollBox.IsValid())
401   Вызывает MyScrollBox->SetScrollBarThickness(ScrollbarThickness)
```

<a id="sym-1585741"></a>

## UScrollBox::GetScrollbarThickness

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 405 · function

```
FVector2D UScrollBox::GetScrollbarThickness() const
```

AST · строки 405–408

```
407 Возвращает ScrollbarThickness
```

<a id="sym-1585742"></a>

## UScrollBox::SetScrollbarPadding

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 410 · function

```
void UScrollBox::SetScrollbarPadding(const FMargin & NewScrollbarPadding)
```

AST · строки 410–418

```
412 Записывает в ScrollbarPadding значение NewScrollbarPadding
414 Если (MyScrollBox.IsValid())
416   Вызывает MyScrollBox->SetScrollBarPadding(ScrollbarPadding)
```

<a id="sym-1585743"></a>

## UScrollBox::GetScrollbarPadding

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 420 · function

```
FMargin UScrollBox::GetScrollbarPadding() const
```

AST · строки 420–423

```
422 Возвращает ScrollbarPadding
```

<a id="sym-1585744"></a>

## UScrollBox::SetAlwaysShowScrollbar

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 425 · function

```
void UScrollBox::SetAlwaysShowScrollbar(bool NewAlwaysShowScrollbar)
```

AST · строки 425–433

```
427 Записывает в AlwaysShowScrollbar значение NewAlwaysShowScrollbar
429 Если (MyScrollBox.IsValid())
431   Вызывает MyScrollBox->SetScrollBarAlwaysVisible(AlwaysShowScrollbar)
```

<a id="sym-1585745"></a>

## UScrollBox::IsAlwaysShowScrollbar

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 435 · function

```
bool UScrollBox::IsAlwaysShowScrollbar() const
```

AST · строки 435–438

```
437 Возвращает AlwaysShowScrollbar
```

<a id="sym-1585746"></a>

## UScrollBox::SetAllowOverscroll

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 440 · function

```
void UScrollBox::SetAllowOverscroll(bool NewAllowOverscroll)
```

AST · строки 440–448

```
442 Записывает в AllowOverscroll значение NewAllowOverscroll
444 Если (MyScrollBox.IsValid())
446   Вызывает MyScrollBox->SetAllowOverscroll(AllowOverscroll ? EAllowOverscroll::Yes : EAllowOverscroll::No)
```

<a id="sym-1585747"></a>

## UScrollBox::IsAllowOverscroll

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 450 · function

```
bool UScrollBox::IsAllowOverscroll() const
```

AST · строки 450–453

```
452 Возвращает AllowOverscroll
```

<a id="sym-1585748"></a>

## UScrollBox::SetAnimateWheelScrolling

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 455 · function

```
void UScrollBox::SetAnimateWheelScrolling(bool bShouldAnimateWheelScrolling)
```

AST · строки 455–462

```
457 Записывает в bAnimateWheelScrolling значение bShouldAnimateWheelScrolling
458 Если (MyScrollBox)
460   Вызывает MyScrollBox->SetAnimateWheelScrolling(bShouldAnimateWheelScrolling)
```

<a id="sym-1585749"></a>

## UScrollBox::IsAnimateWheelScrolling

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 464 · function

```
bool UScrollBox::IsAnimateWheelScrolling() const
```

AST · строки 464–467

```
466 Возвращает bAnimateWheelScrolling
```

<a id="sym-1585750"></a>

## UScrollBox::SetScrollAnimationInterpolationSpeed

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 469 · function

```
void UScrollBox::SetScrollAnimationInterpolationSpeed(float NewScrollAnimationInterpolationSpeed)
```

AST · строки 469–476

```
471 Записывает в ScrollAnimationInterpolationSpeed значение NewScrollAnimationInterpolationSpeed
472 Если (MyScrollBox)
474   Вызывает MyScrollBox->SetScrollingAnimationInterpolationSpeed(ScrollAnimationInterpolationSpeed)
```

<a id="sym-1585751"></a>

## UScrollBox::GetScrollAnimationInterpolationSpeed

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 478 · function

```
float UScrollBox::GetScrollAnimationInterpolationSpeed() const
```

AST · строки 478–481

```
480 Возвращает ScrollAnimationInterpolationSpeed
```

<a id="sym-1585752"></a>

## UScrollBox::SetWheelScrollMultiplier

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 483 · function

```
void UScrollBox::SetWheelScrollMultiplier(float NewWheelScrollMultiplier)
```

AST · строки 483–490

```
485 Записывает в WheelScrollMultiplier значение NewWheelScrollMultiplier
486 Если (MyScrollBox)
488   Вызывает MyScrollBox->SetWheelScrollMultiplier(NewWheelScrollMultiplier)
```

<a id="sym-1585753"></a>

## UScrollBox::GetWheelScrollMultiplier

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 492 · function

```
float UScrollBox::GetWheelScrollMultiplier() const
```

AST · строки 492–495

```
494 Возвращает WheelScrollMultiplier
```

<a id="sym-1585754"></a>

## UScrollBox::SetIsTouchScrollingEnabled

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 497 · function

```
void UScrollBox::SetIsTouchScrollingEnabled(bool bInEnableTouchScrolling)
```

AST · строки 497–504

```
499 Записывает в bEnableTouchScrolling значение bInEnableTouchScrolling
500 Если (MyScrollBox)
502   Вызывает MyScrollBox->SetIsTouchScrollingEnabled(bInEnableTouchScrolling)
```

<a id="sym-1585755"></a>

## UScrollBox::GetIsTouchScrollingEnabled

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 506 · function

```
bool UScrollBox::GetIsTouchScrollingEnabled() const
```

AST · строки 506–509

```
508 Возвращает bEnableTouchScrolling
```

<a id="sym-1585756"></a>

## UScrollBox::SetConsumePointerInput

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 511 · function

```
void UScrollBox::SetConsumePointerInput(bool bInConsumePointerInput)
```

AST · строки 511–519

```
513 Записывает в bConsumePointerInput значение bInConsumePointerInput
515 Если (MyScrollBox.IsValid())
517   Вызывает MyScrollBox->SetConsumePointerInput(bInConsumePointerInput)
```

<a id="sym-1585757"></a>

## UScrollBox::GetConsumePointerInput

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 521 · function

```
bool UScrollBox::GetConsumePointerInput() const
```

AST · строки 521–524

```
523 Возвращает bConsumePointerInput
```

<a id="sym-1585758"></a>

## UScrollBox::SetScrollWhenFocusChanges

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 526 · function

```
void UScrollBox::SetScrollWhenFocusChanges(EScrollWhenFocusChanges NewScrollWhenFocusChanges)
```

AST · строки 526–533

```
528 Записывает в ScrollWhenFocusChanges значение NewScrollWhenFocusChanges
529 Если (MyScrollBox)
531   Вызывает MyScrollBox->SetScrollWhenFocusChanges(NewScrollWhenFocusChanges)
```

<a id="sym-1585759"></a>

## UScrollBox::GetScrollWhenFocusChanges

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 535 · function

```
EScrollWhenFocusChanges UScrollBox::GetScrollWhenFocusChanges() const
```

AST · строки 535–538

```
537 Возвращает ScrollWhenFocusChanges
```

<a id="sym-1585760"></a>

## UScrollBox::EndInertialScrolling

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 540 · function

```
void UScrollBox::EndInertialScrolling()
```

AST · строки 540–546

```
542 Если (MyScrollBox.IsValid())
544   Вызывает MyScrollBox->EndInertialScrolling()
```

<a id="sym-1585761"></a>

## UScrollBox::GetAnalogMouseWheelKey

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 548 · function

```
FKey UScrollBox::GetAnalogMouseWheelKey() const
```

AST · строки 548–551

```
550 Возвращает AnalogMouseWheelKey
```

<a id="sym-1585762"></a>

## UScrollBox::SetAnalogMouseWheelKey

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 553 · function

```
void UScrollBox::SetAnalogMouseWheelKey(FKey InMouseWheelKey)
```

AST · строки 553–560

```
555 Записывает в AnalogMouseWheelKey значение InMouseWheelKey
556 Если (MyScrollBox)
558   Вызывает MyScrollBox->SetAnalogMouseWheelKey(AnalogMouseWheelKey)
```

<a id="sym-1585763"></a>

## UScrollBox::GetIsFocusable

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 562 · function

```
bool UScrollBox::GetIsFocusable() const
```

AST · строки 562–565

```
564 Возвращает bIsFocusable
```

<a id="sym-1585764"></a>

## UScrollBox::SetIsFocusable

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 567 · function

```
void UScrollBox::SetIsFocusable(bool bInIsFocusable)
```

AST · строки 567–574

```
569 Записывает в bIsFocusable значение bInIsFocusable
570 Если (MyScrollBox)
572   Вызывает MyScrollBox->SetIsFocusable(bIsFocusable)
```

<a id="sym-1585765"></a>

## UScrollBox::SetAlwaysShowScrollbarTrack

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 576 · function

```
void UScrollBox::SetAlwaysShowScrollbarTrack(bool NewAlwaysShowScrollbarTrack)
```

AST · строки 576–583

```
578 Записывает в AlwaysShowScrollbarTrack значение NewAlwaysShowScrollbarTrack
579 Если (MyScrollBox)
581   Вызывает MyScrollBox->SetScrollBarTrackAlwaysVisible(AlwaysShowScrollbarTrack)
```

<a id="sym-1585766"></a>

## UScrollBox::IsAlwaysShowScrollbarTrack

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 585 · function

```
bool UScrollBox::IsAlwaysShowScrollbarTrack() const
```

AST · строки 585–588

```
587 Возвращает AlwaysShowScrollbarTrack
```

<a id="sym-1585767"></a>

## UScrollBox::GetNavigationScrollPadding

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 590 · function

```
float UScrollBox::GetNavigationScrollPadding() const
```

AST · строки 590–593

```
592 Возвращает NavigationScrollPadding
```

<a id="sym-1585768"></a>

## UScrollBox::SetAllowRightClickDragScrolling

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 595 · function

```
void UScrollBox::SetAllowRightClickDragScrolling(bool bShouldAllowRightClickDragScrolling)
```

AST · строки 595–602

```
597 Записывает в bAllowRightClickDragScrolling значение bShouldAllowRightClickDragScrolling
598 Если (MyScrollBox)
600   Вызывает MyScrollBox->SetScrollBarRightClickDragAllowed(bAllowRightClickDragScrolling)
```

<a id="sym-1585769"></a>

## UScrollBox::IsAllowRightClickDragScrolling

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 604 · function

```
bool UScrollBox::IsAllowRightClickDragScrolling() const
```

AST · строки 604–607

```
606 Возвращает bAllowRightClickDragScrolling
```

<a id="sym-1585770"></a>

## UScrollBox::IsFrontPadScrolling

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 609 · function

```
bool UScrollBox::IsFrontPadScrolling() const
```

AST · строки 609–612

```
611 Возвращает FrontPadScrolling
```

<a id="sym-1585771"></a>

## UScrollBox::IsBackPadScrolling

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 614 · function

```
bool UScrollBox::IsBackPadScrolling() const
```

AST · строки 614–617

```
616 Возвращает BackPadScrolling
```

<a id="sym-1585772"></a>

## UScrollBox::InitBackPadScrolling

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 619 · function

```
void UScrollBox::InitBackPadScrolling(bool InBackPadScrolling)
```

AST · строки 619–623

```
621 Вызывает ensureMsgf(!MyScrollBox.IsValid(), TEXT("The widget is already created."))
622 Записывает в BackPadScrolling значение InBackPadScrolling
```

<a id="sym-1585773"></a>

## UScrollBox::InitFrontPadScrolling

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 625 · function

```
void UScrollBox::InitFrontPadScrolling(bool InFrontPadScrolling)
```

AST · строки 625–629

```
627 Вызывает ensureMsgf(!MyScrollBox.IsValid(), TEXT("The widget is already created."))
628 Записывает в FrontPadScrolling значение InFrontPadScrolling
```

<a id="sym-1585774"></a>

## UScrollBox::InitNavigationScrollPadding

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 631 · function

```
void UScrollBox::InitNavigationScrollPadding(float InNavigationScrollPadding)
```

AST · строки 631–635

```
633 Вызывает ensureMsgf(!MyScrollBox.IsValid(), TEXT("The widget is already created."))
634 Записывает в NavigationScrollPadding значение InNavigationScrollPadding
```

<a id="sym-1585775"></a>

## UScrollBox::SlateHandleUserScrolled

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 638 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UScrollBox::SlateHandleUserScrolled(float CurrentOffset)
```

Передаёт управление OnUserScrolled.Broadcast с аргументами CurrentOffset. Сам вызов записан как отдельная инструкция.

AST · строки 638–641

```
640 Вызывает OnUserScrolled.Broadcast(CurrentOffset)
```

<a id="sym-1585776"></a>

## UScrollBox::SlateHandleScrollBarVisibilityChanged

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 643 · function

```
void UScrollBox::SlateHandleScrollBarVisibilityChanged(EVisibility NewVisibility)
```

AST · строки 643–646

```
645 Вызывает OnScrollBarVisibilityChanged.Broadcast(ConvertRuntimeToSerializedVisibility(NewVisibility))
```

<a id="sym-1585777"></a>

## UScrollBox::SlateHandleFocusReceived

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 648 · function

```
void UScrollBox::SlateHandleFocusReceived()
```

Передаёт управление OnFocusReceived.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 648–651

```
650 Вызывает OnFocusReceived.Broadcast()
```

<a id="sym-1585778"></a>

## UScrollBox::SlateHandleFocusLost

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 653 · function

```
void UScrollBox::SlateHandleFocusLost()
```

Передаёт управление OnFocusLost.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 653–656

```
655 Вызывает OnFocusLost.Broadcast()
```

<a id="sym-1585779"></a>

## UScrollBox::SlateHandleFocusChanging

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 658 · function

```
void UScrollBox::SlateHandleFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath)
```

AST · строки 658–669

```
660 Если (const SWidget* SlateWidget = this->GetCachedWidget().Get())
662   Объявляет — const bool bNewFocusIsInScrollBox = NewWidgetPath.ContainsWidget(SlateWidget);
663   Объявляет — const bool bOldFocusIsInScrollBox = PreviousFocusPath.ContainsWidget(SlateWidget);
664   Если (!bNewFocusIsInScrollBox || !bOldFocusIsInScrollBox)
666     Вызывает OnFocusUpdated.Broadcast(this, !bOldFocusIsInScrollBox)
```

<a id="sym-1585780"></a>

## UScrollBox::GetPaletteCategory

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 673 · function

```
const FText UScrollBox::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Panel", "Panel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–676

```
675 Возвращает LOCTEXT("Panel", "Panel")
```

<a id="sym-1585781"></a>

## UScrollBox::OnDescendantSelectedByDesigner

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 678 · function

```
void UScrollBox::OnDescendantSelectedByDesigner(UWidget * DescendantWidget)
```

AST · строки 678–691

```
680 Объявляет — UWidget* SelectedChild = UWidget::FindChildContainingDescendant( this, DescendantWidget );
681 Если ( SelectedChild )
683   Вызывает ScrollWidgetIntoView( SelectedChild, true )
685   Если ( TickHandle.IsValid() )
687     Вызывает FTSTicker::RemoveTicker( TickHandle )
688     Вызывает TickHandle.Reset()
```

<a id="sym-1585782"></a>

## UScrollBox::OnDescendantDeselectedByDesigner

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 693 · function

```
void UScrollBox::OnDescendantDeselectedByDesigner(UWidget * DescendantWidget)
```

AST · строки 693–708

```
695 Если ( TickHandle.IsValid() )
697   Вызывает FTSTicker::RemoveTicker( TickHandle )
698   Вызывает TickHandle.Reset()
702 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateWeakLambda(this, [this]( float ) -> bool { QUICK_SCOPE_CYCLE_COUNTER(STAT_UScrollBox_ScrollToStart_LambdaTick); this->ScrollToStart(); return false; } ) )
```

<a id="sym-1585783"></a>

## UScrollBox::OnDescendantDeselectedByDesigner::__anon60fbebb80102

Source/Runtime/UMG/Private/Components/ScrollBox.cpp, строка 703 · function

```
bool UScrollBox::OnDescendantDeselectedByDesigner::__anon60fbebb80102( float )
```

Лямбда AST · строки 703–707

```
702 Захват лямбды — [this]
704 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UScrollBox_ScrollToStart_LambdaTick)
705 Вызывает this->ScrollToStart()
706 Возвращает false
```

<a id="sym-1585784"></a>

## UScrollBoxSlot::UScrollBoxSlot

Source/Runtime/UMG/Private/Components/ScrollBoxSlot.cpp, строка 11 · function

```
UScrollBoxSlot::UScrollBoxSlot(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–20

```
12 Инициализирует — : Super(ObjectInitializer) , Slot(nullptr)
15 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS HorizontalAlignment = HAlign_Fill;
17 Записывает в VerticalAlignment значение VAlign_Fill
18 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Size = FSlateChildSize(ESlateSizeRule::Automatic);
```

<a id="sym-1585785"></a>

## UScrollBoxSlot::BuildSlot

Source/Runtime/UMG/Private/Components/ScrollBoxSlot.cpp, строка 22 · function

```
void UScrollBoxSlot::BuildSlot(TSharedRef<SScrollBox> ScrollBox)
```

AST с фрагментами · строки 22–35

```
24 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ScrollBox->AddSlot() .Padding(Padding) .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) .Expose(Slot) .SizeParam(UWidget::ConvertSerializedSizeParamToRuntime(Size)) [ Content == nullptr ? SNullWidget::NullWidget : Content->TakeWidget() ];
34 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585786"></a>

## UScrollBoxSlot::GetPadding

Source/Runtime/UMG/Private/Components/ScrollBoxSlot.cpp, строка 38 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMargin UScrollBoxSlot::GetPadding() const
```

AST · строки 38–41

```
40 Возвращает Slot ? Slot->GetPadding() : Padding
```

<a id="sym-1585787"></a>

## UScrollBoxSlot::SetPadding

Source/Runtime/UMG/Private/Components/ScrollBoxSlot.cpp, строка 43 · function

```
void UScrollBoxSlot::SetPadding(FMargin InPadding)
```

AST · строки 43–50

```
45 Записывает в Padding значение InPadding
46 Если ( Slot )
48   Вызывает Slot->SetPadding(InPadding)
```

<a id="sym-1585788"></a>

## UScrollBoxSlot::GetSize

Source/Runtime/UMG/Private/Components/ScrollBoxSlot.cpp, строка 52 · function

```
FSlateChildSize UScrollBoxSlot::GetSize() const
```

AST · строки 52–55

```
54 Возвращает Size
```

<a id="sym-1585789"></a>

## UScrollBoxSlot::SetSize

Source/Runtime/UMG/Private/Components/ScrollBoxSlot.cpp, строка 57 · function

```
void UScrollBoxSlot::SetSize(FSlateChildSize InSize)
```

AST · строки 57–64

```
59 Записывает в Size значение InSize
60 Если (Slot)
62   Вызывает Slot->SetSizeParam(UWidget::ConvertSerializedSizeParamToRuntime(InSize))
```

<a id="sym-1585790"></a>

## UScrollBoxSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/ScrollBoxSlot.cpp, строка 66 · function

```
EHorizontalAlignment UScrollBoxSlot::GetHorizontalAlignment() const
```

AST · строки 66–69

```
68 Возвращает Slot ? Slot->GetHorizontalAlignment() : HorizontalAlignment.GetValue()
```

<a id="sym-1585791"></a>

## UScrollBoxSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/ScrollBoxSlot.cpp, строка 71 · function

```
void UScrollBoxSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 71–78

```
73 Записывает в HorizontalAlignment значение InHorizontalAlignment
74 Если ( Slot )
76   Вызывает Slot->SetHorizontalAlignment(InHorizontalAlignment)
```

<a id="sym-1585792"></a>

## UScrollBoxSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/ScrollBoxSlot.cpp, строка 80 · function

```
EVerticalAlignment UScrollBoxSlot::GetVerticalAlignment() const
```

AST · строки 80–83

```
82 Возвращает Slot ? Slot->GetVerticalAlignment() : VerticalAlignment.GetValue()
```

<a id="sym-1585793"></a>

## UScrollBoxSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/ScrollBoxSlot.cpp, строка 85 · function

```
void UScrollBoxSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 85–92

```
87 Записывает в VerticalAlignment значение InVerticalAlignment
88 Если (Slot)
90   Вызывает Slot->SetVerticalAlignment(InVerticalAlignment)
```

<a id="sym-1585794"></a>

## UScrollBoxSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/ScrollBoxSlot.cpp, строка 95 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UScrollBoxSlot::SynchronizeProperties()
```

AST · строки 95–103

```
97 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetPadding(Padding);
99 Вызывает SetHorizontalAlignment(HorizontalAlignment)
100 Вызывает SetVerticalAlignment(VerticalAlignment)
101 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS SetSize(Size);
```

<a id="sym-1585795"></a>

## UScrollBoxSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/ScrollBoxSlot.cpp, строка 105 · function

```
void UScrollBoxSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 105–109

```
107 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
108 Записывает в Slot значение nullptr
```

<a id="sym-1585796"></a>

## USizeBox::USizeBox

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 16 · function

```
USizeBox::USizeBox(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 16–25

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в bIsVariable значение false
20 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
21 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MinAspectRatio = 1.f;
23 Записывает в MaxAspectRatio значение 1.f
24 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585797"></a>

## USizeBox::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 27 · function

```
void USizeBox::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 27–32

```
29 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
31 Вызывает MySizeBox.Reset()
```

<a id="sym-1585798"></a>

## USizeBox::RebuildWidget

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 34 · function

```
TSharedRef<SWidget> USizeBox::RebuildWidget()
```

AST · строки 34–44

```
36 Записывает в MySizeBox значение SNew(SBox)
38 Если (GetChildrenCount() > 0)
40   Вызывает Cast<USizeBoxSlot>(GetContentSlot())->BuildSlot(MySizeBox.ToSharedRef())
43 Возвращает MySizeBox.ToSharedRef()
```

<a id="sym-1585799"></a>

## USizeBox::GetWidthOverride

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 47 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS float USizeBox::GetWidthOverride() const
```

AST · строки 47–50

```
49 Возвращает WidthOverride
```

<a id="sym-1585800"></a>

## USizeBox::IsWidthOverride

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 52 · function

```
bool USizeBox::IsWidthOverride() const
```

AST · строки 52–55

```
54 Возвращает bOverride_WidthOverride
```

<a id="sym-1585801"></a>

## USizeBox::SetWidthOverride

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 57 · function

```
void USizeBox::SetWidthOverride(float InWidthOverride)
```

AST · строки 57–65

```
59 Записывает в bOverride_WidthOverride значение true
60 Записывает в WidthOverride значение InWidthOverride
61 Если (MySizeBox.IsValid())
63   Вызывает MySizeBox->SetWidthOverride(InWidthOverride)
```

<a id="sym-1585802"></a>

## USizeBox::ClearWidthOverride

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 67 · function

```
void USizeBox::ClearWidthOverride()
```

AST · строки 67–74

```
69 Записывает в bOverride_WidthOverride значение false
70 Если (MySizeBox.IsValid())
72   Вызывает MySizeBox->SetWidthOverride(FOptionalSize())
```

<a id="sym-1585803"></a>

## USizeBox::GetHeightOverride

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 76 · function

```
float USizeBox::GetHeightOverride() const
```

AST · строки 76–79

```
78 Возвращает HeightOverride
```

<a id="sym-1585804"></a>

## USizeBox::IsHeightOverride

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 81 · function

```
bool USizeBox::IsHeightOverride() const
```

AST · строки 81–84

```
83 Возвращает bOverride_HeightOverride
```

<a id="sym-1585805"></a>

## USizeBox::SetHeightOverride

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 86 · function

```
void USizeBox::SetHeightOverride(float InHeightOverride)
```

AST · строки 86–94

```
88 Записывает в bOverride_HeightOverride значение true
89 Записывает в HeightOverride значение InHeightOverride
90 Если (MySizeBox.IsValid())
92   Вызывает MySizeBox->SetHeightOverride(InHeightOverride)
```

<a id="sym-1585806"></a>

## USizeBox::ClearHeightOverride

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 96 · function

```
void USizeBox::ClearHeightOverride()
```

AST · строки 96–103

```
98 Записывает в bOverride_HeightOverride значение false
99 Если (MySizeBox.IsValid())
101   Вызывает MySizeBox->SetHeightOverride(FOptionalSize())
```

<a id="sym-1585807"></a>

## USizeBox::GetMinDesiredWidth

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 105 · function

```
float USizeBox::GetMinDesiredWidth() const
```

AST · строки 105–108

```
107 Возвращает MinDesiredWidth
```

<a id="sym-1585808"></a>

## USizeBox::IsMinDesiredWidthOverride

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 110 · function

```
bool USizeBox::IsMinDesiredWidthOverride() const
```

AST · строки 110–113

```
112 Возвращает bOverride_MinDesiredWidth
```

<a id="sym-1585809"></a>

## USizeBox::SetMinDesiredWidth

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 115 · function

```
void USizeBox::SetMinDesiredWidth(float InMinDesiredWidth)
```

AST · строки 115–123

```
117 Записывает в bOverride_MinDesiredWidth значение true
118 Записывает в MinDesiredWidth значение InMinDesiredWidth
119 Если (MySizeBox.IsValid())
121   Вызывает MySizeBox->SetMinDesiredWidth(InMinDesiredWidth)
```

<a id="sym-1585810"></a>

## USizeBox::ClearMinDesiredWidth

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 125 · function

```
void USizeBox::ClearMinDesiredWidth()
```

AST · строки 125–132

```
127 Записывает в bOverride_MinDesiredWidth значение false
128 Если (MySizeBox.IsValid())
130   Вызывает MySizeBox->SetMinDesiredWidth(FOptionalSize())
```

<a id="sym-1585811"></a>

## USizeBox::GetMinDesiredHeight

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 134 · function

```
float USizeBox::GetMinDesiredHeight() const
```

AST · строки 134–137

```
136 Возвращает MinDesiredHeight
```

<a id="sym-1585812"></a>

## USizeBox::IsMinDesiredHeightOverride

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 139 · function

```
bool USizeBox::IsMinDesiredHeightOverride() const
```

AST · строки 139–142

```
141 Возвращает bOverride_MinDesiredHeight
```

<a id="sym-1585813"></a>

## USizeBox::SetMinDesiredHeight

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 144 · function

```
void USizeBox::SetMinDesiredHeight(float InMinDesiredHeight)
```

AST · строки 144–152

```
146 Записывает в bOverride_MinDesiredHeight значение true
147 Записывает в MinDesiredHeight значение InMinDesiredHeight
148 Если (MySizeBox.IsValid())
150   Вызывает MySizeBox->SetMinDesiredHeight(InMinDesiredHeight)
```

<a id="sym-1585814"></a>

## USizeBox::ClearMinDesiredHeight

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 154 · function

```
void USizeBox::ClearMinDesiredHeight()
```

AST · строки 154–161

```
156 Записывает в bOverride_MinDesiredHeight значение false
157 Если (MySizeBox.IsValid())
159   Вызывает MySizeBox->SetMinDesiredHeight(FOptionalSize())
```

<a id="sym-1585815"></a>

## USizeBox::GetMaxDesiredWidth

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 163 · function

```
float USizeBox::GetMaxDesiredWidth() const
```

AST · строки 163–166

```
165 Возвращает MaxDesiredWidth
```

<a id="sym-1585816"></a>

## USizeBox::IsMaxDesiredWidthOverride

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 168 · function

```
bool USizeBox::IsMaxDesiredWidthOverride() const
```

AST · строки 168–171

```
170 Возвращает bOverride_MaxDesiredWidth
```

<a id="sym-1585817"></a>

## USizeBox::SetMaxDesiredWidth

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 173 · function

```
void USizeBox::SetMaxDesiredWidth(float InMaxDesiredWidth)
```

AST · строки 173–181

```
175 Записывает в bOverride_MaxDesiredWidth значение true
176 Записывает в MaxDesiredWidth значение InMaxDesiredWidth
177 Если (MySizeBox.IsValid())
179   Вызывает MySizeBox->SetMaxDesiredWidth(InMaxDesiredWidth)
```

<a id="sym-1585818"></a>

## USizeBox::ClearMaxDesiredWidth

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 183 · function

```
void USizeBox::ClearMaxDesiredWidth()
```

AST · строки 183–190

```
185 Записывает в bOverride_MaxDesiredWidth значение false
186 Если (MySizeBox.IsValid())
188   Вызывает MySizeBox->SetMaxDesiredWidth(FOptionalSize())
```

<a id="sym-1585819"></a>

## USizeBox::GetMaxDesiredHeight

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 192 · function

```
float USizeBox::GetMaxDesiredHeight() const
```

AST · строки 192–195

```
194 Возвращает MaxDesiredHeight
```

<a id="sym-1585820"></a>

## USizeBox::IsMaxDesiredHeightOverride

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 197 · function

```
bool USizeBox::IsMaxDesiredHeightOverride() const
```

AST · строки 197–200

```
199 Возвращает bOverride_MaxDesiredHeight
```

<a id="sym-1585821"></a>

## USizeBox::SetMaxDesiredHeight

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 202 · function

```
void USizeBox::SetMaxDesiredHeight(float InMaxDesiredHeight)
```

AST · строки 202–210

```
204 Записывает в bOverride_MaxDesiredHeight значение true
205 Записывает в MaxDesiredHeight значение InMaxDesiredHeight
206 Если (MySizeBox.IsValid())
208   Вызывает MySizeBox->SetMaxDesiredHeight(InMaxDesiredHeight)
```

<a id="sym-1585822"></a>

## USizeBox::ClearMaxDesiredHeight

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 212 · function

```
void USizeBox::ClearMaxDesiredHeight()
```

AST · строки 212–219

```
214 Записывает в bOverride_MaxDesiredHeight значение false
215 Если (MySizeBox.IsValid())
217   Вызывает MySizeBox->SetMaxDesiredHeight(FOptionalSize())
```

<a id="sym-1585823"></a>

## USizeBox::GetMinAspectRatio

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 221 · function

```
float USizeBox::GetMinAspectRatio() const
```

AST · строки 221–224

```
223 Возвращает MinAspectRatio
```

<a id="sym-1585824"></a>

## USizeBox::IsMinAspectRatioOverride

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 226 · function

```
bool USizeBox::IsMinAspectRatioOverride() const
```

AST · строки 226–229

```
228 Возвращает bOverride_MinAspectRatio
```

<a id="sym-1585825"></a>

## USizeBox::SetMinAspectRatio

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 231 · function

```
void USizeBox::SetMinAspectRatio(float InMinAspectRatio)
```

AST · строки 231–239

```
233 Записывает в bOverride_MinAspectRatio значение true
234 Записывает в MinAspectRatio значение InMinAspectRatio
235 Если (MySizeBox.IsValid())
237   Вызывает MySizeBox->SetMinAspectRatio(InMinAspectRatio)
```

<a id="sym-1585826"></a>

## USizeBox::ClearMinAspectRatio

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 241 · function

```
void USizeBox::ClearMinAspectRatio()
```

AST · строки 241–248

```
243 Записывает в bOverride_MinAspectRatio значение false
244 Если (MySizeBox.IsValid())
246   Вызывает MySizeBox->SetMinAspectRatio(FOptionalSize())
```

<a id="sym-1585827"></a>

## USizeBox::GetMaxAspectRatio

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 250 · function

```
float USizeBox::GetMaxAspectRatio() const
```

AST · строки 250–253

```
252 Возвращает MaxAspectRatio
```

<a id="sym-1585828"></a>

## USizeBox::IsMaxAspectRatioOverride

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 255 · function

```
bool USizeBox::IsMaxAspectRatioOverride() const
```

AST · строки 255–258

```
257 Возвращает bOverride_MaxAspectRatio
```

<a id="sym-1585829"></a>

## USizeBox::SetMaxAspectRatio

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 260 · function

```
void USizeBox::SetMaxAspectRatio(float InMaxAspectRatio)
```

AST · строки 260–268

```
262 Записывает в bOverride_MaxAspectRatio значение true
263 Записывает в MaxAspectRatio значение InMaxAspectRatio
264 Если (MySizeBox.IsValid())
266   Вызывает MySizeBox->SetMaxAspectRatio(InMaxAspectRatio)
```

<a id="sym-1585830"></a>

## USizeBox::ClearMaxAspectRatio

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 270 · function

```
void USizeBox::ClearMaxAspectRatio()
```

AST · строки 270–277

```
272 Записывает в bOverride_MaxAspectRatio значение false
273 Если (MySizeBox.IsValid())
275   Вызывает MySizeBox->SetMaxAspectRatio(FOptionalSize())
```

<a id="sym-1585831"></a>

## USizeBox::SynchronizeProperties

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 279 · function

```
void USizeBox::SynchronizeProperties()
```

AST · строки 279–354

```
281 Вызывает Super::SynchronizeProperties()
283 Если (bOverride_WidthOverride)
285   Вызывает SetWidthOverride(WidthOverride)
287 Иначе
289   Вызывает ClearWidthOverride()
292 Если (bOverride_HeightOverride)
294   Вызывает SetHeightOverride(HeightOverride)
296 Иначе
298   Вызывает ClearHeightOverride()
301 Если (bOverride_MinDesiredWidth)
303   Вызывает SetMinDesiredWidth(MinDesiredWidth)
305 Иначе
307   Вызывает ClearMinDesiredWidth()
310 Если (bOverride_MinDesiredHeight)
312   Вызывает SetMinDesiredHeight(MinDesiredHeight)
314 Иначе
316   Вызывает ClearMinDesiredHeight()
319 Если (bOverride_MaxDesiredWidth)
321   Вызывает SetMaxDesiredWidth(MaxDesiredWidth)
323 Иначе
325   Вызывает ClearMaxDesiredWidth()
328 Если (bOverride_MaxDesiredHeight)
330   Вызывает SetMaxDesiredHeight(MaxDesiredHeight)
332 Иначе
334   Вызывает ClearMaxDesiredHeight()
337 Если (bOverride_MinAspectRatio)
339   Вызывает SetMinAspectRatio(MinAspectRatio)
341 Иначе
343   Вызывает ClearMinAspectRatio()
346 Если (bOverride_MaxAspectRatio)
348   Вызывает SetMaxAspectRatio(MaxAspectRatio)
350 Иначе
352   Вызывает ClearMaxAspectRatio()
```

<a id="sym-1585832"></a>

## USizeBox::GetSlotClass

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 357 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UClass * USizeBox::GetSlotClass() const
```

Возвращает результат USizeBoxSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает USizeBoxSlot::StaticClass()
```

<a id="sym-1585833"></a>

## USizeBox::OnSlotAdded

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 362 · function

```
void USizeBox::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 362–369

```
365 Если (MySizeBox.IsValid())
367   Вызывает CastChecked<USizeBoxSlot>(InSlot)->BuildSlot(MySizeBox.ToSharedRef())
```

<a id="sym-1585834"></a>

## USizeBox::OnSlotRemoved

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 371 · function

```
void USizeBox::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 371–378

```
374 Если (MySizeBox.IsValid())
376   Вызывает MySizeBox->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1585835"></a>

## USizeBox::GetPaletteCategory

Source/Runtime/UMG/Private/Components/SizeBox.cpp, строка 382 · function

```
const FText USizeBox::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Panel", "Panel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает LOCTEXT("Panel", "Panel")
```

<a id="sym-1585836"></a>

## USizeBoxComponent::GetWidthOverride

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 15 · function

```
float USizeBoxComponent::GetWidthOverride() const
```

AST · строки 15–18

```
17 Возвращает WidthOverride
```

<a id="sym-1585837"></a>

## USizeBoxComponent::IsWidthOverride

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 20 · function

```
bool USizeBoxComponent::IsWidthOverride() const
```

AST · строки 20–23

```
22 Возвращает bOverride_WidthOverride
```

<a id="sym-1585838"></a>

## USizeBoxComponent::SetWidthOverride

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 25 · function

```
void USizeBoxComponent::SetWidthOverride(float InWidthOverride)
```

AST · строки 25–33

```
27 Записывает в bOverride_WidthOverride значение true
28 Записывает в WidthOverride значение InWidthOverride
29 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
31   Вызывает SizeBox->SetWidthOverride(InWidthOverride)
```

<a id="sym-1585839"></a>

## USizeBoxComponent::ClearWidthOverride

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 35 · function

```
void USizeBoxComponent::ClearWidthOverride()
```

AST · строки 35–42

```
37 Записывает в bOverride_WidthOverride значение false
38 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
40   Вызывает SizeBox->SetWidthOverride(FOptionalSize())
```

<a id="sym-1585840"></a>

## USizeBoxComponent::GetHeightOverride

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 44 · function

```
float USizeBoxComponent::GetHeightOverride() const
```

AST · строки 44–47

```
46 Возвращает HeightOverride
```

<a id="sym-1585841"></a>

## USizeBoxComponent::IsHeightOverride

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 49 · function

```
bool USizeBoxComponent::IsHeightOverride() const
```

AST · строки 49–52

```
51 Возвращает bOverride_HeightOverride
```

<a id="sym-1585842"></a>

## USizeBoxComponent::SetHeightOverride

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 54 · function

```
void USizeBoxComponent::SetHeightOverride(float InHeightOverride)
```

AST · строки 54–62

```
56 Записывает в bOverride_HeightOverride значение true
57 Записывает в HeightOverride значение InHeightOverride
58 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
60   Вызывает SizeBox->SetHeightOverride(InHeightOverride)
```

<a id="sym-1585843"></a>

## USizeBoxComponent::ClearHeightOverride

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 64 · function

```
void USizeBoxComponent::ClearHeightOverride()
```

AST · строки 64–71

```
66 Записывает в bOverride_HeightOverride значение false
67 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
69   Вызывает SizeBox->SetHeightOverride(FOptionalSize())
```

<a id="sym-1585844"></a>

## USizeBoxComponent::GetMinDesiredWidth

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 73 · function

```
float USizeBoxComponent::GetMinDesiredWidth() const
```

AST · строки 73–76

```
75 Возвращает MinDesiredWidth
```

<a id="sym-1585845"></a>

## USizeBoxComponent::IsMinDesiredWidthOverride

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 78 · function

```
bool USizeBoxComponent::IsMinDesiredWidthOverride() const
```

AST · строки 78–81

```
80 Возвращает bOverride_MinDesiredWidth
```

<a id="sym-1585846"></a>

## USizeBoxComponent::SetMinDesiredWidth

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 83 · function

```
void USizeBoxComponent::SetMinDesiredWidth(float InMinDesiredWidth)
```

AST · строки 83–91

```
85 Записывает в bOverride_MinDesiredWidth значение true
86 Записывает в MinDesiredWidth значение InMinDesiredWidth
87 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
89   Вызывает SizeBox->SetMinDesiredWidth(InMinDesiredWidth)
```

<a id="sym-1585847"></a>

## USizeBoxComponent::ClearMinDesiredWidth

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 93 · function

```
void USizeBoxComponent::ClearMinDesiredWidth()
```

AST · строки 93–100

```
95 Записывает в bOverride_MinDesiredWidth значение false
96 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
98   Вызывает SizeBox->SetMinDesiredWidth(FOptionalSize())
```

<a id="sym-1585848"></a>

## USizeBoxComponent::GetMinDesiredHeight

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 102 · function

```
float USizeBoxComponent::GetMinDesiredHeight() const
```

AST · строки 102–105

```
104 Возвращает MinDesiredHeight
```

<a id="sym-1585849"></a>

## USizeBoxComponent::IsMinDesiredHeightOverride

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 107 · function

```
bool USizeBoxComponent::IsMinDesiredHeightOverride() const
```

AST · строки 107–110

```
109 Возвращает bOverride_MinDesiredHeight
```

<a id="sym-1585850"></a>

## USizeBoxComponent::SetMinDesiredHeight

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 112 · function

```
void USizeBoxComponent::SetMinDesiredHeight(float InMinDesiredHeight)
```

AST · строки 112–120

```
114 Записывает в bOverride_MinDesiredHeight значение true
115 Записывает в MinDesiredHeight значение InMinDesiredHeight
116 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
118   Вызывает SizeBox->SetMinDesiredHeight(InMinDesiredHeight)
```

<a id="sym-1585851"></a>

## USizeBoxComponent::ClearMinDesiredHeight

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 122 · function

```
void USizeBoxComponent::ClearMinDesiredHeight()
```

AST · строки 122–129

```
124 Записывает в bOverride_MinDesiredHeight значение false
125 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
127   Вызывает SizeBox->SetMinDesiredHeight(FOptionalSize())
```

<a id="sym-1585852"></a>

## USizeBoxComponent::GetMaxDesiredWidth

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 131 · function

```
float USizeBoxComponent::GetMaxDesiredWidth() const
```

AST · строки 131–134

```
133 Возвращает MaxDesiredWidth
```

<a id="sym-1585853"></a>

## USizeBoxComponent::IsMaxDesiredWidthOverride

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 136 · function

```
bool USizeBoxComponent::IsMaxDesiredWidthOverride() const
```

AST · строки 136–139

```
138 Возвращает bOverride_MaxDesiredWidth
```

<a id="sym-1585854"></a>

## USizeBoxComponent::SetMaxDesiredWidth

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 141 · function

```
void USizeBoxComponent::SetMaxDesiredWidth(float InMaxDesiredWidth)
```

AST · строки 141–149

```
143 Записывает в bOverride_MaxDesiredWidth значение true
144 Записывает в MaxDesiredWidth значение InMaxDesiredWidth
145 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
147   Вызывает SizeBox->SetMaxDesiredWidth(InMaxDesiredWidth)
```

<a id="sym-1585855"></a>

## USizeBoxComponent::ClearMaxDesiredWidth

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 151 · function

```
void USizeBoxComponent::ClearMaxDesiredWidth()
```

AST · строки 151–158

```
153 Записывает в bOverride_MaxDesiredWidth значение false
154 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
156   Вызывает SizeBox->SetMaxDesiredWidth(FOptionalSize())
```

<a id="sym-1585856"></a>

## USizeBoxComponent::GetMaxDesiredHeight

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 160 · function

```
float USizeBoxComponent::GetMaxDesiredHeight() const
```

AST · строки 160–163

```
162 Возвращает MaxDesiredHeight
```

<a id="sym-1585857"></a>

## USizeBoxComponent::IsMaxDesiredHeightOverride

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 165 · function

```
bool USizeBoxComponent::IsMaxDesiredHeightOverride() const
```

AST · строки 165–168

```
167 Возвращает bOverride_MaxDesiredHeight
```

<a id="sym-1585858"></a>

## USizeBoxComponent::SetMaxDesiredHeight

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 170 · function

```
void USizeBoxComponent::SetMaxDesiredHeight(float InMaxDesiredHeight)
```

AST · строки 170–178

```
172 Записывает в bOverride_MaxDesiredHeight значение true
173 Записывает в MaxDesiredHeight значение InMaxDesiredHeight
174 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
176   Вызывает SizeBox->SetMaxDesiredHeight(InMaxDesiredHeight)
```

<a id="sym-1585859"></a>

## USizeBoxComponent::ClearMaxDesiredHeight

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 180 · function

```
void USizeBoxComponent::ClearMaxDesiredHeight()
```

AST · строки 180–187

```
182 Записывает в bOverride_MaxDesiredHeight значение false
183 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
185   Вызывает SizeBox->SetMaxDesiredHeight(FOptionalSize())
```

<a id="sym-1585860"></a>

## USizeBoxComponent::GetMinAspectRatio

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 189 · function

```
float USizeBoxComponent::GetMinAspectRatio() const
```

AST · строки 189–192

```
191 Возвращает MinAspectRatio
```

<a id="sym-1585861"></a>

## USizeBoxComponent::IsMinAspectRatioOverride

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 194 · function

```
bool USizeBoxComponent::IsMinAspectRatioOverride() const
```

AST · строки 194–197

```
196 Возвращает bOverride_MinAspectRatio
```

<a id="sym-1585862"></a>

## USizeBoxComponent::SetMinAspectRatio

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 199 · function

```
void USizeBoxComponent::SetMinAspectRatio(float InMinAspectRatio)
```

AST · строки 199–207

```
201 Записывает в bOverride_MinAspectRatio значение true
202 Записывает в MinAspectRatio значение InMinAspectRatio
203 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
205   Вызывает SizeBox->SetMinAspectRatio(InMinAspectRatio)
```

<a id="sym-1585863"></a>

## USizeBoxComponent::ClearMinAspectRatio

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 209 · function

```
void USizeBoxComponent::ClearMinAspectRatio()
```

AST · строки 209–216

```
211 Записывает в bOverride_MinAspectRatio значение false
212 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
214   Вызывает SizeBox->SetMinAspectRatio(FOptionalSize())
```

<a id="sym-1585864"></a>

## USizeBoxComponent::GetMaxAspectRatio

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 218 · function

```
float USizeBoxComponent::GetMaxAspectRatio() const
```

AST · строки 218–221

```
220 Возвращает MaxAspectRatio
```

<a id="sym-1585865"></a>

## USizeBoxComponent::IsMaxAspectRatioOverride

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 223 · function

```
bool USizeBoxComponent::IsMaxAspectRatioOverride() const
```

AST · строки 223–226

```
225 Возвращает bOverride_MaxAspectRatio
```

<a id="sym-1585866"></a>

## USizeBoxComponent::SetMaxAspectRatio

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 228 · function

```
void USizeBoxComponent::SetMaxAspectRatio(float InMaxAspectRatio)
```

AST · строки 228–236

```
230 Записывает в bOverride_MaxAspectRatio значение true
231 Записывает в MaxAspectRatio значение InMaxAspectRatio
232 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
234   Вызывает SizeBox->SetMaxAspectRatio(InMaxAspectRatio)
```

<a id="sym-1585867"></a>

## USizeBoxComponent::ClearMaxAspectRatio

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 238 · function

```
void USizeBoxComponent::ClearMaxAspectRatio()
```

AST · строки 238–245

```
240 Записывает в bOverride_MaxAspectRatio значение false
241 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
243   Вызывает SizeBox->SetMaxAspectRatio(FOptionalSize())
```

<a id="sym-1585868"></a>

## USizeBoxComponent::GetPadding

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 247 · function

```
FMargin USizeBoxComponent::GetPadding() const
```

AST · строки 247–250

```
249 Возвращает Padding
```

<a id="sym-1585869"></a>

## USizeBoxComponent::SetPadding

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 252 · function

```
void USizeBoxComponent::SetPadding(FMargin InPadding)
```

AST · строки 252–259

```
254 Записывает в Padding значение InPadding
255 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
257   Вызывает SizeBox->SetPadding(InPadding)
```

<a id="sym-1585870"></a>

## USizeBoxComponent::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 261 · function

```
EHorizontalAlignment USizeBoxComponent::GetHorizontalAlignment() const
```

AST · строки 261–264

```
263 Возвращает HorizontalAlignment
```

<a id="sym-1585871"></a>

## USizeBoxComponent::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 266 · function

```
void USizeBoxComponent::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 266–273

```
268 Записывает в HorizontalAlignment значение InHorizontalAlignment
269 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
271   Вызывает SizeBox->SetHAlign(InHorizontalAlignment)
```

<a id="sym-1585872"></a>

## USizeBoxComponent::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 275 · function

```
EVerticalAlignment USizeBoxComponent::GetVerticalAlignment() const
```

AST · строки 275–278

```
277 Возвращает VerticalAlignment
```

<a id="sym-1585873"></a>

## USizeBoxComponent::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 280 · function

```
void USizeBoxComponent::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 280–287

```
282 Записывает в VerticalAlignment значение InVerticalAlignment
283 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
285   Вызывает SizeBox->SetVAlign(InVerticalAlignment)
```

<a id="sym-1585874"></a>

## USizeBoxComponent::PostEditChangeProperty

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 290 · function

```
void USizeBoxComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 290–299

```
292 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
295 Если (const TSharedPtr<SBox> SizeBox = MySizeBox.Pin())
297   Вызывает SynchronizeProperties(SizeBox.ToSharedRef())
```

<a id="sym-1585875"></a>

## USizeBoxComponent::SynchronizeProperties

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 302 · function

```
void USizeBoxComponent::SynchronizeProperties(TSharedRef<SBox> SizeBox)
```

AST · строки 302–317

```
304 Вызывает SizeBox->SetWidthOverride(bOverride_WidthOverride? WidthOverride : FOptionalSize())
305 Вызывает SizeBox->SetHeightOverride(bOverride_HeightOverride ? HeightOverride : FOptionalSize())
306 Вызывает SizeBox->SetMinDesiredWidth(bOverride_MinDesiredWidth? MinDesiredWidth : FOptionalSize())
307 Вызывает SizeBox->SetMinDesiredHeight(bOverride_MinDesiredHeight ? MinDesiredHeight : FOptionalSize())
308 Вызывает SizeBox->SetMaxDesiredWidth(bOverride_MaxDesiredWidth ? MaxDesiredWidth : FOptionalSize())
309 Вызывает SizeBox->SetMaxDesiredHeight(bOverride_MaxDesiredHeight ? MaxDesiredHeight : FOptionalSize())
310 Вызывает SizeBox->SetMinAspectRatio(bOverride_MinAspectRatio ? MinAspectRatio : FOptionalSize())
311 Вызывает SizeBox->SetMaxAspectRatio(bOverride_MaxAspectRatio ? MaxAspectRatio : FOptionalSize())
314 Вызывает SizeBox->SetPadding(Padding)
315 Вызывает SizeBox->SetHAlign(HorizontalAlignment)
316 Вызывает SizeBox->SetVAlign(VerticalAlignment)
```

<a id="sym-1585876"></a>

## USizeBoxComponent::RebuildWidgetWithContent

Source/Runtime/UMG/Private/Components/SizeBoxComponent.cpp, строка 319 · function

```
TSharedRef<SWidget> USizeBoxComponent::RebuildWidgetWithContent(TSharedRef<SWidget> OwnerContent)
```

AST · строки 319–327

```
321 Объявляет — TSharedRef<SBox> SizeBox = SNew(SBox) [OwnerContent];
324 Записывает в MySizeBox значение SizeBox.ToWeakPtr()
325 Вызывает SynchronizeProperties(SizeBox)
326 Возвращает SizeBox
```

<a id="sym-1585877"></a>

## USizeBoxSlot::USizeBoxSlot

Source/Runtime/UMG/Private/Components/SizeBoxSlot.cpp, строка 13 · function

```
USizeBoxSlot::USizeBoxSlot(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 13–22

```
14 Инициализирует — : Super(ObjectInitializer)
16 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Padding = FMargin(0.f, 0.f);
19 Записывает в HorizontalAlignment значение HAlign_Fill
20 Записывает в VerticalAlignment значение VAlign_Fill
21 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585878"></a>

## USizeBoxSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/SizeBoxSlot.cpp, строка 24 · function

```
void USizeBoxSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 24–29

```
26 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
28 Вызывает SizeBox.Reset()
```

<a id="sym-1585879"></a>

## USizeBoxSlot::BuildSlot

Source/Runtime/UMG/Private/Components/SizeBoxSlot.cpp, строка 31 · function

```
void USizeBoxSlot::BuildSlot(TSharedRef<SBox> InSizeBox)
```

AST · строки 31–38

```
33 Записывает в SizeBox значение InSizeBox
35 Вызывает SynchronizeProperties()
37 Вызывает SizeBox.Pin()->SetContent(Content ? Content->TakeWidget() : SNullWidget::NullWidget)
```

<a id="sym-1585880"></a>

## USizeBoxSlot::GetPadding

Source/Runtime/UMG/Private/Components/SizeBoxSlot.cpp, строка 41 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMargin USizeBoxSlot::GetPadding() const
```

AST · строки 41–44

```
43 Возвращает Padding
```

<a id="sym-1585881"></a>

## USizeBoxSlot::SetPadding

Source/Runtime/UMG/Private/Components/SizeBoxSlot.cpp, строка 46 · function

```
void USizeBoxSlot::SetPadding(FMargin InPadding)
```

AST · строки 46–53

```
48 Записывает в Padding значение InPadding
49 Если ( SizeBox.IsValid() )
51   Вызывает SizeBox.Pin()->SetPadding(InPadding)
```

<a id="sym-1585882"></a>

## USizeBoxSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/SizeBoxSlot.cpp, строка 55 · function

```
EHorizontalAlignment USizeBoxSlot::GetHorizontalAlignment() const
```

AST · строки 55–58

```
57 Возвращает HorizontalAlignment
```

<a id="sym-1585883"></a>

## USizeBoxSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/SizeBoxSlot.cpp, строка 60 · function

```
void USizeBoxSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 60–67

```
62 Записывает в HorizontalAlignment значение InHorizontalAlignment
63 Если ( SizeBox.IsValid() )
65   Вызывает SizeBox.Pin()->SetHAlign(InHorizontalAlignment)
```

<a id="sym-1585884"></a>

## USizeBoxSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/SizeBoxSlot.cpp, строка 69 · function

```
EVerticalAlignment USizeBoxSlot::GetVerticalAlignment() const
```

AST · строки 69–72

```
71 Возвращает VerticalAlignment
```

<a id="sym-1585885"></a>

## USizeBoxSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/SizeBoxSlot.cpp, строка 74 · function

```
void USizeBoxSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 74–81

```
76 Записывает в VerticalAlignment значение InVerticalAlignment
77 Если ( SizeBox.IsValid() )
79   Вызывает SizeBox.Pin()->SetVAlign(InVerticalAlignment)
```

<a id="sym-1585886"></a>

## USizeBoxSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/SizeBoxSlot.cpp, строка 84 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void USizeBoxSlot::SynchronizeProperties()
```

AST с фрагментами · строки 84–91

```
86 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetPadding(Padding);
88 Вызывает SetHorizontalAlignment(HorizontalAlignment)
89 Вызывает SetVerticalAlignment(VerticalAlignment)
90 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585887"></a>

## USlider::USlider

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 16 · function

```
USlider::USlider(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 16–45

```
17 Инициализирует — : Super(ObjectInitializer)
19 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MinValue = 0.0f;
21 Записывает в MaxValue значение 1.0f
22 Записывает в Orientation значение EOrientation::Orient_Horizontal
23 Записывает в SliderBarColor значение FLinearColor::White
24 Записывает в SliderHandleColor значение FLinearColor::White
25 Записывает в StepSize значение 0.01f
26 Записывает в IsFocusable значение true
27 Записывает в MouseUsesStep значение false
28 Записывает в RequiresControllerLock значение true
30 Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetSliderStyle()
32 Ветка препроцессора — #if WITH_EDITOR
33   Если (IsEditorWidget())
35     Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetSliderStyle()
39 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
41 Ветка препроцессора — #if WITH_EDITORONLY_DATA
42   Записывает в AccessibleBehavior значение ESlateAccessibleBehavior::Summary
43   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-1585888"></a>

## USlider::RebuildWidget

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 47 · function

```
TSharedRef<SWidget> USlider::RebuildWidget()
```

AST с фрагментами · строки 47–61

```
49 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MySlider = SNew(SSlider) .Style(&WidgetStyle) .IsFocusable(IsFocusable) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureEnd)) .OnControllerCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnControllerCaptureBegin)) .OnControllerCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnControllerCaptureEnd)) .OnValueChanged(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChanged)) .PreventThrottling(bPreventThrottling);
59 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return MySlider.ToSharedRef();
```

<a id="sym-1585889"></a>

## USlider::SynchronizeProperties

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 63 · function

```
void USlider::SynchronizeProperties()
```

AST с фрагментами · строки 63–86

```
65 Вызывает Super::SynchronizeProperties()
67 Если (!MySlider.IsValid())
69   Завершает вызов без значения
72 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TAttribute<float> ValueBinding = PROPERTY_BINDING(float, Value);
75 Вызывает MySlider->SetOrientation(Orientation)
76 Вызывает MySlider->SetMouseUsesStep(MouseUsesStep)
77 Вызывает MySlider->SetRequiresControllerLock(RequiresControllerLock)
78 Вызывает MySlider->SetSliderBarColor(SliderBarColor)
79 Вызывает MySlider->SetSliderHandleColor(SliderHandleColor)
80 Вызывает MySlider->SetValue(ValueBinding)
81 Вызывает MySlider->SetMinAndMaxValues(MinValue, MaxValue)
82 Вызывает MySlider->SetLocked(Locked)
83 Вызывает MySlider->SetIndentHandle(IndentHandle)
84 Вызывает MySlider->SetStepSize(StepSize)
85 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585890"></a>

## USlider::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 88 · function

```
void USlider::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 88–93

```
90 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
92 Вызывает MySlider.Reset()
```

<a id="sym-1585891"></a>

## USlider::HandleOnValueChanged

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 95 · function

```
void USlider::HandleOnValueChanged(float InValue)
```

AST с фрагментами · строки 95–102

```
97 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Value = InValue;
99 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnValueChanged.Broadcast(InValue);
101 Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Value)
```

<a id="sym-1585892"></a>

## USlider::HandleOnMouseCaptureBegin

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 104 · function

```
void USlider::HandleOnMouseCaptureBegin()
```

Передаёт управление OnMouseCaptureBegin.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает OnMouseCaptureBegin.Broadcast()
```

<a id="sym-1585893"></a>

## USlider::HandleOnMouseCaptureEnd

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 109 · function

```
void USlider::HandleOnMouseCaptureEnd()
```

Передаёт управление OnMouseCaptureEnd.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает OnMouseCaptureEnd.Broadcast()
```

<a id="sym-1585894"></a>

## USlider::HandleOnControllerCaptureBegin

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 114 · function

```
void USlider::HandleOnControllerCaptureBegin()
```

Передаёт управление OnControllerCaptureBegin.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает OnControllerCaptureBegin.Broadcast()
```

<a id="sym-1585895"></a>

## USlider::HandleOnControllerCaptureEnd

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 119 · function

```
void USlider::HandleOnControllerCaptureEnd()
```

Передаёт управление OnControllerCaptureEnd.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает OnControllerCaptureEnd.Broadcast()
```

<a id="sym-1585896"></a>

## USlider::GetValue

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 125 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS float USlider::GetValue() const
```

AST · строки 125–133

```
127 Если ( MySlider.IsValid() )
129   Возвращает MySlider->GetValue()
132 Возвращает Value
```

<a id="sym-1585897"></a>

## USlider::GetNormalizedValue

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 135 · function

```
float USlider::GetNormalizedValue() const
```

AST · строки 135–150

```
137 Если (MySlider.IsValid())
139   Возвращает MySlider->GetNormalizedValue()
142 Если (MinValue == MaxValue)
144   Возвращает 1.0f
146 Иначе
148   Возвращает (Value - MinValue) / (MaxValue - MinValue)
```

<a id="sym-1585898"></a>

## USlider::SetValue

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 152 · function

```
void USlider::SetValue(float InValue)
```

AST · строки 152–164

```
154 Если (MySlider.IsValid())
156   Вызывает MySlider->SetValue(InValue)
159 Если (Value != InValue)
161   Записывает в Value значение InValue
162   Вызывает HandleOnValueChanged(InValue)
```

<a id="sym-1585899"></a>

## USlider::GetMinValue

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 166 · function

```
float USlider::GetMinValue() const
```

AST · строки 166–173

```
168 Если (MySlider.IsValid())
170   Возвращает MySlider->GetMinValue()
172 Возвращает MinValue
```

<a id="sym-1585900"></a>

## USlider::SetMinValue

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 175 · function

```
void USlider::SetMinValue(float InValue)
```

AST · строки 175–185

```
177 Записывает в MinValue значение InValue
178 Если (MySlider.IsValid())
183   Вызывает MySlider->SetMinAndMaxValues(MinValue, MaxValue)
```

<a id="sym-1585901"></a>

## USlider::GetMaxValue

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 187 · function

```
float USlider::GetMaxValue() const
```

AST · строки 187–194

```
189 Если (MySlider.IsValid())
191   Возвращает MySlider->GetMaxValue()
193 Возвращает MaxValue
```

<a id="sym-1585902"></a>

## USlider::SetMaxValue

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 196 · function

```
void USlider::SetMaxValue(float InValue)
```

AST · строки 196–203

```
198 Записывает в MaxValue значение InValue
199 Если (MySlider.IsValid())
201   Вызывает MySlider->SetMinAndMaxValues(MinValue, MaxValue)
```

<a id="sym-1585903"></a>

## USlider::GetWidgetStyle

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 205 · function

```
const FSliderStyle & USlider::GetWidgetStyle() const
```

Границы Ctags · строки 205–208

```
207 Возвращает WidgetStyle
```

<a id="sym-1585904"></a>

## USlider::SetWidgetStyle

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 210 · function

```
void USlider::SetWidgetStyle(const FSliderStyle & InStyle)
```

AST · строки 210–217

```
212 Записывает в WidgetStyle значение InStyle
213 Если (MySlider.IsValid())
215   Вызывает MySlider->SetStyle(&WidgetStyle)
```

<a id="sym-1585905"></a>

## USlider::GetOrientation

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 219 · function

```
EOrientation USlider::GetOrientation() const
```

AST · строки 219–222

```
221 Возвращает Orientation
```

<a id="sym-1585906"></a>

## USlider::SetOrientation

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 224 · function

```
void USlider::SetOrientation(EOrientation InOrientation)
```

AST · строки 224–231

```
226 Записывает в Orientation значение InOrientation
227 Если (MySlider.IsValid())
229   Вызывает MySlider->SetOrientation(Orientation)
```

<a id="sym-1585907"></a>

## USlider::HasIndentHandle

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 233 · function

```
bool USlider::HasIndentHandle() const
```

AST · строки 233–236

```
235 Возвращает IndentHandle
```

<a id="sym-1585908"></a>

## USlider::SetIndentHandle

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 238 · function

```
void USlider::SetIndentHandle(bool InIndentHandle)
```

AST · строки 238–245

```
240 Записывает в IndentHandle значение InIndentHandle
241 Если ( MySlider.IsValid() )
243   Вызывает MySlider->SetIndentHandle(InIndentHandle)
```

<a id="sym-1585909"></a>

## USlider::IsLocked

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 247 · function

```
bool USlider::IsLocked() const
```

AST · строки 247–250

```
249 Возвращает Locked
```

<a id="sym-1585910"></a>

## USlider::SetLocked

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 252 · function

```
void USlider::SetLocked(bool InLocked)
```

AST · строки 252–259

```
254 Записывает в Locked значение InLocked
255 Если ( MySlider.IsValid() )
257   Вызывает MySlider->SetLocked(InLocked)
```

<a id="sym-1585911"></a>

## USlider::GetStepSize

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 261 · function

```
float USlider::GetStepSize() const
```

AST · строки 261–268

```
263 Если (MySlider.IsValid())
265   Возвращает MySlider->GetStepSize()
267 Возвращает StepSize
```

<a id="sym-1585912"></a>

## USlider::SetStepSize

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 270 · function

```
void USlider::SetStepSize(float InValue)
```

AST · строки 270–277

```
272 Записывает в StepSize значение InValue
273 Если (MySlider.IsValid())
275   Вызывает MySlider->SetStepSize(InValue)
```

<a id="sym-1585913"></a>

## USlider::GetSliderHandleColor

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 279 · function

```
FLinearColor USlider::GetSliderHandleColor() const
```

AST · строки 279–282

```
281 Возвращает SliderHandleColor
```

<a id="sym-1585914"></a>

## USlider::SetSliderHandleColor

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 284 · function

```
void USlider::SetSliderHandleColor(FLinearColor InValue)
```

AST · строки 284–291

```
286 Записывает в SliderHandleColor значение InValue
287 Если (MySlider.IsValid())
289   Вызывает MySlider->SetSliderHandleColor(InValue)
```

<a id="sym-1585915"></a>

## USlider::GetSliderBarColor

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 293 · function

```
FLinearColor USlider::GetSliderBarColor() const
```

AST · строки 293–296

```
295 Возвращает SliderBarColor
```

<a id="sym-1585916"></a>

## USlider::SetSliderBarColor

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 298 · function

```
void USlider::SetSliderBarColor(FLinearColor InValue)
```

AST · строки 298–305

```
300 Записывает в SliderBarColor значение InValue
301 Если (MySlider.IsValid())
303   Вызывает MySlider->SetSliderBarColor(InValue)
```

<a id="sym-1585917"></a>

## USlider::GetAccessibleWidget

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 309 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedPtr<SWidget> USlider::GetAccessibleWidget() const
```

AST · строки 309–312

```
311 Возвращает MySlider
```

<a id="sym-1585918"></a>

## USlider::GetPaletteCategory

Source/Runtime/UMG/Private/Components/Slider.cpp, строка 317 · function

```
const FText USlider::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Common", "Common". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает LOCTEXT("Common", "Common")
```

<a id="sym-1585919"></a>

## USpacer::USpacer

Source/Runtime/UMG/Private/Components/Spacer.cpp, строка 15 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS USpacer::USpacer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
16 Инициализирует — : Super(ObjectInitializer) , Size(1.0f, 1.0f)
19 Записывает в bIsVariable значение false
20 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-1585920"></a>

## USpacer::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/Spacer.cpp, строка 24 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void USpacer::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 24–29

```
26 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
28 Вызывает MySpacer.Reset()
```

<a id="sym-1585921"></a>

## USpacer::GetSize

Source/Runtime/UMG/Private/Components/Spacer.cpp, строка 32 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVector2D USpacer::GetSize() const
```

AST · строки 32–40

```
34 Если (MySpacer.IsValid())
36   Возвращает MySpacer->GetSize()
39 Возвращает Size
```

<a id="sym-1585922"></a>

## USpacer::SetSize

Source/Runtime/UMG/Private/Components/Spacer.cpp, строка 42 · function

```
void USpacer::SetSize(FVector2D InSize)
```

AST · строки 42–50

```
44 Записывает в Size значение InSize
46 Если ( MySpacer.IsValid() )
48   Вызывает MySpacer->SetSize(InSize)
```

<a id="sym-1585923"></a>

## USpacer::RebuildWidget

Source/Runtime/UMG/Private/Components/Spacer.cpp, строка 52 · function

```
TSharedRef<SWidget> USpacer::RebuildWidget()
```

AST · строки 52–58

```
54 Записывает в MySpacer значение SNew(SSpacer) .Size(Size)
57 Возвращает MySpacer.ToSharedRef()
```

<a id="sym-1585924"></a>

## USpacer::SynchronizeProperties

Source/Runtime/UMG/Private/Components/Spacer.cpp, строка 60 · function

```
void USpacer::SynchronizeProperties()
```

AST · строки 60–70

```
62 Вызывает Super::SynchronizeProperties()
64 Если (!MySpacer.IsValid())
66   Завершает вызов без значения
69 Вызывает MySpacer->SetSize(Size)
```

<a id="sym-1585925"></a>

## USpacer::GetPaletteCategory

Source/Runtime/UMG/Private/Components/Spacer.cpp, строка 75 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FText USpacer::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Primitive", "Primitive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает LOCTEXT("Primitive", "Primitive")
```

<a id="sym-1585926"></a>

## USpinBox::USpinBox

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 16 · function

```
USpinBox::USpinBox(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 16–54

```
17 Инициализирует — : Super(ObjectInitializer)
19 Если (!IsRunningDedicatedServer())
21   Объявляет — static ConstructorHelpers::FObjectFinder<UFont> RobotoFontObj(*UWidget::GetDefaultFontName());
22   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Font = FSlateFontInfo(RobotoFontObj.Object, 12, FName("Bold"));
26 Записывает в Value значение 0
27 Записывает в MinValue значение 0
28 Записывает в MaxValue значение 0
29 Записывает в MinSliderValue значение 0
30 Записывает в MaxSliderValue значение 0
31 Записывает в MinFractionalDigits значение 1
32 Записывает в MaxFractionalDigits значение 6
33 Записывает в bAlwaysUsesDeltaSnap значение false
34 Записывает в bEnableSlider значение true
35 Записывает в Delta значение 0
36 Записывает в SliderExponent значение 1
37 Записывает в MinDesiredWidth значение 0
38 Записывает в ClearKeyboardFocusOnCommit значение false
39 Записывает в SelectAllTextOnCommit значение true
40 Записывает в KeyboardType значение EVirtualKeyboardType::Number
41 Записывает в VirtualKeyboardDismissAction значение EVirtualKeyboardDismissAction::TextChangeOnDismiss
43 Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetRuntime().GetSpinBoxStyle()
45 Ветка препроцессора — #if WITH_EDITOR
46   Если (IsEditorWidget())
48     Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetSpinBoxStyle()
52 Записывает в ForegroundColor значение WidgetStyle.ForegroundColor
53 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1585927"></a>

## USpinBox::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 56 · function

```
void USpinBox::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 56–61

```
58 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
60 Вызывает MySpinBox.Reset()
```

<a id="sym-1585928"></a>

## USpinBox::RebuildWidget

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 64 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedRef<SWidget> USpinBox::RebuildWidget()
```

AST · строки 64–81

```
66 Записывает в MySpinBox значение SNew(SSpinBox<float>) .Style(&WidgetStyle) .Font(Font) .ClearKeyboardFocusOnCommit(ClearKeyboardFocusOnCommit) .SelectAllTextOnCommit(SelectAllTextOnCommit) .Justification(Justification) .KeyboardType(EVirtualKeyboardType::AsKeyboardType(KeyboardType.GetValue())) .VirtualKeyboardDismissAction(VirtualKeyboardDismissAction) .OnValueChanged(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChanged)) .OnValueCommitted(BIND_UOBJECT_DELEGATE(FOnFloatValueCommitted, HandleOnValueCommitted)) .OnBeginSliderMovement(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnBeginSliderMovement)) .OnEndSliderMovement(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnEndSliderMovement))
80 Возвращает MySpinBox.ToSharedRef()
```

<a id="sym-1585929"></a>

## USpinBox::SynchronizeProperties

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 84 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void USpinBox::SynchronizeProperties()
```

AST с фрагментами · строки 84–123

```
86 Вызывает Super::SynchronizeProperties()
88 Если (!MySpinBox.IsValid())
90   Завершает вызов без значения
93 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MySpinBox->SetDelta(Delta);
95 Вызывает MySpinBox->SetSliderExponent(SliderExponent)
96 Вызывает MySpinBox->SetMinDesiredWidth(MinDesiredWidth)
98 Вызывает MySpinBox->SetForegroundColor(ForegroundColor)
100 Вызывает MySpinBox->SetMinFractionalDigits(MinFractionalDigits)
101 Вызывает MySpinBox->SetMaxFractionalDigits(MaxFractionalDigits)
102 Вызывает MySpinBox->SetAlwaysUsesDeltaSnap(bAlwaysUsesDeltaSnap)
103 Вызывает MySpinBox->SetEnableSlider(bEnableSlider)
106 Операция — bOverride_MinValue ? SetMinValue(MinValue) : ClearMinValue()
107 Операция — bOverride_MaxValue ? SetMaxValue(MaxValue) : ClearMaxValue()
108 Операция — bOverride_MinSliderValue ? SetMinSliderValue(MinSliderValue) : ClearMinSliderValue()
109 Операция — bOverride_MaxSliderValue ? SetMaxSliderValue(MaxSliderValue) : ClearMaxSliderValue()
111 Вызывает MySpinBox->SetWidgetStyle(&WidgetStyle)
112 Вызывает MySpinBox->InvalidateStyle()
114 Вызывает MySpinBox->SetTextJustification(Justification)
115 Вызывает MySpinBox->SetTextBlockFont(Font)
116 Вызывает MySpinBox->SetTextClearKeyboardFocusOnCommit(ClearKeyboardFocusOnCommit)
117 Вызывает MySpinBox->SetTextSelectAllTextOnCommit(ClearKeyboardFocusOnCommit)
120 Объявляет — TAttribute<float> ValueBinding = PROPERTY_BINDING(float, Value);
121 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS MySpinBox->SetValue(ValueBinding);
```

<a id="sym-1585930"></a>

## USpinBox::GetValue

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 126 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS float USpinBox::GetValue() const
```

AST · строки 126–129

```
128 Возвращает Value
```

<a id="sym-1585931"></a>

## USpinBox::SetValue

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 131 · function

```
void USpinBox::SetValue(float InValue)
```

AST · строки 131–142

```
133 Если (Value != InValue)
135   Записывает в Value значение InValue
136   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Value)
137   Если (MySpinBox.IsValid())
139     Вызывает MySpinBox->SetValue(InValue)
```

<a id="sym-1585932"></a>

## USpinBox::GetWidgetStyle

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 144 · function

```
const FSpinBoxStyle & USpinBox::GetWidgetStyle() const
```

Границы Ctags · строки 144–147

```
146 Возвращает WidgetStyle
```

<a id="sym-1585933"></a>

## USpinBox::SetWidgetStyle

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 149 · function

```
void USpinBox::SetWidgetStyle(const FSpinBoxStyle & InWidgetStyle)
```

AST · строки 149–156

```
151 Записывает в WidgetStyle значение InWidgetStyle
152 Если (MySpinBox.IsValid())
154   Вызывает MySpinBox->InvalidateStyle()
```

<a id="sym-1585934"></a>

## USpinBox::GetMinFractionalDigits

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 158 · function

```
int32 USpinBox::GetMinFractionalDigits() const
```

AST · строки 158–161

```
160 Возвращает MinFractionalDigits
```

<a id="sym-1585935"></a>

## USpinBox::SetMinFractionalDigits

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 163 · function

```
void USpinBox::SetMinFractionalDigits(int32 NewValue)
```

AST · строки 163–170

```
165 Записывает в MinFractionalDigits значение FMath::Max(0, NewValue)
166 Если (MySpinBox.IsValid())
168   Вызывает MySpinBox->SetMinFractionalDigits(MinFractionalDigits)
```

<a id="sym-1585936"></a>

## USpinBox::GetMaxFractionalDigits

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 172 · function

```
int32 USpinBox::GetMaxFractionalDigits() const
```

AST · строки 172–175

```
174 Возвращает MaxFractionalDigits
```

<a id="sym-1585937"></a>

## USpinBox::SetMaxFractionalDigits

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 177 · function

```
void USpinBox::SetMaxFractionalDigits(int32 NewValue)
```

AST · строки 177–184

```
179 Записывает в MaxFractionalDigits значение FMath::Max(0, NewValue)
180 Если (MySpinBox.IsValid())
182   Вызывает MySpinBox->SetMaxFractionalDigits(MaxFractionalDigits)
```

<a id="sym-1585938"></a>

## USpinBox::GetAlwaysUsesDeltaSnap

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 186 · function

```
bool USpinBox::GetAlwaysUsesDeltaSnap() const
```

AST · строки 186–194

```
188 Если (MySpinBox.IsValid())
190   Возвращает MySpinBox->GetAlwaysUsesDeltaSnap()
193 Возвращает bAlwaysUsesDeltaSnap
```

<a id="sym-1585939"></a>

## USpinBox::SetAlwaysUsesDeltaSnap

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 196 · function

```
void USpinBox::SetAlwaysUsesDeltaSnap(bool bNewValue)
```

AST · строки 196–204

```
198 Записывает в bAlwaysUsesDeltaSnap значение bNewValue
200 Если (MySpinBox.IsValid())
202   Вызывает MySpinBox->SetAlwaysUsesDeltaSnap(bNewValue)
```

<a id="sym-1585940"></a>

## USpinBox::GetEnableSlider

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 206 · function

```
bool USpinBox::GetEnableSlider() const
```

AST · строки 206–209

```
208 Возвращает bEnableSlider
```

<a id="sym-1585941"></a>

## USpinBox::SetEnableSlider

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 211 · function

```
void USpinBox::SetEnableSlider(bool bNewValue)
```

AST · строки 211–219

```
213 Записывает в bEnableSlider значение bNewValue
215 Если (MySpinBox.IsValid())
217   Вызывает MySpinBox->SetEnableSlider(bNewValue)
```

<a id="sym-1585942"></a>

## USpinBox::GetDelta

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 221 · function

```
float USpinBox::GetDelta() const
```

AST · строки 221–224

```
223 Возвращает Delta
```

<a id="sym-1585943"></a>

## USpinBox::SetDelta

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 226 · function

```
void USpinBox::SetDelta(float NewValue)
```

AST · строки 226–233

```
228 Записывает в Delta значение NewValue
229 Если (MySpinBox.IsValid())
231   Вызывает MySpinBox->SetDelta(NewValue)
```

<a id="sym-1585944"></a>

## USpinBox::GetSliderExponent

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 235 · function

```
float USpinBox::GetSliderExponent() const
```

AST · строки 235–238

```
237 Возвращает SliderExponent
```

<a id="sym-1585945"></a>

## USpinBox::SetSliderExponent

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 240 · function

```
void USpinBox::SetSliderExponent(float NewValue)
```

AST · строки 240–247

```
242 Записывает в SliderExponent значение NewValue
243 Если (MySpinBox.IsValid())
245   Вызывает MySpinBox->SetSliderExponent(NewValue)
```

<a id="sym-1585946"></a>

## USpinBox::GetFont

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 249 · function

```
const FSlateFontInfo & USpinBox::GetFont() const
```

Границы Ctags · строки 249–252

```
251 Возвращает Font
```

<a id="sym-1585947"></a>

## USpinBox::SetFont

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 254 · function

```
void USpinBox::SetFont(const FSlateFontInfo & InFont)
```

AST · строки 254–261

```
256 Записывает в Font значение InFont
257 Если (MySpinBox.IsValid())
259   Вызывает MySpinBox->SetTextBlockFont(InFont)
```

<a id="sym-1585948"></a>

## USpinBox::GetJustification

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 263 · function

```
const ETextJustify::Type USpinBox::GetJustification() const
```

AST · строки 263–266

```
265 Возвращает Justification
```

<a id="sym-1585949"></a>

## USpinBox::SetJustification

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 268 · function

```
void USpinBox::SetJustification(ETextJustify::Type InJustification)
```

AST · строки 268–275

```
270 Записывает в Justification значение InJustification
271 Если (MySpinBox.IsValid())
273   Вызывает MySpinBox->SetTextJustification(InJustification)
```

<a id="sym-1585950"></a>

## USpinBox::GetMinDesiredWidth

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 277 · function

```
float USpinBox::GetMinDesiredWidth() const
```

AST · строки 277–280

```
279 Возвращает MinDesiredWidth
```

<a id="sym-1585951"></a>

## USpinBox::SetMinDesiredWidth

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 282 · function

```
void USpinBox::SetMinDesiredWidth(float NewValue)
```

AST · строки 282–289

```
284 Записывает в MinDesiredWidth значение NewValue
285 Если (MySpinBox.IsValid())
287   Вызывает MySpinBox->SetMinDesiredWidth(NewValue)
```

<a id="sym-1585952"></a>

## USpinBox::GetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 291 · function

```
bool USpinBox::GetClearKeyboardFocusOnCommit() const
```

AST · строки 291–294

```
293 Возвращает ClearKeyboardFocusOnCommit
```

<a id="sym-1585953"></a>

## USpinBox::SetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 296 · function

```
void USpinBox::SetClearKeyboardFocusOnCommit(bool bNewValue)
```

AST · строки 296–303

```
298 Записывает в ClearKeyboardFocusOnCommit значение bNewValue
299 Если (MySpinBox.IsValid())
301   Вызывает MySpinBox->SetTextClearKeyboardFocusOnCommit(bNewValue)
```

<a id="sym-1585954"></a>

## USpinBox::GetSelectAllTextOnCommit

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 305 · function

```
bool USpinBox::GetSelectAllTextOnCommit() const
```

AST · строки 305–308

```
307 Возвращает SelectAllTextOnCommit
```

<a id="sym-1585955"></a>

## USpinBox::SetSelectAllTextOnCommit

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 310 · function

```
void USpinBox::SetSelectAllTextOnCommit(bool bNewValue)
```

AST · строки 310–317

```
312 Записывает в SelectAllTextOnCommit значение bNewValue
313 Если (MySpinBox.IsValid())
315   Вызывает MySpinBox->SetTextSelectAllTextOnCommit(bNewValue)
```

<a id="sym-1585956"></a>

## USpinBox::GetMinValue

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 320 · function

```
float USpinBox::GetMinValue() const
```

AST · строки 320–330

```
322 Объявляет — float ReturnVal = TNumericLimits<float>::Lowest();
324 Если (bOverride_MinValue)
326   Записывает в ReturnVal значение MinValue
329 Возвращает ReturnVal
```

<a id="sym-1585957"></a>

## USpinBox::SetMinValue

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 332 · function

```
void USpinBox::SetMinValue(float InMinValue)
```

AST · строки 332–340

```
334 Записывает в bOverride_MinValue значение true
335 Записывает в MinValue значение InMinValue
336 Если (MySpinBox.IsValid())
338   Вызывает MySpinBox->SetMinValue(InMinValue)
```

<a id="sym-1585958"></a>

## USpinBox::ClearMinValue

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 342 · function

```
void USpinBox::ClearMinValue()
```

AST · строки 342–349

```
344 Записывает в bOverride_MinValue значение false
345 Если (MySpinBox.IsValid())
347   Вызывает MySpinBox->SetMinValue(TOptional<float>())
```

<a id="sym-1585959"></a>

## USpinBox::GetMaxValue

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 352 · function

```
float USpinBox::GetMaxValue() const
```

AST · строки 352–362

```
354 Объявляет — float ReturnVal = TNumericLimits<float>::Max();
356 Если (bOverride_MaxValue)
358   Записывает в ReturnVal значение MaxValue
361 Возвращает ReturnVal
```

<a id="sym-1585960"></a>

## USpinBox::SetMaxValue

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 364 · function

```
void USpinBox::SetMaxValue(float InMaxValue)
```

AST · строки 364–372

```
366 Записывает в bOverride_MaxValue значение true
367 Записывает в MaxValue значение InMaxValue
368 Если (MySpinBox.IsValid())
370   Вызывает MySpinBox->SetMaxValue(InMaxValue)
```

<a id="sym-1585961"></a>

## USpinBox::ClearMaxValue

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 373 · function

```
void USpinBox::ClearMaxValue()
```

AST · строки 373–380

```
375 Записывает в bOverride_MaxValue значение false
376 Если (MySpinBox.IsValid())
378   Вызывает MySpinBox->SetMaxValue(TOptional<float>())
```

<a id="sym-1585962"></a>

## USpinBox::GetMinSliderValue

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 383 · function

```
float USpinBox::GetMinSliderValue() const
```

AST · строки 383–393

```
385 Объявляет — float ReturnVal = TNumericLimits<float>::Min();
387 Если (bOverride_MinSliderValue)
389   Записывает в ReturnVal значение MinSliderValue
392 Возвращает ReturnVal
```

<a id="sym-1585963"></a>

## USpinBox::SetMinSliderValue

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 395 · function

```
void USpinBox::SetMinSliderValue(float InMinSliderValue)
```

AST · строки 395–403

```
397 Записывает в bOverride_MinSliderValue значение true
398 Записывает в MinSliderValue значение InMinSliderValue
399 Если (MySpinBox.IsValid())
401   Вызывает MySpinBox->SetMinSliderValue(InMinSliderValue)
```

<a id="sym-1585964"></a>

## USpinBox::ClearMinSliderValue

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 405 · function

```
void USpinBox::ClearMinSliderValue()
```

AST · строки 405–412

```
407 Записывает в bOverride_MinSliderValue значение false
408 Если (MySpinBox.IsValid())
410   Вызывает MySpinBox->SetMinSliderValue(TOptional<float>())
```

<a id="sym-1585965"></a>

## USpinBox::GetMaxSliderValue

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 415 · function

```
float USpinBox::GetMaxSliderValue() const
```

AST · строки 415–425

```
417 Объявляет — float ReturnVal = TNumericLimits<float>::Max();
419 Если (bOverride_MaxSliderValue)
421   Записывает в ReturnVal значение MaxSliderValue
424 Возвращает ReturnVal
```

<a id="sym-1585966"></a>

## USpinBox::SetMaxSliderValue

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 427 · function

```
void USpinBox::SetMaxSliderValue(float InMaxSliderValue)
```

AST · строки 427–435

```
429 Записывает в bOverride_MaxSliderValue значение true
430 Записывает в MaxSliderValue значение InMaxSliderValue
431 Если (MySpinBox.IsValid())
433   Вызывает MySpinBox->SetMaxSliderValue(InMaxSliderValue)
```

<a id="sym-1585967"></a>

## USpinBox::ClearMaxSliderValue

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 437 · function

```
void USpinBox::ClearMaxSliderValue()
```

AST · строки 437–444

```
439 Записывает в bOverride_MaxSliderValue значение false
440 Если (MySpinBox.IsValid())
442   Вызывает MySpinBox->SetMaxSliderValue(TOptional<float>())
```

<a id="sym-1585968"></a>

## USpinBox::SetForegroundColor

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 446 · function

```
void USpinBox::SetForegroundColor(FSlateColor InForegroundColor)
```

AST · строки 446–453

```
448 Записывает в ForegroundColor значение InForegroundColor
449 Если ( MySpinBox.IsValid() )
451   Вызывает MySpinBox->SetForegroundColor(ForegroundColor)
```

<a id="sym-1585969"></a>

## USpinBox::GetForegroundColor

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 455 · function

```
FSlateColor USpinBox::GetForegroundColor() const
```

AST · строки 455–458

```
457 Возвращает ForegroundColor
```

<a id="sym-1585970"></a>

## USpinBox::HandleOnValueChanged

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 462 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void USpinBox::HandleOnValueChanged(float InValue)
```

AST с фрагментами · строки 462–475

```
464 Если ( !IsDesignTime() )
466   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Value != InValue)
469   Записывает в Value значение InValue
470   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Value)
472   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnValueChanged.Broadcast(InValue);
```

<a id="sym-1585971"></a>

## USpinBox::HandleOnValueCommitted

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 477 · function

```
void USpinBox::HandleOnValueCommitted(float InValue,ETextCommit::Type CommitMethod)
```

AST с фрагментами · строки 477–490

```
479 Если ( !IsDesignTime() )
481   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Value != InValue)
484   Записывает в Value значение InValue
485   Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::Value)
487   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnValueCommitted.Broadcast(InValue, CommitMethod);
```

<a id="sym-1585972"></a>

## USpinBox::HandleOnBeginSliderMovement

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 492 · function

```
void USpinBox::HandleOnBeginSliderMovement()
```

AST · строки 492–498

```
494 Если ( !IsDesignTime() )
496   Вызывает OnBeginSliderMovement.Broadcast()
```

<a id="sym-1585973"></a>

## USpinBox::HandleOnEndSliderMovement

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 500 · function

```
void USpinBox::HandleOnEndSliderMovement(float InValue)
```

AST · строки 500–506

```
502 Если ( !IsDesignTime() )
504   Вызывает OnEndSliderMovement.Broadcast(InValue)
```

<a id="sym-1585974"></a>

## USpinBox::GetPaletteCategory

Source/Runtime/UMG/Private/Components/SpinBox.cpp, строка 510 · function

```
const FText USpinBox::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Input", "Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–513

```
512 Возвращает LOCTEXT("Input", "Input")
```

<a id="sym-1585975"></a>

## UStackBox::UStackBox

Source/Runtime/UMG/Private/Components/StackBox.cpp, строка 16 · function

```
UStackBox::UStackBox()
```

AST · строки 16–20

```
18 Записывает в bIsVariable значение false
19 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-1585976"></a>

## UStackBox::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/StackBox.cpp, строка 22 · function

```
void UStackBox::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 22–27

```
24 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
26 Вызывает MyBox.Reset()
```

<a id="sym-1585977"></a>

## UStackBox::GetSlotClass

Source/Runtime/UMG/Private/Components/StackBox.cpp, строка 29 · function

```
UClass * UStackBox::GetSlotClass() const
```

Возвращает результат UStackBoxSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает UStackBoxSlot::StaticClass()
```

<a id="sym-1585978"></a>

## UStackBox::OnSlotAdded

Source/Runtime/UMG/Private/Components/StackBox.cpp, строка 34 · function

```
void UStackBox::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 34–41

```
37 Если (MyBox.IsValid() )
39   Вызывает CastChecked<UStackBoxSlot>(InSlot)->BuildSlot(MyBox.ToSharedRef())
```

<a id="sym-1585979"></a>

## UStackBox::OnSlotRemoved

Source/Runtime/UMG/Private/Components/StackBox.cpp, строка 43 · function

```
void UStackBox::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 43–54

```
46 Если (MyBox.IsValid() && InSlot->Content)
48   Объявляет — TSharedPtr<SWidget> Widget = InSlot->Content->GetCachedWidget();
49   Если ( Widget.IsValid() )
51     Вызывает MyBox->RemoveSlot(Widget.ToSharedRef())
```

<a id="sym-1585980"></a>

## UStackBox::GetOrientation

Source/Runtime/UMG/Private/Components/StackBox.cpp, строка 56 · function

```
EOrientation UStackBox::GetOrientation() const
```

AST · строки 56–59

```
58 Возвращает Orientation
```

<a id="sym-1585981"></a>

## UStackBox::SetOrientation

Source/Runtime/UMG/Private/Components/StackBox.cpp, строка 61 · function

```
void UStackBox::SetOrientation(EOrientation InOrientation)
```

AST · строки 61–71

```
63 Если (Orientation != InOrientation)
65   Записывает в Orientation значение InOrientation
66   Если (MyBox)
68     Вызывает MyBox->SetOrientation(InOrientation)
```

<a id="sym-1585982"></a>

## UStackBox::AddChildToStackBox

Source/Runtime/UMG/Private/Components/StackBox.cpp, строка 73 · function

```
UStackBoxSlot * UStackBox::AddChildToStackBox(UWidget * Content)
```

AST · строки 73–76

```
75 Возвращает Cast<UStackBoxSlot>(Super::AddChild(Content))
```

<a id="sym-1585983"></a>

## UStackBox::ReplaceStackBoxChildAt

Source/Runtime/UMG/Private/Components/StackBox.cpp, строка 78 · function

```
bool UStackBox::ReplaceStackBoxChildAt(int32 Index,UWidget * Content)
```

AST · строки 78–88

```
80 Если (!Slots.IsValidIndex(Index) || Content == nullptr)
82   Возвращает false
85 Объявляет — UStackBoxSlot* StackBoxSlot = CastChecked<UStackBoxSlot>(Slots[Index]);
86 Вызывает StackBoxSlot->ReplaceContent(Content)
87 Возвращает true
```

<a id="sym-1585984"></a>

## UStackBox::RebuildWidget

Source/Runtime/UMG/Private/Components/StackBox.cpp, строка 90 · function

```
TSharedRef<SWidget> UStackBox::RebuildWidget()
```

AST · строки 90–105

```
92 Записывает в MyBox значение SNew(SStackBox) .Orientation(Orientation)
95 Перебор — for ( UPanelSlot* PanelSlot : Slots )
97   Если ( UStackBoxSlot* TypedSlot = Cast<UStackBoxSlot>(PanelSlot) )
99     Записывает в TypedSlot->Parent значение this
100     Вызывает TypedSlot->BuildSlot(MyBox.ToSharedRef())
104 Возвращает MyBox.ToSharedRef()
```

<a id="sym-1585985"></a>

## UStackBox::SynchronizeProperties

Source/Runtime/UMG/Private/Components/StackBox.cpp, строка 107 · function

```
void UStackBox::SynchronizeProperties()
```

AST · строки 107–117

```
109 Вызывает Super::SynchronizeProperties()
111 Если (!MyBox.IsValid())
113   Завершает вызов без значения
116 Вызывает MyBox->SetOrientation(Orientation)
```

<a id="sym-1585986"></a>

## UStackBox::GetPaletteCategory

Source/Runtime/UMG/Private/Components/StackBox.cpp, строка 121 · function

```
const FText UStackBox::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Panel", "Panel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает LOCTEXT("Panel", "Panel")
```

<a id="sym-1585987"></a>

## UStackBoxSlot::ReleaseSlateResources

Source/Runtime/UMG/Private/Components/StackBoxSlot.cpp, строка 15 · function

```
void UStackBoxSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 15–20

```
17 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
19 Записывает в Slot значение nullptr
```

<a id="sym-1585988"></a>

## UStackBoxSlot::BuildSlot

Source/Runtime/UMG/Private/Components/StackBoxSlot.cpp, строка 22 · function

```
void UStackBoxSlot::BuildSlot(TSharedRef<SStackBox> StackBox)
```

AST · строки 22–33

```
24 Операция — StackBox->AddSlot() .Expose(Slot) .Padding(Padding) .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) .SizeParam(UWidget::ConvertSerializedSizeParamToRuntime(Size)) [ Content == nullptr ? SNullWidget::NullWidget : Content->TakeWidget() ]
```

<a id="sym-1585989"></a>

## UStackBoxSlot::ReplaceContent

Source/Runtime/UMG/Private/Components/StackBoxSlot.cpp, строка 35 · function

```
void UStackBoxSlot::ReplaceContent(UWidget * NewContent)
```

AST · строки 35–63

```
37 Если (Content != NewContent)
39   Если (NewContent)
41     Вызывает NewContent->RemoveFromParent()
44   Если (UWidget* PreviousWidget = Content)
47     Записывает в PreviousWidget->Slot значение nullptr
48     Вызывает PreviousWidget->RemoveFromParent()
51   Записывает в Content значение NewContent
53   Если (Content)
55     Записывает в Content->Slot значение this
58   Если (Slot)
60     Вызывает Slot->AttachWidget(Content == nullptr ? SNullWidget::NullWidget : Content->TakeWidget())
```

<a id="sym-1585990"></a>

## UStackBoxSlot::GetPadding

Source/Runtime/UMG/Private/Components/StackBoxSlot.cpp, строка 65 · function

```
FMargin UStackBoxSlot::GetPadding() const
```

AST · строки 65–68

```
67 Возвращает Padding
```

<a id="sym-1585991"></a>

## UStackBoxSlot::SetPadding

Source/Runtime/UMG/Private/Components/StackBoxSlot.cpp, строка 70 · function

```
void UStackBoxSlot::SetPadding(FMargin InPadding)
```

AST · строки 70–77

```
72 Записывает в Padding значение InPadding
73 Если (Slot)
75   Вызывает Slot->SetPadding(InPadding)
```

<a id="sym-1585992"></a>

## UStackBoxSlot::GetSize

Source/Runtime/UMG/Private/Components/StackBoxSlot.cpp, строка 79 · function

```
FSlateChildSize UStackBoxSlot::GetSize() const
```

AST · строки 79–82

```
81 Возвращает Size
```

<a id="sym-1585993"></a>

## UStackBoxSlot::SetSize

Source/Runtime/UMG/Private/Components/StackBoxSlot.cpp, строка 84 · function

```
void UStackBoxSlot::SetSize(FSlateChildSize InSize)
```

AST · строки 84–91

```
86 Записывает в Size значение InSize
87 Если (Slot)
89   Вызывает Slot->SetSizeParam(UWidget::ConvertSerializedSizeParamToRuntime(InSize))
```

<a id="sym-1585994"></a>

## UStackBoxSlot::GetHorizontalAlignment

Source/Runtime/UMG/Private/Components/StackBoxSlot.cpp, строка 93 · function

```
EHorizontalAlignment UStackBoxSlot::GetHorizontalAlignment() const
```

AST · строки 93–96

```
95 Возвращает HorizontalAlignment
```

<a id="sym-1585995"></a>

## UStackBoxSlot::SetHorizontalAlignment

Source/Runtime/UMG/Private/Components/StackBoxSlot.cpp, строка 98 · function

```
void UStackBoxSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

AST · строки 98–105

```
100 Записывает в HorizontalAlignment значение InHorizontalAlignment
101 Если (Slot)
103   Вызывает Slot->SetHorizontalAlignment(InHorizontalAlignment)
```

<a id="sym-1585996"></a>

## UStackBoxSlot::GetVerticalAlignment

Source/Runtime/UMG/Private/Components/StackBoxSlot.cpp, строка 107 · function

```
EVerticalAlignment UStackBoxSlot::GetVerticalAlignment() const
```

AST · строки 107–110

```
109 Возвращает VerticalAlignment
```

<a id="sym-1585997"></a>

## UStackBoxSlot::SetVerticalAlignment

Source/Runtime/UMG/Private/Components/StackBoxSlot.cpp, строка 112 · function

```
void UStackBoxSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 112–119

```
114 Записывает в VerticalAlignment значение InVerticalAlignment
115 Если (Slot)
117   Вызывает Slot->SetVerticalAlignment(InVerticalAlignment)
```

<a id="sym-1585998"></a>

## UStackBoxSlot::SynchronizeProperties

Source/Runtime/UMG/Private/Components/StackBoxSlot.cpp, строка 121 · function

```
void UStackBoxSlot::SynchronizeProperties()
```

AST · строки 121–127

```
123 Вызывает SetPadding(Padding)
124 Вызывает SetSize(Size)
125 Вызывает SetHorizontalAlignment(HorizontalAlignment)
126 Вызывает SetVerticalAlignment(VerticalAlignment)
```

<a id="sym-1585999"></a>

## UStackBoxSlot::NudgeByDesigner

Source/Runtime/UMG/Private/Components/StackBoxSlot.cpp, строка 130 · function

```
bool UStackBoxSlot::NudgeByDesigner(const FVector2D & NudgeDirection,const TOptional<int32> & GridSnapSize)
```

AST · строки 130–153

```
132 Объявляет — const FVector2D ClampedDirection = NudgeDirection.ClampAxes(-1, 1);
133 Объявляет — UStackBox* ParentStackBox = CastChecked<UStackBox>(Parent);
134 Объявляет — const EOrientation Orientation = ParentStackBox->GetOrientation();
135 Объявляет — const int32 UnitDirection = Orientation == EOrientation::Orient_Horizontal ? (int32)ClampedDirection.X : (int32)ClampedDirection.Y;
136 Если (UnitDirection == 0)
138   Возвращает false
141 Объявляет — const int32 CurrentIndex = ParentStackBox->GetChildIndex(Content);
143 Если ((CurrentIndex == 0 && UnitDirection < 0) || (CurrentIndex + 1 >= ParentStackBox->GetChildrenCount() && UnitDirection > 0))
146   Возвращает false
149 Вызывает ParentStackBox->Modify()
150 Вызывает ParentStackBox->ShiftChild(CurrentIndex + UnitDirection, Content)
152 Возвращает true
```

<a id="sym-1586000"></a>

## UStackBoxSlot::SynchronizeFromTemplate

Source/Runtime/UMG/Private/Components/StackBoxSlot.cpp, строка 155 · function

```
void UStackBoxSlot::SynchronizeFromTemplate(const UPanelSlot * const TemplateSlot)
```

AST · строки 155–162

```
157 Объявляет — const ThisClass* const TemplateStackBoxSlot = CastChecked<ThisClass>(TemplateSlot);
158 Объявляет — const int32 CurrentIndex = TemplateStackBoxSlot->Parent->GetChildIndex(TemplateStackBoxSlot->Content);
160 Объявляет — UStackBox* ParentStackBox = CastChecked<UStackBox>(Parent);
161 Вызывает ParentStackBox->ShiftChild(CurrentIndex, Content)
```

