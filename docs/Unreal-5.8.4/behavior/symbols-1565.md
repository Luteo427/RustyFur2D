# Записи 1564001–1565000

[По модулям](README.md) · [Предыдущий том](symbols-1564.md) · [Следующий том](symbols-1566.md)

<a id="sym-1564001"></a>

## SBreadcrumbTrail::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 93 · function

```
SBreadcrumbTrail::SLATE_STYLE_ARGUMENT(FButtonStyle,ButtonStyle)
```

Границы Ctags · строки 93–153

```
130 Записывает в ButtonStyle значение InArgs._ButtonStyle
131 Записывает в TextStyle значение InArgs._TextStyle
132 Записывает в ButtonContentPadding значение InArgs._ButtonContentPadding
133 Записывает в DelimiterImage значение InArgs._DelimiterImage
134 Записывает в ShowLeadingDelimiter значение InArgs._ShowLeadingDelimiter
135 Записывает в OnCrumbPushed значение InArgs._OnCrumbPushed
136 Записывает в OnCrumbPopped значение InArgs._OnCrumbPopped
137 Записывает в OnCrumbClicked значение InArgs._OnCrumbClicked
138 Записывает в bHasStaticBreadcrumbs значение InArgs._PersistentBreadcrumbs
139 Записывает в HasCrumbMenuContentCallback значение InArgs._HasCrumbMenuContent
140 Записывает в GetCrumbMenuContentCallback значение InArgs._GetCrumbMenuContent
141 Записывает в GetCrumbButtonContentCallback значение InArgs._GetCrumbButtonContent
143 Записывает в NextValidCrumbID значение 0
145 Операция — ChildSlot [ SAssignNew(CrumbBox, SScrollBox) .Orientation(Orient_Horizontal) .ScrollBarVisibility(EVisibility::Collapsed) ]
152 Вызывает AddLeadingDelimiter()
```

<a id="sym-1564002"></a>

## SBreadcrumbTrail::PushCrumb

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 156 · function

```
void SBreadcrumbTrail::PushCrumb(const TAttribute<FText> & CrumbText,const ItemType & NewCrumbData)
```

AST · строки 156–245

```
159 Объявляет — TSharedPtr<SButton> NewButton;
160 Объявляет — TSharedPtr<SMenuAnchor> NewDelimiter;
162 Объявляет — TSharedPtr<SVerticalBox> NewButtonBox;
163 Объявляет — TSharedPtr<SVerticalBox> NewDelimiterBox;
165 Объявляет — TSharedRef<SWidget> ContentWidget = GetCrumbButtonContentCallback.IsBound() ? GetCrumbButtonContentCallback.Execute(NewCrumbData, TextStyle) : SNullWidget::NullWidget;
168 Операция — CrumbBox->AddSlot() [ SAssignNew(NewButtonBox, SVerticalBox) +SVerticalBox::Slot() .FillHeight( 1.0f ) [ // Crumb Button SAssignNew(NewButton, SButton) .ButtonStyle(ButtonStyle) .ContentPadding(ButtonContentPadding) .TextStyle(TextStyle) .Text(CrumbText) .OnClicked( this, &SBreadcrumbTrail::CrumbButtonClicked, NextValidCrumbID ) .Content() [ ContentWidget ] ] ]
189 Объявляет — TSharedRef< SWidget > DelimiterContent = SNullWidget::NullWidget;
190 Если ( GetCrumbMenuContentCallback.IsBound() )
193   Записывает в DelimiterContent значение SNew(SButton) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(ButtonStyle) .Visibility(this, &SBreadcrumbTrail::GetCrumbDelimiterVisibility, NextValidCrumbID) .OnClicked(this, &SBreadcrumbTrail::OnCrumbDelimiterClicked, NextValidCrumbID) .ContentPadding(FMargin(3, 0)) [ SNew(SImage) .Image(DelimiterImage) .ColorAndOpacity(FSlateColor::UseForeground()) ]
205 Иначе
207   Записывает в DelimiterContent значение SNew(SButton) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(ButtonStyle) .Visibility( this, &SBreadcrumbTrail::GetDelimiterVisibility, NextValidCrumbID ) .ContentPadding( FMargin(3, 0) ) [ SNew(SImage) .Image(DelimiterImage) .ColorAndOpacity(FSlateColor::UseForeground()) ]
219 Операция — CrumbBox->AddSlot() [ SAssignNew(NewDelimiterBox, SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew( NewDelimiter, SMenuAnchor ) .OnGetMenuContent( this, &SBreadcrumbTrail::GetCrumbMenuContent, NextValidCrumbID ) [ DelimiterContent ] ] ]
235 Вызывает CrumbList.Emplace(NextValidCrumbID, NewButton.ToSharedRef(), NewDelimiter.ToSharedRef(), NewButtonBox.ToSharedRef(), NewDelimiterBox.ToSharedRef(), NewCrumbData)
238 Записывает в NextValidCrumbID значение (NextValidCrumbID + 1) % (INT_MAX - 1)
241 Вызывает OnCrumbPushed.ExecuteIfBound(NewCrumbData)
244 Вызывает CrumbBox->ScrollToEnd()
```

<a id="sym-1564003"></a>

## SBreadcrumbTrail::PopCrumb

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 248 · function

```
ItemType SBreadcrumbTrail::PopCrumb()
```

AST · строки 248–263

```
250 Вызывает check(HasCrumbs())
253 Объявляет — const FCrumbItem& LastCrumbItem = CrumbList.Pop();
255 Вызывает CrumbBox->RemoveSlot(LastCrumbItem.ButtonBox)
256 Вызывает CrumbBox->RemoveSlot(LastCrumbItem.DelimiterBox)
259 Вызывает OnCrumbPopped.ExecuteIfBound(LastCrumbItem.CrumbData)
262 Возвращает LastCrumbItem.CrumbData
```

<a id="sym-1564004"></a>

## SBreadcrumbTrail::PeekCrumb

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 266 · function

```
ItemType SBreadcrumbTrail::PeekCrumb() const
```

AST · строки 266–272

```
268 Вызывает check(HasCrumbs())
271 Возвращает CrumbList.Last().CrumbData
```

<a id="sym-1564005"></a>

## SBreadcrumbTrail::HasCrumbs

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 275 · function

```
bool SBreadcrumbTrail::HasCrumbs() const
```

AST · строки 275–278

```
277 Возвращает NumCrumbs() > 0
```

<a id="sym-1564006"></a>

## SBreadcrumbTrail::NumCrumbs

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 281 · function

```
int32 SBreadcrumbTrail::NumCrumbs() const
```

Возвращает результат CrumbList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает CrumbList.Num()
```

<a id="sym-1564007"></a>

## SBreadcrumbTrail::ClearCrumbs

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 287 · function

```
void SBreadcrumbTrail::ClearCrumbs(bool bPopAllCrumbsToClear=false)
```

AST · строки 287–303

```
289 Если (bPopAllCrumbsToClear)
291   Цикл с условием — while ( HasCrumbs() )
293     Вызывает PopCrumb()
296 Иначе
298   Вызывает CrumbBox->ClearChildren()
299   Вызывает CrumbList.Empty()
301   Вызывает AddLeadingDelimiter()
```

<a id="sym-1564008"></a>

## SBreadcrumbTrail::GetAllCrumbData

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 306 · function

```
void SBreadcrumbTrail::GetAllCrumbData(TArray<ItemType> & CrumbData) const
```

AST · строки 306–312

```
308 Цикл — for (int32 CrumbIdx = 0; CrumbIdx < NumCrumbs(); ++CrumbIdx)
310   Вызывает CrumbData.Add(CrumbList[CrumbIdx].CrumbData)
```

<a id="sym-1564009"></a>

## SBreadcrumbTrail::GetCrumbDelimiterVisibility

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 316 · function

```
EVisibility SBreadcrumbTrail::GetCrumbDelimiterVisibility(int32 CrumbID) const
```

AST · строки 316–323

```
318 Если (HasCrumbs() && CrumbList.Last().CrumbID == CrumbID && HasCrumbMenuContentCallback.IsBound() && !HasCrumbMenuContentCallback.Execute(CrumbList.Last().CrumbData))
320   Возвращает EVisibility::Collapsed
322 Возвращает EVisibility::Visible
```

<a id="sym-1564010"></a>

## SBreadcrumbTrail::OnCrumbDelimiterClicked

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 325 · function

```
FReply SBreadcrumbTrail::OnCrumbDelimiterClicked(int32 CrumbID)
```

AST · строки 325–343

```
327 Объявляет — FReply Reply = FReply::Unhandled();
329 Если ( GetCrumbMenuContentCallback.IsBound() )
331   Цикл — for (int32 CrumbListIdx = 0; CrumbListIdx < NumCrumbs(); ++CrumbListIdx)
333     Если (CrumbList[CrumbListIdx].CrumbID == CrumbID)
335       Вызывает CrumbList[CrumbListIdx].Delimiter->SetIsOpen( true )
336       Записывает в Reply значение FReply::Handled()
337       Выходит из ближайшего цикла или switch — break;
342 Возвращает Reply
```

<a id="sym-1564011"></a>

## SBreadcrumbTrail::GetCrumbMenuContent

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 345 · function

```
TSharedRef<SWidget> SBreadcrumbTrail::GetCrumbMenuContent(int32 CrumbId)
```

AST · строки 345–372

```
347 Если ( !GetCrumbMenuContentCallback.IsBound() )
349   Возвращает SNullWidget::NullWidget
352 Объявляет — TSharedPtr< SWidget > MenuContent;
354 Цикл — for (int32 CrumbListIdx = 0; CrumbListIdx < NumCrumbs(); ++CrumbListIdx)
356   Если (CrumbList[CrumbListIdx].CrumbID == CrumbId)
358     Если (HasCrumbMenuContentCallback.IsBound() )
360       Если (!HasCrumbMenuContentCallback.Execute( CrumbList[CrumbListIdx].CrumbData ))
362         Возвращает SNullWidget::NullWidget
366     Записывает в MenuContent значение GetCrumbMenuContentCallback.Execute( CrumbList[CrumbListIdx].CrumbData )
367     Выходит из ближайшего цикла или switch — break;
371 Возвращает MenuContent.ToSharedRef()
```

<a id="sym-1564012"></a>

## SBreadcrumbTrail::GetDelimiterVisibility

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 375 · function

```
EVisibility SBreadcrumbTrail::GetDelimiterVisibility(int32 CrumbID) const
```

AST · строки 375–384

```
377 Если ( HasCrumbs() && CrumbList.Last().CrumbID == CrumbID )
380   Возвращает EVisibility::Collapsed
383 Возвращает EVisibility::Visible
```

<a id="sym-1564013"></a>

## SBreadcrumbTrail::GetLeadingDelimiterVisibility

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 387 · function

```
EVisibility SBreadcrumbTrail::GetLeadingDelimiterVisibility() const
```

AST · строки 387–390

```
389 Возвращает ShowLeadingDelimiter.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1564014"></a>

## SBreadcrumbTrail::CrumbButtonClicked

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 393 · function

```
FReply SBreadcrumbTrail::CrumbButtonClicked(int32 CrumbID)
```

AST · строки 393–430

```
395 Объявляет — int32 CrumbIdx = INDEX_NONE;
397 Если (bHasStaticBreadcrumbs)
399   Цикл — for (int32 CrumbListIdx = 0; CrumbListIdx < NumCrumbs(); ++CrumbListIdx)
401     Если (CrumbList[CrumbListIdx].CrumbID == CrumbID)
403       Вызывает OnCrumbClicked.ExecuteIfBound(CrumbList[CrumbListIdx].CrumbData)
404       Выходит из ближайшего цикла или switch — break;
408 Иначе
410   Цикл — for (int32 CrumbListIdx = 0; CrumbListIdx < NumCrumbs(); ++CrumbListIdx)
412     Если (CrumbList[CrumbListIdx].CrumbID == CrumbID)
414       Записывает в CrumbIdx значение CrumbListIdx
415       Выходит из ближайшего цикла или switch — break;
419   Если ( CrumbIdx != INDEX_NONE )
421     Цикл с условием — while (NumCrumbs() - 1 > CrumbIdx)
423       Вызывает PopCrumb()
426     Вызывает OnCrumbClicked.ExecuteIfBound(CrumbList.Last().CrumbData)
429 Возвращает FReply::Handled()
```

<a id="sym-1564015"></a>

## SBreadcrumbTrail::AddLeadingDelimiter

Source/Runtime/Slate/Public/Widgets/Navigation/SBreadcrumbTrail.h, строка 433 · function

```
void SBreadcrumbTrail::AddLeadingDelimiter()
```

AST · строки 433–442

```
435 Операция — CrumbBox->AddSlot() .VAlign(VAlign_Center) [ SNew(SImage) .Image(DelimiterImage) .Visibility( this, &SBreadcrumbTrail::GetLeadingDelimiterVisibility ) ]
```

<a id="sym-1564016"></a>

## FGlobalNotification::FGlobalNotification

Source/Runtime/Slate/Public/Widgets/Notifications/GlobalNotification.h, строка 14 · function

```
FGlobalNotification::FGlobalNotification(const double InEnableDelayInSeconds=1.0)
```

AST · строки 14–18

```
15 Инициализирует — : EnableDelayInSeconds(InEnableDelayInSeconds) , NextEnableTimeInSeconds(0)
17 Пустое тело функции.
```

<a id="sym-1564017"></a>

## FGlobalNotification::~FGlobalNotification

Source/Runtime/Slate/Public/Widgets/Notifications/GlobalNotification.h, строка 20 · prototype

```
FGlobalNotification::~FGlobalNotification()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1564018"></a>

## FGlobalNotification::TickNotification

Source/Runtime/Slate/Public/Widgets/Notifications/GlobalNotification.h, строка 23 · prototype

```
void FGlobalNotification::TickNotification(float DeltaTime)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558436)

Комментарий исходника

```
Called to Tick this notification and update its state
```

<a id="sym-1564019"></a>

## FGlobalNotification::ShouldShowNotification

Source/Runtime/Slate/Public/Widgets/Notifications/GlobalNotification.h, строка 30 · prototype

```
bool FGlobalNotification::ShouldShowNotification(const bool bIsNotificationAlreadyActive) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564020"></a>

## FGlobalNotification::SetNotificationText

Source/Runtime/Slate/Public/Widgets/Notifications/GlobalNotification.h, строка 33 · prototype

```
void FGlobalNotification::SetNotificationText(const TSharedPtr<SNotificationItem> & InNotificationItem) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564021"></a>

## FGlobalNotification::BeginNotification

Source/Runtime/Slate/Public/Widgets/Notifications/GlobalNotification.h, строка 37 · prototype

```
TSharedPtr<SNotificationItem> FGlobalNotification::BeginNotification()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558434)

Комментарий исходника

```
Begin the notification (make it visible, and mark it as pending)
```

<a id="sym-1564022"></a>

## FGlobalNotification::EndNotification

Source/Runtime/Slate/Public/Widgets/Notifications/GlobalNotification.h, строка 40 · prototype

```
void FGlobalNotification::EndNotification()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558435)

Комментарий исходника

```
End the notification (hide it, and mark is at complete)
```

<a id="sym-1564023"></a>

## INotificationWidget::OnSetCompletionState

Source/Runtime/Slate/Public/Widgets/Notifications/INotificationWidget.h, строка 12 · prototype

```
void INotificationWidget::OnSetCompletionState(SNotificationItem::ECompletionState State)
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564024"></a>

## INotificationWidget::AsWidget

Source/Runtime/Slate/Public/Widgets/Notifications/INotificationWidget.h, строка 13 · prototype

```
TSharedRef<SWidget> INotificationWidget::AsWidget()
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564025"></a>

## INotificationWidget::UseNotificationBackground

Source/Runtime/Slate/Public/Widgets/Notifications/INotificationWidget.h, строка 14 · function

```
bool INotificationWidget::UseNotificationBackground() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-1564026"></a>

## SErrorHint::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorHint.h, строка 20 · function

```
SErrorHint::SLATE_BEGIN_ARGS(SErrorHint)
```

AST · строки 20–22

```
21 Инициализирует — : _ErrorText()
22 Пустое тело функции.
```

<a id="sym-1564027"></a>

## SErrorHint::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorHint.h, строка 23 · prototype

```
SErrorHint::SLATE_ARGUMENT(FText,ErrorText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1564028"></a>

## SErrorHint::SetError

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorHint.h, строка 32 · prototype

```
void SErrorHint::SetError(const FText & InErrorText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558438)

<a id="sym-1564029"></a>

## SErrorHint::SetError

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorHint.h, строка 33 · prototype

```
void SErrorHint::SetError(const FString & InErrorText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558439)

<a id="sym-1564030"></a>

## SErrorHint::HasError

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorHint.h, строка 34 · prototype

```
bool SErrorHint::HasError() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558440)

<a id="sym-1564031"></a>

## SErrorHint::AsWidget

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorHint.h, строка 35 · prototype

```
TSharedRef<SWidget> SErrorHint::AsWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558441)

<a id="sym-1564032"></a>

## SErrorHint::MyVisibility

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorHint.h, строка 40 · prototype

```
EVisibility SErrorHint::MyVisibility() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558442)

<a id="sym-1564033"></a>

## SErrorHint::GetDesiredSizeScale

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorHint.h, строка 42 · prototype

```
FVector2D SErrorHint::GetDesiredSizeScale() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558443)

<a id="sym-1564034"></a>

## SErrorHint::GetErrorText

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorHint.h, строка 47 · prototype

```
FText SErrorHint::GetErrorText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558444)

<a id="sym-1564035"></a>

## IErrorReportingWidget::SetError

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorText.h, строка 24 · prototype

```
void IErrorReportingWidget::SetError(const FString & InErrorText)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564036"></a>

## IErrorReportingWidget::SetError

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorText.h, строка 25 · prototype

```
void IErrorReportingWidget::SetError(const FText & InErrorText)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564037"></a>

## IErrorReportingWidget::HasError

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorText.h, строка 26 · prototype

```
bool IErrorReportingWidget::HasError() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564038"></a>

## IErrorReportingWidget::AsWidget

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorText.h, строка 27 · prototype

```
TSharedRef<SWidget> IErrorReportingWidget::AsWidget()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564039"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorText.h, строка 34 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-1564040"></a>

## SErrorText::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorText.h, строка 46 · function

```
SErrorText::SLATE_BEGIN_ARGS(SErrorText)
```

AST · строки 46–51

```
47 Инициализирует — : _ErrorText() , _BackgroundColor(FCoreStyle::Get().GetColor("ErrorReporting.BackgroundColor")) , _Font() , _AutoWrapText(false)
51 Пустое тело функции.
```

<a id="sym-1564041"></a>

## SErrorText::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorText.h, строка 53 · prototype

```
SErrorText::SLATE_ARGUMENT(FText,ErrorText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1564042"></a>

## SErrorText::SetError

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorText.h, строка 66 · prototype

```
void SErrorText::SetError(const FText & InErrorText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558446)

<a id="sym-1564043"></a>

## SErrorText::SetError

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorText.h, строка 67 · prototype

```
void SErrorText::SetError(const FString & InErrorText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558447)

<a id="sym-1564044"></a>

## SErrorText::HasError

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorText.h, строка 68 · prototype

```
bool SErrorText::HasError() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558448)

<a id="sym-1564045"></a>

## SErrorText::AsWidget

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorText.h, строка 69 · prototype

```
TSharedRef<SWidget> SErrorText::AsWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558449)

<a id="sym-1564046"></a>

## SErrorText::MyVisibility

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorText.h, строка 73 · prototype

```
EVisibility SErrorText::MyVisibility() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558450)

<a id="sym-1564047"></a>

## SErrorText::GetDesiredSizeScale

Source/Runtime/Slate/Public/Widgets/Notifications/SErrorText.h, строка 77 · prototype

```
FVector2D SErrorText::GetDesiredSizeScale() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558451)

<a id="sym-1564048"></a>

## SNotificationBackground::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationBackground.h, строка 12 · function

```
SNotificationBackground::SLATE_BEGIN_ARGS(SNotificationBackground)
```

AST · строки 12–16

```
13 Инициализирует — : _ColorAndOpacity(FLinearColor::White) , _BorderBackgroundColor(FLinearColor::White) , _DesiredSizeScale(FVector2D(1.0f, 1.0f))
16 Пустое тело функции.
```

<a id="sym-1564049"></a>

## SNotificationBackground::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationBackground.h, строка 17 · prototype

```
SNotificationBackground::SLATE_ATTRIBUTE(FMargin,Padding)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1564050"></a>

## SNotificationBackground::OnPaint

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationBackground.h, строка 25 · prototype

```
int32 SNotificationBackground::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558453)

<a id="sym-1564051"></a>

## SNotificationItem::SetText

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 36 · prototype

```
void SNotificationItem::SetText(const TAttribute<FText> & InText)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564052"></a>

## SNotificationItem::SetSubText

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 39 · prototype

```
void SNotificationItem::SetSubText(const TAttribute<FText> & InSubText)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564053"></a>

## SNotificationItem::SetHyperlink

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 42 · prototype

```
void SNotificationItem::SetHyperlink(const FSimpleDelegate & InHyperlink,const TAttribute<FText> & InHyperlinkText=TAttribute<FText> ())
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564054"></a>

## SNotificationItem::SetExpireDuration

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 45 · prototype

```
void SNotificationItem::SetExpireDuration(float ExpireDuration)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564055"></a>

## SNotificationItem::SetFadeInDuration

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 48 · prototype

```
void SNotificationItem::SetFadeInDuration(float FadeInDuration)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564056"></a>

## SNotificationItem::SetFadeOutDuration

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 51 · prototype

```
void SNotificationItem::SetFadeOutDuration(float FadeOutDuration)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564057"></a>

## SNotificationItem::GetCompletionState

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 54 · prototype

```
ECompletionState SNotificationItem::GetCompletionState() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564058"></a>

## SNotificationItem::SetCompletionState

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 57 · prototype

```
void SNotificationItem::SetCompletionState(ECompletionState State)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564059"></a>

## SNotificationItem::ExpireAndFadeout

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 60 · prototype

```
void SNotificationItem::ExpireAndFadeout()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564060"></a>

## SNotificationItem::Fadeout

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 63 · prototype

```
void SNotificationItem::Fadeout()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564061"></a>

## SNotificationItem::Pulse

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 66 · prototype

```
void SNotificationItem::Pulse(const FLinearColor & GlowColor)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564062"></a>

## FNotificationButtonInfo::FNotificationButtonInfo

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 78 · function

```
FNotificationButtonInfo::FNotificationButtonInfo(const TAttribute<FText> & InText,const TAttribute<FText> & InToolTip,FSimpleDelegate InCallback,SNotificationItem::ECompletionState VisibleInState=SNotificationItem::CS_Pending)
```

AST · строки 78–88

```
79 Инициализирует — : Text( InText ) , ToolTip( InToolTip ) , Callback( MoveTemp(InCallback) ) , VisibilityCallback() , IsEnabledCallback() , VisibilityOnNone( VisibleInState == SNotificationItem::CS_None ? EVisibility::Visible : EVisibility::Collapsed ) , VisibilityOnPending( VisibleInState == SNotificationItem::CS_Pending ? EVisibility::Visible : EVisibility::Collapsed ) , VisibilityOnSuccess( VisibleInState == SNotificationItem::CS_Success ? EVisibility::Visible : EVisibility::Collapsed ) , VisibilityOnFail( VisibleInState == SNotificationItem::CS_Fail ? EVisibility::Visible : EVisibility::Collapsed )
88 Пустое тело функции.
```

<a id="sym-1564063"></a>

## FNotificationButtonInfo::FNotificationButtonInfo

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 90 · function

```
FNotificationButtonInfo::FNotificationButtonInfo(const TAttribute<FText> & InText,const TAttribute<FText> & InToolTip,FSimpleDelegate InCallback,FVisibilityDelegate InVisibilityCallback,FIsEnabledDelegate InIsEnabledCallback=FIsEnabledDelegate ())
```

AST · строки 90–100

```
91 Инициализирует — : Text( InText ) , ToolTip( InToolTip ) , Callback( MoveTemp(InCallback) ) , VisibilityCallback( MoveTemp(InVisibilityCallback) ) , IsEnabledCallback( MoveTemp(InIsEnabledCallback) ) , VisibilityOnNone( VisibilityCallback.IsBound() ? EVisibility::Collapsed : EVisibility::Visible ) , VisibilityOnPending( VisibilityCallback.IsBound() ? EVisibility::Collapsed : EVisibility::Visible ) , VisibilityOnSuccess( VisibilityCallback.IsBound() ? EVisibility::Collapsed : EVisibility::Visible ) , VisibilityOnFail( VisibilityCallback.IsBound() ? EVisibility::Collapsed : EVisibility::Visible )
100 Пустое тело функции.
```

<a id="sym-1564064"></a>

## FNotificationInfo::FNotificationInfo

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 134 · function

```
FNotificationInfo::FNotificationInfo(const FText & InText)
```

AST · строки 134–156

```
135 Инициализирует — : ContentWidget(), Text(InText), SubText(), ButtonDetails(), Image(nullptr), FadeInDuration(0.5f), FadeOutDuration(2.0f), ExpireDuration(1.0f), bUseThrobber(true), bUseSuccessFailIcons(true), bUseLargeFont(true), bUseCopyToClipboard(false), WidthOverride(320.0f), bFireAndForget(true), DefaultState(SNotificationItem::CS_None), CheckBoxState(ECheckBoxState::Unchecked), CheckBoxStateChanged(), CheckBoxText(), Hyperlink(), HyperlinkText( NSLOCTEXT("EditorNotification", "DefaultHyperlinkText", "Show Log") ), bAllowThrottleWhenFrameRateIsLow(true)
156 Пустое тело функции.
```

<a id="sym-1564065"></a>

## FNotificationInfo::FNotificationInfo

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 163 · function

```
FNotificationInfo::FNotificationInfo(TSharedPtr<INotificationWidget> InContentWidget)
```

AST · строки 163–185

```
164 Инициализирует — : ContentWidget(InContentWidget), Text(), SubText(), ButtonDetails(), Image(nullptr), FadeInDuration(0.5f), FadeOutDuration(2.0f), ExpireDuration(1.0f), bUseThrobber(false), bUseSuccessFailIcons(false), bUseLargeFont(false), bUseCopyToClipboard(false), WidthOverride(320.0f), bFireAndForget(true), DefaultState(SNotificationItem::CS_None), CheckBoxState(ECheckBoxState::Unchecked), CheckBoxStateChanged(), CheckBoxText(), Hyperlink(), HyperlinkText(), bAllowThrottleWhenFrameRateIsLow(true)
185 Пустое тело функции.
```

<a id="sym-1564066"></a>

## FNotificationInfo::ShowCopyToClipboadHyperlink

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 192 · prototype

```
void FNotificationInfo::ShowCopyToClipboadHyperlink()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558499)

Комментарий исходника

```
Shows a "Copy to Clipboard" hyperlink that when clicked copies the text and sub-text to the operating system clipboard
@note Text and SubText must be set prior to calling this method for them to be included
```

<a id="sym-1564067"></a>

## SNotificationList::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 273 · function

```
SNotificationList::SLATE_BEGIN_ARGS(SNotificationList)
```

AST · строки 273–273

```
273 Пустое тело функции.
```

<a id="sym-1564068"></a>

## SNotificationList::SLATE_END_ARGS

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 274 · prototype

```
SNotificationList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1564069"></a>

## SNotificationList::AddNotification

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 288 · prototype

```
TSharedRef<SNotificationItem> SNotificationList::AddNotification(const FNotificationInfo & Info)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558501)

Комментарий исходника

```
Adds a floating notification.

@param Info 		Contains various settings used to initialize the notification.
```

<a id="sym-1564070"></a>

## SNotificationList::NotificationItemFadedOut

Source/Runtime/Slate/Public/Widgets/Notifications/SNotificationList.h, строка 297 · prototype

```
void SNotificationList::NotificationItemFadedOut(const TSharedRef<SNotificationItem> & NotificationItem)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558502)

Комментарий исходника

```
Invoked when a notification item has finished fading out. Called by the faded item.

@param NotificationItem The item which finished fading out.
```

<a id="sym-1564071"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Notifications/SPopUpErrorText.h, строка 15 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-1564072"></a>

## SPopupErrorText::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Notifications/SPopUpErrorText.h, строка 21 · function

```
SPopupErrorText::SLATE_BEGIN_ARGS(SPopupErrorText)
```

AST · строки 21–24

```
22 Инициализирует — : _ShowInNewWindow( false ) , _Font()
24 Пустое тело функции.
```

<a id="sym-1564073"></a>

## SPopupErrorText::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Notifications/SPopUpErrorText.h, строка 26 · prototype

```
SPopupErrorText::SLATE_ARGUMENT(bool,ShowInNewWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The popup appears in a new window instead of in the same window that this widget is in
```

<a id="sym-1564074"></a>

## SPopupErrorText::SetError

Source/Runtime/Slate/Public/Widgets/Notifications/SPopUpErrorText.h, строка 34 · prototype

```
void SPopupErrorText::SetError(const FText & InErrorText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558505)

<a id="sym-1564075"></a>

## SPopupErrorText::SetError

Source/Runtime/Slate/Public/Widgets/Notifications/SPopUpErrorText.h, строка 35 · prototype

```
void SPopupErrorText::SetError(const FString & InErrorText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558506)

<a id="sym-1564076"></a>

## SPopupErrorText::HasError

Source/Runtime/Slate/Public/Widgets/Notifications/SPopUpErrorText.h, строка 37 · prototype

```
bool SPopupErrorText::HasError() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558507)

<a id="sym-1564077"></a>

## SPopupErrorText::AsWidget

Source/Runtime/Slate/Public/Widgets/Notifications/SPopUpErrorText.h, строка 39 · prototype

```
TSharedRef<SWidget> SPopupErrorText::AsWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558508)

<a id="sym-1564078"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 64 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-1564079"></a>

## SProgressBar::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 72 · function

```
SProgressBar::SLATE_BEGIN_ARGS(SProgressBar)
```

AST · строки 72–85

```
73 Инициализирует — : _Style( &FAppStyle::Get().GetWidgetStyle<FProgressBarStyle>("ProgressBar") ) , _BarFillType(EProgressBarFillType::LeftToRight) , _BarFillStyle(EProgressBarFillStyle::Mask) , _Percent( TOptional<float>() ) , _FillColorAndOpacity( FLinearColor::White ) , _BorderPadding( FVector2D(0,0) ) , _BackgroundImage(nullptr) , _FillImage(nullptr) , _MarqueeImage(nullptr) , _RefreshRate(2.0f)
84 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1564080"></a>

## SProgressBar::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 88 · prototype

```
SProgressBar::SLATE_STYLE_ARGUMENT(FProgressBarStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
Style used for the progress bar
```

<a id="sym-1564081"></a>

## SProgressBar::~SProgressBar

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 120 · prototype

```
SProgressBar::~SProgressBar()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558512)

<a id="sym-1564082"></a>

## SProgressBar::Construct

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 127 · prototype

```
void SProgressBar::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558513)

Комментарий исходника

```
Construct the widget

@param InArgs   A declaration from which to construct the widget
```

<a id="sym-1564083"></a>

## SProgressBar::OnPaint

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 129 · prototype

```
int32 SProgressBar::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558527)

<a id="sym-1564084"></a>

## SProgressBar::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 130 · prototype

```
FVector2D SProgressBar::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558528)

<a id="sym-1564085"></a>

## SProgressBar::SetPercent

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 133 · prototype

```
void SProgressBar::SetPercent(TAttribute<TOptional<float>> InPercent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558514)

Комментарий исходника

```
See attribute Percent
```

<a id="sym-1564086"></a>

## SProgressBar::SetStyle

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 136 · prototype

```
void SProgressBar::SetStyle(const FProgressBarStyle * InStyle)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558515)

Комментарий исходника

```
See attribute Style
```

<a id="sym-1564087"></a>

## SProgressBar::SetBarFillType

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 139 · prototype

```
void SProgressBar::SetBarFillType(EProgressBarFillType::Type InBarFillType)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558516)

Комментарий исходника

```
See attribute BarFillType
```

<a id="sym-1564088"></a>

## SProgressBar::SetBarFillStyle

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 142 · prototype

```
void SProgressBar::SetBarFillStyle(EProgressBarFillStyle::Type InBarFillStyle)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558517)

Комментарий исходника

```
See attribute BarFillStyle
```

<a id="sym-1564089"></a>

## SProgressBar::SetFillColorAndOpacity

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 145 · prototype

```
void SProgressBar::SetFillColorAndOpacity(TAttribute<FSlateColor> InFillColorAndOpacity)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558518)

Комментарий исходника

```
See attribute SetFillColorAndOpacity
```

<a id="sym-1564090"></a>

## SProgressBar::SetBorderPadding

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 148 · prototype

```
void SProgressBar::SetBorderPadding(TAttribute<FVector2D> InBorderPadding)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558519)

Комментарий исходника

```
See attribute BorderPadding
```

<a id="sym-1564091"></a>

## SProgressBar::SetBackgroundImage

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 151 · prototype

```
void SProgressBar::SetBackgroundImage(const FSlateBrush * InBackgroundImage)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558520)

Комментарий исходника

```
See attribute BackgroundImage
```

<a id="sym-1564092"></a>

## SProgressBar::SetFillImage

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 154 · prototype

```
void SProgressBar::SetFillImage(const FSlateBrush * InFillImage)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558521)

Комментарий исходника

```
See attribute FillImage
```

<a id="sym-1564093"></a>

## SProgressBar::SetMarqueeImage

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 157 · prototype

```
void SProgressBar::SetMarqueeImage(const FSlateBrush * InMarqueeImage)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558522)

Комментарий исходника

```
See attribute MarqueeImage
```

<a id="sym-1564094"></a>

## SProgressBar::UpdateMarqueeActiveTimer

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 161 · prototype

```
void SProgressBar::UpdateMarqueeActiveTimer()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558529)

<a id="sym-1564095"></a>

## SProgressBar::ActiveTick

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 164 · prototype

```
EActiveTimerReturnType SProgressBar::ActiveTick(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558530)

Комментарий исходника

```
Widgets active tick
```

<a id="sym-1564096"></a>

## SProgressBar::GetBackgroundImage

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 167 · prototype

```
const FSlateBrush * SProgressBar::GetBackgroundImage() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558523)

Комментарий исходника

```
Gets the current background image.
```

<a id="sym-1564097"></a>

## SProgressBar::GetFillImage

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 169 · prototype

```
const FSlateBrush * SProgressBar::GetFillImage() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558524)

Комментарий исходника

```
Gets the current fill image
```

<a id="sym-1564098"></a>

## SProgressBar::GetMarqueeImage

Source/Runtime/Slate/Public/Widgets/Notifications/SProgressBar.h, строка 171 · prototype

```
const FSlateBrush * SProgressBar::GetMarqueeImage() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558525)

Комментарий исходника

```
Gets the current marquee image
```

<a id="sym-1564099"></a>

## SCanvas::FSlot::SLATE_SLOT_BEGIN_ARGS_OneMixin

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 56 · function

```
SCanvas::FSlot::SLATE_SLOT_BEGIN_ARGS_OneMixin(FSlot,TWidgetSlotWithAttributeSupport<FSlot>,TAlignmentWidgetSlotMixin<FSlot>)
```

Границы Ctags · строки 56–64

```
63 Вызывает Position.Assign(*this, MoveTemp(InPosition))
```

<a id="sym-1564100"></a>

## SCanvas::FSlot::GetPosition

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 65 · function

```
FVector2D SCanvas::FSlot::GetPosition() const
```

Возвращает результат Position.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Position.Get()
```

<a id="sym-1564101"></a>

## SCanvas::FSlot::SetSize

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 70 · function

```
void SCanvas::FSlot::SetSize(TAttribute<FVector2D> InSize)
```

AST · строки 70–73

```
72 Вызывает Size.Assign(*this, MoveTemp(InSize))
```

<a id="sym-1564102"></a>

## SCanvas::FSlot::GetSize

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 74 · function

```
FVector2D SCanvas::FSlot::GetSize() const
```

Возвращает результат Size.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает Size.Get()
```

<a id="sym-1564103"></a>

## SCanvas::FSlot::FSlot

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 81 · function

```
SCanvas::FSlot::FSlot()
```

AST · строки 81–86

```
82 Инициализирует — : TWidgetSlotWithAttributeSupport<FSlot>() , TAlignmentWidgetSlotMixin<FSlot>(HAlign_Left, VAlign_Top) , Position(*this, FVector2D::ZeroVector) , Size(*this, FVector2D(1.0f, 1.0f))
86 Пустое тело функции.
```

<a id="sym-1564104"></a>

## SCanvas::FSlot::Construct

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 88 · prototype

```
void SCanvas::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArg)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558533)

<a id="sym-1564105"></a>

## SCanvas::FSlot::RegisterAttributes

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 89 · prototype

```
void SCanvas::FSlot::RegisterAttributes(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558532)

<a id="sym-1564106"></a>

## SCanvas::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 99 · function

```
SCanvas::SLATE_BEGIN_ARGS(SCanvas)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–102

```
101 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1564107"></a>

## SCanvas::SLATE_SLOT_ARGUMENT

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 104 · prototype

```
SCanvas::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

<a id="sym-1564108"></a>

## SCanvas::~SCanvas

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 109 · prototype

```
SCanvas::~SCanvas()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558535)

<a id="sym-1564109"></a>

## SCanvas::Construct

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 116 · prototype

```
void SCanvas::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1564110"></a>

## SCanvas::Slot

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 118 · prototype

```
FSlot::FSlotArguments SCanvas::Slot()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558537)

<a id="sym-1564111"></a>

## SCanvas::AddSlot

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 126 · prototype

```
FScopedWidgetSlotArguments SCanvas::AddSlot()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558538)

Комментарий исходника

```
Adds a content slot.

@return The added slot.
```

<a id="sym-1564112"></a>

## SCanvas::RemoveSlot

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 133 · prototype

```
int32 SCanvas::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558540)

Комментарий исходника

```
Removes a particular content slot.

@param SlotWidget The widget in the slot to remove.
```

<a id="sym-1564113"></a>

## SCanvas::ClearChildren

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 138 · prototype

```
void SCanvas::ClearChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558539)

Комментарий исходника

```
Removes all slots from the panel.
```

<a id="sym-1564114"></a>

## SCanvas::NumSlots

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 141 · function

```
int32 SCanvas::NumSlots() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает Children.Num()
```

<a id="sym-1564115"></a>

## SCanvas::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 146 · prototype

```
void SCanvas::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558541)

Комментарий исходника

```
~ SWidget overrides
```

<a id="sym-1564116"></a>

## SCanvas::OnPaint

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 147 · prototype

```
int32 SCanvas::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558542)

<a id="sym-1564117"></a>

## SCanvas::GetChildren

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 148 · prototype

```
FChildren * SCanvas::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558544)

<a id="sym-1564118"></a>

## SCanvas::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/SCanvas.h, строка 152 · prototype

```
FVector2D SCanvas::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558543)

Комментарий исходника

```
~ Begin SWidget overrides.
```

<a id="sym-1564119"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 12 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedPtr<IToolTip>,FOnGetDeferredToolTip)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IToolTip>,FOnGetDeferredToolTip). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1564120"></a>

## SDeferredToolTip::SDeferredToolTip

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 21 · prototype

```
SDeferredToolTip::SDeferredToolTip(FOnGetDeferredToolTip InOnGetDeferredToolTip)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558545)

<a id="sym-1564121"></a>

## SDeferredToolTip::AsWidget

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 26 · prototype

```
TSharedRef<SWidget> SDeferredToolTip::AsWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558546)

Комментарий исходника

```
~Begin IToolTip Interface
```

<a id="sym-1564122"></a>

## SDeferredToolTip::GetContentWidget

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 27 · prototype

```
TSharedRef<SWidget> SDeferredToolTip::GetContentWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558547)

<a id="sym-1564123"></a>

## SDeferredToolTip::SetContentWidget

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 28 · prototype

```
void SDeferredToolTip::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558548)

<a id="sym-1564124"></a>

## SDeferredToolTip::ResetContentWidget

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 29 · prototype

```
void SDeferredToolTip::ResetContentWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558549)

<a id="sym-1564125"></a>

## SDeferredToolTip::IsEmpty

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 30 · prototype

```
bool SDeferredToolTip::IsEmpty() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558550)

<a id="sym-1564126"></a>

## SDeferredToolTip::IsInteractive

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 31 · prototype

```
bool SDeferredToolTip::IsInteractive() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558551)

<a id="sym-1564127"></a>

## SDeferredToolTip::OnOpening

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 32 · prototype

```
void SDeferredToolTip::OnOpening()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558553)

<a id="sym-1564128"></a>

## SDeferredToolTip::OnClosed

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 33 · prototype

```
void SDeferredToolTip::OnClosed()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558552)

<a id="sym-1564129"></a>

## SDeferredToolTip::OnSetInteractiveWindowLocation

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 34 · prototype

```
void SDeferredToolTip::OnSetInteractiveWindowLocation(FVector2D & InOutDesiredLocation) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558554)

<a id="sym-1564130"></a>

## SDeferredToolTip::TryCacheToolTip

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 45 · prototype

```
void SDeferredToolTip::TryCacheToolTip() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558555)

Комментарий исходника

```
Helper method to cache the tooltip if needed
```

<a id="sym-1564131"></a>

## SDeferredToolTipText::SDeferredToolTipText

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 61 · prototype

```
SDeferredToolTipText::SDeferredToolTipText(const TAttribute<FText> & InToolTipText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558556)

<a id="sym-1564132"></a>

## SDeferredToolTipText::SDeferredToolTipText

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 62 · prototype

```
SDeferredToolTipText::SDeferredToolTipText(const FText & InToolTipText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558557)

<a id="sym-1564133"></a>

## SDeferredToolTipText::AsWidget

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 67 · prototype

```
TSharedRef<SWidget> SDeferredToolTipText::AsWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558558)

Комментарий исходника

```
~Begin IToolTip Interface
```

<a id="sym-1564134"></a>

## SDeferredToolTipText::GetContentWidget

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 68 · prototype

```
TSharedRef<SWidget> SDeferredToolTipText::GetContentWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558559)

<a id="sym-1564135"></a>

## SDeferredToolTipText::SetContentWidget

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 69 · prototype

```
void SDeferredToolTipText::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558560)

<a id="sym-1564136"></a>

## SDeferredToolTipText::ResetContentWidget

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 70 · prototype

```
void SDeferredToolTipText::ResetContentWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558561)

<a id="sym-1564137"></a>

## SDeferredToolTipText::IsEmpty

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 71 · prototype

```
bool SDeferredToolTipText::IsEmpty() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558562)

<a id="sym-1564138"></a>

## SDeferredToolTipText::IsInteractive

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 72 · prototype

```
bool SDeferredToolTipText::IsInteractive() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558563)

<a id="sym-1564139"></a>

## SDeferredToolTipText::OnOpening

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 73 · prototype

```
void SDeferredToolTipText::OnOpening()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558565)

<a id="sym-1564140"></a>

## SDeferredToolTipText::OnClosed

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 74 · prototype

```
void SDeferredToolTipText::OnClosed()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558564)

<a id="sym-1564141"></a>

## SDeferredToolTipText::OnSetInteractiveWindowLocation

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 75 · prototype

```
void SDeferredToolTipText::OnSetInteractiveWindowLocation(FVector2D & InOutDesiredLocation) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558566)

<a id="sym-1564142"></a>

## SDeferredToolTipText::TryCacheToolTip

Source/Runtime/Slate/Public/Widgets/SDeferredToolTip.h, строка 86 · prototype

```
void SDeferredToolTipText::TryCacheToolTip() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558567)

Комментарий исходника

```
Helper method to cache the tooltip if needed
```

<a id="sym-1564143"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 25 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-1564144"></a>

## SInvalidationPanel::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 32 · function

```
SInvalidationPanel::SLATE_BEGIN_ARGS(SInvalidationPanel)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 32–38

```
37 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1564145"></a>

## SInvalidationPanel::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 39 · prototype

```
SInvalidationPanel::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1564146"></a>

## SInvalidationPanel::~SInvalidationPanel

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 49 · prototype

```
SInvalidationPanel::~SInvalidationPanel()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558579)

<a id="sym-1564147"></a>

## SInvalidationPanel::AreInvalidationPanelsEnabled

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 52 · prototype

```
bool SInvalidationPanel::AreInvalidationPanelsEnabled()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558581)

<a id="sym-1564148"></a>

## SInvalidationPanel::EnableInvalidationPanels

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 53 · prototype

```
void SInvalidationPanel::EnableInvalidationPanels(bool bEnable)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558582)

<a id="sym-1564149"></a>

## SInvalidationPanel::Construct

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 55 · prototype

```
void SInvalidationPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558577)

<a id="sym-1564150"></a>

## SInvalidationPanel::GetAllChildren

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 57 · prototype

```
FChildren * SInvalidationPanel::GetAllChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558578)

<a id="sym-1564151"></a>

## SInvalidationPanel::GetCanCache

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 60 · prototype

```
bool SInvalidationPanel::GetCanCache() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558583)

Комментарий исходника

```
Returns true when the invalidation panel is able to cache the widgets. *
```

<a id="sym-1564152"></a>

## SInvalidationPanel::SetCanCache

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 62 · prototype

```
void SInvalidationPanel::SetCanCache(bool InCanCache)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558586)

<a id="sym-1564153"></a>

## SInvalidationPanel::GetUseDynamicInvalidation

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 71 · prototype

```
bool SInvalidationPanel::GetUseDynamicInvalidation() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558587)

Комментарий исходника

```
Returns true when the invalidation panel should use Dynamic Invalidation.
Dynamic Invalidation means that the widget's content will only be cached if all descendant widgets support invalidation.
Dynamic Invalidation can be globally disabled or forced. Use `CanUseDynamicInvalidation` to check if this invalidation panel will actually
use Dynamic Invalidation
```

<a id="sym-1564154"></a>

## SInvalidationPanel::SetUseDynamicInvalidation

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 72 · prototype

```
void SInvalidationPanel::SetUseDynamicInvalidation(bool InUseDynamicInvalidation)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558588)

<a id="sym-1564155"></a>

## SInvalidationPanel::CanUseDynamicInvalidation

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 81 · prototype

```
bool SInvalidationPanel::CanUseDynamicInvalidation() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558589)

Комментарий исходника

```
Checks if this invalidation panel will actually use Dynamic Invalidation, depending on the CVar `Slate.DynamicInvalidation.Options`
If Dynamic Invalidation is disabled, this will return false.
If this invalidation panel is not dynamic, or if Dynamic Invalidation is forced Static, this will return false.
If Dynamic Invalidation is enabled, this will return the same value as `GetUseDynamicInvalidation`.
If Dynamic Invalidation is forced, this will return true.
```

<a id="sym-1564156"></a>

## SInvalidationPanel::SupportsInvalidationRecursive

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 83 · prototype

```
bool SInvalidationPanel::SupportsInvalidationRecursive(EInvalidationStrategy InInvalidationStrategy) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558592)

<a id="sym-1564157"></a>

## SInvalidationPanel::CanCacheThisFrame

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 86 · prototype

```
bool SInvalidationPanel::CanCacheThisFrame() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558593)

<a id="sym-1564158"></a>

## SInvalidationPanel::OnPaint

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 89 · prototype

```
int32 SInvalidationPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Комментарий исходника

```
~ SWidget overrides
```

<a id="sym-1564159"></a>

## SInvalidationPanel::GetChildren

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 90 · prototype

```
FChildren * SInvalidationPanel::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558590)

<a id="sym-1564160"></a>

## SInvalidationPanel::Debug_GetChildrenForReflector

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 92 · prototype

```
FChildren * SInvalidationPanel::Debug_GetChildrenForReflector()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558591)

<a id="sym-1564161"></a>

## SInvalidationPanel::SetContent

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 96 · prototype

```
void SInvalidationPanel::SetContent(const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558595)

<a id="sym-1564162"></a>

## SInvalidationPanel::CustomPrepass

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 99 · prototype

```
bool SInvalidationPanel::CustomPrepass(float LayoutScaleMultiplier)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558596)

<a id="sym-1564163"></a>

## SInvalidationPanel::Advanced_IsInvalidationRoot

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 100 · prototype

```
bool SInvalidationPanel::Advanced_IsInvalidationRoot() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558597)

<a id="sym-1564164"></a>

## SInvalidationPanel::Advanced_AsInvalidationRoot

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 101 · prototype

```
const FSlateInvalidationRoot * SInvalidationPanel::Advanced_AsInvalidationRoot() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558598)

<a id="sym-1564165"></a>

## SInvalidationPanel::GetRootWidget

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 102 · prototype

```
TSharedRef<SWidget> SInvalidationPanel::GetRootWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558599)

<a id="sym-1564166"></a>

## SInvalidationPanel::PaintSlowPath

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 103 · prototype

```
int32 SInvalidationPanel::PaintSlowPath(const FSlateInvalidationContext & Context)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558600)

<a id="sym-1564167"></a>

## SInvalidationPanel::OnGlobalInvalidationToggled

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 106 · prototype

```
void SInvalidationPanel::OnGlobalInvalidationToggled(bool bGlobalInvalidationEnabled)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558584)

<a id="sym-1564168"></a>

## SInvalidationPanel::UpdateCachePrequisites

Source/Runtime/Slate/Public/Widgets/SInvalidationPanel.h, строка 107 · prototype

```
bool SInvalidationPanel::UpdateCachePrequisites(FSlateWindowElementList & OutDrawElements,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,int32 LayerId,const FWidgetStyle & InWidgetStyle) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558585)

<a id="sym-1564169"></a>

## SToolTip::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/SToolTip.h, строка 24 · prototype

```
SToolTip::DECLARE_DELEGATE_OneParam(FOnSetInteractiveWindowLocation,FVector2D &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetInteractiveWindowLocation,FVector2D &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1564170"></a>

## SToolTip::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/SToolTip.h, строка 26 · function

```
SToolTip::SLATE_BEGIN_ARGS(SToolTip)
```

AST · строки 26–34

```
27 Инициализирует — : _Text() , _Content() , _Font(FCoreStyle::Get().GetFontStyle("ToolTip.Font")) , _TextMargin(FMargin(8.0f)) , _BorderImage(FCoreStyle::Get().GetBrush("ToolTip.Background")) , _IsInteractive(false) , _OnSetInteractiveWindowLocation()
34 Пустое тело функции.
```

<a id="sym-1564171"></a>

## SToolTip::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/SToolTip.h, строка 37 · prototype

```
SToolTip::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text displayed in this tool tip
```

<a id="sym-1564172"></a>

## SToolTip::AsWidget

Source/Runtime/Slate/Public/Widgets/SToolTip.h, строка 70 · function

```
TSharedRef<class SWidget> SToolTip::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает AsShared()
```

<a id="sym-1564173"></a>

## SToolTip::GetContentWidget

Source/Runtime/Slate/Public/Widgets/SToolTip.h, строка 75 · function

```
TSharedRef<SWidget> SToolTip::GetContentWidget()
```

Возвращает результат ToolTipContent.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает ToolTipContent.ToSharedRef()
```

<a id="sym-1564174"></a>

## SToolTip::SetContentWidget

Source/Runtime/Slate/Public/Widgets/SToolTip.h, строка 80 · prototype

```
void SToolTip::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558603)

<a id="sym-1564175"></a>

## SToolTip::ResetContentWidget

Source/Runtime/Slate/Public/Widgets/SToolTip.h, строка 81 · prototype

```
void SToolTip::ResetContentWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558604)

<a id="sym-1564176"></a>

## SToolTip::IsEmpty

Source/Runtime/Slate/Public/Widgets/SToolTip.h, строка 83 · prototype

```
bool SToolTip::IsEmpty() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558605)

<a id="sym-1564177"></a>

## SToolTip::IsInteractive

Source/Runtime/Slate/Public/Widgets/SToolTip.h, строка 84 · prototype

```
bool SToolTip::IsInteractive() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558606)

<a id="sym-1564178"></a>

## SToolTip::OnOpening

Source/Runtime/Slate/Public/Widgets/SToolTip.h, строка 85 · function

```
void SToolTip::OnOpening()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1564179"></a>

## SToolTip::OnClosed

Source/Runtime/Slate/Public/Widgets/SToolTip.h, строка 86 · function

```
void SToolTip::OnClosed()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1564180"></a>

## SToolTip::OnSetInteractiveWindowLocation

Source/Runtime/Slate/Public/Widgets/SToolTip.h, строка 87 · prototype

```
void SToolTip::OnSetInteractiveWindowLocation(FVector2D & InOutDesiredLocation) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558607)

<a id="sym-1564181"></a>

## SToolTip::GetTextTooltip

Source/Runtime/Slate/Public/Widgets/SToolTip.h, строка 89 · function

```
const FText & SToolTip::GetTextTooltip() const
```

Возвращает результат TextContent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89–92

```
91 Возвращает TextContent.Get()
```

<a id="sym-1564182"></a>

## SToolTip::GetToolTipWrapWidth

Source/Runtime/Slate/Public/Widgets/SToolTip.h, строка 96 · prototype

```
float SToolTip::GetToolTipWrapWidth()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558601)

<a id="sym-1564183"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 26 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-1564184"></a>

## SViewport::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 34 · function

```
SViewport::SLATE_BEGIN_ARGS(SViewport)
```

AST · строки 34–47

```
35 Инициализирует — : _Content() , _ShowEffectWhenDisabled(true) , _RenderDirectlyToWindow(false) , _EnableGammaCorrection(true) , _ReverseGammaCorrection(false) , _EnableBlending(false) , _EnableStereoRendering(false) , _PreMultipliedAlpha(true) , _IgnoreTextureAlpha(true) , _ViewportSize(GetDefaultViewportSize())
46 Записывает в _Clipping значение EWidgetClipping::ClipToBoundsAlways
```

<a id="sym-1564185"></a>

## SViewport::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 49 · prototype

```
SViewport::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1564186"></a>

## SViewport::GetDefaultViewportSize

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 88 · prototype

```
UE::Slate::FDeprecateVector2DResult SViewport::GetDefaultViewportSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1564187"></a>

## SViewport::SViewport

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 93 · prototype

```
SLATE_END_ARGS () SViewport::SViewport()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1564188"></a>

## SViewport::~SViewport

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 94 · prototype

```
SViewport::~SViewport()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558610)

<a id="sym-1564189"></a>

## SViewport::Construct

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 101 · prototype

```
void SViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558611)

Комментарий исходника

```
Construct the widget.

@param InArgs  Declaration from which to construct the widget.
```

<a id="sym-1564190"></a>

## SViewport::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 106 · function

```
bool SViewport::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-1564191"></a>

## SViewport::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 113 · function

```
FVector2D SViewport::ComputeDesiredSize(float) const
```

Возвращает результат ViewportSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает ViewportSize.Get()
```

<a id="sym-1564192"></a>

## SViewport::SetViewportInterface

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 123 · prototype

```
void SViewport::SetViewportInterface(TSharedRef<ISlateViewport> InViewportInterface)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558612)

Комментарий исходника

```
Sets the interface to be used by this viewport for rendering and I/O

@param InViewportInterface The interface to use
```

<a id="sym-1564193"></a>

## SViewport::GetViewportInterface

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 130 · function

```
TWeakPtr<ISlateViewport> SViewport::GetViewportInterface()
```

AST · строки 130–133

```
132 Возвращает ViewportInterface
```

<a id="sym-1564194"></a>

## SViewport::SetContent

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 140 · prototype

```
void SViewport::SetContent(TSharedPtr<SWidget> InContent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558635)

Комментарий исходника

```
Sets the content for this widget

@param InContent	The new content (can be null)
```

<a id="sym-1564195"></a>

## SViewport::SetCustomHitTestPath

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 142 · prototype

```
void SViewport::SetCustomHitTestPath(TSharedPtr<ICustomHitTestPath> CustomHitTestPath)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558636)

<a id="sym-1564196"></a>

## SViewport::GetCustomHitTestPath

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 144 · prototype

```
TSharedPtr<ICustomHitTestPath> SViewport::GetCustomHitTestPath()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558637)

<a id="sym-1564197"></a>

## SViewport::GetContent

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 146 · function

```
const TSharedPtr<SWidget> SViewport::GetContent() const
```

Возвращает результат ChildSlot.GetWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает ChildSlot.GetWidget()
```

<a id="sym-1564198"></a>

## SViewport::OnWindowClosed

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 153 · prototype

```
void SViewport::OnWindowClosed(const TSharedRef<SWindow> & InWindowBeingClosed)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558638)

Комментарий исходника

```
A delegate called when the viewports top level window is being closed

@param InWindowBeingClosed	The window that is about to be closed
```

<a id="sym-1564199"></a>

## SViewport::OnViewportActivated

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 158 · prototype

```
FReply SViewport::OnViewportActivated(const FWindowActivateEvent & InActivateEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558639)

Комментарий исходника

```
A delegate called when the viewports top level window is activated
```

<a id="sym-1564200"></a>

## SViewport::OnViewportDeactivated

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 163 · prototype

```
void SViewport::OnViewportDeactivated(const FWindowActivateEvent & InActivateEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558640)

Комментарий исходника

```
A delegate called when the viewports top level window is deactivated
```

<a id="sym-1564201"></a>

## SViewport::ShouldRenderDirectly

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 166 · function

```
bool SViewport::ShouldRenderDirectly() const
```

AST · строки 166–166

```
166 Возвращает bRenderDirectlyToWindow
```

<a id="sym-1564202"></a>

## SViewport::IsStereoRenderingAllowed

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 169 · function

```
bool SViewport::IsStereoRenderingAllowed() const
```

AST · строки 169–169

```
169 Возвращает bEnableStereoRendering
```

<a id="sym-1564203"></a>

## SViewport::SetRenderDirectlyToWindow

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 176 · prototype

```
void SViewport::SetRenderDirectlyToWindow(const bool bInRenderDirectlyToWindow)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558613)

Комментарий исходника

```
Sets whether this viewport can render directly to the back buffer.  Advanced use only

@param	bInRenderDirectlyToWindow	Whether we should be able to render to the back buffer
```

<a id="sym-1564204"></a>

## SViewport::SetIgnoreTextureAlpha

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 184 · prototype

```
void SViewport::SetIgnoreTextureAlpha(const bool bInIgnoreTextureAlpha)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558614)

Комментарий исходника

```
If true, the viewport's texture alpha is ignored when performing blending.  In this case only the viewport tint opacity is used
If false, the texture alpha is used during blending

@param bIgnoreTextureAlpha If texture alpha should be ignored when blending.
```

<a id="sym-1564205"></a>

## SViewport::GetIgnoreTextureAlpha

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 187 · function

```
bool SViewport::GetIgnoreTextureAlpha(void) const
```

AST · строки 187–190

```
189 Возвращает bIgnoreTextureAlpha
```

<a id="sym-1564206"></a>

## SViewport::EnableStereoRendering

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 197 · function

```
void SViewport::EnableStereoRendering(const bool bInEnableStereoRendering)
```

Выполняет присваивание bEnableStereoRendering из bInEnableStereoRendering. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–200

```
199 Записывает в bEnableStereoRendering значение bInEnableStereoRendering
```

<a id="sym-1564207"></a>

## SViewport::SetActive

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 207 · prototype

```
void SViewport::SetActive(bool bActive)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558615)

Комментарий исходника

```
Sets whether this viewport is active. 
While active, a persistent Active Timer is registered and a Slate tick/paint pass is guaranteed every frame.
@param bActive Whether to set the viewport as active
```

<a id="sym-1564208"></a>

## SViewport::OnPaint

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 213 · prototype

```
int32 SViewport::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558617)

<a id="sym-1564209"></a>

## SViewport::Tick

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 214 · prototype

```
void SViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558619)

<a id="sym-1564210"></a>

## SViewport::OnTouchStarted

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 215 · prototype

```
FReply SViewport::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558641)

<a id="sym-1564211"></a>

## SViewport::OnTouchMoved

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 216 · prototype

```
FReply SViewport::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558642)

<a id="sym-1564212"></a>

## SViewport::OnTouchEnded

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 217 · prototype

```
FReply SViewport::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558643)

<a id="sym-1564213"></a>

## SViewport::OnTouchForceChanged

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 218 · prototype

```
FReply SViewport::OnTouchForceChanged(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558644)

<a id="sym-1564214"></a>

## SViewport::OnTouchFirstMove

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 219 · prototype

```
FReply SViewport::OnTouchFirstMove(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558645)

<a id="sym-1564215"></a>

## SViewport::OnTouchGesture

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 220 · prototype

```
FReply SViewport::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558646)

<a id="sym-1564216"></a>

## SViewport::OnCursorQuery

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 221 · prototype

```
FCursorReply SViewport::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558620)

<a id="sym-1564217"></a>

## SViewport::OnMapCursor

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 222 · prototype

```
TOptional<TSharedRef<SWidget>> SViewport::OnMapCursor(const FCursorReply & CursorReply) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558621)

<a id="sym-1564218"></a>

## SViewport::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 223 · prototype

```
FReply SViewport::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558622)

<a id="sym-1564219"></a>

## SViewport::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 224 · prototype

```
FReply SViewport::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558623)

<a id="sym-1564220"></a>

## SViewport::OnMouseEnter

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 225 · prototype

```
void SViewport::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558624)

<a id="sym-1564221"></a>

## SViewport::OnMouseLeave

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 226 · prototype

```
void SViewport::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558625)

<a id="sym-1564222"></a>

## SViewport::OnMouseMove

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 227 · prototype

```
FReply SViewport::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558626)

<a id="sym-1564223"></a>

## SViewport::OnMouseWheel

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 228 · prototype

```
FReply SViewport::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558627)

<a id="sym-1564224"></a>

## SViewport::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 229 · prototype

```
FReply SViewport::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558628)

<a id="sym-1564225"></a>

## SViewport::OnKeyDown

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 230 · prototype

```
FReply SViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558629)

<a id="sym-1564226"></a>

## SViewport::OnKeyUp

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 231 · prototype

```
FReply SViewport::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558630)

<a id="sym-1564227"></a>

## SViewport::OnAnalogValueChanged

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 232 · prototype

```
FReply SViewport::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558631)

<a id="sym-1564228"></a>

## SViewport::OnKeyChar

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 233 · prototype

```
FReply SViewport::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & CharacterEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558632)

<a id="sym-1564229"></a>

## SViewport::OnFocusReceived

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 234 · prototype

```
FReply SViewport::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558633)

<a id="sym-1564230"></a>

## SViewport::OnFocusLost

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 235 · prototype

```
void SViewport::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558634)

<a id="sym-1564231"></a>

## SViewport::OnMotionDetected

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 236 · prototype

```
FReply SViewport::OnMotionDetected(const FGeometry & MyGeometry,const FMotionEvent & InMotionEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558647)

<a id="sym-1564232"></a>

## SViewport::OnQueryShowFocus

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 237 · prototype

```
TOptional<bool> SViewport::OnQueryShowFocus(const EFocusCause InFocusCause) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558648)

<a id="sym-1564233"></a>

## SViewport::OnQueryPopupMethod

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 238 · prototype

```
FPopupMethodReply SViewport::OnQueryPopupMethod() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558649)

<a id="sym-1564234"></a>

## SViewport::OnFinishedPointerInput

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 239 · prototype

```
void SViewport::OnFinishedPointerInput()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558650)

<a id="sym-1564235"></a>

## SViewport::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 240 · prototype

```
void SViewport::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558651)

<a id="sym-1564236"></a>

## SViewport::TranslateMouseCoordinateForCustomHitTestChild

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 241 · prototype

```
TOptional<FVirtualPointerPosition> SViewport::TranslateMouseCoordinateForCustomHitTestChild(const SWidget & ChildWidget,const FGeometry & MyGeometry,const FVector2D ScreenSpaceMouseCoordinate,const FVector2D LastScreenSpaceMouseCoordinate) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558652)

<a id="sym-1564237"></a>

## SViewport::OnNavigation

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 242 · prototype

```
FNavigationReply SViewport::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558653)

<a id="sym-1564238"></a>

## SViewport::GetFocusBrush

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 246 · function

```
const FSlateBrush * SViewport::GetFocusBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 246–249

```
248 Возвращает nullptr
```

<a id="sym-1564239"></a>

## SViewport::EnsureTick

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 253 · prototype

```
EActiveTimerReturnType SViewport::EnsureTick(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558616)

Комментарий исходника

```
Empty active timer meant to ensure a tick/paint pass while this viewport is active
```

<a id="sym-1564240"></a>

## UE::Slate::Viewport::GetViewportLocalToPixelScale

Source/Runtime/Slate/Public/Widgets/SViewport.h, строка 304 · prototype

```
FVector2D UE::Slate::Viewport::GetViewportLocalToPixelScale(const FGeometry & InGeometry,const FVector2D & InViewportSize)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558654)

Комментарий исходника

```
Calculates the scaling factor needed to transform from local Slate geometry to viewport pixel geometry
@param InGeometry The viewport's Slate geometry
@param InViewportSize The viewport's render size
@return A non-uniform scaling factor to convert from local Slate coordinates to viewport pixel coordinates
```

<a id="sym-1564241"></a>

## SVirtualWindow::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/SVirtualWindow.h, строка 23 · function

```
SVirtualWindow::SLATE_BEGIN_ARGS(SVirtualWindow)
```

AST · строки 23–25

```
24 Инициализирует — : _Size(FVector2D(100, 100))
25 Пустое тело функции.
```

<a id="sym-1564242"></a>

## SVirtualWindow::Construct

Source/Runtime/Slate/Public/Widgets/SVirtualWindow.h, строка 32 · prototype

```
void SVirtualWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558655)

<a id="sym-1564243"></a>

## SVirtualWindow::SetShouldResolveDeferred

Source/Runtime/Slate/Public/Widgets/SVirtualWindow.h, строка 40 · prototype

```
void SVirtualWindow::SetShouldResolveDeferred(bool bResolve)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558658)

Комментарий исходника

```
We allow users to control the resolve policy for deferred content. When a virtual window is used in a retainer, we don't want it trying to resolve
the deferred content, we instead need it to pass that content up to the non-retained window drawing the retainer. If a virtual window is used in
a case like the WidgetComponent, we always want to resolve the deferred content because there won't be another opportunity since the 3D widget has
no owner window that can draw it.
```

<a id="sym-1564244"></a>

## SVirtualWindow::SetIsFocusable

Source/Runtime/Slate/Public/Widgets/SVirtualWindow.h, строка 43 · prototype

```
void SVirtualWindow::SetIsFocusable(bool bFocusable)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558659)

<a id="sym-1564245"></a>

## SVirtualWindow::OnQueryPopupMethod

Source/Runtime/Slate/Public/Widgets/SVirtualWindow.h, строка 45 · prototype

```
FPopupMethodReply SVirtualWindow::OnQueryPopupMethod() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558656)

<a id="sym-1564246"></a>

## SVirtualWindow::OnVisualizeTooltip

Source/Runtime/Slate/Public/Widgets/SVirtualWindow.h, строка 46 · prototype

```
bool SVirtualWindow::OnVisualizeTooltip(const TSharedPtr<SWidget> & TooltipContent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558657)

<a id="sym-1564247"></a>

## SVirtualWindow::OnPaint

Source/Runtime/Slate/Public/Widgets/SVirtualWindow.h, строка 47 · prototype

```
int32 SVirtualWindow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558663)

<a id="sym-1564248"></a>

## SVirtualWindow::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/SVirtualWindow.h, строка 48 · prototype

```
void SVirtualWindow::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558664)

<a id="sym-1564249"></a>

## SVirtualWindow::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/SVirtualWindow.h, строка 49 · prototype

```
bool SVirtualWindow::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558660)

<a id="sym-1564250"></a>

## SVirtualWindow::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/SVirtualWindow.h, строка 50 · prototype

```
FVector2D SVirtualWindow::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558662)

<a id="sym-1564251"></a>

## SVirtualWindow::Advanced_IsInvalidationRoot

Source/Runtime/Slate/Public/Widgets/SVirtualWindow.h, строка 51 · prototype

```
bool SVirtualWindow::Advanced_IsInvalidationRoot() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558661)

<a id="sym-1564252"></a>

## SWeakWidget::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/SWeakWidget.h, строка 27 · function

```
SWeakWidget::SLATE_BEGIN_ARGS(SWeakWidget)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–30

```
29 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1564253"></a>

## SWeakWidget::SWeakWidget

Source/Runtime/Slate/Public/Widgets/SWeakWidget.h, строка 36 · prototype

```
SWeakWidget::SWeakWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558665)

<a id="sym-1564254"></a>

## SWeakWidget::~SWeakWidget

Source/Runtime/Slate/Public/Widgets/SWeakWidget.h, строка 37 · prototype

```
SWeakWidget::~SWeakWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558666)

<a id="sym-1564255"></a>

## SWeakWidget::Construct

Source/Runtime/Slate/Public/Widgets/SWeakWidget.h, строка 39 · prototype

```
void SWeakWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558667)

<a id="sym-1564256"></a>

## SWeakWidget::SetContent

Source/Runtime/Slate/Public/Widgets/SWeakWidget.h, строка 41 · prototype

```
void SWeakWidget::SetContent(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558672)

<a id="sym-1564257"></a>

## SWeakWidget::ChildWidgetIsValid

Source/Runtime/Slate/Public/Widgets/SWeakWidget.h, строка 43 · prototype

```
bool SWeakWidget::ChildWidgetIsValid() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558673)

<a id="sym-1564258"></a>

## SWeakWidget::GetChildWidget

Source/Runtime/Slate/Public/Widgets/SWeakWidget.h, строка 45 · prototype

```
TWeakPtr<SWidget> SWeakWidget::GetChildWidget() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1564259"></a>

## SWeakWidget::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/SWeakWidget.h, строка 50 · prototype

```
void SWeakWidget::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558669)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1564260"></a>

## SWeakWidget::GetChildren

Source/Runtime/Slate/Public/Widgets/SWeakWidget.h, строка 51 · prototype

```
FChildren * SWeakWidget::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558670)

<a id="sym-1564261"></a>

## SWeakWidget::OnPaint

Source/Runtime/Slate/Public/Widgets/SWeakWidget.h, строка 52 · prototype

```
int32 SWeakWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558671)

<a id="sym-1564262"></a>

## SWeakWidget::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/SWeakWidget.h, строка 56 · prototype

```
FVector2D SWeakWidget::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558668)

Комментарий исходника

```
Begin SWidget overrides.
```

<a id="sym-1564263"></a>

## FMoveCursor::Cardinal

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 91 · prototype

```
FMoveCursor FMoveCursor::Cardinal(ECursorMoveGranularity Granularity,FIntPoint Direction,ECursorAction Action)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558674)

Комментарий исходника

```
Creates a MoveCursor action that describes moving by a single character in any of the cardinal directions.

@param Granularity    Move one character at a time, or on word boundaries (e.g. Ctrl is held down, or double-click mouse+drag)
@param Direction      Axis-aligned unit vector along which to move. e.g. Move right: (0,1) or Move Up: (-1, 0)
@param Action         Just move or also select text?
```

<a id="sym-1564264"></a>

## FMoveCursor::ViaScreenPointer

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 101 · prototype

```
FMoveCursor FMoveCursor::ViaScreenPointer(FVector2D LocalPosition,float GeometryScale,ECursorAction Action)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558675)

Комментарий исходника

```
Creates a MoveCursor action that describes moving the text cursor by selecting an arbitrary coordinate on the screen.
e.g. User user touches a touch device screen or uses the mouse to point at text.

@param LocalPosition          Position in the text widget where the user wants to move the cursor by pointing
@param GeometryScale          DPI Scale of the widget geometry.
@param Action                 Just move or also select text?
```

<a id="sym-1564265"></a>

## FMoveCursor::GetMoveMethod

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 104 · prototype

```
ECursorMoveMethod FMoveCursor::GetMoveMethod() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558676)

Комментарий исходника

```
@see ECursorMoveMethod
```

<a id="sym-1564266"></a>

## FMoveCursor::IsVerticalMovement

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 107 · prototype

```
bool FMoveCursor::IsVerticalMovement() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558677)

Комментарий исходника

```
Is the cursor moving up/down; Only valid for word and character movement methods.
```

<a id="sym-1564267"></a>

## FMoveCursor::IsHorizontalMovement

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 110 · prototype

```
bool FMoveCursor::IsHorizontalMovement() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558678)

Комментарий исходника

```
Is the cursor moving left/right; Only valid for word and character movement methods.
```

<a id="sym-1564268"></a>

## FMoveCursor::GetAction

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 113 · prototype

```
ECursorAction FMoveCursor::GetAction() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558680)

Комментарий исходника

```
@see ECursorAction
```

<a id="sym-1564269"></a>

## FMoveCursor::GetMoveDirection

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 116 · prototype

```
FIntPoint FMoveCursor::GetMoveDirection() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558679)

Комментарий исходника

```
When using directional movement (i.e. Character or Word granularity; not screen position, which way to move.)
```

<a id="sym-1564270"></a>

## FMoveCursor::GetLocalPosition

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 119 · prototype

```
FVector2D FMoveCursor::GetLocalPosition() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558681)

Комментарий исходника

```
Which position in the widget where the user touched when using ScreenPosition mode.
```

<a id="sym-1564271"></a>

## FMoveCursor::GetGranularity

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 122 · prototype

```
ECursorMoveGranularity FMoveCursor::GetGranularity() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558682)

Комментарий исходника

```
Move one character at a time, or one word?
```

<a id="sym-1564272"></a>

## FMoveCursor::GetGeometryScale

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 125 · prototype

```
float FMoveCursor::GetGeometryScale() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558683)

Комментарий исходника

```
Geometry Scale at the time of the event that caused this action
```

<a id="sym-1564273"></a>

## FMoveCursor::FMoveCursor

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 128 · prototype

```
FMoveCursor::FMoveCursor(ECursorMoveGranularity InGranularity,ECursorMoveMethod InMethod,FVector2D InDirectionOrPosition,float InGeometryScale,ECursorAction InAction)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558684)

<a id="sym-1564274"></a>

## FActiveTextEditContextMenu::FActiveTextEditContextMenu

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 141 · function

```
FActiveTextEditContextMenu::FActiveTextEditContextMenu()
```

AST · строки 141–145

```
142 Инициализирует — : bIsPendingSummon(false) , ActiveMenu()
144 Пустое тело функции.
```

<a id="sym-1564275"></a>

## FActiveTextEditContextMenu::IsValid

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 148 · function

```
bool FActiveTextEditContextMenu::IsValid() const
```

AST · строки 148–151

```
150 Возвращает bIsPendingSummon || ActiveMenu.IsValid()
```

<a id="sym-1564276"></a>

## FActiveTextEditContextMenu::Reset

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 154 · function

```
void FActiveTextEditContextMenu::Reset()
```

AST · строки 154–158

```
156 Записывает в bIsPendingSummon значение false
157 Вызывает ActiveMenu.Reset()
```

<a id="sym-1564277"></a>

## FActiveTextEditContextMenu::PrepareToSummon

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 161 · function

```
void FActiveTextEditContextMenu::PrepareToSummon()
```

AST · строки 161–165

```
163 Записывает в bIsPendingSummon значение true
164 Вызывает ActiveMenu.Reset()
```

<a id="sym-1564278"></a>

## FActiveTextEditContextMenu::SummonSucceeded

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 168 · function

```
void FActiveTextEditContextMenu::SummonSucceeded(const TSharedRef<IMenu> & InMenu)
```

AST · строки 168–172

```
170 Записывает в bIsPendingSummon значение false
171 Записывает в ActiveMenu значение InMenu
```

<a id="sym-1564279"></a>

## FActiveTextEditContextMenu::SummonFailed

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 175 · function

```
void FActiveTextEditContextMenu::SummonFailed()
```

AST · строки 175–179

```
177 Записывает в bIsPendingSummon значение false
178 Вызывает ActiveMenu.Reset()
```

<a id="sym-1564280"></a>

## FActiveTextEditContextMenu::Dismiss

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 182 · function

```
void FActiveTextEditContextMenu::Dismiss()
```

AST · строки 182–190

```
184 Если (ActiveMenu.IsValid())
186   Объявляет — auto ActiveMenuPin = ActiveMenu.Pin();
187   Вызывает ActiveMenuPin->Dismiss()
189 Вызывает Reset()
```

<a id="sym-1564281"></a>

## ISlateEditableTextWidget::IsWidgetConstructed

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 205 · prototype

```
bool ISlateEditableTextWidget::IsWidgetConstructed() const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564282"></a>

## ISlateEditableTextWidget::IsTextReadOnly

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 208 · prototype

```
bool ISlateEditableTextWidget::IsTextReadOnly() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564283"></a>

## ISlateEditableTextWidget::IsTextPassword

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 211 · prototype

```
bool ISlateEditableTextWidget::IsTextPassword() const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564284"></a>

## ISlateEditableTextWidget::IsMultiLineTextEdit

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 214 · prototype

```
bool ISlateEditableTextWidget::IsMultiLineTextEdit() const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564285"></a>

## ISlateEditableTextWidget::ShouldJumpCursorToEndWhenFocused

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 217 · prototype

```
bool ISlateEditableTextWidget::ShouldJumpCursorToEndWhenFocused() const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564286"></a>

## ISlateEditableTextWidget::ShouldSelectAllTextWhenFocused

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 220 · prototype

```
bool ISlateEditableTextWidget::ShouldSelectAllTextWhenFocused() const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564287"></a>

## ISlateEditableTextWidget::ShouldClearTextSelectionOnFocusLoss

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 223 · prototype

```
bool ISlateEditableTextWidget::ShouldClearTextSelectionOnFocusLoss() const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564288"></a>

## ISlateEditableTextWidget::ShouldRevertTextOnEscape

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 226 · prototype

```
bool ISlateEditableTextWidget::ShouldRevertTextOnEscape() const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564289"></a>

## ISlateEditableTextWidget::ShouldClearKeyboardFocusOnCommit

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 229 · prototype

```
bool ISlateEditableTextWidget::ShouldClearKeyboardFocusOnCommit() const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564290"></a>

## ISlateEditableTextWidget::ShouldSelectAllTextOnCommit

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 232 · prototype

```
bool ISlateEditableTextWidget::ShouldSelectAllTextOnCommit() const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564291"></a>

## ISlateEditableTextWidget::ShouldSelectWordOnMouseDoubleClick

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 235 · prototype

```
bool ISlateEditableTextWidget::ShouldSelectWordOnMouseDoubleClick() const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564292"></a>

## ISlateEditableTextWidget::CanInsertCarriageReturn

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 238 · prototype

```
bool ISlateEditableTextWidget::CanInsertCarriageReturn() const
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564293"></a>

## ISlateEditableTextWidget::CanTypeCharacter

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 241 · prototype

```
bool ISlateEditableTextWidget::CanTypeCharacter(const TCHAR InChar) const
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564294"></a>

## ISlateEditableTextWidget::IsIntegratedKeyboardEnabled

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 244 · prototype

```
bool ISlateEditableTextWidget::IsIntegratedKeyboardEnabled() const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564295"></a>

## ISlateEditableTextWidget::EnsureActiveTick

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 250 · prototype

```
void ISlateEditableTextWidget::EnsureActiveTick()
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564296"></a>

## ISlateEditableTextWidget::GetVirtualKeyboardType

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 253 · prototype

```
EKeyboardType ISlateEditableTextWidget::GetVirtualKeyboardType() const
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564297"></a>

## ISlateEditableTextWidget::GetVirtualKeyboardOptions

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 256 · prototype

```
FVirtualKeyboardOptions ISlateEditableTextWidget::GetVirtualKeyboardOptions() const
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564298"></a>

## ISlateEditableTextWidget::GetVirtualKeyboardTrigger

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 259 · prototype

```
EVirtualKeyboardTrigger ISlateEditableTextWidget::GetVirtualKeyboardTrigger() const
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564299"></a>

## ISlateEditableTextWidget::GetVirtualKeyboardDismissAction

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 262 · prototype

```
EVirtualKeyboardDismissAction ISlateEditableTextWidget::GetVirtualKeyboardDismissAction() const
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564300"></a>

## ISlateEditableTextWidget::GetSlateWidget

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 265 · prototype

```
TSharedRef<SWidget> ISlateEditableTextWidget::GetSlateWidget()
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564301"></a>

## ISlateEditableTextWidget::GetSlateWidgetPtr

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 268 · prototype

```
TSharedPtr<SWidget> ISlateEditableTextWidget::GetSlateWidgetPtr()
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564302"></a>

## ISlateEditableTextWidget::BuildContextMenuContent

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 271 · prototype

```
TSharedPtr<SWidget> ISlateEditableTextWidget::BuildContextMenuContent() const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564303"></a>

## ISlateEditableTextWidget::OnBeginTextEdit

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 274 · prototype

```
void ISlateEditableTextWidget::OnBeginTextEdit(const FText & InText)
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564304"></a>

## ISlateEditableTextWidget::OnTextChanged

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 277 · prototype

```
void ISlateEditableTextWidget::OnTextChanged(const FText & InText)
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564305"></a>

## ISlateEditableTextWidget::OnTextCommitted

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 280 · prototype

```
void ISlateEditableTextWidget::OnTextCommitted(const FText & InText,const ETextCommit::Type InTextAction)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564306"></a>

## ISlateEditableTextWidget::OnCursorMoved

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 283 · prototype

```
void ISlateEditableTextWidget::OnCursorMoved(const FTextLocation & InLocation)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564307"></a>

## ISlateEditableTextWidget::UpdateAndClampHorizontalScrollBar

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 286 · prototype

```
float ISlateEditableTextWidget::UpdateAndClampHorizontalScrollBar(const float InViewOffset,const float InViewFraction,const EVisibility InVisiblityOverride)
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564308"></a>

## ISlateEditableTextWidget::UpdateAndClampVerticalScrollBar

Source/Runtime/Slate/Public/Widgets/Text/ISlateEditableTextWidget.h, строка 289 · prototype

```
float ISlateEditableTextWidget::UpdateAndClampVerticalScrollBar(const float InViewOffset,const float InViewFraction,const EVisibility InVisiblityOverride)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564309"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 29 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1564310"></a>

## SInlineEditableTextBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 39 · function

```
SInlineEditableTextBlock,SCompoundWidget, SInlineEditableTextBlock::SLATE_BEGIN_ARGS(SInlineEditableTextBlock)
```

AST · строки 39–61

```
40 Инициализирует — : _Text() , _HintText() , _Style( &FCoreStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("InlineEditableTextBlockStyle") ) , _Font() , _ColorAndOpacity() , _ShadowOffset() , _ShadowColorAndOpacity() , _HighlightText() , _WrapTextAt(0.0f) , _AutoWrapNonEditText(false) , _AutoWrapMultilineEditText(false) , _Justification(ETextJustify::Left) , _MaximumLength(-1) , _LineBreakPolicy() , _IsReadOnly(false) , _MultiLine(false) , _DoubleSelectDelay(0.5f) , _DelayedLeftClickEntersEditMode(true) , _ModiferKeyForNewLine(EModifierKey::None) , _OverflowPolicy()
60 Пустое тело функции.
```

<a id="sym-1564311"></a>

## SInlineEditableTextBlock::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 64 · prototype

```
SInlineEditableTextBlock::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text displayed in this text block
```

<a id="sym-1564312"></a>

## SInlineEditableTextBlock::~SInlineEditableTextBlock

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 146 · prototype

```
SInlineEditableTextBlock::~SInlineEditableTextBlock()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558690)

<a id="sym-1564313"></a>

## SInlineEditableTextBlock::Construct

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 154 · prototype

```
void SInlineEditableTextBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558688)

Комментарий исходника

```
Construct this widget.  Called by the SNew() Slate macro.

@param	InArgs				Declaration used by the SNew() macro to construct this widget
@param	InViewModel			The UI logic not specific to slate
```

<a id="sym-1564314"></a>

## SInlineEditableTextBlock::OnPaint

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 156 · prototype

```
int32 SInlineEditableTextBlock::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558689)

<a id="sym-1564315"></a>

## SInlineEditableTextBlock::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 163 · prototype

```
bool SInlineEditableTextBlock::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558692)

Комментарий исходника

```
See SWidget::SupportsKeyboardFocus().

@return  This widget can gain focus if IsSelected is not bound.
```

<a id="sym-1564316"></a>

## SInlineEditableTextBlock::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 165 · prototype

```
FReply SInlineEditableTextBlock::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558709)

<a id="sym-1564317"></a>

## SInlineEditableTextBlock::OnDragOver

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 167 · prototype

```
FReply SInlineEditableTextBlock::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558710)

<a id="sym-1564318"></a>

## SInlineEditableTextBlock::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 169 · prototype

```
FReply SInlineEditableTextBlock::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558711)

<a id="sym-1564319"></a>

## SInlineEditableTextBlock::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 171 · prototype

```
FReply SInlineEditableTextBlock::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558713)

<a id="sym-1564320"></a>

## SInlineEditableTextBlock::EnterEditingMode

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 174 · prototype

```
void SInlineEditableTextBlock::EnterEditingMode()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558693)

Комментарий исходника

```
Switches the widget to editing mode
```

<a id="sym-1564321"></a>

## SInlineEditableTextBlock::ExitEditingMode

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 177 · prototype

```
void SInlineEditableTextBlock::ExitEditingMode()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558694)

Комментарий исходника

```
Switches the widget to label mode.
```

<a id="sym-1564322"></a>

## SInlineEditableTextBlock::IsInEditMode

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 180 · prototype

```
bool SInlineEditableTextBlock::IsInEditMode() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558695)

Комментарий исходника

```
Checks if the widget is in edit mode
```

<a id="sym-1564323"></a>

## SInlineEditableTextBlock::SetReadOnly

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 182 · prototype

```
void SInlineEditableTextBlock::SetReadOnly(const TAttribute<bool> & bInIsReadOnly)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558696)

<a id="sym-1564324"></a>

## SInlineEditableTextBlock::SetMaximumLength

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 189 · prototype

```
void SInlineEditableTextBlock::SetMaximumLength(TAttribute<int32> InMaximumLength)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558697)

Комментарий исходника

```
Sets the maximum text length that will be accepted by the widget

@param  InMaximumLength		Length to check for. Only values superior to 0 will be taken into account, otherwise no length check will occur.
```

<a id="sym-1564325"></a>

## SInlineEditableTextBlock::GetMaximumLengthAttribute

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 190 · function

```
TSlateAttributeRef<int32> SInlineEditableTextBlock::GetMaximumLengthAttribute() const
```

AST · строки 190–193

```
192 Возвращает TSlateAttributeRef<int32>{SharedThis(this), MaximumLengthAttribute}
```

<a id="sym-1564326"></a>

## SInlineEditableTextBlock::SetText

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 195 · prototype

```
void SInlineEditableTextBlock::SetText(const TAttribute<FText> & InText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558698)

<a id="sym-1564327"></a>

## SInlineEditableTextBlock::SetText

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 196 · prototype

```
void SInlineEditableTextBlock::SetText(const FString & InText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558699)

<a id="sym-1564328"></a>

## SInlineEditableTextBlock::GetText

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 199 · prototype

```
FText SInlineEditableTextBlock::GetText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558700)

Комментарий исходника

```
Return the current text
```

<a id="sym-1564329"></a>

## SInlineEditableTextBlock::SetHintText

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 201 · prototype

```
void SInlineEditableTextBlock::SetHintText(const TAttribute<FText> & InHintText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558718)

<a id="sym-1564330"></a>

## SInlineEditableTextBlock::SetHighlightText

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 203 · prototype

```
void SInlineEditableTextBlock::SetHighlightText(const TAttribute<FText> & InText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558701)

<a id="sym-1564331"></a>

## SInlineEditableTextBlock::SetWrapTextAt

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 206 · prototype

```
void SInlineEditableTextBlock::SetWrapTextAt(const TAttribute<float> & InWrapTextAt)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558702)

Комментарий исходника

```
Sets the wrap text at attribute.  See WrapTextAt attribute
```

<a id="sym-1564332"></a>

## SInlineEditableTextBlock::SetOverflowPolicy

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 209 · prototype

```
void SInlineEditableTextBlock::SetOverflowPolicy(TOptional<ETextOverflowPolicy> InOverflowPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558703)

Комментарий исходника

```
Sets the overflow policy for this text block
```

<a id="sym-1564333"></a>

## SInlineEditableTextBlock::SetOnTextCommitted

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 211 · prototype

```
void SInlineEditableTextBlock::SetOnTextCommitted(FOnTextCommitted InOnTextCommitted)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558704)

<a id="sym-1564334"></a>

## SInlineEditableTextBlock::SetOnEnterEditingMode

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 213 · prototype

```
void SInlineEditableTextBlock::SetOnEnterEditingMode(FSimpleDelegate InOnEnterEditingMode)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558705)

<a id="sym-1564335"></a>

## SInlineEditableTextBlock::SetOnExitEditingMode

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 215 · prototype

```
void SInlineEditableTextBlock::SetOnExitEditingMode(FSimpleDelegate InOnExitEditingMode)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558706)

<a id="sym-1564336"></a>

## SInlineEditableTextBlock::SetOnExitEditingMode

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 217 · prototype

```
void SInlineEditableTextBlock::SetOnExitEditingMode(FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558707)

<a id="sym-1564337"></a>

## SInlineEditableTextBlock::SetOnVerifyTextChanged

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 219 · prototype

```
void SInlineEditableTextBlock::SetOnVerifyTextChanged(FOnVerifyTextChanged InOnVerifyTextChanged)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558708)

<a id="sym-1564338"></a>

## SInlineEditableTextBlock::OnTextChanged

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 223 · prototype

```
void SInlineEditableTextBlock::OnTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558714)

Комментарий исходника

```
Callback for the text box's OnTextChanged event
```

<a id="sym-1564339"></a>

## SInlineEditableTextBlock::IsTextAllowed

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 226 · prototype

```
bool SInlineEditableTextBlock::IsTextAllowed(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558715)

Комментарий исходника

```
Validate the given text by verifying its length and by calling OnVerifyTextChanged if bound.
```

<a id="sym-1564340"></a>

## SInlineEditableTextBlock::OnTextBoxCommitted

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 229 · prototype

```
void SInlineEditableTextBlock::OnTextBoxCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558716)

Комментарий исходника

```
Callback when the text box is committed, switches back to label mode.
```

<a id="sym-1564341"></a>

## SInlineEditableTextBlock::CancelEditMode

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 232 · prototype

```
void SInlineEditableTextBlock::CancelEditMode()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558691)

Комментарий исходника

```
Cancels the edit mode and switches back to label mode
```

<a id="sym-1564342"></a>

## SInlineEditableTextBlock::GetEditableTextWidget

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 284 · prototype

```
TSharedPtr<SWidget> SInlineEditableTextBlock::GetEditableTextWidget() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558717)

Комментарий исходника

```
Get editable text widget
```

<a id="sym-1564343"></a>

## SInlineEditableTextBlock::SetEditableText

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 287 · prototype

```
void SInlineEditableTextBlock::SetEditableText(const TAttribute<FText> & InNewText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558719)

Комментарий исходника

```
Set editable text
```

<a id="sym-1564344"></a>

## SInlineEditableTextBlock::GetEditableText

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 289 · prototype

```
FText SInlineEditableTextBlock::GetEditableText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558720)

<a id="sym-1564345"></a>

## SInlineEditableTextBlock::SetTextBoxError

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 292 · prototype

```
void SInlineEditableTextBlock::SetTextBoxError(const FText & ErrorText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558721)

Комментарий исходника

```
Set textbox error
```

<a id="sym-1564346"></a>

## SInlineEditableTextBlock::HasTextBoxError

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 293 · prototype

```
bool SInlineEditableTextBlock::HasTextBoxError() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558722)

<a id="sym-1564347"></a>

## SInlineEditableTextBlock::TriggerEditMode

Source/Runtime/Slate/Public/Widgets/Text/SInlineEditableTextBlock.h, строка 296 · prototype

```
EActiveTimerReturnType SInlineEditableTextBlock::TriggerEditMode(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558712)

Комментарий исходника

```
Active timer to trigger entry into edit mode after a delay
```

<a id="sym-1564348"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 44 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-1564349"></a>

## SMultiLineEditableText::FScopedEditableTextTransaction::FScopedEditableTextTransaction

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 57 · function

```
SMultiLineEditableText::FScopedEditableTextTransaction::FScopedEditableTextTransaction(TSharedPtr<SMultiLineEditableText> InText)
```

AST · строки 57–61

```
58 Инициализирует — : Text(MoveTemp(InText))
60 Вызывает Text->BeginEditTransaction()
```

<a id="sym-1564350"></a>

## SMultiLineEditableText::FScopedEditableTextTransaction::~FScopedEditableTextTransaction

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 63 · function

```
SMultiLineEditableText::FScopedEditableTextTransaction::~FScopedEditableTextTransaction()
```

Передаёт управление Text->EndEditTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает Text->EndEditTransaction()
```

<a id="sym-1564351"></a>

## SMultiLineEditableText::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 73 · prototype

```
SMultiLineEditableText::DECLARE_DELEGATE_OneParam(FOnCursorMoved,const FTextLocation &)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCursorMoved,const FTextLocation &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1564352"></a>

## SMultiLineEditableText::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 75 · function

```
SMultiLineEditableText::SLATE_BEGIN_ARGS(SMultiLineEditableText)
```

AST · строки 75–110

```
76 Инициализирует — : _Text() , _HintText() , _SearchText() , _Marshaller() , _WrapTextAt( 0.0f ) , _AutoWrapText(false) , _WrappingPolicy(ETextWrappingPolicy::DefaultWrapping) , _TextStyle( &FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "NormalText" ) ) , _Font() , _Margin( FMargin() ) , _LineHeightPercentage( 1.0f ) , _ApplyLineHeightToBottomLine( true ) , _Justification( ETextJustify::Left ) , _OnTextChanged() , _OnTextCommitted() , _AllowMultiLine(true) , _SelectAllTextWhenFocused(false) , _SelectWordOnMouseDoubleClick(true) , _ClearTextSelectionOnFocusLoss(true) , _RevertTextOnEscape(false) , _ClearKeyboardFocusOnCommit(true) , _AllowContextMenu(true) , _OnCursorMoved() , _ContextMenuExtender() , _ModiferKeyForNewLine(EModifierKey::None) , _VirtualKeyboardOptions( FVirtualKeyboardOptions() ) , _VirtualKeyboardTrigger(EVirtualKeyboardTrigger::OnFocusByPointer) , _VirtualKeyboardDismissAction(EVirtualKeyboardDismissAction::TextChangeOnDismiss) , _TextShapingMethod() , _TextFlowDirection() , _OverflowPolicy() , _FontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy::DoNotPaint)
109 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1564353"></a>

## SMultiLineEditableText::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 113 · prototype

```
SMultiLineEditableText::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The initial text that will appear in the widget.
```

<a id="sym-1564354"></a>

## SMultiLineEditableText::Construct

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 254 · prototype

```
void SMultiLineEditableText::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558726)

<a id="sym-1564355"></a>

## SMultiLineEditableText::SetText

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 259 · prototype

```
void SMultiLineEditableText::SetText(TAttribute<FText> InText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558730)

Комментарий исходника

```
Sets the text for this text block
```

<a id="sym-1564356"></a>

## SMultiLineEditableText::GetText

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 266 · prototype

```
FText SMultiLineEditableText::GetText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558732)

Комментарий исходника

```
Returns the text string

@return  Text string
```

<a id="sym-1564357"></a>

## SMultiLineEditableText::GetPlainText

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 272 · prototype

```
FText SMultiLineEditableText::GetPlainText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558733)

Комментарий исходника

```
Returns the plain text string without richtext formatting
@return  Text string
```

<a id="sym-1564358"></a>

## SMultiLineEditableText::GetCurrentTextLine

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 279 · prototype

```
void SMultiLineEditableText::GetCurrentTextLine(FString & OutTextLine) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558728)

Комментарий исходника

```
Fill OutTextLine with the text line where the current cursor location is at

@param OutTextLine   FString of the line
```

<a id="sym-1564359"></a>

## SMultiLineEditableText::GetTextLine

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 287 · prototype

```
void SMultiLineEditableText::GetTextLine(const int32 InLineIndex,FString & OutTextLine) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558729)

Комментарий исходника

```
Fill OutTextLine with the text line at the specified index

@param InLineIndex   Index of the line
@param OutTextLine   FString of the line
```

<a id="sym-1564360"></a>

## SMultiLineEditableText::SetHintText

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 292 · prototype

```
void SMultiLineEditableText::SetHintText(TAttribute<FText> InHintText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558734)

Комментарий исходника

```
Sets the text that appears when there is no text in the text box
```

<a id="sym-1564361"></a>

## SMultiLineEditableText::GetHintText

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 295 · prototype

```
FText SMultiLineEditableText::GetHintText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558735)

Комментарий исходника

```
Get the text that appears when there is no text in the text box
```

<a id="sym-1564362"></a>

## SMultiLineEditableText::SetSearchText

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 298 · prototype

```
void SMultiLineEditableText::SetSearchText(TAttribute<FText> InSearchText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558736)

Комментарий исходника

```
Set the text that is currently being searched for (if any)
```

<a id="sym-1564363"></a>

## SMultiLineEditableText::GetSearchText

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 301 · prototype

```
FText SMultiLineEditableText::GetSearchText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558737)

Комментарий исходника

```
Get the text that is currently being searched for (if any)
```

<a id="sym-1564364"></a>

## SMultiLineEditableText::GetSearchResultIndex

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 304 · prototype

```
int32 SMultiLineEditableText::GetSearchResultIndex() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558738)

Комментарий исходника

```
Get the index of the search result (0 if none)
```

<a id="sym-1564365"></a>

## SMultiLineEditableText::GetNumSearchResults

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 307 · prototype

```
int32 SMultiLineEditableText::GetNumSearchResults() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558739)

Комментарий исходника

```
Get the total number of search results (0 if none)
```

<a id="sym-1564366"></a>

## SMultiLineEditableText::SetTextStyle

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 310 · prototype

```
void SMultiLineEditableText::SetTextStyle(const FTextBlockStyle * InTextStyle)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558740)

Комментарий исходника

```
See attribute TextStyle
```

<a id="sym-1564367"></a>

## SMultiLineEditableText::SetFont

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 313 · prototype

```
void SMultiLineEditableText::SetFont(TAttribute<FSlateFontInfo> InNewFont)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558741)

Комментарий исходника

```
See attribute Font
```

<a id="sym-1564368"></a>

## SMultiLineEditableText::GetFont

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 314 · prototype

```
FSlateFontInfo SMultiLineEditableText::GetFont() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558742)

<a id="sym-1564369"></a>

## SMultiLineEditableText::SetTextShapingMethod

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 317 · prototype

```
void SMultiLineEditableText::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558743)

Комментарий исходника

```
See TextShapingMethod attribute
```

<a id="sym-1564370"></a>

## SMultiLineEditableText::SetTextFlowDirection

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 320 · prototype

```
void SMultiLineEditableText::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558744)

Комментарий исходника

```
See TextFlowDirection attribute
```

<a id="sym-1564371"></a>

## SMultiLineEditableText::SetWrapTextAt

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 323 · prototype

```
void SMultiLineEditableText::SetWrapTextAt(TAttribute<float> InWrapTextAt)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558745)

Комментарий исходника

```
See WrapTextAt attribute
```

<a id="sym-1564372"></a>

## SMultiLineEditableText::SetAutoWrapText

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 326 · prototype

```
void SMultiLineEditableText::SetAutoWrapText(TAttribute<bool> InAutoWrapText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558746)

Комментарий исходника

```
See AutoWrapText attribute
```

<a id="sym-1564373"></a>

## SMultiLineEditableText::SetWrappingPolicy

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 329 · prototype

```
void SMultiLineEditableText::SetWrappingPolicy(TAttribute<ETextWrappingPolicy> InWrappingPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558747)

Комментарий исходника

```
Set WrappingPolicy attribute
```

<a id="sym-1564374"></a>

## SMultiLineEditableText::SetLineHeightPercentage

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 332 · prototype

```
void SMultiLineEditableText::SetLineHeightPercentage(TAttribute<float> InLineHeightPercentage)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558748)

Комментарий исходника

```
See LineHeightPercentage attribute
```

<a id="sym-1564375"></a>

## SMultiLineEditableText::SetApplyLineHeightToBottomLine

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 335 · prototype

```
void SMultiLineEditableText::SetApplyLineHeightToBottomLine(TAttribute<bool> InApplyLineHeightToBottomLine)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558749)

Комментарий исходника

```
See ApplyLineHeightToBottomLine attribute
```

<a id="sym-1564376"></a>

## SMultiLineEditableText::SetMargin

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 338 · prototype

```
void SMultiLineEditableText::SetMargin(TAttribute<FMargin> InMargin)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558750)

Комментарий исходника

```
See Margin attribute
```

<a id="sym-1564377"></a>

## SMultiLineEditableText::SetJustification

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 341 · prototype

```
void SMultiLineEditableText::SetJustification(TAttribute<ETextJustify::Type> InJustification)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558751)

Комментарий исходника

```
See Justification attribute
```

<a id="sym-1564378"></a>

## SMultiLineEditableText::SetOverflowPolicy

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 344 · prototype

```
void SMultiLineEditableText::SetOverflowPolicy(const TOptional<ETextOverflowPolicy> & InOverflowPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558752)

Комментарий исходника

```
Sets the overflow policy for this text block
```

<a id="sym-1564379"></a>

## SMultiLineEditableText::SetAllowContextMenu

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 347 · prototype

```
void SMultiLineEditableText::SetAllowContextMenu(TAttribute<bool> InAllowContextMenu)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558753)

Комментарий исходника

```
See the AllowContextMenu attribute
```

<a id="sym-1564380"></a>

## SMultiLineEditableText::SetVirtualKeyboardDismissAction

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 350 · prototype

```
void SMultiLineEditableText::SetVirtualKeyboardDismissAction(TAttribute<EVirtualKeyboardDismissAction> InVirtualKeyboardDismissAction)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558754)

Комментарий исходника

```
Set the VirtualKeyboardDismissAction attribute
```

<a id="sym-1564381"></a>

## SMultiLineEditableText::SetSelectWordOnMouseDoubleClick

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 357 · prototype

```
void SMultiLineEditableText::SetSelectWordOnMouseDoubleClick(TAttribute<bool> InSelectWordOnMouseDoubleClick)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558757)

Комментарий исходника

```
Sets whether to select word on the mouse double click

@param  InSelectWordOnMouseDoubleClick		Select word on the mouse double click
```

<a id="sym-1564382"></a>

## SMultiLineEditableText::SetIsReadOnly

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 360 · prototype

```
void SMultiLineEditableText::SetIsReadOnly(TAttribute<bool> InIsReadOnly)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558755)

Комментарий исходника

```
Sets the ReadOnly attribute
```

<a id="sym-1564383"></a>

## SMultiLineEditableText::GetTextLineCount

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 364 · function

```
int32 SMultiLineEditableText::GetTextLineCount()
```

AST · строки 364–367

```
366 Возвращает const_cast<const SMultiLineEditableText*>(this)->GetTextLineCount()
```

<a id="sym-1564384"></a>

## SMultiLineEditableText::GetTextLineCount

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 369 · prototype

```
int32 SMultiLineEditableText::GetTextLineCount() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558731)

Комментарий исходника

```
Get the number of Text Lines
```

<a id="sym-1564385"></a>

## SMultiLineEditableText::SetSelectAllTextWhenFocused

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 376 · prototype

```
void SMultiLineEditableText::SetSelectAllTextWhenFocused(TAttribute<bool> InSelectAllTextWhenFocused)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558756)

Комментарий исходника

```
Sets whether to select all text when the user clicks to give focus on the widget

@param  InSelectAllTextWhenFocused	Select all text when the user clicks?
```

<a id="sym-1564386"></a>

## SMultiLineEditableText::SetClearTextSelectionOnFocusLoss

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 383 · prototype

```
void SMultiLineEditableText::SetClearTextSelectionOnFocusLoss(TAttribute<bool> InClearTextSelectionOnFocusLoss)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558758)

Комментарий исходника

```
Sets whether to clear text selection when focus is lost

@param  InClearTextSelectionOnFocusLoss	Clear text selection when focus is lost?
```

<a id="sym-1564387"></a>

## SMultiLineEditableText::SetRevertTextOnEscape

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 390 · prototype

```
void SMultiLineEditableText::SetRevertTextOnEscape(TAttribute<bool> InRevertTextOnEscape)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558759)

Комментарий исходника

```
Sets whether to allow the user to back out of changes when they press the escape key

@param  InRevertTextOnEscape			Allow the user to back out of changes?
```

<a id="sym-1564388"></a>

## SMultiLineEditableText::SetClearKeyboardFocusOnCommit

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 397 · prototype

```
void SMultiLineEditableText::SetClearKeyboardFocusOnCommit(TAttribute<bool> InClearKeyboardFocusOnCommit)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558760)

Комментарий исходника

```
Sets whether to clear keyboard focus when pressing enter to commit changes

@param  InClearKeyboardFocusOnCommit		Clear keyboard focus when pressing enter?
```

<a id="sym-1564389"></a>

## SMultiLineEditableText::AnyTextSelected

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 400 · prototype

```
bool SMultiLineEditableText::AnyTextSelected() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558797)

Комментарий исходника

```
Query to see if any text is selected within the document
```

<a id="sym-1564390"></a>

## SMultiLineEditableText::SelectAllText

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 403 · prototype

```
void SMultiLineEditableText::SelectAllText()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558798)

Комментарий исходника

```
Select all the text in the document
```

<a id="sym-1564391"></a>

## SMultiLineEditableText::SelectText

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 406 · prototype

```
void SMultiLineEditableText::SelectText(const FTextLocation & InSelectionStart,const FTextLocation & InCursorLocation)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558799)

Комментарий исходника

```
Select a block of text
```

<a id="sym-1564392"></a>

## SMultiLineEditableText::ClearSelection

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 409 · prototype

```
void SMultiLineEditableText::ClearSelection()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558800)

Комментарий исходника

```
Clear the active text selection
```

<a id="sym-1564393"></a>

## SMultiLineEditableText::GetSelectedText

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 412 · prototype

```
FText SMultiLineEditableText::GetSelectedText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558801)

Комментарий исходника

```
Get the currently selected text
```

<a id="sym-1564394"></a>

## SMultiLineEditableText::GetSelection

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 415 · prototype

```
FTextSelection SMultiLineEditableText::GetSelection() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558802)

Комментарий исходника

```
Get the current selection
```

<a id="sym-1564395"></a>

## SMultiLineEditableText::DeleteSelectedText

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 418 · prototype

```
void SMultiLineEditableText::DeleteSelectedText()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558803)

Комментарий исходника

```
Delete any currently selected text
```

<a id="sym-1564396"></a>

## SMultiLineEditableText::InsertTextAtCursor

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 421 · prototype

```
void SMultiLineEditableText::InsertTextAtCursor(const FText & InText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558804)

Комментарий исходника

```
Insert the given text at the current cursor position, correctly taking into account new line characters
```

<a id="sym-1564397"></a>

## SMultiLineEditableText::InsertTextAtCursor

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 422 · prototype

```
void SMultiLineEditableText::InsertTextAtCursor(const FString & InString)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558805)

<a id="sym-1564398"></a>

## SMultiLineEditableText::InsertRunAtCursor

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 425 · prototype

```
void SMultiLineEditableText::InsertRunAtCursor(TSharedRef<IRun> InRun)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558806)

Комментарий исходника

```
Insert the given run at the current cursor position
```

<a id="sym-1564399"></a>

## SMultiLineEditableText::GoTo

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 428 · prototype

```
void SMultiLineEditableText::GoTo(const FTextLocation & NewLocation)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558807)

Комментарий исходника

```
Move the cursor to the given location in the document (will also scroll to this point)
```

<a id="sym-1564400"></a>

## SMultiLineEditableText::GoTo

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 431 · prototype

```
void SMultiLineEditableText::GoTo(const ETextLocation NewLocation)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558808)

Комментарий исходника

```
Move the cursor specified location
```

<a id="sym-1564401"></a>

## SMultiLineEditableText::ScrollTo

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 434 · prototype

```
void SMultiLineEditableText::ScrollTo(const FTextLocation & NewLocation)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558809)

Комментарий исходника

```
Scroll to the given location in the document (without moving the cursor)
```

<a id="sym-1564402"></a>

## SMultiLineEditableText::ScrollTo

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 437 · prototype

```
void SMultiLineEditableText::ScrollTo(const ETextLocation NewLocation)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558810)

Комментарий исходника

```
Scroll to the given location in the document (without moving the cursor)
```

<a id="sym-1564403"></a>

## SMultiLineEditableText::ApplyToSelection

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 440 · prototype

```
void SMultiLineEditableText::ApplyToSelection(const FRunInfo & InRunInfo,const FTextBlockStyle & InStyle)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558811)

Комментарий исходника

```
Apply the given style to the currently selected text (or insert a new run at the current cursor position if no text is selected)
```

<a id="sym-1564404"></a>

## SMultiLineEditableText::BeginSearch

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 443 · prototype

```
void SMultiLineEditableText::BeginSearch(const FText & InSearchText,const ESearchCase::Type InSearchCase=ESearchCase::IgnoreCase,const bool InReverse=false)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558812)

Комментарий исходника

```
Begin a new text search (this is called automatically when the bound search text changes)
```

<a id="sym-1564405"></a>

## SMultiLineEditableText::AdvanceSearch

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 446 · prototype

```
void SMultiLineEditableText::AdvanceSearch(const bool InReverse=false)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558813)

Комментарий исходника

```
Advance the current search to the next match (does nothing if not currently searching)
```

<a id="sym-1564406"></a>

## SMultiLineEditableText::GetRunUnderCursor

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 449 · prototype

```
TSharedPtr<const IRun> SMultiLineEditableText::GetRunUnderCursor() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558814)

Комментарий исходника

```
Get the run currently under the cursor, or null if there is no run currently under the cursor
```

<a id="sym-1564407"></a>

## SMultiLineEditableText::GetSelectedRuns

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 452 · prototype

```
TArray<TSharedRef<const IRun>> SMultiLineEditableText::GetSelectedRuns() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558815)

Комментарий исходника

```
Get the runs that are currently selected, some of which may be only partially selected
```

<a id="sym-1564408"></a>

## SMultiLineEditableText::GetCursorLocation

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 455 · prototype

```
FTextLocation SMultiLineEditableText::GetCursorLocation() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558816)

Комментарий исходника

```
Get the interaction position of the cursor (where to insert, delete, etc, text from/to)
```

<a id="sym-1564409"></a>

## SMultiLineEditableText::GetCharacterAt

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 458 · prototype

```
TCHAR SMultiLineEditableText::GetCharacterAt(const FTextLocation & Location) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558817)

Комментарий исходника

```
Get the character at Location
```

<a id="sym-1564410"></a>

## SMultiLineEditableText::GetHScrollBar

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 461 · prototype

```
TSharedPtr<const SScrollBar> SMultiLineEditableText::GetHScrollBar() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558818)

Комментарий исходника

```
Get the horizontal scroll bar widget
```

<a id="sym-1564411"></a>

## SMultiLineEditableText::GetVScrollBar

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 464 · prototype

```
TSharedPtr<const SScrollBar> SMultiLineEditableText::GetVScrollBar() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558819)

Комментарий исходника

```
Get the vertical scroll bar widget
```

<a id="sym-1564412"></a>

## SMultiLineEditableText::Refresh

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 467 · prototype

```
void SMultiLineEditableText::Refresh()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558820)

Комментарий исходника

```
Refresh this editable text immediately, rather than wait for the usual caching mechanisms to take effect on the text Tick
```

<a id="sym-1564413"></a>

## SMultiLineEditableText::SetOnKeyCharHandler

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 474 · function

```
void SMultiLineEditableText::SetOnKeyCharHandler(FOnKeyChar InOnKeyCharHandler)
```

AST · строки 474–477

```
476 Записывает в OnKeyCharHandler значение MoveTemp(InOnKeyCharHandler)
```

<a id="sym-1564414"></a>

## SMultiLineEditableText::SetOnKeyDownHandler

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 484 · function

```
void SMultiLineEditableText::SetOnKeyDownHandler(FOnKeyDown InOnKeyDownHandler)
```

AST · строки 484–487

```
486 Записывает в OnKeyDownHandler значение MoveTemp(InOnKeyDownHandler)
```

<a id="sym-1564415"></a>

## SMultiLineEditableText::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 490 · prototype

```
void SMultiLineEditableText::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558761)

Комментарий исходника

```
Sets the paint policy to use for text if the font faces are still async loading.
```

<a id="sym-1564416"></a>

## SMultiLineEditableText::ForceScroll

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 494 · prototype

```
void SMultiLineEditableText::ForceScroll(int32 UserIndex,float ScrollAxisMagnitude)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558821)

Комментарий исходника

```
Force a single scroll operation.
```

<a id="sym-1564417"></a>

## SMultiLineEditableText::SynchronizeTextStyle

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 498 · prototype

```
void SMultiLineEditableText::SynchronizeTextStyle()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558822)

Комментарий исходника

```
Synchronize the text style currently set (including from overrides) and update the text layout if required
```

<a id="sym-1564418"></a>

## SMultiLineEditableText::Tick

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 502 · prototype

```
void SMultiLineEditableText::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558823)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1564419"></a>

## SMultiLineEditableText::OnPaint

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 503 · prototype

```
int32 SMultiLineEditableText::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558824)

<a id="sym-1564420"></a>

## SMultiLineEditableText::CacheDesiredSize

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 504 · prototype

```
void SMultiLineEditableText::CacheDesiredSize(float LayoutScaleMultiplier)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558825)

<a id="sym-1564421"></a>

## SMultiLineEditableText::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 505 · prototype

```
FVector2D SMultiLineEditableText::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558826)

<a id="sym-1564422"></a>

## SMultiLineEditableText::GetChildren

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 506 · prototype

```
FChildren * SMultiLineEditableText::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558827)

<a id="sym-1564423"></a>

## SMultiLineEditableText::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 507 · prototype

```
void SMultiLineEditableText::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558828)

<a id="sym-1564424"></a>

## SMultiLineEditableText::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 508 · prototype

```
bool SMultiLineEditableText::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558829)

<a id="sym-1564425"></a>

## SMultiLineEditableText::OnKeyChar

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 509 · prototype

```
FReply SMultiLineEditableText::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558830)

<a id="sym-1564426"></a>

## SMultiLineEditableText::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 510 · prototype

```
FReply SMultiLineEditableText::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558831)

<a id="sym-1564427"></a>

## SMultiLineEditableText::OnKeyUp

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 511 · prototype

```
FReply SMultiLineEditableText::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558832)

<a id="sym-1564428"></a>

## SMultiLineEditableText::OnFocusReceived

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 512 · prototype

```
FReply SMultiLineEditableText::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558795)

<a id="sym-1564429"></a>

## SMultiLineEditableText::OnFocusLost

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 513 · prototype

```
void SMultiLineEditableText::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558796)

<a id="sym-1564430"></a>

## SMultiLineEditableText::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 514 · prototype

```
FReply SMultiLineEditableText::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558833)

<a id="sym-1564431"></a>

## SMultiLineEditableText::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 515 · prototype

```
FReply SMultiLineEditableText::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558834)

<a id="sym-1564432"></a>

## SMultiLineEditableText::OnMouseMove

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 516 · prototype

```
FReply SMultiLineEditableText::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558835)

<a id="sym-1564433"></a>

## SMultiLineEditableText::OnMouseWheel

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 517 · prototype

```
FReply SMultiLineEditableText::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558836)

<a id="sym-1564434"></a>

## SMultiLineEditableText::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 518 · prototype

```
FReply SMultiLineEditableText::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558837)

<a id="sym-1564435"></a>

## SMultiLineEditableText::OnCursorQuery

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 519 · prototype

```
FCursorReply SMultiLineEditableText::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558838)

<a id="sym-1564436"></a>

## SMultiLineEditableText::IsInteractable

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 520 · prototype

```
bool SMultiLineEditableText::IsInteractable() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558839)

<a id="sym-1564437"></a>

## SMultiLineEditableText::ComputeVolatility

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 521 · prototype

```
bool SMultiLineEditableText::ComputeVolatility() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558840)

<a id="sym-1564438"></a>

## SMultiLineEditableText::OnHScrollBarMoved

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 525 · prototype

```
void SMultiLineEditableText::OnHScrollBarMoved(const float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558762)

<a id="sym-1564439"></a>

## SMultiLineEditableText::OnVScrollBarMoved

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 526 · prototype

```
void SMultiLineEditableText::OnVScrollBarMoved(const float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558763)

<a id="sym-1564440"></a>

## SMultiLineEditableText::IsRightClickScrolling

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 529 · prototype

```
bool SMultiLineEditableText::IsRightClickScrolling() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558841)

Комментарий исходника

```
Return whether a RMB+Drag scroll operation is taking place
```

<a id="sym-1564441"></a>

## SMultiLineEditableText::IsWidgetConstructed

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 533 · prototype

```
bool SMultiLineEditableText::IsWidgetConstructed() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558764)

Комментарий исходника

```
~ Begin ISlateEditableTextWidget Interface
```

<a id="sym-1564442"></a>

## SMultiLineEditableText::IsTextReadOnly

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 534 · prototype

```
bool SMultiLineEditableText::IsTextReadOnly() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558765)

<a id="sym-1564443"></a>

## SMultiLineEditableText::IsTextPassword

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 535 · prototype

```
bool SMultiLineEditableText::IsTextPassword() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558766)

<a id="sym-1564444"></a>

## SMultiLineEditableText::IsMultiLineTextEdit

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 536 · prototype

```
bool SMultiLineEditableText::IsMultiLineTextEdit() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558767)

<a id="sym-1564445"></a>

## SMultiLineEditableText::IsIntegratedKeyboardEnabled

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 537 · prototype

```
bool SMultiLineEditableText::IsIntegratedKeyboardEnabled() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558768)

<a id="sym-1564446"></a>

## SMultiLineEditableText::ShouldJumpCursorToEndWhenFocused

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 542 · prototype

```
bool SMultiLineEditableText::ShouldJumpCursorToEndWhenFocused() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558769)

Комментарий исходника

```
~ Begin ISlateEditableTextWidget Interface
```

<a id="sym-1564447"></a>

## SMultiLineEditableText::ShouldSelectAllTextWhenFocused

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 543 · prototype

```
bool SMultiLineEditableText::ShouldSelectAllTextWhenFocused() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558770)

<a id="sym-1564448"></a>

## SMultiLineEditableText::ShouldClearTextSelectionOnFocusLoss

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 544 · prototype

```
bool SMultiLineEditableText::ShouldClearTextSelectionOnFocusLoss() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558771)

<a id="sym-1564449"></a>

## SMultiLineEditableText::ShouldRevertTextOnEscape

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 545 · prototype

```
bool SMultiLineEditableText::ShouldRevertTextOnEscape() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558772)

<a id="sym-1564450"></a>

## SMultiLineEditableText::ShouldClearKeyboardFocusOnCommit

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 546 · prototype

```
bool SMultiLineEditableText::ShouldClearKeyboardFocusOnCommit() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558773)

<a id="sym-1564451"></a>

## SMultiLineEditableText::ShouldSelectAllTextOnCommit

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 547 · prototype

```
bool SMultiLineEditableText::ShouldSelectAllTextOnCommit() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558774)

<a id="sym-1564452"></a>

## SMultiLineEditableText::ShouldSelectWordOnMouseDoubleClick

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 548 · prototype

```
bool SMultiLineEditableText::ShouldSelectWordOnMouseDoubleClick() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558775)

<a id="sym-1564453"></a>

## SMultiLineEditableText::CanInsertCarriageReturn

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 549 · prototype

```
bool SMultiLineEditableText::CanInsertCarriageReturn() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558776)

<a id="sym-1564454"></a>

## SMultiLineEditableText::CanTypeCharacter

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 550 · prototype

```
bool SMultiLineEditableText::CanTypeCharacter(const TCHAR InChar) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558777)

<a id="sym-1564455"></a>

## SMultiLineEditableText::EnsureActiveTick

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 551 · prototype

```
void SMultiLineEditableText::EnsureActiveTick()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558778)

<a id="sym-1564456"></a>

## SMultiLineEditableText::GetVirtualKeyboardType

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 552 · prototype

```
EKeyboardType SMultiLineEditableText::GetVirtualKeyboardType() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558780)

<a id="sym-1564457"></a>

## SMultiLineEditableText::GetVirtualKeyboardOptions

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 553 · prototype

```
FVirtualKeyboardOptions SMultiLineEditableText::GetVirtualKeyboardOptions() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558781)

<a id="sym-1564458"></a>

## SMultiLineEditableText::GetVirtualKeyboardTrigger

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 554 · prototype

```
EVirtualKeyboardTrigger SMultiLineEditableText::GetVirtualKeyboardTrigger() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558782)

<a id="sym-1564459"></a>

## SMultiLineEditableText::GetVirtualKeyboardDismissAction

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 555 · prototype

```
EVirtualKeyboardDismissAction SMultiLineEditableText::GetVirtualKeyboardDismissAction() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558783)

<a id="sym-1564460"></a>

## SMultiLineEditableText::GetSlateWidget

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 556 · prototype

```
TSharedRef<SWidget> SMultiLineEditableText::GetSlateWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558784)

<a id="sym-1564461"></a>

## SMultiLineEditableText::GetSlateWidgetPtr

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 557 · prototype

```
TSharedPtr<SWidget> SMultiLineEditableText::GetSlateWidgetPtr()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558785)

<a id="sym-1564462"></a>

## SMultiLineEditableText::BuildContextMenuContent

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 558 · prototype

```
TSharedPtr<SWidget> SMultiLineEditableText::BuildContextMenuContent() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558786)

<a id="sym-1564463"></a>

## SMultiLineEditableText::OnBeginTextEdit

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 559 · prototype

```
void SMultiLineEditableText::OnBeginTextEdit(const FText & InText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558787)

<a id="sym-1564464"></a>

## SMultiLineEditableText::OnTextChanged

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 560 · prototype

```
void SMultiLineEditableText::OnTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558788)

<a id="sym-1564465"></a>

## SMultiLineEditableText::OnTextCommitted

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 561 · prototype

```
void SMultiLineEditableText::OnTextCommitted(const FText & InText,const ETextCommit::Type InTextAction)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558789)

<a id="sym-1564466"></a>

## SMultiLineEditableText::OnCursorMoved

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 562 · prototype

```
void SMultiLineEditableText::OnCursorMoved(const FTextLocation & InLocation)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558790)

<a id="sym-1564467"></a>

## SMultiLineEditableText::UpdateAndClampHorizontalScrollBar

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 563 · prototype

```
float SMultiLineEditableText::UpdateAndClampHorizontalScrollBar(const float InViewOffset,const float InViewFraction,const EVisibility InVisibilityOverride)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558791)

<a id="sym-1564468"></a>

## SMultiLineEditableText::UpdateAndClampVerticalScrollBar

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 564 · prototype

```
float SMultiLineEditableText::UpdateAndClampVerticalScrollBar(const float InViewOffset,const float InViewFraction,const EVisibility InVisibilityOverride)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558792)

<a id="sym-1564469"></a>

## SMultiLineEditableText::BeginEditTransaction

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 569 · prototype

```
void SMultiLineEditableText::BeginEditTransaction()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558793)

Комментарий исходника

```
Called to begin an undoable editable text transaction, marked as protected for use with FScopedEditableTextTransaction only
```

<a id="sym-1564470"></a>

## SMultiLineEditableText::EndEditTransaction

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 572 · prototype

```
void SMultiLineEditableText::EndEditTransaction()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558794)

Комментарий исходника

```
Called to end an undoable editable text transaction, marked as protected for use with FScopedEditableTextTransaction only
```

<a id="sym-1564471"></a>

## SMultiLineEditableText::GetFontAttribute

Source/Runtime/Slate/Public/Widgets/Text/SMultiLineEditableText.h, строка 575 · function

```
TSlateAttributeRef<FSlateFontInfo> SMultiLineEditableText::GetFontAttribute() const
```

AST · строки 575–578

```
577 Возвращает TSlateAttributeRef<FSlateFontInfo>{SharedThis(this), FontAttribute}
```

<a id="sym-1564472"></a>

## SRichTextBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 38 · function

```
SRichTextBlock::SLATE_BEGIN_ARGS(SRichTextBlock)
```

AST · строки 38–61

```
39 Инициализирует — : _Text() , _HighlightText() , _WrapTextAt( 0.0f ) , _AutoWrapText(false) , _WrappingPolicy(ETextWrappingPolicy::DefaultWrapping) , _TransformPolicy(ETextTransformPolicy::None) , _Marshaller() , _DecoratorStyleSet( &FCoreStyle::Get() ) , _TextStyle( &FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "NormalText" ) ) , _Margin( FMargin() ) , _LineHeightPercentage( 1.0f ) , _ApplyLineHeightToBottomLine( true ) , _Justification( ETextJustify::Left ) , _TextShapingMethod() , _TextFlowDirection() , _Decorators() , _Parser() , _OverflowPolicy() , _MinDesiredWidth() , _FontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy::DoNotPaint)
60 Записывает в _Clipping значение EWidgetClipping::OnDemand
```

<a id="sym-1564473"></a>

## SRichTextBlock::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 63 · prototype

```
SRichTextBlock::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text displayed in this text block
```

<a id="sym-1564474"></a>

## SRichTextBlock::operator +

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 132 · function

```
SRichTextBlock::FArguments & SRichTextBlock::operator +(const TSharedRef<ITextDecorator> & DecoratorToAdd)
```

Границы Ctags · строки 132–136

```
134 Вызывает InlineDecorators.Add( DecoratorToAdd )
135 Возвращает *this
```

<a id="sym-1564475"></a>

## SRichTextBlock::SLATE_END_ARGS

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 138 · function

```
SRichTextBlock::SLATE_END_ARGS()
```

Границы Ctags · строки 138–143

```
142 Возвращает Decorator
```

<a id="sym-1564476"></a>

## SRichTextBlock::WidgetDecorator

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 145 · function

```
TSharedRef<ITextDecorator> SRichTextBlock::WidgetDecorator(const FString RunName,const FWidgetDecorator::FCreateWidget & FactoryDelegate)
```

Возвращает результат FWidgetDecorator::Create с аргументами  RunName, FactoryDelegate . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает FWidgetDecorator::Create( RunName, FactoryDelegate )
```

<a id="sym-1564477"></a>

## SRichTextBlock::WidgetDecorator

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 151 · function

```
TSharedRef<ITextDecorator> SRichTextBlock::WidgetDecorator(const FString RunName,UserClass * InUserObjectPtr,typename FWidgetDecorator::FCreateWidget::TConstMethodPtr<UserClass> InFunc)
```

AST · строки 151–154

```
153 Возвращает FWidgetDecorator::Create( RunName, FWidgetDecorator::FCreateWidget::CreateSP( InUserObjectPtr, InFunc ) )
```

<a id="sym-1564478"></a>

## SRichTextBlock::ImageDecorator

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 156 · function

```
TSharedRef<ITextDecorator> SRichTextBlock::ImageDecorator(FString RunName=TEXT ("img"),const ISlateStyle * const OverrideStyle=NULL)
```

Возвращает результат FImageDecorator::Create с аргументами  RunName, OverrideStyle . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает FImageDecorator::Create( RunName, OverrideStyle )
```

<a id="sym-1564479"></a>

## SRichTextBlock::HyperlinkDecorator

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 161 · function

```
TSharedRef<ITextDecorator> SRichTextBlock::HyperlinkDecorator(const FString Id,const FSlateHyperlinkRun::FOnClick & NavigateDelegate)
```

Возвращает результат FHyperlinkDecorator::Create с аргументами  Id, NavigateDelegate . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает FHyperlinkDecorator::Create( Id, NavigateDelegate )
```

<a id="sym-1564480"></a>

## SRichTextBlock::HyperlinkDecorator

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 167 · function

```
TSharedRef<ITextDecorator> SRichTextBlock::HyperlinkDecorator(const FString Id,UserClass * InUserObjectPtr,typename FSlateHyperlinkRun::FOnClick::TMethodPtr<UserClass> NavigateFunc)
```

AST · строки 167–170

```
169 Возвращает FHyperlinkDecorator::Create( Id, FSlateHyperlinkRun::FOnClick::CreateSP( InUserObjectPtr, NavigateFunc ) )
```

<a id="sym-1564481"></a>

## SRichTextBlock::SRichTextBlock

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 173 · prototype

```
SRichTextBlock::SRichTextBlock()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558842)

Комментарий исходника

```
Constructor
```

<a id="sym-1564482"></a>

## SRichTextBlock::~SRichTextBlock

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 176 · prototype

```
SRichTextBlock::~SRichTextBlock()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558843)

Комментарий исходника

```
Destructor
```

<a id="sym-1564483"></a>

## SRichTextBlock::Construct

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 179 · prototype

```
void SRichTextBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558844)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1564484"></a>

## SRichTextBlock::OnPaint

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 180 · prototype

```
int32 SRichTextBlock::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558846)

<a id="sym-1564485"></a>

## SRichTextBlock::GetChildren

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 181 · prototype

```
FChildren * SRichTextBlock::GetChildren()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558848)

<a id="sym-1564486"></a>

## SRichTextBlock::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 182 · prototype

```
void SRichTextBlock::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558849)

<a id="sym-1564487"></a>

## SRichTextBlock::GetText

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 188 · function

```
const FText & SRichTextBlock::GetText() const
```

Границы Ctags · строки 188–191

```
190 Возвращает BoundText.Get(FText::GetEmpty())
```

<a id="sym-1564488"></a>

## SRichTextBlock::SetText

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 196 · prototype

```
void SRichTextBlock::SetText(const TAttribute<FText> & InTextAttr)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558850)

Комментарий исходника

```
Sets the text for this text block
```

<a id="sym-1564489"></a>

## SRichTextBlock::SetHighlightText

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 199 · prototype

```
void SRichTextBlock::SetHighlightText(const TAttribute<FText> & InHighlightText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558851)

Комментарий исходника

```
See HighlightText attribute
```

<a id="sym-1564490"></a>

## SRichTextBlock::SetTextShapingMethod

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 202 · prototype

```
void SRichTextBlock::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558852)

Комментарий исходника

```
See TextShapingMethod attribute
```

<a id="sym-1564491"></a>

## SRichTextBlock::SetTextFlowDirection

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 205 · prototype

```
void SRichTextBlock::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558853)

Комментарий исходника

```
See TextFlowDirection attribute
```

<a id="sym-1564492"></a>

## SRichTextBlock::SetWrapTextAt

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 208 · prototype

```
void SRichTextBlock::SetWrapTextAt(const TAttribute<float> & InWrapTextAt)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558854)

Комментарий исходника

```
See WrapTextAt attribute
```

<a id="sym-1564493"></a>

## SRichTextBlock::SetAutoWrapText

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 211 · prototype

```
void SRichTextBlock::SetAutoWrapText(const TAttribute<bool> & InAutoWrapText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558855)

Комментарий исходника

```
See AutoWrapText attribute
```

<a id="sym-1564494"></a>

## SRichTextBlock::SetWrappingPolicy

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 214 · prototype

```
void SRichTextBlock::SetWrappingPolicy(const TAttribute<ETextWrappingPolicy> & InWrappingPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558856)

Комментарий исходника

```
Set WrappingPolicy attribute
```

<a id="sym-1564495"></a>

## SRichTextBlock::SetTransformPolicy

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 217 · prototype

```
void SRichTextBlock::SetTransformPolicy(const TAttribute<ETextTransformPolicy> & InTransformPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558857)

Комментарий исходника

```
Set TransformPolicy attribute
```

<a id="sym-1564496"></a>

## SRichTextBlock::SetLineHeightPercentage

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 220 · prototype

```
void SRichTextBlock::SetLineHeightPercentage(const TAttribute<float> & InLineHeightPercentage)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558858)

Комментарий исходника

```
See LineHeightPercentage attribute
```

<a id="sym-1564497"></a>

## SRichTextBlock::SetApplyLineHeightToBottomLine

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 223 · prototype

```
void SRichTextBlock::SetApplyLineHeightToBottomLine(const TAttribute<bool> & InApplyLineHeightToBottomLine)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558859)

Комментарий исходника

```
See ApplyLineHeightToBottomLine attribute
```

<a id="sym-1564498"></a>

## SRichTextBlock::SetMargin

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 226 · prototype

```
void SRichTextBlock::SetMargin(const TAttribute<FMargin> & InMargin)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558860)

Комментарий исходника

```
See Margin attribute
```

<a id="sym-1564499"></a>

## SRichTextBlock::SetJustification

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 229 · prototype

```
void SRichTextBlock::SetJustification(const TAttribute<ETextJustify::Type> & InJustification)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558861)

Комментарий исходника

```
See Justification attribute
```

<a id="sym-1564500"></a>

## SRichTextBlock::SetTextStyle

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 232 · prototype

```
void SRichTextBlock::SetTextStyle(const FTextBlockStyle & InTextStyle)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558862)

Комментарий исходника

```
See TextStyle argument
```

<a id="sym-1564501"></a>

## SRichTextBlock::SetMinDesiredWidth

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 235 · prototype

```
void SRichTextBlock::SetMinDesiredWidth(const TAttribute<float> & InMinDesiredWidth)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558863)

Комментарий исходника

```
See MinDesiredWidth attribute
```

<a id="sym-1564502"></a>

## SRichTextBlock::SetDecoratorStyleSet

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 238 · prototype

```
void SRichTextBlock::SetDecoratorStyleSet(const ISlateStyle * NewDecoratorStyleSet)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558864)

<a id="sym-1564503"></a>

## SRichTextBlock::SetDecorators

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 241 · prototype

```
void SRichTextBlock::SetDecorators(TArrayView<TSharedRef<ITextDecorator>> InDecorators)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558865)

Комментарий исходника

```
Replaces the decorators for this text block
```

<a id="sym-1564504"></a>

## SRichTextBlock::SetOverflowPolicy

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 244 · prototype

```
void SRichTextBlock::SetOverflowPolicy(TOptional<ETextOverflowPolicy> InOverflowPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558866)

Комментарий исходника

```
Sets the overflow policy for this text block
```

<a id="sym-1564505"></a>

## SRichTextBlock::Refresh

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 249 · prototype

```
void SRichTextBlock::Refresh()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558869)

Комментарий исходника

```
Causes the text to reflow it's layout
```

<a id="sym-1564506"></a>

## SRichTextBlock::SetTextBlockScale

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 252 · prototype

```
void SRichTextBlock::SetTextBlockScale(const float NewTextBlockScale)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558867)

Комментарий исходника

```
set the scale value at the TextLayout
```

<a id="sym-1564507"></a>

## SRichTextBlock::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 255 · prototype

```
void SRichTextBlock::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558868)

Комментарий исходника

```
Set the paint policy for the text layout if font faces are still async loading.
```

<a id="sym-1564508"></a>

## SRichTextBlock::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 258 · prototype

```
FVector2D SRichTextBlock::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558847)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-1564509"></a>

## SRichTextBlock::ComputeVolatility

Source/Runtime/Slate/Public/Widgets/Text/SRichTextBlock.h, строка 259 · prototype

```
bool SRichTextBlock::ComputeVolatility() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558870)

<a id="sym-1564510"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 40 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1564511"></a>

## STextBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 52 · function

```
STextBlock::SLATE_BEGIN_ARGS(STextBlock)
```

AST · строки 52–80

```
53 Инициализирует — : _Text() , _TextStyle( &FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "NormalText" ) ) , _Font() , _StrikeBrush() , _ColorAndOpacity() , _ShadowOffset() , _ShadowColorAndOpacity() , _HighlightColor() , _HighlightShape() , _HighlightText() , _WrapTextAt(0.0f) , _AutoWrapText(false) , _WrappingPolicy(ETextWrappingPolicy::DefaultWrapping) , _TransformPolicy() , _Margin() , _LineHeightPercentage(1.0f) , _ApplyLineHeightToBottomLine(true) , _Justification(ETextJustify::Left) , _MinDesiredWidth(0.0f) , _TextShapingMethod() , _TextFlowDirection() , _LineBreakPolicy() , _OverflowPolicy() , _SimpleTextMode(false) , _FontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy::DoNotPaint)
79 Записывает в _Clipping значение EWidgetClipping::OnDemand
```

<a id="sym-1564512"></a>

## STextBlock::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 83 · prototype

```
STextBlock::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text displayed in this text block
```

<a id="sym-1564513"></a>

## STextBlock::~STextBlock

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 174 · prototype

```
STextBlock::~STextBlock()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558877)

Комментарий исходника

```
Destructor
```

<a id="sym-1564514"></a>

## STextBlock::Construct

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 181 · prototype

```
void STextBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558878)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1564515"></a>

## STextBlock::GetText

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 188 · function

```
const FText & STextBlock::GetText() const
```

Границы Ctags · строки 188–196

```
190 Если (bIsAttributeBoundTextBound)
192   Объявляет — STextBlock& MutableSelf = const_cast<STextBlock&>(*this);
193   Вызывает MutableSelf.BoundText.UpdateNow(MutableSelf)
195 Возвращает BoundText.Get()
```

<a id="sym-1564516"></a>

## STextBlock::SetText

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 200 · prototype

```
void STextBlock::SetText(TAttribute<FText> InText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558894)

Комментарий исходника

```
Sets the text for this text block
```

<a id="sym-1564517"></a>

## STextBlock::SetHighlightText

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 203 · prototype

```
void STextBlock::SetHighlightText(TAttribute<FText> InText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558895)

Комментарий исходника

```
Sets the highlight text for this text block
```

<a id="sym-1564518"></a>

## STextBlock::SetFont

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 206 · prototype

```
void STextBlock::SetFont(TAttribute<FSlateFontInfo> InFont)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558898)

Комментарий исходника

```
Sets the font used to draw the text
```

<a id="sym-1564519"></a>

## STextBlock::SetStrikeBrush

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 209 · prototype

```
void STextBlock::SetStrikeBrush(TAttribute<const FSlateBrush * > InStrikeBrush)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558899)

Комментарий исходника

```
Sets the brush used to strike through the text
```

<a id="sym-1564520"></a>

## STextBlock::SetColorAndOpacity

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 212 · prototype

```
void STextBlock::SetColorAndOpacity(TAttribute<FSlateColor> InColorAndOpacity)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558900)

Комментарий исходника

```
See ColorAndOpacity attribute
```

<a id="sym-1564521"></a>

## STextBlock::SetTextStyle

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 215 · prototype

```
void STextBlock::SetTextStyle(const FTextBlockStyle * InTextStyle,bool bUpdateTextLayout=false)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558901)

Комментарий исходника

```
See TextStyle argument
```

<a id="sym-1564522"></a>

## STextBlock::SetTextShapingMethod

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 218 · prototype

```
void STextBlock::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558902)

Комментарий исходника

```
See TextShapingMethod attribute
```

<a id="sym-1564523"></a>

## STextBlock::SetTextFlowDirection

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 221 · prototype

```
void STextBlock::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558903)

Комментарий исходника

```
See TextFlowDirection attribute
```

<a id="sym-1564524"></a>

## STextBlock::SetWrapTextAt

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 224 · prototype

```
void STextBlock::SetWrapTextAt(TAttribute<float> InWrapTextAt)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558904)

Комментарий исходника

```
See WrapTextAt attribute
```

<a id="sym-1564525"></a>

## STextBlock::SetAutoWrapText

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 227 · prototype

```
void STextBlock::SetAutoWrapText(TAttribute<bool> InAutoWrapText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558905)

Комментарий исходника

```
See AutoWrapText attribute
```

<a id="sym-1564526"></a>

## STextBlock::SetWrappingPolicy

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 230 · prototype

```
void STextBlock::SetWrappingPolicy(TAttribute<ETextWrappingPolicy> InWrappingPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558906)

Комментарий исходника

```
Set WrappingPolicy attribute
```

<a id="sym-1564527"></a>

## STextBlock::SetTransformPolicy

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 233 · prototype

```
void STextBlock::SetTransformPolicy(TAttribute<ETextTransformPolicy> InTransformPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558907)

Комментарий исходника

```
Set TransformPolicy attribute
```

<a id="sym-1564528"></a>

## STextBlock::SetOverflowPolicy

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 236 · prototype

```
void STextBlock::SetOverflowPolicy(TOptional<ETextOverflowPolicy> InOverflowPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558908)

Комментарий исходника

```
Sets the overflow policy for this text block
```

<a id="sym-1564529"></a>

## STextBlock::SetShadowOffset

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 239 · prototype

```
void STextBlock::SetShadowOffset(TAttribute<FVector2D> InShadowOffset)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558909)

Комментарий исходника

```
See ShadowOffset attribute
```

<a id="sym-1564530"></a>

## STextBlock::SetShadowColorAndOpacity

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 242 · prototype

```
void STextBlock::SetShadowColorAndOpacity(TAttribute<FLinearColor> InShadowColorAndOpacity)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558910)

Комментарий исходника

```
See ShadowColorAndOpacity attribute
```

<a id="sym-1564531"></a>

## STextBlock::SetHighlightColor

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 245 · prototype

```
void STextBlock::SetHighlightColor(TAttribute<FLinearColor> InHighlightColor)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558911)

Комментарий исходника

```
See HighlightColor attribute
```

<a id="sym-1564532"></a>

## STextBlock::SetHighlightShape

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 248 · prototype

```
void STextBlock::SetHighlightShape(TAttribute<const FSlateBrush * > InHighlightShape)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558912)

Комментарий исходника

```
See HighlightShape attribute
```

<a id="sym-1564533"></a>

## STextBlock::SetMinDesiredWidth

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 251 · prototype

```
void STextBlock::SetMinDesiredWidth(TAttribute<float> InMinDesiredWidth)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558913)

Комментарий исходника

```
See MinDesiredWidth attribute
```

<a id="sym-1564534"></a>

## STextBlock::SetLineHeightPercentage

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 254 · prototype

```
void STextBlock::SetLineHeightPercentage(TAttribute<float> InLineHeightPercentage)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558914)

Комментарий исходника

```
See LineHeightPercentage attribute
```

<a id="sym-1564535"></a>

## STextBlock::SetApplyLineHeightToBottomLine

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 257 · prototype

```
void STextBlock::SetApplyLineHeightToBottomLine(TAttribute<bool> InApplyLineHeightToBottomLine)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558915)

Комментарий исходника

```
See ApplyLineHeightToBottomLine attribute
```

<a id="sym-1564536"></a>

## STextBlock::SetMargin

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 260 · prototype

```
void STextBlock::SetMargin(TAttribute<FMargin> InMargin)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558916)

Комментарий исходника

```
See Margin attribute
```

<a id="sym-1564537"></a>

## STextBlock::SetJustification

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 263 · prototype

```
void STextBlock::SetJustification(TAttribute<ETextJustify::Type> InJustification)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558917)

Комментарий исходника

```
See Justification attribute
```

<a id="sym-1564538"></a>

## STextBlock::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 266 · prototype

```
void STextBlock::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558918)

Комментарий исходника

```
See FontFacesLoadingPaintPolicy argument
```

<a id="sym-1564539"></a>

## STextBlock::OnPaint

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 268 · prototype

```
int32 STextBlock::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558896)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1564540"></a>

## STextBlock::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 269 · prototype

```
FVector2D STextBlock::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558897)

<a id="sym-1564541"></a>

## STextBlock::CreateAccessibleWidget

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 271 · prototype

```
TSharedRef<FSlateAccessibleWidget> STextBlock::CreateAccessibleWidget()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558921)

<a id="sym-1564542"></a>

## STextBlock::GetDefaultAccessibleText

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 272 · prototype

```
TOptional<FText> STextBlock::GetDefaultAccessibleText(EAccessibleType AccessibleType=EAccessibleType::Main) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558922)

<a id="sym-1564543"></a>

## STextBlock::GetColorAndOpacity

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 278 · prototype

```
FSlateColor STextBlock::GetColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558883)

Комментарий исходника

```
Gets the current foreground color
```

<a id="sym-1564544"></a>

## STextBlock::GetColorAndOpacityRef

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 281 · prototype

```
const FSlateColor & STextBlock::GetColorAndOpacityRef() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558884)

Комментарий исходника

```
Gets the current foreground color as ref
```

<a id="sym-1564545"></a>

## STextBlock::GetFont

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 284 · prototype

```
FSlateFontInfo STextBlock::GetFont() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558880)

Комментарий исходника

```
Gets the current font
```

<a id="sym-1564546"></a>

## STextBlock::GetFontRef

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 287 · prototype

```
const FSlateFontInfo & STextBlock::GetFontRef() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558881)

Комментарий исходника

```
Gets the current font as ref
```

<a id="sym-1564547"></a>

## STextBlock::GetStrikeBrush

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 290 · prototype

```
const FSlateBrush * STextBlock::GetStrikeBrush() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558882)

Комментарий исходника

```
Gets the current strike brush
```

<a id="sym-1564548"></a>

## STextBlock::GetTransformPolicyImpl

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 293 · prototype

```
ETextTransformPolicy STextBlock::GetTransformPolicyImpl() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558890)

Комментарий исходника

```
Get TransformPolicy attribute
```

<a id="sym-1564549"></a>

## STextBlock::GetShadowOffset

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 296 · prototype

```
FVector2f STextBlock::GetShadowOffset() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558885)

Комментарий исходника

```
Gets the current shadow offset
```

<a id="sym-1564550"></a>

## STextBlock::GetShadowColorAndOpacity

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 299 · prototype

```
FLinearColor STextBlock::GetShadowColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558886)

Комментарий исходника

```
Gets the current shadow color and opacity
```

<a id="sym-1564551"></a>

## STextBlock::GetShadowColorAndOpacityRef

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 302 · prototype

```
const FLinearColor & STextBlock::GetShadowColorAndOpacityRef() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558887)

Комментарий исходника

```
Gets the current shadow color and opacity as ref
```

<a id="sym-1564552"></a>

## STextBlock::GetHighlightColor

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 305 · prototype

```
FSlateColor STextBlock::GetHighlightColor() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558888)

Комментарий исходника

```
Gets the current highlight color
```

<a id="sym-1564553"></a>

## STextBlock::GetHighlightShape

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 308 · prototype

```
const FSlateBrush * STextBlock::GetHighlightShape() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558889)

Комментарий исходника

```
Gets the current highlight shape
```

<a id="sym-1564554"></a>

## STextBlock::GetMargin

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 311 · prototype

```
FMargin STextBlock::GetMargin() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558891)

Комментарий исходника

```
Gets the current margin
```

<a id="sym-1564555"></a>

## STextBlock::GetMinDesiredWidth

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 314 · prototype

```
float STextBlock::GetMinDesiredWidth() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558892)

Комментарий исходника

```
Gets the current min desired width
```

<a id="sym-1564556"></a>

## STextBlock::GetComputedTextStyle

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 318 · prototype

```
FTextBlockStyle STextBlock::GetComputedTextStyle() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558919)

Комментарий исходника

```
Get the computed text style to use with the text marshaller
```

<a id="sym-1564557"></a>

## STextBlock::UpdateTextBlockLayout

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 321 · prototype

```
void STextBlock::UpdateTextBlockLayout(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558920)

Комментарий исходника

```
Update the TextBlock layout.
```

<a id="sym-1564558"></a>

## STextBlock::InvalidateText

Source/Runtime/Slate/Public/Widgets/Text/STextBlock.h, строка 324 · prototype

```
void STextBlock::InvalidateText(EInvalidateWidgetReason InvalidateReason)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558893)

Комментарий исходника

```
Call to invalidate this text block
```

<a id="sym-1564559"></a>

## STextScroller::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Text/STextScroller.h, строка 32 · function

```
STextScroller::SLATE_BEGIN_ARGS(STextScroller)
```

AST · строки 32–36

```
33 Инициализирует — : _ScrollOrientation(Orient_Horizontal)
35 Записывает в _Clipping значение EWidgetClipping::OnDemand
```

<a id="sym-1564560"></a>

## STextScroller::Construct

Source/Runtime/Slate/Public/Widgets/Text/STextScroller.h, строка 46 · prototype

```
void STextScroller::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558923)

<a id="sym-1564561"></a>

## STextScroller::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Text/STextScroller.h, строка 48 · prototype

```
void STextScroller::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558924)

<a id="sym-1564562"></a>

## STextScroller::OnPaint

Source/Runtime/Slate/Public/Widgets/Text/STextScroller.h, строка 49 · prototype

```
int32 STextScroller::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558925)

<a id="sym-1564563"></a>

## STextScroller::ResetScrollState

Source/Runtime/Slate/Public/Widgets/Text/STextScroller.h, строка 51 · prototype

```
void STextScroller::ResetScrollState()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558926)

<a id="sym-1564564"></a>

## STextScroller::StartScrolling

Source/Runtime/Slate/Public/Widgets/Text/STextScroller.h, строка 52 · prototype

```
void STextScroller::StartScrolling()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558927)

<a id="sym-1564565"></a>

## STextScroller::SuspendScrolling

Source/Runtime/Slate/Public/Widgets/Text/STextScroller.h, строка 53 · prototype

```
void STextScroller::SuspendScrolling()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558928)

<a id="sym-1564566"></a>

## STextScroller::IsScrollingEnabled

Source/Runtime/Slate/Public/Widgets/Text/STextScroller.h, строка 55 · function

```
bool STextScroller::IsScrollingEnabled() const
```

Результат определяет оператор != для левого операнда ActiveState и правого операнда EActiveState::Suspend.

AST · строки 55–55

```
55 Возвращает ActiveState != EActiveState::Suspend
```

<a id="sym-1564567"></a>

## STextScroller::OnScrollTextTick

Source/Runtime/Slate/Public/Widgets/Text/STextScroller.h, строка 58 · prototype

```
EActiveTimerReturnType STextScroller::OnScrollTextTick(double CurrentTime,float DeltaTime)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558929)

<a id="sym-1564568"></a>

## FSlateEditableTextLayout::RegisterNestedAttributes

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 41 · function

```
void FSlateEditableTextLayout::RegisterNestedAttributes(FSlateAttributeInitializer & AttributeInitializer)
```

AST · строки 41–62

```
43 Вызывает SLATE_ADD_NESTED_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, InPointerToAttributeOwner, BoundText, EInvalidateWidgetReason::Layout) .OnValueChanged_Static(OnBoundTextChanged)
45 Вызывает SLATE_ADD_NESTED_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, InPointerToAttributeOwner, HintText, EInvalidateWidgetReason::Layout)
46 Вызывает SLATE_ADD_NESTED_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, InPointerToAttributeOwner, HintTextOpacity, EInvalidateWidgetReason::Paint)
47 Вызывает SLATE_ADD_NESTED_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, InPointerToAttributeOwner, BoundSearchText, EInvalidateWidgetReason::Layout) .OnValueChanged_Static(OnBoundSearchTextChanged)
50 Вызывает SLATE_ADD_NESTED_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, InPointerToAttributeOwner, bIsReadOnlyAttribute, EInvalidateWidgetReason::PaintAndVolatility) .OnValueChanged_Static(OnIsReadOnlyChanged)
53 Вызывает SLATE_ADD_NESTED_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, InPointerToAttributeOwner, WrapTextAt, EInvalidateWidgetReason::Layout)
54 Вызывает SLATE_ADD_NESTED_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, InPointerToAttributeOwner, AutoWrapText, EInvalidateWidgetReason::Layout)
55 Вызывает SLATE_ADD_NESTED_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, InPointerToAttributeOwner, WrappingPolicy, EInvalidateWidgetReason::Layout)
57 Вызывает SLATE_ADD_NESTED_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, InPointerToAttributeOwner, Margin, EInvalidateWidgetReason::Layout)
59 Вызывает SLATE_ADD_NESTED_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, InPointerToAttributeOwner, Justification, EInvalidateWidgetReason::Layout)
60 Вызывает SLATE_ADD_NESTED_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, InPointerToAttributeOwner, LineHeightPercentage, EInvalidateWidgetReason::Layout)
61 Вызывает SLATE_ADD_NESTED_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, InPointerToAttributeOwner, ApplyLineHeightToBottomLine, EInvalidateWidgetReason::Layout)
```

<a id="sym-1564569"></a>

## FSlateEditableTextLayout::FSlateEditableTextLayout

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 66 · function

```
FSlateEditableTextLayout::FSlateEditableTextLayout(RealWidgetType & InOwnerWidget,TAttribute<FText> InInitialText,FTextBlockStyle InTextStyle,const TOptional<ETextShapingMethod> InTextShapingMethod,const TOptional<ETextFlowDirection> InTextFlowDirection,const FCreateSlateTextLayout & InCreateSlateTextLayout,TSharedRef<ITextLayoutMarshaller> InTextMarshaller,TSharedRef<ITextLayoutMarshaller> InHintTextMarshaller)
```

AST · строки 66–70

```
67 Инициализирует — : FSlateEditableTextLayout(InOwnerWidget)
69 Вызывает Construct(MoveTemp(InInitialText), MoveTemp(InTextStyle), InTextShapingMethod, InTextFlowDirection, InCreateSlateTextLayout, MoveTemp(InTextMarshaller), MoveTemp(InHintTextMarshaller))
```

<a id="sym-1564570"></a>

## FSlateEditableTextLayout::FSlateEditableTextLayout

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 74 · function

```
FSlateEditableTextLayout::FSlateEditableTextLayout(RealWidgetType & InOwnerWidget)
```

AST · строки 74–108

```
75 Инициализирует — : OwnerWidget(&InOwnerWidget) , BoundText(InOwnerWidget, FText::GetEmpty()) , bWasPasswordLastTick(false) , HintText(InOwnerWidget, FText::GetEmpty()) , HintTextOpacity(InOwnerWidget, 0.35f) , BoundSearchText(InOwnerWidget, FText::GetEmpty()) , SearchCase(ESearchCase::IgnoreCase) , CurrentSearchResultIndex(0) , bIsReadOnlyAttribute(InOwnerWidget, false) , WrapTextAt(InOwnerWidget, 0.0f) , AutoWrapText(InOwnerWidget, false) , WrappingPolicy(InOwnerWidget, ETextWrappingPolicy::DefaultWrapping) , Margin(InOwnerWidget, FMargin(0)) , Justification(InOwnerWidget, ETextJustify::Left) , LineHeightPercentage(InOwnerWidget, 1.0f) , ApplyLineHeightToBottomLine(InOwnerWidget, false) , bHasRegisteredTextInputMethodContext(false) , PreferredCursorScreenOffsetInLine(0) , CurrentUndoLevel(0) , NumTransactionsOpened(0) , bIsDragSelecting(false) , bWasFocusedByLastMouseDown(false) , bHasDragSelectedSinceFocused(false) , bTextChangedByVirtualKeyboard(false) , bTextCommittedByVirtualKeyboard(false) , VirtualKeyboardTextCommitType() , bSelectionChangedExternally(false) , bForceBoundTextReview(false) , ExternalSelectionStart(0) , ExternalSelectionEnd(0)
106 Операция — static_assert(std::is_base_of_v<SWidget, RealWidgetType>, "RealWidgetType must be a Widget type.");
107 Операция — static_assert(std::is_base_of_v<ISlateEditableTextWidget, RealWidgetType>, "RealWidgetType must derive from ISlateEditableTextWidget.");
```

<a id="sym-1564571"></a>

## FSlateEditableTextLayout::~FSlateEditableTextLayout

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 110 · prototype

```
FSlateEditableTextLayout::~FSlateEditableTextLayout()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558938)

<a id="sym-1564572"></a>

## FSlateEditableTextLayout::Construct

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 112 · prototype

```
void FSlateEditableTextLayout::Construct(TAttribute<FText> InInitialText,FTextBlockStyle InTextStyle,const TOptional<ETextShapingMethod> & InTextShapingMethod,const TOptional<ETextFlowDirection> & InTextFlowDirection,const FCreateSlateTextLayout & InCreateSlateTextLayout,TSharedRef<ITextLayoutMarshaller> InTextMarshaller,TSharedRef<ITextLayoutMarshaller> InHintTextMarshaller)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558935)

<a id="sym-1564573"></a>

## FSlateEditableTextLayout::SetText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 114 · prototype

```
void FSlateEditableTextLayout::SetText(TAttribute<FText> InText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558939)

<a id="sym-1564574"></a>

## FSlateEditableTextLayout::GetText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 115 · prototype

```
FText FSlateEditableTextLayout::GetText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558941)

<a id="sym-1564575"></a>

## FSlateEditableTextLayout::SetHintText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 117 · prototype

```
void FSlateEditableTextLayout::SetHintText(TAttribute<FText> InHintText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558942)

<a id="sym-1564576"></a>

## FSlateEditableTextLayout::GetHintText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 118 · prototype

```
FText FSlateEditableTextLayout::GetHintText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558943)

<a id="sym-1564577"></a>

## FSlateEditableTextLayout::SetSearchText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 120 · prototype

```
void FSlateEditableTextLayout::SetSearchText(TAttribute<FText> InSearchText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558944)

<a id="sym-1564578"></a>

## FSlateEditableTextLayout::GetSearchText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 121 · prototype

```
FText FSlateEditableTextLayout::GetSearchText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558945)

<a id="sym-1564579"></a>

## FSlateEditableTextLayout::GetSearchResultIndex

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 124 · prototype

```
int32 FSlateEditableTextLayout::GetSearchResultIndex() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558946)

Комментарий исходника

```
Get the index of the search result (0 if none)
```

<a id="sym-1564580"></a>

## FSlateEditableTextLayout::GetNumSearchResults

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 127 · prototype

```
int32 FSlateEditableTextLayout::GetNumSearchResults() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558947)

Комментарий исходника

```
Get the total number of search results (0 if none)
```

<a id="sym-1564581"></a>

## FSlateEditableTextLayout::SetTextStyle

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 129 · prototype

```
void FSlateEditableTextLayout::SetTextStyle(const FTextBlockStyle & InTextStyle)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558948)

<a id="sym-1564582"></a>

## FSlateEditableTextLayout::GetTextStyle

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 130 · prototype

```
const FTextBlockStyle & FSlateEditableTextLayout::GetTextStyle() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558949)

<a id="sym-1564583"></a>

## FSlateEditableTextLayout::SetHintTextOpacity

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 132 · prototype

```
void FSlateEditableTextLayout::SetHintTextOpacity(TAttribute<float> InOpacity)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558950)

<a id="sym-1564584"></a>

## FSlateEditableTextLayout::GetHintTextOpacity

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 133 · prototype

```
float FSlateEditableTextLayout::GetHintTextOpacity() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558951)

<a id="sym-1564585"></a>

## FSlateEditableTextLayout::SetIsReadOnly

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 135 · prototype

```
void FSlateEditableTextLayout::SetIsReadOnly(TAttribute<bool> InIsReadOnly)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558952)

<a id="sym-1564586"></a>

## FSlateEditableTextLayout::GetIsReadOnly

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 136 · prototype

```
bool FSlateEditableTextLayout::GetIsReadOnly() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558953)

<a id="sym-1564587"></a>

## FSlateEditableTextLayout::GetTextLineCount

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 140 · function

```
int32 FSlateEditableTextLayout::GetTextLineCount()
```

AST · строки 140–143

```
142 Возвращает const_cast<const FSlateEditableTextLayout*>(this)->GetTextLineCount()
```

<a id="sym-1564588"></a>

## FSlateEditableTextLayout::GetTextLineCount

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 145 · prototype

```
int32 FSlateEditableTextLayout::GetTextLineCount() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558940)

Комментарий исходника

```
Get the number of Text Lines
```

<a id="sym-1564589"></a>

## FSlateEditableTextLayout::SetCursorBrush

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 148 · prototype

```
void FSlateEditableTextLayout::SetCursorBrush(const TAttribute<const FSlateBrush * > & InCursorBrush)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558954)

Комментарий исходника

```
Set the brush to use when drawing the cursor
```

<a id="sym-1564590"></a>

## FSlateEditableTextLayout::SetCompositionBrush

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 151 · prototype

```
void FSlateEditableTextLayout::SetCompositionBrush(const TAttribute<const FSlateBrush * > & InCompositionBrush)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558955)

Комментарий исходника

```
Set the brush to use when drawing the composition highlight
```

<a id="sym-1564591"></a>

## FSlateEditableTextLayout::GetPlainText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 154 · prototype

```
FText FSlateEditableTextLayout::GetPlainText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558956)

Комментарий исходника

```
Get the plain text string without rich-text formatting
```

<a id="sym-1564592"></a>

## FSlateEditableTextLayout::SetEditableText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 165 · prototype

```
bool FSlateEditableTextLayout::SetEditableText(const FText & TextToSet,const bool bForce=false)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558957)

Комментарий исходника

```
Sets the current editable text for this text block
Note: Doesn't update the value of BoundText, nor does it call OnTextChanged

@param TextToSet	The new text to set in the internal TextLayout
@param bForce	True to force the update, even if the text currently matches what's in the TextLayout

@return true if the text was updated, false if the text wasn't update (because it was already up-to-date)
```

<a id="sym-1564593"></a>

## FSlateEditableTextLayout::GetEditableText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 171 · prototype

```
FText FSlateEditableTextLayout::GetEditableText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558958)

Комментарий исходника

```
Gets the current editable text for this text block
Note: We don't store text in this form (it's stored as lines in the text layout) so every call to this function has to reconstruct it
```

<a id="sym-1564594"></a>

## FSlateEditableTextLayout::GetSelectedText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 174 · prototype

```
FText FSlateEditableTextLayout::GetSelectedText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558959)

Комментарий исходника

```
Get the currently selected text
```

<a id="sym-1564595"></a>

## FSlateEditableTextLayout::GetSelection

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 177 · prototype

```
FTextSelection FSlateEditableTextLayout::GetSelection() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558960)

Комментарий исходника

```
Get the current selection
```

<a id="sym-1564596"></a>

## FSlateEditableTextLayout::SetTextShapingMethod

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 180 · prototype

```
void FSlateEditableTextLayout::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558961)

Комментарий исходника

```
Set the text shaping method that the internal text layout should use
```

<a id="sym-1564597"></a>

## FSlateEditableTextLayout::SetTextFlowDirection

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 183 · prototype

```
void FSlateEditableTextLayout::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558962)

Комментарий исходника

```
Set the text flow direction that the internal text layout should use
```

<a id="sym-1564598"></a>

## FSlateEditableTextLayout::SetTextWrapping

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 186 · prototype

```
void FSlateEditableTextLayout::SetTextWrapping(TAttribute<float> InWrapTextAt,TAttribute<bool> InAutoWrapText,TAttribute<ETextWrappingPolicy> InWrappingPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558963)

Комментарий исходника

```
Set the wrapping to use for this document
```

<a id="sym-1564599"></a>

## FSlateEditableTextLayout::SetWrapTextAt

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 189 · prototype

```
void FSlateEditableTextLayout::SetWrapTextAt(TAttribute<float> InWrapTextAt)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558964)

Комментарий исходника

```
Set whether text wraps onto a new line when it's length exceeds this width; if this value is zero or negative, no wrapping occurs
```

<a id="sym-1564600"></a>

## FSlateEditableTextLayout::SetAutoWrapText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 192 · prototype

```
void FSlateEditableTextLayout::SetAutoWrapText(TAttribute<bool> InAutoWrapText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558965)

Комментарий исходника

```
Set whether to wrap text automatically based on the widget's computed horizontal space
```

<a id="sym-1564601"></a>

## FSlateEditableTextLayout::SetWrappingPolicy

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 195 · prototype

```
void FSlateEditableTextLayout::SetWrappingPolicy(TAttribute<ETextWrappingPolicy> InWrappingPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558966)

Комментарий исходника

```
Set the wrapping policy to use
```

<a id="sym-1564602"></a>

## FSlateEditableTextLayout::SetMargin

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 198 · prototype

```
void FSlateEditableTextLayout::SetMargin(TAttribute<FMargin> InMargin)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558967)

Комментарий исходника

```
Set the amount of blank space left around the edges of text area
```

<a id="sym-1564603"></a>

## FSlateEditableTextLayout::SetJustification

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 201 · prototype

```
void FSlateEditableTextLayout::SetJustification(TAttribute<ETextJustify::Type> InJustification)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558968)

Комментарий исходника

```
Set how the text should be aligned with the margin
```

<a id="sym-1564604"></a>

## FSlateEditableTextLayout::GetJustification

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 203 · prototype

```
ETextJustify::Type FSlateEditableTextLayout::GetJustification() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558969)

Комментарий исходника

```
Get how the text should be aligned with the margin
```

<a id="sym-1564605"></a>

## FSlateEditableTextLayout::SetLineHeightPercentage

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 206 · prototype

```
void FSlateEditableTextLayout::SetLineHeightPercentage(TAttribute<float> InLineHeightPercentage)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558970)

Комментарий исходника

```
Set the amount to scale each lines height by
```

<a id="sym-1564606"></a>

## FSlateEditableTextLayout::SetApplyLineHeightToBottomLine

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 209 · prototype

```
void FSlateEditableTextLayout::SetApplyLineHeightToBottomLine(TAttribute<bool> InApplyLineHeightToBottomLine)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558971)

Комментарий исходника

```
Set whether to leave extra space below the last line due to line height
```

<a id="sym-1564607"></a>

## FSlateEditableTextLayout::SetOverflowPolicy

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 212 · prototype

```
void FSlateEditableTextLayout::SetOverflowPolicy(const TOptional<ETextOverflowPolicy> & InOverflowPolicy)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558972)

Комментарий исходника

```
Set the text overflow policy that should be used to determine what happens to clipped text
```

<a id="sym-1564608"></a>

## FSlateEditableTextLayout::SetDebugSourceInfo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 215 · prototype

```
void FSlateEditableTextLayout::SetDebugSourceInfo(const TAttribute<FString> & InDebugSourceInfo)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558973)

Комментарий исходника

```
Set the information used to help identify who owns this text layout in the case of an error
```

<a id="sym-1564609"></a>

## FSlateEditableTextLayout::GetVirtualKeyboardEntry

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 218 · prototype

```
TSharedRef<IVirtualKeyboardEntry> FSlateEditableTextLayout::GetVirtualKeyboardEntry() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558974)

Комментарий исходника

```
Get the virtual keyboard handler for this text layout
```

<a id="sym-1564610"></a>

## FSlateEditableTextLayout::GetTextInputMethodContext

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 221 · prototype

```
TSharedRef<ITextInputMethodContext> FSlateEditableTextLayout::GetTextInputMethodContext() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558975)

Комментарий исходника

```
Get the IME context for this text layout
```

<a id="sym-1564611"></a>

## FSlateEditableTextLayout::EnableTextInputMethodContext

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 224 · prototype

```
void FSlateEditableTextLayout::EnableTextInputMethodContext()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558976)

Комментарий исходника

```
Register and activate the IME context for this text layout
```

<a id="sym-1564612"></a>

## FSlateEditableTextLayout::Refresh

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 227 · prototype

```
bool FSlateEditableTextLayout::Refresh()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558977)

Комментарий исходника

```
Refresh this editable text immediately, rather than wait for the usual caching mechanisms to take effect on the text Tick
```

<a id="sym-1564613"></a>

## FSlateEditableTextLayout::ForceRefreshTextLayout

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 230 · prototype

```
void FSlateEditableTextLayout::ForceRefreshTextLayout(const FText & CurrentText)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558979)

Комментарий исходника

```
Force the text layout to be updated from the marshaller
```

<a id="sym-1564614"></a>

## FSlateEditableTextLayout::BeginSearch

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 233 · prototype

```
void FSlateEditableTextLayout::BeginSearch(const FText & InSearchText,const ESearchCase::Type InSearchCase=ESearchCase::IgnoreCase,const bool InReverse=false)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558980)

Комментарий исходника

```
Begin a new text search (this is called automatically when BoundSearchText changes)
```

<a id="sym-1564615"></a>

## FSlateEditableTextLayout::AdvanceSearch

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 236 · prototype

```
void FSlateEditableTextLayout::AdvanceSearch(const bool InReverse=false)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558981)

Комментарий исходника

```
Advance the current search to the next match (does nothing if not currently searching)
```

<a id="sym-1564616"></a>

## FSlateEditableTextLayout::SetHorizontalScrollFraction

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 239 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateEditableTextLayout::SetHorizontalScrollFraction(const float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558982)

Комментарий исходника

```
Update the horizontal scroll amount from the given fraction
```

<a id="sym-1564617"></a>

## FSlateEditableTextLayout::SetVerticalScrollFraction

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 242 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateEditableTextLayout::SetVerticalScrollFraction(const float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558983)

Комментарий исходника

```
Update the vertical scroll amount from the given fraction
```

<a id="sym-1564618"></a>

## FSlateEditableTextLayout::SetScrollOffset

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 245 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateEditableTextLayout::SetScrollOffset(const UE::Slate::FDeprecateVector2DParameter & InScrollOffset,const FGeometry & InGeometry)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558984)

Комментарий исходника

```
Set the absolute scroll offset value
```

<a id="sym-1564619"></a>

## FSlateEditableTextLayout::GetScrollOffset

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 248 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateEditableTextLayout::GetScrollOffset() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558985)

Комментарий исходника

```
Get the absolute scroll offset value
```

<a id="sym-1564620"></a>

## FSlateEditableTextLayout::GetComputedWrappingWidth

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 251 · prototype

```
float FSlateEditableTextLayout::GetComputedWrappingWidth() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558986)

Комментарий исходника

```
Returns the computed wrap location for this layout
```

<a id="sym-1564621"></a>

## FSlateEditableTextLayout::GetAutoWrapText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 254 · prototype

```
bool FSlateEditableTextLayout::GetAutoWrapText() const
```

[Разбор связанной реализации](symbols-1559.md#sym-1558987)

Комментарий исходника

```
Returns whether or not we are auto wrapping text
```

<a id="sym-1564622"></a>

## FSlateEditableTextLayout::HandleFocusReceived

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 257 · prototype

```
bool FSlateEditableTextLayout::HandleFocusReceived(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558988)

Комментарий исходника

```
Called when our parent widget receives focus
```

<a id="sym-1564623"></a>

## FSlateEditableTextLayout::HandleFocusLost

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 260 · prototype

```
bool FSlateEditableTextLayout::HandleFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558989)

Комментарий исходника

```
Called when our parent widget loses focus
```

<a id="sym-1564624"></a>

## FSlateEditableTextLayout::HandleKeyChar

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 263 · prototype

```
FReply FSlateEditableTextLayout::HandleKeyChar(const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558990)

Комментарий исходника

```
Called to handle an OnKeyChar event from our parent widget
```

<a id="sym-1564625"></a>

## FSlateEditableTextLayout::HandleKeyDown

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 266 · prototype

```
FReply FSlateEditableTextLayout::HandleKeyDown(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558991)

Комментарий исходника

```
Called to handle an OnKeyDown event from our parent widget
```

<a id="sym-1564626"></a>

## FSlateEditableTextLayout::HandleKeyUp

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 269 · prototype

```
FReply FSlateEditableTextLayout::HandleKeyUp(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558992)

Комментарий исходника

```
Called to handle an OnKeyUp event from our parent widget
```

<a id="sym-1564627"></a>

## FSlateEditableTextLayout::HandleMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 272 · prototype

```
FReply FSlateEditableTextLayout::HandleMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558993)

Комментарий исходника

```
Called to handle an OnMouseButtonDown event from our parent widget
```

<a id="sym-1564628"></a>

## FSlateEditableTextLayout::HandleMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 275 · prototype

```
FReply FSlateEditableTextLayout::HandleMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558994)

Комментарий исходника

```
Called to handle an OnMouseButtonUp event from our parent widget
```

<a id="sym-1564629"></a>

## FSlateEditableTextLayout::HandleMouseMove

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 278 · prototype

```
FReply FSlateEditableTextLayout::HandleMouseMove(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558995)

Комментарий исходника

```
Called to handle an OnMouseMove event from our parent widget
```

<a id="sym-1564630"></a>

## FSlateEditableTextLayout::HandleMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 281 · prototype

```
FReply FSlateEditableTextLayout::HandleMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558996)

Комментарий исходника

```
Called to handle an OnMouseButtonDoubleClick event from our parent widget
```

<a id="sym-1564631"></a>

## FSlateEditableTextLayout::HandleEscape

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 284 · prototype

```
bool FSlateEditableTextLayout::HandleEscape()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558997)

Комментарий исходника

```
Called to handle an escape action acting on the current selection
```

<a id="sym-1564632"></a>

## FSlateEditableTextLayout::HandleBackspace

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 287 · prototype

```
bool FSlateEditableTextLayout::HandleBackspace()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558998)

Комментарий исходника

```
Called to handle a backspace action acting on the current selection or at the cursor position
```

<a id="sym-1564633"></a>

## FSlateEditableTextLayout::HandleDelete

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 290 · prototype

```
bool FSlateEditableTextLayout::HandleDelete()
```

[Разбор связанной реализации](symbols-1559.md#sym-1558999)

Комментарий исходника

```
Called to handle a delete action acting on the current selection or at the cursor position
```

<a id="sym-1564634"></a>

## FSlateEditableTextLayout::HandleTypeChar

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 293 · prototype

```
bool FSlateEditableTextLayout::HandleTypeChar(const TCHAR InChar)
```

[Разбор связанной реализации](symbols-1559.md#sym-1559000)

Комментарий исходника

```
Called to handle a typing a character on the current selection or at the cursor position
```

<a id="sym-1564635"></a>

## FSlateEditableTextLayout::HandleCarriageReturn

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 296 · prototype

```
bool FSlateEditableTextLayout::HandleCarriageReturn(bool isRepeat,int32 UserIndex=0)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559001)

Комментарий исходника

```
Called to handle a carriage return action acting on the current selection or at the cursor position
```

<a id="sym-1564636"></a>

## FSlateEditableTextLayout::CanExecuteDelete

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 299 · prototype

```
bool FSlateEditableTextLayout::CanExecuteDelete() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559002)

Комментарий исходника

```
Are we able to delete the currently selected text?
```

<a id="sym-1564637"></a>

## FSlateEditableTextLayout::DeleteSelectedText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 302 · prototype

```
void FSlateEditableTextLayout::DeleteSelectedText()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559003)

Комментарий исходника

```
Delete any currently selected text
```

<a id="sym-1564638"></a>

## FSlateEditableTextLayout::AnyTextSelected

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 305 · prototype

```
bool FSlateEditableTextLayout::AnyTextSelected() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559004)

Комментарий исходника

```
Query to see if any text is selected within the document
```

<a id="sym-1564639"></a>

## FSlateEditableTextLayout::IsTextSelectedAt

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 308 · prototype

```
bool FSlateEditableTextLayout::IsTextSelectedAt(const FGeometry & MyGeometry,const UE::Slate::FDeprecateVector2DParameter & ScreenSpacePosition) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559005)

Комментарий исходника

```
Query to see if the text under the given position is currently selected
```

<a id="sym-1564640"></a>

## FSlateEditableTextLayout::IsTextSelectedAt

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 311 · prototype

```
bool FSlateEditableTextLayout::IsTextSelectedAt(const UE::Slate::FDeprecateVector2DParameter & InLocalPosition) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559006)

Комментарий исходника

```
Query to see if the text under the given position is currently selected (the position is local to the text layout space)
```

<a id="sym-1564641"></a>

## FSlateEditableTextLayout::CanExecuteSelectAll

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 314 · prototype

```
bool FSlateEditableTextLayout::CanExecuteSelectAll() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559007)

Комментарий исходника

```
Are we able to execute the "Select All" command?
```

<a id="sym-1564642"></a>

## FSlateEditableTextLayout::SelectAllText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 317 · prototype

```
void FSlateEditableTextLayout::SelectAllText()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559008)

Комментарий исходника

```
Select all the text in the document
```

<a id="sym-1564643"></a>

## FSlateEditableTextLayout::SelectWordAt

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 320 · prototype

```
void FSlateEditableTextLayout::SelectWordAt(const FGeometry & MyGeometry,const UE::Slate::FDeprecateVector2DParameter & ScreenSpacePosition)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559009)

Комментарий исходника

```
Select the word under the given position
```

<a id="sym-1564644"></a>

## FSlateEditableTextLayout::SelectWordAt

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 323 · prototype

```
void FSlateEditableTextLayout::SelectWordAt(const UE::Slate::FDeprecateVector2DParameter & InLocalPosition)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559010)

Комментарий исходника

```
Select the word under the given position (the position is local to the text layout space)
```

<a id="sym-1564645"></a>

## FSlateEditableTextLayout::SelectText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 326 · prototype

```
void FSlateEditableTextLayout::SelectText(const FTextLocation & InSelectionStart,const FTextLocation & InCursorLocation)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559011)

Комментарий исходника

```
Select a block of text
```

<a id="sym-1564646"></a>

## FSlateEditableTextLayout::ClearSelection

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 329 · prototype

```
void FSlateEditableTextLayout::ClearSelection()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559012)

Комментарий исходника

```
Clear the active text selection
```

<a id="sym-1564647"></a>

## FSlateEditableTextLayout::CanExecuteCut

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 332 · prototype

```
bool FSlateEditableTextLayout::CanExecuteCut() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559013)

Комментарий исходника

```
Are we able to cut the currently selected text?
```

<a id="sym-1564648"></a>

## FSlateEditableTextLayout::CutSelectedTextToClipboard

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 335 · prototype

```
void FSlateEditableTextLayout::CutSelectedTextToClipboard()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559014)

Комментарий исходника

```
Cut the currently selected text and place it on the clipboard
```

<a id="sym-1564649"></a>

## FSlateEditableTextLayout::CanExecuteCopy

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 338 · prototype

```
bool FSlateEditableTextLayout::CanExecuteCopy() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559015)

Комментарий исходника

```
Are we able to copy the currently selected text?
```

<a id="sym-1564650"></a>

## FSlateEditableTextLayout::CopySelectedTextToClipboard

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 341 · prototype

```
void FSlateEditableTextLayout::CopySelectedTextToClipboard()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559016)

Комментарий исходника

```
Copy the currently selected text and place it on the clipboard
```

<a id="sym-1564651"></a>

## FSlateEditableTextLayout::CanExecutePaste

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 344 · prototype

```
bool FSlateEditableTextLayout::CanExecutePaste() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559017)

Комментарий исходника

```
Are we able to paste the text from the clipboard into this document?
```

<a id="sym-1564652"></a>

## FSlateEditableTextLayout::PasteTextFromClipboard

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 347 · prototype

```
void FSlateEditableTextLayout::PasteTextFromClipboard()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559018)

Комментарий исходника

```
Paste the text from the clipboard into this document
```

<a id="sym-1564653"></a>

## FSlateEditableTextLayout::InsertTextAtCursor

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 350 · prototype

```
void FSlateEditableTextLayout::InsertTextAtCursor(const FString & InString)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559019)

Комментарий исходника

```
Insert the given text at the current cursor position, correctly taking into account new line characters
```

<a id="sym-1564654"></a>

## FSlateEditableTextLayout::InsertRunAtCursor

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 353 · prototype

```
void FSlateEditableTextLayout::InsertRunAtCursor(TSharedRef<IRun> InRun)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559025)

Комментарий исходника

```
Insert the given run at the current cursor position
```

<a id="sym-1564655"></a>

## FSlateEditableTextLayout::MoveCursor

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 356 · prototype

```
bool FSlateEditableTextLayout::MoveCursor(const FMoveCursor & InArgs)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559026)

Комментарий исходника

```
Move the cursor in the document using the specified move method
```

<a id="sym-1564656"></a>

## FSlateEditableTextLayout::GoTo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 359 · prototype

```
void FSlateEditableTextLayout::GoTo(const FTextLocation & NewLocation)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559027)

Комментарий исходника

```
Move the cursor to the given location in the document (will also scroll to this point)
```

<a id="sym-1564657"></a>

## FSlateEditableTextLayout::GoTo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 362 · prototype

```
void FSlateEditableTextLayout::GoTo(const ETextLocation NewLocation)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559028)

Комментарий исходника

```
Move the cursor specified location
```

<a id="sym-1564658"></a>

## FSlateEditableTextLayout::JumpTo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 365 · prototype

```
void FSlateEditableTextLayout::JumpTo(ETextLocation JumpLocation,ECursorAction Action)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559029)

Комментарий исходника

```
Jump the cursor to the given location in the document
```

<a id="sym-1564659"></a>

## FSlateEditableTextLayout::ScrollTo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 368 · prototype

```
void FSlateEditableTextLayout::ScrollTo(const FTextLocation & NewLocation)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559031)

Комментарий исходника

```
Scroll to the given location in the document (without moving the cursor)
```

<a id="sym-1564660"></a>

## FSlateEditableTextLayout::ScrollTo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 371 · prototype

```
void FSlateEditableTextLayout::ScrollTo(const ETextLocation NewLocation)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559032)

Комментарий исходника

```
Scroll to the given location in the document (without moving the cursor)
```

<a id="sym-1564661"></a>

## FSlateEditableTextLayout::UpdateCursorHighlight

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 374 · prototype

```
void FSlateEditableTextLayout::UpdateCursorHighlight()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559033)

Комментарий исходника

```
Update the active cursor highlight based on the state of the text layout
```

<a id="sym-1564662"></a>

## FSlateEditableTextLayout::RemoveCursorHighlight

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 377 · prototype

```
void FSlateEditableTextLayout::RemoveCursorHighlight()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559034)

Комментарий исходника

```
Remove any active cursor highlights
```

<a id="sym-1564663"></a>

## FSlateEditableTextLayout::UpdatePreferredCursorScreenOffsetInLine

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 380 · prototype

```
void FSlateEditableTextLayout::UpdatePreferredCursorScreenOffsetInLine()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559035)

Комментарий исходника

```
Update the preferred offset of the cursor, based on the current state of the text layout
```

<a id="sym-1564664"></a>

## FSlateEditableTextLayout::ApplyToSelection

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 383 · prototype

```
void FSlateEditableTextLayout::ApplyToSelection(const FRunInfo & InRunInfo,const FTextBlockStyle & InStyle)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559036)

Комментарий исходника

```
Apply the given style to the currently selected text (or insert a new run at the current cursor position if no text is selected)
```

<a id="sym-1564665"></a>

## FSlateEditableTextLayout::GetRunUnderCursor

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 386 · prototype

```
TSharedPtr<const IRun> FSlateEditableTextLayout::GetRunUnderCursor() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559037)

Комментарий исходника

```
Get the run currently under the cursor, or null if there is no run currently under the cursor
```

<a id="sym-1564666"></a>

## FSlateEditableTextLayout::GetSelectedRuns

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 389 · prototype

```
TArray<TSharedRef<const IRun>> FSlateEditableTextLayout::GetSelectedRuns() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559038)

Комментарий исходника

```
Get the runs currently that are current selected, some of which may be only partially selected
```

<a id="sym-1564667"></a>

## FSlateEditableTextLayout::GetCursorLocation

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 392 · prototype

```
FTextLocation FSlateEditableTextLayout::GetCursorLocation() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559039)

Комментарий исходника

```
Get the interaction position of the cursor (where to insert, delete, etc, text from/to)
```

<a id="sym-1564668"></a>

## FSlateEditableTextLayout::TranslatedLocation

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 400 · prototype

```
FTextLocation FSlateEditableTextLayout::TranslatedLocation(const FTextLocation & CurrentLocation,int8 Direction) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559040)

Комментарий исходника

```
Given a location and a Direction to offset, return a new location.

@param CurrentLocation    Cursor location from which to offset
@param Direction   Positive means right, negative means left.
```

<a id="sym-1564669"></a>

## FSlateEditableTextLayout::TranslateLocationVertical

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 411 · prototype

```
void FSlateEditableTextLayout::TranslateLocationVertical(const FTextLocation & Location,int32 NumLinesToMove,float GeometryScale,FTextLocation & OutCursorPosition,TOptional<SlateEditableTextTypes::ECursorAlignment> & OutCursorAlignment) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559041)

Комментарий исходника

```
Given a location and a Direction to offset, return a new location.

@param Location              Cursor location from which to offset
@param NumLinesToMove        Number of lines to move in a given direction. Positive means down, negative means up.
@param GeometryScale         Geometry DPI scale at which the widget is being rendered
@param OutCursorPosition     Fill with the updated cursor position.
@param OutCursorAlignment    Optionally fill with a new cursor alignment (will be auto-calculated if not set).
```

<a id="sym-1564670"></a>

## FSlateEditableTextLayout::ScanForWordBoundary

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 414 · prototype

```
FTextLocation FSlateEditableTextLayout::ScanForWordBoundary(const FTextLocation & Location,int8 Direction) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559042)

Комментарий исходника

```
Find the closest word boundary
```

<a id="sym-1564671"></a>

## FSlateEditableTextLayout::GetCharacterAt

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 417 · prototype

```
TCHAR FSlateEditableTextLayout::GetCharacterAt(const FTextLocation & Location) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559043)

Комментарий исходника

```
Get the character at Location
```

<a id="sym-1564672"></a>

## FSlateEditableTextLayout::IsAtBeginningOfDocument

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 420 · prototype

```
bool FSlateEditableTextLayout::IsAtBeginningOfDocument(const FTextLocation & Location) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559044)

Комментарий исходника

```
Are we at the beginning of all the text.
```

<a id="sym-1564673"></a>

## FSlateEditableTextLayout::IsAtEndOfDocument

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 423 · prototype

```
bool FSlateEditableTextLayout::IsAtEndOfDocument(const FTextLocation & Location) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559045)

Комментарий исходника

```
Are we at the end of all the text.
```

<a id="sym-1564674"></a>

## FSlateEditableTextLayout::IsAtBeginningOfLine

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 426 · prototype

```
bool FSlateEditableTextLayout::IsAtBeginningOfLine(const FTextLocation & Location) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559046)

Комментарий исходника

```
Is this location the beginning of a line
```

<a id="sym-1564675"></a>

## FSlateEditableTextLayout::IsAtEndOfLine

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 429 · prototype

```
bool FSlateEditableTextLayout::IsAtEndOfLine(const FTextLocation & Location) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559047)

Комментарий исходника

```
Is this location the end of a line.
```

<a id="sym-1564676"></a>

## FSlateEditableTextLayout::IsAtWordStart

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 432 · prototype

```
bool FSlateEditableTextLayout::IsAtWordStart(const FTextLocation & Location) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559048)

Комментарий исходника

```
Are we currently at the beginning of a word
```

<a id="sym-1564677"></a>

## FSlateEditableTextLayout::RestoreOriginalText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 435 · prototype

```
void FSlateEditableTextLayout::RestoreOriginalText()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559049)

Комментарий исходника

```
Restores the text to the original state
```

<a id="sym-1564678"></a>

## FSlateEditableTextLayout::HasTextChangedFromOriginal

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 438 · prototype

```
bool FSlateEditableTextLayout::HasTextChangedFromOriginal() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559050)

Комментарий исходника

```
Returns whether the current text varies from the original
```

<a id="sym-1564679"></a>

## FSlateEditableTextLayout::BeginEditTransation

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 441 · function

```
void FSlateEditableTextLayout::BeginEditTransation()
```

Передаёт управление BeginEditTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 441–444

```
443 Вызывает BeginEditTransaction()
```

<a id="sym-1564680"></a>

## FSlateEditableTextLayout::BeginEditTransaction

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 446 · prototype

```
void FSlateEditableTextLayout::BeginEditTransaction()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559051)

Комментарий исходника

```
Called to begin an undoable editable text transaction
```

<a id="sym-1564681"></a>

## FSlateEditableTextLayout::EndEditTransaction

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 449 · prototype

```
void FSlateEditableTextLayout::EndEditTransaction()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559052)

Комментарий исходника

```
Called to end an undoable editable text transaction
```

<a id="sym-1564682"></a>

## FSlateEditableTextLayout::PushUndoState

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 452 · prototype

```
void FSlateEditableTextLayout::PushUndoState(const SlateEditableTextTypes::FUndoState & InUndoState)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559053)

Комментарий исходника

```
Push the given undo state onto the undo stack
```

<a id="sym-1564683"></a>

## FSlateEditableTextLayout::ClearUndoStates

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 455 · prototype

```
void FSlateEditableTextLayout::ClearUndoStates()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559054)

Комментарий исходника

```
Clear the current undo stack
```

<a id="sym-1564684"></a>

## FSlateEditableTextLayout::MakeUndoState

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 458 · prototype

```
void FSlateEditableTextLayout::MakeUndoState(SlateEditableTextTypes::FUndoState & OutUndoState)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559055)

Комментарий исходника

```
Create an undo state that reflects the current state of the document
```

<a id="sym-1564685"></a>

## FSlateEditableTextLayout::CanExecuteUndo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 461 · prototype

```
bool FSlateEditableTextLayout::CanExecuteUndo() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559056)

Комментарий исходника

```
Are we currently able to execute an undo action?
```

<a id="sym-1564686"></a>

## FSlateEditableTextLayout::Undo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 464 · prototype

```
void FSlateEditableTextLayout::Undo()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559057)

Комментарий исходника

```
Execute an undo action
```

<a id="sym-1564687"></a>

## FSlateEditableTextLayout::CanExecuteRedo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 467 · prototype

```
bool FSlateEditableTextLayout::CanExecuteRedo() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559058)

Комментарий исходника

```
Are we currently able to execute a redo action?
```

<a id="sym-1564688"></a>

## FSlateEditableTextLayout::Redo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 470 · prototype

```
void FSlateEditableTextLayout::Redo()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559059)

Комментарий исходника

```
Execute a redo action
```

<a id="sym-1564689"></a>

## FSlateEditableTextLayout::SaveText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 472 · prototype

```
void FSlateEditableTextLayout::SaveText(const FText & TextToSave)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559060)

<a id="sym-1564690"></a>

## FSlateEditableTextLayout::LoadText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 474 · prototype

```
void FSlateEditableTextLayout::LoadText()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559061)

<a id="sym-1564691"></a>

## FSlateEditableTextLayout::ComputeVolatility

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 476 · prototype

```
bool FSlateEditableTextLayout::ComputeVolatility() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559062)

<a id="sym-1564692"></a>

## FSlateEditableTextLayout::Tick

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 478 · prototype

```
void FSlateEditableTextLayout::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559064)

<a id="sym-1564693"></a>

## FSlateEditableTextLayout::OnPaint

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 481 · function

```
int32 FSlateEditableTextLayout::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled)
```

AST · строки 481–484

```
483 Возвращает const_cast<const FSlateEditableTextLayout*>(this)->OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1564694"></a>

## FSlateEditableTextLayout::OnPaint

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 485 · prototype

```
int32 FSlateEditableTextLayout::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559065)

<a id="sym-1564695"></a>

## FSlateEditableTextLayout::SetCachedSize

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 487 · prototype

```
void FSlateEditableTextLayout::SetCachedSize(const FGeometry & AllottedGeometry)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559066)

<a id="sym-1564696"></a>

## FSlateEditableTextLayout::CacheDesiredSize

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 489 · prototype

```
void FSlateEditableTextLayout::CacheDesiredSize(float LayoutScaleMultiplier)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559067)

<a id="sym-1564697"></a>

## FSlateEditableTextLayout::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 491 · prototype

```
FVector2D FSlateEditableTextLayout::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559068)

<a id="sym-1564698"></a>

## FSlateEditableTextLayout::GetChildren

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 493 · prototype

```
FChildren * FSlateEditableTextLayout::GetChildren()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559069)

<a id="sym-1564699"></a>

## FSlateEditableTextLayout::OnArrangeChildren

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 495 · prototype

```
void FSlateEditableTextLayout::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559070)

<a id="sym-1564700"></a>

## FSlateEditableTextLayout::GetSize

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 497 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateEditableTextLayout::GetSize() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559071)

<a id="sym-1564701"></a>

## FSlateEditableTextLayout::BuildDefaultContextMenu

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 499 · prototype

```
TSharedRef<SWidget> FSlateEditableTextLayout::BuildDefaultContextMenu(const TSharedPtr<FExtender> & InMenuExtender) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559072)

<a id="sym-1564702"></a>

## FSlateEditableTextLayout::HasActiveContextMenu

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 501 · prototype

```
bool FSlateEditableTextLayout::HasActiveContextMenu() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559073)

<a id="sym-1564703"></a>

## FSlateEditableTextLayout::GetCurrentTextLine

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 508 · prototype

```
void FSlateEditableTextLayout::GetCurrentTextLine(FString & OutTextLine) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559074)

Комментарий исходника

```
Fill OutTextLine with the text line where the current cursor location is at

@param OutTextLine   FString of the line
```

<a id="sym-1564704"></a>

## FSlateEditableTextLayout::GetTextLine

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 516 · prototype

```
void FSlateEditableTextLayout::GetTextLine(const int32 InLineIndex,FString & OutTextLine) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559075)

Комментарий исходника

```
Fill OutTextLine with the text line at the specified index

@param InLineIndex   Index of the line
@param OutTextLine   FString of the line
```

<a id="sym-1564705"></a>

## FSlateEditableTextLayout::ToggleVirtualKeyboard

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 519 · prototype

```
void FSlateEditableTextLayout::ToggleVirtualKeyboard(bool bShow,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559104)

Комментарий исходника

```
Function to spawn virtual keyboard on demand
```

<a id="sym-1564706"></a>

## FSlateEditableTextLayout::SetOnAllFontFacesFinishLoadingDelegate

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 522 · prototype

```
void FSlateEditableTextLayout::SetOnAllFontFacesFinishLoadingDelegate(const FSimpleDelegate & InAllFontFacesFinishLoadingDelegate)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559105)

Комментарий исходника

```
Sets the delegate for the internal text layout that is Called when all font faces for the text have finished loading asynchronously.
```

<a id="sym-1564707"></a>

## FSlateEditableTextLayout::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 525 · prototype

```
void FSlateEditableTextLayout::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559106)

Комментарий исходника

```
Sets the paint policy to use for text if the font faces are still async loading.
```

<a id="sym-1564708"></a>

## FSlateEditableTextLayout::BroadcastOnTextChanged

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 529 · prototype

```
void FSlateEditableTextLayout::BroadcastOnTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559107)

Комментарий исходника

```
Function to call OnTextChanged on the owner widget and to properly set the PreviousText.
```

<a id="sym-1564709"></a>

## FSlateEditableTextLayout::OnBoundTextChanged

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 532 · function

```
void FSlateEditableTextLayout::OnBoundTextChanged(SWidget & Widget,FSlateEditableTextLayout & SlateTextLayout)
```

Передаёт управление SlateTextLayout.OnBoundTextChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 532–535

```
534 Вызывает SlateTextLayout.OnBoundTextChanged()
```

<a id="sym-1564710"></a>

## FSlateEditableTextLayout::OnBoundTextChanged

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 538 · prototype

```
void FSlateEditableTextLayout::OnBoundTextChanged()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559108)

Комментарий исходника

```
Function called when the BoundText attribute changes or called manually from SetText. Will call the Widget's OnTextChanged
```

<a id="sym-1564711"></a>

## FSlateEditableTextLayout::OnBoundSearchTextChanged

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 541 · prototype

```
void FSlateEditableTextLayout::OnBoundSearchTextChanged(SWidget & Widget,FSlateEditableTextLayout & SlateTextLayout)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559109)

Комментарий исходника

```
Function called when the BoundSearchText attribute changes
```

<a id="sym-1564712"></a>

## FSlateEditableTextLayout::OnIsReadOnlyChanged

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 544 · prototype

```
void FSlateEditableTextLayout::OnIsReadOnlyChanged(SWidget & Widget,FSlateEditableTextLayout & SlateTextLayout)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559110)

Комментарий исходника

```
Function called when the bIsReadOnlyAttribute attribute changes
```

<a id="sym-1564713"></a>

## FSlateEditableTextLayout::InsertTextAtCursorImpl

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 547 · prototype

```
void FSlateEditableTextLayout::InsertTextAtCursorImpl(const FString & InString)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559020)

Комментарий исходника

```
Insert the given text at the current cursor position, correctly taking into account new line characters
```

<a id="sym-1564714"></a>

## FSlateEditableTextLayout::InsertNewLineAtCursorImpl

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 550 · prototype

```
void FSlateEditableTextLayout::InsertNewLineAtCursorImpl()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559022)

Комментарий исходника

```
Insert a new-line at the current cursor position
```

<a id="sym-1564715"></a>

## FSlateEditableTextLayout::RefreshImpl

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 553 · prototype

```
bool FSlateEditableTextLayout::RefreshImpl(const FText * InTextToSet,const bool bForce=false)
```

[Разбор связанной реализации](symbols-1559.md#sym-1558978)

Комментарий исходника

```
Implementation of Refresh that actually updates the layout. Optionally takes text to set, or will use the current editable text if none if provided
```

<a id="sym-1564716"></a>

## FSlateEditableTextLayout::CreateTextOrPasswordRun

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 556 · prototype

```
TSharedRef<IRun> FSlateEditableTextLayout::CreateTextOrPasswordRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559023)

Комментарий исходника

```
Create a text or password run using the given text and style
```

<a id="sym-1564717"></a>

## FSlateEditableTextLayout::OnContextMenuClosed

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 559 · prototype

```
void FSlateEditableTextLayout::OnContextMenuClosed(TSharedRef<IMenu> Menu)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559024)

Комментарий исходника

```
Called when the active context menu is closed
```

<a id="sym-1564718"></a>

## FSlateEditableTextLayout::UpdateTextChangedByVirtualKeyboard

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 561 · prototype

```
void FSlateEditableTextLayout::UpdateTextChangedByVirtualKeyboard()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559063)

<a id="sym-1564719"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::Create

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 569 · prototype

```
TSharedRef<FVirtualKeyboardEntry> FSlateEditableTextLayout::FVirtualKeyboardEntry::Create(FSlateEditableTextLayout & InOwnerLayout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1564720"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::SetTextFromVirtualKeyboard

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 571 · prototype

```
void FSlateEditableTextLayout::FVirtualKeyboardEntry::SetTextFromVirtualKeyboard(const FText & InNewText,ETextEntryType TextEntryType)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559078)

<a id="sym-1564721"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::SetSelectionFromVirtualKeyboard

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 572 · prototype

```
void FSlateEditableTextLayout::FVirtualKeyboardEntry::SetSelectionFromVirtualKeyboard(int InSelStart,int InSelEnd)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559079)

<a id="sym-1564722"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::GetSelection

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 573 · prototype

```
bool FSlateEditableTextLayout::FVirtualKeyboardEntry::GetSelection(int & OutSelStart,int & OutSelEnd)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559081)

<a id="sym-1564723"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::GetText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 575 · prototype

```
FText FSlateEditableTextLayout::FVirtualKeyboardEntry::GetText() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559080)

<a id="sym-1564724"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::GetHintText

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 576 · prototype

```
FText FSlateEditableTextLayout::FVirtualKeyboardEntry::GetHintText() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559082)

<a id="sym-1564725"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::GetVirtualKeyboardType

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 577 · prototype

```
EKeyboardType FSlateEditableTextLayout::FVirtualKeyboardEntry::GetVirtualKeyboardType() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559083)

<a id="sym-1564726"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::GetVirtualKeyboardOptions

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 578 · prototype

```
FVirtualKeyboardOptions FSlateEditableTextLayout::FVirtualKeyboardEntry::GetVirtualKeyboardOptions() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559084)

<a id="sym-1564727"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::IsMultilineEntry

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 579 · prototype

```
bool FSlateEditableTextLayout::FVirtualKeyboardEntry::IsMultilineEntry() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559085)

<a id="sym-1564728"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::IsIntegratedKeyboardEnabled

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 580 · prototype

```
bool FSlateEditableTextLayout::FVirtualKeyboardEntry::IsIntegratedKeyboardEnabled() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559086)

<a id="sym-1564729"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::FVirtualKeyboardEntry

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 583 · prototype

```
FSlateEditableTextLayout::FVirtualKeyboardEntry::FVirtualKeyboardEntry(FSlateEditableTextLayout & InOwnerLayout)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559077)

<a id="sym-1564730"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::Create

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 596 · prototype

```
TSharedRef<FTextInputMethodContext> FSlateEditableTextLayout::FTextInputMethodContext::Create(FSlateEditableTextLayout & InOwnerLayout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1564731"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::CacheWindow

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 598 · prototype

```
void FSlateEditableTextLayout::FTextInputMethodContext::CacheWindow()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559099)

<a id="sym-1564732"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::KillContext

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 600 · function

```
void FSlateEditableTextLayout::FTextInputMethodContext::KillContext()
```

AST · строки 600–604

```
602 Записывает в OwnerLayout значение nullptr
603 Записывает в bIsComposing значение false
```

<a id="sym-1564733"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetCompositionRange

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 606 · function

```
FTextRange FSlateEditableTextLayout::FTextInputMethodContext::GetCompositionRange() const
```

Возвращает результат FTextRange с аргументами CompositionBeginIndex, CompositionBeginIndex + CompositionLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает FTextRange(CompositionBeginIndex, CompositionBeginIndex + CompositionLength)
```

<a id="sym-1564734"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::UpdateCachedGeometry

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 611 · function

```
bool FSlateEditableTextLayout::FTextInputMethodContext::UpdateCachedGeometry(const FGeometry & InAllottedGeometry)
```

AST · строки 611–619

```
613 Если (CachedGeometry != InAllottedGeometry)
615   Записывает в CachedGeometry значение InAllottedGeometry
616   Возвращает true
618 Возвращает false
```

<a id="sym-1564735"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::IsComposing

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 621 · prototype

```
bool FSlateEditableTextLayout::FTextInputMethodContext::IsComposing()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559089)

<a id="sym-1564736"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::IsReadOnly

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 622 · prototype

```
bool FSlateEditableTextLayout::FTextInputMethodContext::IsReadOnly()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559090)

<a id="sym-1564737"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetTextLength

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 623 · prototype

```
uint32 FSlateEditableTextLayout::FTextInputMethodContext::GetTextLength()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559091)

<a id="sym-1564738"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetSelectionRange

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 624 · prototype

```
void FSlateEditableTextLayout::FTextInputMethodContext::GetSelectionRange(uint32 & BeginIndex,uint32 & Length,ECaretPosition & CaretPosition)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559092)

<a id="sym-1564739"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::SetSelectionRange

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 625 · prototype

```
void FSlateEditableTextLayout::FTextInputMethodContext::SetSelectionRange(const uint32 BeginIndex,const uint32 Length,const ECaretPosition CaretPosition)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559093)

<a id="sym-1564740"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetTextInRange

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 626 · prototype

```
void FSlateEditableTextLayout::FTextInputMethodContext::GetTextInRange(const uint32 BeginIndex,const uint32 Length,FString & OutString)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559094)

<a id="sym-1564741"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::SetTextInRange

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 627 · prototype

```
void FSlateEditableTextLayout::FTextInputMethodContext::SetTextInRange(const uint32 BeginIndex,const uint32 Length,const FString & InString)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559095)

<a id="sym-1564742"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetCharacterIndexFromPoint

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 628 · prototype

```
int32 FSlateEditableTextLayout::FTextInputMethodContext::GetCharacterIndexFromPoint(const FVector2D & Point)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559096)

<a id="sym-1564743"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetTextBounds

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 629 · prototype

```
bool FSlateEditableTextLayout::FTextInputMethodContext::GetTextBounds(const uint32 BeginIndex,const uint32 Length,FVector2D & Position,FVector2D & Size)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559097)

<a id="sym-1564744"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetScreenBounds

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 630 · prototype

```
void FSlateEditableTextLayout::FTextInputMethodContext::GetScreenBounds(FVector2D & Position,FVector2D & Size)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559098)

<a id="sym-1564745"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetWindow

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 631 · prototype

```
TSharedPtr<FGenericWindow> FSlateEditableTextLayout::FTextInputMethodContext::GetWindow()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559100)

<a id="sym-1564746"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::BeginComposition

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 632 · prototype

```
void FSlateEditableTextLayout::FTextInputMethodContext::BeginComposition()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559101)

<a id="sym-1564747"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::UpdateCompositionRange

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 633 · prototype

```
void FSlateEditableTextLayout::FTextInputMethodContext::UpdateCompositionRange(const int32 InBeginIndex,const uint32 InLength)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559102)

<a id="sym-1564748"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::EndComposition

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 634 · prototype

```
void FSlateEditableTextLayout::FTextInputMethodContext::EndComposition()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559103)

<a id="sym-1564749"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::FTextInputMethodContext

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextLayout.h, строка 637 · prototype

```
FSlateEditableTextLayout::FTextInputMethodContext::FTextInputMethodContext(FSlateEditableTextLayout & InOwnerLayout)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559088)

<a id="sym-1564750"></a>

## SlateEditableTextTypes::FCursorInfo::FCursorInfo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 34 · function

```
SlateEditableTextTypes::FCursorInfo::FCursorInfo()
```

AST · строки 34–40

```
35 Инициализирует — : CursorPosition() , CursorAlignment(ECursorAlignment::Left) , CursorTextDirection(TextBiDi::ETextDirection::LeftToRight) , LastCursorInteractionTime(0)
39 Пустое тело функции.
```

<a id="sym-1564751"></a>

## SlateEditableTextTypes::FCursorInfo::GetCursorLocation

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 43 · function

```
FTextLocation SlateEditableTextTypes::FCursorInfo::GetCursorLocation() const
```

AST · строки 43–46

```
45 Возвращает CursorPosition
```

<a id="sym-1564752"></a>

## SlateEditableTextTypes::FCursorInfo::GetCursorAlignment

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 49 · function

```
ECursorAlignment SlateEditableTextTypes::FCursorInfo::GetCursorAlignment() const
```

AST · строки 49–52

```
51 Возвращает CursorAlignment
```

<a id="sym-1564753"></a>

## SlateEditableTextTypes::FCursorInfo::GetCursorTextDirection

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 55 · function

```
TextBiDi::ETextDirection SlateEditableTextTypes::FCursorInfo::GetCursorTextDirection() const
```

AST · строки 55–58

```
57 Возвращает CursorTextDirection
```

<a id="sym-1564754"></a>

## SlateEditableTextTypes::FCursorInfo::GetCursorInteractionLocation

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 61 · function

```
FTextLocation SlateEditableTextTypes::FCursorInfo::GetCursorInteractionLocation() const
```

AST · строки 61–65

```
64 Возвращает FTextLocation(CursorPosition, (CursorAlignment == ECursorAlignment::Right) ? 1 : 0)
```

<a id="sym-1564755"></a>

## SlateEditableTextTypes::FCursorInfo::GetLastCursorInteractionTime

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 67 · function

```
double SlateEditableTextTypes::FCursorInfo::GetLastCursorInteractionTime() const
```

AST · строки 67–70

```
69 Возвращает LastCursorInteractionTime
```

<a id="sym-1564756"></a>

## SlateEditableTextTypes::FCursorInfo::UpdateLastCursorInteractionTime

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 73 · prototype

```
void SlateEditableTextTypes::FCursorInfo::UpdateLastCursorInteractionTime()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559111)

Комментарий исходника

```
Update the last cursor interaction time to now
```

<a id="sym-1564757"></a>

## SlateEditableTextTypes::FCursorInfo::SetCursorLocationAndCalculateAlignment

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 76 · prototype

```
void SlateEditableTextTypes::FCursorInfo::SetCursorLocationAndCalculateAlignment(const FTextLayout & InTextLayout,const FTextLocation & InCursorPosition)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559112)

Комментарий исходника

```
Set the position of the cursor, and then work out the correct alignment based on the current text layout
```

<a id="sym-1564758"></a>

## SlateEditableTextTypes::FCursorInfo::SetCursorLocationAndAlignment

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 79 · prototype

```
void SlateEditableTextTypes::FCursorInfo::SetCursorLocationAndAlignment(const FTextLayout & InTextLayout,const FTextLocation & InCursorPosition,const ECursorAlignment InCursorAlignment)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559113)

Комментарий исходника

```
Set the literal position and alignment of the cursor
```

<a id="sym-1564759"></a>

## SlateEditableTextTypes::FCursorInfo::CreateUndo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 82 · prototype

```
FCursorInfo SlateEditableTextTypes::FCursorInfo::CreateUndo() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559114)

Комментарий исходника

```
Create an undo for this cursor data
```

<a id="sym-1564760"></a>

## SlateEditableTextTypes::FCursorInfo::RestoreFromUndo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 85 · prototype

```
void SlateEditableTextTypes::FCursorInfo::RestoreFromUndo(const FCursorInfo & UndoData)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559115)

Комментарий исходника

```
Restore this cursor data from an undo
```

<a id="sym-1564761"></a>

## SlateEditableTextTypes::FScrollInfo::FScrollInfo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 117 · function

```
SlateEditableTextTypes::FScrollInfo::FScrollInfo()
```

AST · строки 117–121

```
118 Инициализирует — : Position() , Alignment(ECursorAlignment::Left)
120 Пустое тело функции.
```

<a id="sym-1564762"></a>

## SlateEditableTextTypes::FScrollInfo::FScrollInfo

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 123 · function

```
SlateEditableTextTypes::FScrollInfo::FScrollInfo(const FTextLocation InPosition,const ECursorAlignment InAlignment)
```

AST · строки 123–127

```
124 Инициализирует — : Position(InPosition) , Alignment(InAlignment)
126 Пустое тело функции.
```

<a id="sym-1564763"></a>

## SlateEditableTextTypes::FCursorLineHighlighter::Create

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 140 · prototype

```
TSharedRef<FCursorLineHighlighter> SlateEditableTextTypes::FCursorLineHighlighter::Create(const FCursorInfo * InCursorInfo)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559119)

<a id="sym-1564764"></a>

## SlateEditableTextTypes::FCursorLineHighlighter::SetCursorBrush

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 142 · prototype

```
void SlateEditableTextTypes::FCursorLineHighlighter::SetCursorBrush(const TAttribute<const FSlateBrush * > & InCursorBrush)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559117)

<a id="sym-1564765"></a>

## SlateEditableTextTypes::FCursorLineHighlighter::OnPaint

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 144 · prototype

```
int32 SlateEditableTextTypes::FCursorLineHighlighter::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const FVector2D Offset,const float Width,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559118)

<a id="sym-1564766"></a>

## SlateEditableTextTypes::FCursorLineHighlighter::SetDrawCursor

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 147 · function

```
void SlateEditableTextTypes::FCursorLineHighlighter::SetDrawCursor(bool bInDrawCursor)
```

Выполняет присваивание bDrawCursor из bInDrawCursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–147

```
147 Записывает в bDrawCursor значение bInDrawCursor
```

<a id="sym-1564767"></a>

## SlateEditableTextTypes::FCursorLineHighlighter::GetDrawCursor

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 149 · function

```
bool SlateEditableTextTypes::FCursorLineHighlighter::GetDrawCursor() const
```

AST · строки 149–149

```
149 Возвращает bDrawCursor
```

<a id="sym-1564768"></a>

## SlateEditableTextTypes::FCursorLineHighlighter::FCursorLineHighlighter

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 152 · prototype

```
SlateEditableTextTypes::FCursorLineHighlighter::FCursorLineHighlighter(const FCursorInfo * InCursorInfo)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559116)

<a id="sym-1564769"></a>

## SlateEditableTextTypes::FTextCompositionHighlighter::Create

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 168 · prototype

```
TSharedRef<FTextCompositionHighlighter> SlateEditableTextTypes::FTextCompositionHighlighter::Create()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559123)

<a id="sym-1564770"></a>

## SlateEditableTextTypes::FTextCompositionHighlighter::SetCompositionBrush

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 170 · prototype

```
void SlateEditableTextTypes::FTextCompositionHighlighter::SetCompositionBrush(const TAttribute<const FSlateBrush * > & InCompositionBrush)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559121)

<a id="sym-1564771"></a>

## SlateEditableTextTypes::FTextCompositionHighlighter::OnPaint

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 172 · prototype

```
int32 SlateEditableTextTypes::FTextCompositionHighlighter::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const FVector2D Offset,const float Width,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559122)

<a id="sym-1564772"></a>

## SlateEditableTextTypes::FTextCompositionHighlighter::FTextCompositionHighlighter

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 175 · prototype

```
SlateEditableTextTypes::FTextCompositionHighlighter::FTextCompositionHighlighter()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559120)

<a id="sym-1564773"></a>

## SlateEditableTextTypes::FTextSelectionHighlighter::Create

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 185 · prototype

```
TSharedRef<FTextSelectionHighlighter> SlateEditableTextTypes::FTextSelectionHighlighter::Create()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559126)

<a id="sym-1564774"></a>

## SlateEditableTextTypes::FTextSelectionHighlighter::OnPaint

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 187 · prototype

```
int32 SlateEditableTextTypes::FTextSelectionHighlighter::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const FVector2D Offset,const float Width,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559125)

<a id="sym-1564775"></a>

## SlateEditableTextTypes::FTextSelectionHighlighter::SetHasKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 189 · function

```
void SlateEditableTextTypes::FTextSelectionHighlighter::SetHasKeyboardFocus(const bool bInHasKeyboardFocus)
```

Выполняет присваивание bHasKeyboardFocus из bInHasKeyboardFocus. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в bHasKeyboardFocus значение bInHasKeyboardFocus
```

<a id="sym-1564776"></a>

## SlateEditableTextTypes::FTextSelectionHighlighter::FTextSelectionHighlighter

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 195 · prototype

```
SlateEditableTextTypes::FTextSelectionHighlighter::FTextSelectionHighlighter()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559124)

<a id="sym-1564777"></a>

## SlateEditableTextTypes::FTextSearchHighlighter::Create

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 205 · prototype

```
TSharedRef<FTextSearchHighlighter> SlateEditableTextTypes::FTextSearchHighlighter::Create()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559129)

<a id="sym-1564778"></a>

## SlateEditableTextTypes::FTextSearchHighlighter::OnPaint

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 207 · prototype

```
int32 SlateEditableTextTypes::FTextSearchHighlighter::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const FVector2D Offset,const float Width,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559128)

<a id="sym-1564779"></a>

## SlateEditableTextTypes::FTextSearchHighlighter::SetHasKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 209 · function

```
void SlateEditableTextTypes::FTextSearchHighlighter::SetHasKeyboardFocus(const bool bInHasKeyboardFocus)
```

Выполняет присваивание bHasKeyboardFocus из bInHasKeyboardFocus. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–212

```
211 Записывает в bHasKeyboardFocus значение bInHasKeyboardFocus
```

<a id="sym-1564780"></a>

## SlateEditableTextTypes::FTextSearchHighlighter::FTextSearchHighlighter

Source/Runtime/Slate/Public/Widgets/Text/SlateEditableTextTypes.h, строка 215 · prototype

```
SlateEditableTextTypes::FTextSearchHighlighter::FTextSearchHighlighter()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559127)

<a id="sym-1564781"></a>

## FSlateTextBlockLayout::FWidgetDesiredSizeArgs::FWidgetDesiredSizeArgs

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 26 · function

```
FSlateTextBlockLayout::FWidgetDesiredSizeArgs::FWidgetDesiredSizeArgs(const FText & InText,const FText & InHighlightText,const float InWrapTextAt,const bool InAutoWrapText,const ETextWrappingPolicy InWrappingPolicy,const ETextTransformPolicy InTransformPolicy,const FMargin & InMargin,const float InLineHeightPercentage,const bool InApplyLineHeightToBottomLine,const ETextJustify::Type InJustification)
```

AST · строки 26–49

```
38 Инициализирует — : Text(InText) , HighlightText(InHighlightText) , Margin(InMargin) , WrapTextAt(InWrapTextAt) , LineHeightPercentage(InLineHeightPercentage) , ApplyLineHeightToBottomLine(InApplyLineHeightToBottomLine) , WrappingPolicy(InWrappingPolicy) , TransformPolicy(InTransformPolicy) , Justification(InJustification) , AutoWrapText(InAutoWrapText)
48 Пустое тело функции.
```

<a id="sym-1564782"></a>

## FSlateTextBlockLayout::FWidgetDesiredSizeArgs::FWidgetDesiredSizeArgs

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 51 · function

```
FSlateTextBlockLayout::FWidgetDesiredSizeArgs::FWidgetDesiredSizeArgs(const FText & InText,const FText & InHighlightText,const float InWrapTextAt,const bool InAutoWrapText,const ETextWrappingPolicy InWrappingPolicy,const ETextTransformPolicy InTransformPolicy,const FMargin & InMargin,const float InLineHeightPercentage,const ETextJustify::Type InJustification)
```

AST · строки 51–73

```
62 Инициализирует — : Text(InText) , HighlightText(InHighlightText) , Margin(InMargin) , WrapTextAt(InWrapTextAt) , LineHeightPercentage(InLineHeightPercentage) , ApplyLineHeightToBottomLine(true) , WrappingPolicy(InWrappingPolicy) , TransformPolicy(InTransformPolicy) , Justification(InJustification) , AutoWrapText(InAutoWrapText)
72 Пустое тело функции.
```

<a id="sym-1564783"></a>

## FSlateTextBlockLayout::FWidgetArgs::FWidgetArgs

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 91 · function

```
FSlateTextBlockLayout::FWidgetArgs::FWidgetArgs(const TAttribute<FText> & InText,const TAttribute<FText> & InHighlightText,const TAttribute<float> & InWrapTextAt,const TAttribute<bool> & InAutoWrapText,const TAttribute<ETextWrappingPolicy> & InWrappingPolicy,const TAttribute<ETextTransformPolicy> & InTransformPolicy,const TAttribute<FMargin> & InMargin,const TAttribute<float> & InLineHeightPercentage,const TAttribute<ETextJustify::Type> & InJustification)
```

AST · строки 91–112

```
102 Инициализирует — : Text(InText) , HighlightText(InHighlightText) , WrapTextAt(InWrapTextAt) , AutoWrapText(InAutoWrapText) , WrappingPolicy(InWrappingPolicy) , TransformPolicy(InTransformPolicy) , Margin(InMargin) , LineHeightPercentage(InLineHeightPercentage) , Justification(InJustification)
111 Пустое тело функции.
```

<a id="sym-1564784"></a>

## FSlateTextBlockLayout::FSlateTextBlockLayout

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 128 · prototype

```
FSlateTextBlockLayout::FSlateTextBlockLayout(SWidget * InOwner,FTextBlockStyle InDefaultTextStyle,const TOptional<ETextShapingMethod> InTextShapingMethod,const TOptional<ETextFlowDirection> InTextFlowDirection,const FCreateSlateTextLayout & InCreateSlateTextLayout,TSharedRef<ITextLayoutMarshaller> InMarshaller,TSharedPtr<IBreakIterator> InLineBreakPolicy)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559130)

Комментарий исходника

```
Constructor
```

<a id="sym-1564785"></a>

## FSlateTextBlockLayout::ConditionallyUpdateTextStyle

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 133 · prototype

```
void FSlateTextBlockLayout::ConditionallyUpdateTextStyle(const FTextBlockStyle & InTextStyle)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559131)

Комментарий исходника

```
Conditionally update the text style if needed
```

<a id="sym-1564786"></a>

## FSlateTextBlockLayout::ConditionallyUpdateTextStyle

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 138 · prototype

```
void FSlateTextBlockLayout::ConditionallyUpdateTextStyle(const FTextBlockStyle::CompareParams & InNewStyleParams)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559132)

Комментарий исходника

```
Conditionally update the text style if needed
```

<a id="sym-1564787"></a>

## FSlateTextBlockLayout::UpdateTextStyle

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 143 · prototype

```
void FSlateTextBlockLayout::UpdateTextStyle(const FTextBlockStyle & InTextStyle)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559133)

Комментарий исходника

```
Update the text style.
```

<a id="sym-1564788"></a>

## FSlateTextBlockLayout::UpdateTextStyle

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 148 · prototype

```
void FSlateTextBlockLayout::UpdateTextStyle(const FTextBlockStyle::CompareParams & InNewStyleParams)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559134)

Комментарий исходника

```
Update the text style.
```

<a id="sym-1564789"></a>

## FSlateTextBlockLayout::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 153 · prototype

```
FVector2D FSlateTextBlockLayout::ComputeDesiredSize(const FWidgetDesiredSizeArgs & InWidgetArgs,const float InScale)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559135)

Комментарий исходника

```
Get the computed desired size for this layout, updating the internal cache as required
```

<a id="sym-1564790"></a>

## FSlateTextBlockLayout::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 158 · prototype

```
FVector2D FSlateTextBlockLayout::ComputeDesiredSize(const FWidgetDesiredSizeArgs & InWidgetArgs,const float InScale,const FTextBlockStyle & InTextStyle)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559136)

Комментарий исходника

```
Get the computed desired size for this layout, updating the internal cache as required
```

<a id="sym-1564791"></a>

## FSlateTextBlockLayout::ComputeDesiredSize

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 165 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVector2D FSlateTextBlockLayout::ComputeDesiredSize(const FWidgetArgs & InWidgetArgs,const float InScale,const FTextBlockStyle & InTextStyle)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559137)

Комментарий исходника

```
Get the computed desired size for this layout, updating the internal cache as required
```

<a id="sym-1564792"></a>

## FSlateTextBlockLayout::GetDesiredSize

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 172 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FVector2D FSlateTextBlockLayout::GetDesiredSize() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559138)

Комментарий исходника

```
Gets the last computed desired size.
```

<a id="sym-1564793"></a>

## FSlateTextBlockLayout::GetLayoutScale

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 178 · prototype

```
float FSlateTextBlockLayout::GetLayoutScale() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559139)

Комментарий исходника

```
Get the TextLayout scale.
```

<a id="sym-1564794"></a>

## FSlateTextBlockLayout::OnPaint

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 184 · prototype

```
int32 FSlateTextBlockLayout::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559140)

Комментарий исходника

```
Paint this layout, updating the internal cache as required
```

<a id="sym-1564795"></a>

## FSlateTextBlockLayout::DirtyLayout

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 189 · prototype

```
void FSlateTextBlockLayout::DirtyLayout()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559141)

Комментарий исходника

```
Force dirty the layout due to an external change that can't be picked up automatically by this cache
```

<a id="sym-1564796"></a>

## FSlateTextBlockLayout::DirtyContent

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 195 · prototype

```
void FSlateTextBlockLayout::DirtyContent()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559142)

Комментарий исходника

```
Force dirty the content due to an external change that can't be picked up automatically by this cache.
Also force dirties the layout. Will cause the contained text to be re-parsed by the marshaller next frame.
```

<a id="sym-1564797"></a>

## FSlateTextBlockLayout::OverrideTextStyle

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 202 · prototype

```
void FSlateTextBlockLayout::OverrideTextStyle(const FTextBlockStyle & InTextStyle)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559143)

Комментарий исходника

```
Override the text style used and immediately update the text layout (if required).
This can be used to override the text style after calling ComputeDesiredSize (eg, if you can only compute your text style in OnPaint)
Please note that changing the size or font used by the text may causing clipping issues until the next call to ComputeDesiredSize
```

<a id="sym-1564798"></a>

## FSlateTextBlockLayout::SetTextShapingMethod

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 207 · prototype

```
void FSlateTextBlockLayout::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559144)

Комментарий исходника

```
Set the text shaping method that the internal text layout should use
```

<a id="sym-1564799"></a>

## FSlateTextBlockLayout::SetTextFlowDirection

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 212 · prototype

```
void FSlateTextBlockLayout::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559145)

Комментарий исходника

```
Set the text flow direction that the internal text layout should use
```

<a id="sym-1564800"></a>

## FSlateTextBlockLayout::SetTextOverflowPolicy

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 217 · prototype

```
void FSlateTextBlockLayout::SetTextOverflowPolicy(const TOptional<ETextOverflowPolicy> InTextOverflowPolicy)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559146)

Комментарий исходника

```
Set the text overflow policy that the internal text layout should use
```

<a id="sym-1564801"></a>

## FSlateTextBlockLayout::SetDebugSourceInfo

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 222 · prototype

```
void FSlateTextBlockLayout::SetDebugSourceInfo(const TAttribute<FString> & InDebugSourceInfo)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559147)

Комментарий исходника

```
Set the information used to help identify who owns this text layout in the case of an error
```

<a id="sym-1564802"></a>

## FSlateTextBlockLayout::GetChildren

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 227 · prototype

```
FChildren * FSlateTextBlockLayout::GetChildren()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559148)

Комментарий исходника

```
Get the child widgets of this layout
```

<a id="sym-1564803"></a>

## FSlateTextBlockLayout::ArrangeChildren

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 232 · prototype

```
void FSlateTextBlockLayout::ArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559149)

Комментарий исходника

```
Arrange any child widgets in this layout
```

<a id="sym-1564804"></a>

## FSlateTextBlockLayout::SetOnAllFontFacesFinishLoading

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 237 · prototype

```
void FSlateTextBlockLayout::SetOnAllFontFacesFinishLoading(const FSimpleDelegate & InAllFontFacesFinishLoading)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559156)

Комментарий исходника

```
Sets the delegate for the internal text layout that is Called when all font faces for the text have finished loading asynchronously.
```

<a id="sym-1564805"></a>

## FSlateTextBlockLayout::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 242 · prototype

```
void FSlateTextBlockLayout::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559157)

Комментарий исходника

```
Sets the paint policy to use for text if the font faces are still async loading.
```

<a id="sym-1564806"></a>

## FSlateTextBlockLayout::UpdateTextLayout

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 245 · prototype

```
void FSlateTextBlockLayout::UpdateTextLayout(const FText & InText)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559150)

Комментарий исходника

```
Updates the text layout to contain the given text
```

<a id="sym-1564807"></a>

## FSlateTextBlockLayout::UpdateTextLayout

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 248 · prototype

```
void FSlateTextBlockLayout::UpdateTextLayout(const FString & InText)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559151)

Комментарий исходника

```
Updates the text layout to contain the given string
```

<a id="sym-1564808"></a>

## FSlateTextBlockLayout::UpdateTextHighlights

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 251 · prototype

```
void FSlateTextBlockLayout::UpdateTextHighlights(const FText & InHighlightText)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559152)

Комментарий исходника

```
Update the text highlights
```

<a id="sym-1564809"></a>

## FSlateTextBlockLayout::IsStyleUpToDate

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 254 · prototype

```
bool FSlateTextBlockLayout::IsStyleUpToDate(const FTextBlockStyle & NewStyle) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559153)

Комментарий исходника

```
Is the style used by the text marshaller up-to-date?
```

<a id="sym-1564810"></a>

## FSlateTextBlockLayout::IsStyleUpToDate

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 257 · prototype

```
bool FSlateTextBlockLayout::IsStyleUpToDate(const FTextBlockStyle::CompareParams & InNewStyleParams) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559154)

Комментарий исходника

```
Is the style used by the text marshaller up-to-date?
```

<a id="sym-1564811"></a>

## FSlateTextBlockLayout::CalculateWrappingWidth

Source/Runtime/Slate/Public/Widgets/Text/SlateTextBlockLayout.h, строка 260 · prototype

```
float FSlateTextBlockLayout::CalculateWrappingWidth() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559155)

Комментарий исходника

```
Calculate the wrapping width based on the given fixed wrap width, and whether we're auto-wrapping
```

<a id="sym-1564812"></a>

## UE::Slate::ItemsSource::IItemsSource::~IItemsSource

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 93 · prototype

```
UE::Slate::ItemsSource::IItemsSource::~IItemsSource()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1564813"></a>

## UE::Slate::ItemsSource::IItemsSource::GetItems

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 95 · prototype

```
const TArrayView<const ItemType> UE::Slate::ItemsSource::IItemsSource::GetItems() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564814"></a>

## UE::Slate::ItemsSource::IItemsSource::IsSame

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 97 · prototype

```
bool UE::Slate::ItemsSource::IItemsSource::IsSame(const void * RawPointer) const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564815"></a>

## UE::Slate::ItemsSource::FArrayPointer::FArrayPointer

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 108 · function

```
UE::Slate::ItemsSource::FArrayPointer::FArrayPointer(const TArray<ItemType> * InItemsSource)
```

AST · строки 108–111

```
109 Инициализирует — : ItemsSource(InItemsSource)
110 Пустое тело функции.
```

<a id="sym-1564816"></a>

## UE::Slate::ItemsSource::FArrayPointer::GetItems

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 113 · function

```
const TArrayView<const ItemType> UE::Slate::ItemsSource::FArrayPointer::GetItems() const
```

AST · строки 113–116

```
115 Возвращает *ItemsSource
```

<a id="sym-1564817"></a>

## UE::Slate::ItemsSource::FArrayPointer::IsSame

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 118 · function

```
bool UE::Slate::ItemsSource::FArrayPointer::IsSame(const void * RawPointer) const
```

AST · строки 118–121

```
120 Возвращает RawPointer == reinterpret_cast<const void*>(ItemsSource)
```

<a id="sym-1564818"></a>

## UE::Slate::ItemsSource::FObservableArrayPointer::FObservableArrayPointer

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 138 · function

```
UE::Slate::ItemsSource::FObservableArrayPointer::FObservableArrayPointer(TSharedRef<WidgetType> InListView,::UE::Slate::Containers::TObservableArray<ItemType> * InItemsSource)
```

AST · строки 138–143

```
139 Инициализирует — : ItemsSource(InItemsSource) , ListViewOwner(InListView)
142 Записывает в ArrayChangedHandle значение InItemsSource->OnArrayChanged().AddRaw(this, &FObservableArrayPointer::HandleArrayChanged)
```

<a id="sym-1564819"></a>

## UE::Slate::ItemsSource::FObservableArrayPointer::~FObservableArrayPointer

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 145 · function

```
UE::Slate::ItemsSource::FObservableArrayPointer::~FObservableArrayPointer()
```

AST · строки 145–168

```
166 Вызывает checkf(ListViewOwner.IsValid(), TEXT("The View widget has a source needed to be released to prevent bad memory access."))
167 Вызывает ItemsSource->OnArrayChanged().Remove(ArrayChangedHandle)
```

<a id="sym-1564820"></a>

## UE::Slate::ItemsSource::FObservableArrayPointer::GetItems

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 170 · function

```
const TArrayView<const ItemType> UE::Slate::ItemsSource::FObservableArrayPointer::GetItems() const
```

AST · строки 170–173

```
172 Возвращает TArrayView<const ItemType>(ItemsSource->GetData(), ItemsSource->Num())
```

<a id="sym-1564821"></a>

## UE::Slate::ItemsSource::FObservableArrayPointer::IsSame

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 175 · function

```
bool UE::Slate::ItemsSource::FObservableArrayPointer::IsSame(const void * RawPointer) const
```

AST · строки 175–178

```
177 Возвращает RawPointer == reinterpret_cast<const void*>(&ItemsSource)
```

<a id="sym-1564822"></a>

## UE::Slate::ItemsSource::FObservableArrayPointer::HandleArrayChanged

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 181 · function

```
void UE::Slate::ItemsSource::FObservableArrayPointer::HandleArrayChanged(typename::UE::Slate::Containers::TObservableArray<ItemType>::ObservableArrayChangedArgsType Args)
```

AST · строки 181–187

```
183 Если (TSharedPtr<WidgetType> ListViewOwnerPin = ListViewOwner.Pin())
185   Вызывает ListViewOwnerPin->RequestListRefresh()
```

<a id="sym-1564823"></a>

## UE::Slate::ItemsSource::FSharedObservableArray::FSharedObservableArray

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 205 · function

```
UE::Slate::ItemsSource::FSharedObservableArray::FSharedObservableArray(TSharedRef<WidgetType> InListView,TSharedRef<::UE::Slate::Containers::TObservableArray<ItemType>> InItemsSource)
```

AST · строки 205–210

```
206 Инициализирует — : ItemsSource(InItemsSource) , ListViewOwner(InListView)
209 Записывает в ArrayChangedHandle значение InItemsSource->OnArrayChanged().AddRaw(this, &FSharedObservableArray::HandleArrayChanged)
```

<a id="sym-1564824"></a>

## UE::Slate::ItemsSource::FSharedObservableArray::~FSharedObservableArray

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 212 · function

```
UE::Slate::ItemsSource::FSharedObservableArray::~FSharedObservableArray()
```

AST · строки 212–215

```
214 Вызывает ItemsSource->OnArrayChanged().Remove(ArrayChangedHandle)
```

<a id="sym-1564825"></a>

## UE::Slate::ItemsSource::FSharedObservableArray::GetItems

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 217 · function

```
const TArrayView<const ItemType> UE::Slate::ItemsSource::FSharedObservableArray::GetItems() const
```

AST · строки 217–220

```
219 Возвращает TArrayView<const ItemType>(ItemsSource->GetData(), ItemsSource->Num())
```

<a id="sym-1564826"></a>

## UE::Slate::ItemsSource::FSharedObservableArray::IsSame

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 222 · function

```
bool UE::Slate::ItemsSource::FSharedObservableArray::IsSame(const void * RawPointer) const
```

AST · строки 222–226

```
224 Объявляет — UE::Slate::Containers::TObservableArray<ItemType>* ValueToTest = &(ItemsSource.Get());
225 Возвращает RawPointer == reinterpret_cast<const void*>(ValueToTest)
```

<a id="sym-1564827"></a>

## UE::Slate::ItemsSource::FSharedObservableArray::HandleArrayChanged

Source/Runtime/Slate/Public/Widgets/Views/IItemsSource.h, строка 229 · function

```
void UE::Slate::ItemsSource::FSharedObservableArray::HandleArrayChanged(typename::UE::Slate::Containers::TObservableArray<ItemType>::ObservableArrayChangedArgsType Args)
```

AST · строки 229–235

```
231 Если (TSharedPtr<WidgetType> ListViewOwnerPin = ListViewOwner.Pin())
233   Вызывает ListViewOwnerPin->RequestListRefresh()
```

<a id="sym-1564828"></a>

## ITableRow::InitializeRow

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 22 · prototype

```
void ITableRow::InitializeRow()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564829"></a>

## ITableRow::ResetRow

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 28 · prototype

```
void ITableRow::ResetRow()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564830"></a>

## ITableRow::SetIndexInList

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 33 · prototype

```
void ITableRow::SetIndexInList(int32 InIndexInList)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564831"></a>

## ITableRow::GetIndexInList

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 36 · prototype

```
int32 ITableRow::GetIndexInList()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564832"></a>

## ITableRow::IsItemExpanded

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 39 · prototype

```
bool ITableRow::IsItemExpanded() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564833"></a>

## ITableRow::ToggleExpansion

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 42 · prototype

```
void ITableRow::ToggleExpansion()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564834"></a>

## ITableRow::IsItemSelected

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 45 · prototype

```
bool ITableRow::IsItemSelected() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564835"></a>

## ITableRow::GetIndentLevel

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 48 · prototype

```
int32 ITableRow::GetIndentLevel() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564836"></a>

## ITableRow::DoesItemHaveChildren

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 51 · prototype

```
int32 ITableRow::DoesItemHaveChildren() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564837"></a>

## ITableRow::GetWiresNeededByDepth

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 54 · prototype

```
TBitArray<> ITableRow::GetWiresNeededByDepth() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564838"></a>

## ITableRow::IsLastChild

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 57 · prototype

```
bool ITableRow::IsLastChild() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564839"></a>

## ITableRow::AsWidget

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 60 · prototype

```
TSharedRef<SWidget> ITableRow::AsWidget()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564840"></a>

## ITableRow::GetContent

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 63 · prototype

```
TSharedPtr<SWidget> ITableRow::GetContent()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564841"></a>

## ITableRow::Private_OnExpanderArrowShiftClicked

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 66 · prototype

```
void ITableRow::Private_OnExpanderArrowShiftClicked()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564842"></a>

## ITableRow::GetRowSizeForColumn

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 69 · prototype

```
FVector2D ITableRow::GetRowSizeForColumn(const FName & InColumnName) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564843"></a>

## ITableRow::GetUserWidget

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 72 · function

```
class:UUserWidget * ITableRow::GetUserWidget() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 72–72

```
72 Возвращает nullptr
```

<a id="sym-1564844"></a>

## ITableRow::GetSelectionMode

Source/Runtime/Slate/Public/Widgets/Views/ITableRow.h, строка 76 · prototype

```
ESelectionMode::Type ITableRow::GetSelectionMode() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1564845"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 20 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-1564846"></a>

## SExpanderArrow::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 32 · function

```
SExpanderArrow::SLATE_BEGIN_ARGS(SExpanderArrow)
```

AST · строки 32–37

```
33 Инициализирует — : _StyleSet(&FCoreStyle::Get()) , _IndentAmount(10) , _BaseIndentLevel(0) , _ShouldDrawWires(false)
37 Пустое тело функции.
```

<a id="sym-1564847"></a>

## SExpanderArrow::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 38 · prototype

```
SExpanderArrow::SLATE_ARGUMENT(const ISlateStyle *,StyleSet)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1564848"></a>

## SExpanderArrow::~SExpanderArrow

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 48 · prototype

```
SExpanderArrow::~SExpanderArrow()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559160)

<a id="sym-1564849"></a>

## SExpanderArrow::Construct

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 49 · prototype

```
void SExpanderArrow::Construct(const FArguments & InArgs,const TSharedPtr<class ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559161)

<a id="sym-1564850"></a>

## SExpanderArrow::OnPaint

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 53 · prototype

```
int32 SExpanderArrow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559162)

<a id="sym-1564851"></a>

## SExpanderArrow::OnArrowClicked

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 56 · prototype

```
FReply SExpanderArrow::OnArrowClicked()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559163)

Комментарий исходника

```
Invoked when the expanded button is clicked (toggle item expansion)
```

<a id="sym-1564852"></a>

## SExpanderArrow::SetIndentAmount

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 58 · prototype

```
void SExpanderArrow::SetIndentAmount(TAttribute<float> InIndentAmount)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559164)

<a id="sym-1564853"></a>

## SExpanderArrow::SetBaseIndentLevel

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 59 · prototype

```
void SExpanderArrow::SetBaseIndentLevel(TAttribute<int32> InBaseIndentLevel)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559165)

<a id="sym-1564854"></a>

## SExpanderArrow::GetIndentAmount

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 60 · function

```
float SExpanderArrow::GetIndentAmount() const
```

Возвращает результат IndentAmountAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает IndentAmountAttribute.Get()
```

<a id="sym-1564855"></a>

## SExpanderArrow::GetBaseIndentLevel

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 61 · function

```
int32 SExpanderArrow::GetBaseIndentLevel() const
```

Возвращает результат BaseIndentLevelAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает BaseIndentLevelAttribute.Get()
```

<a id="sym-1564856"></a>

## SExpanderArrow::GetIndentAmountAttribute

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 63 · function

```
TSlateAttributeRef<float> SExpanderArrow::GetIndentAmountAttribute() const
```

AST · строки 63–66

```
65 Возвращает TSlateAttributeRef<float>{SharedThis(this), IndentAmountAttribute}
```

<a id="sym-1564857"></a>

## SExpanderArrow::GetBaseIndentLevelAttribute

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 68 · function

```
TSlateAttributeRef<int32> SExpanderArrow::GetBaseIndentLevelAttribute() const
```

AST · строки 68–71

```
70 Возвращает TSlateAttributeRef<int32>{SharedThis(this), BaseIndentLevelAttribute}
```

<a id="sym-1564858"></a>

## SExpanderArrow::GetExpanderVisibility

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 74 · prototype

```
EVisibility SExpanderArrow::GetExpanderVisibility() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559166)

Комментарий исходника

```
@return Visible when has children; invisible otherwise
```

<a id="sym-1564859"></a>

## SExpanderArrow::GetExpanderPadding

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 77 · prototype

```
FMargin SExpanderArrow::GetExpanderPadding() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559167)

Комментарий исходника

```
@return the margin corresponding to how far this item is indented
```

<a id="sym-1564860"></a>

## SExpanderArrow::GetExpanderImage

Source/Runtime/Slate/Public/Widgets/Views/SExpanderArrow.h, строка 80 · prototype

```
const FSlateBrush * SExpanderArrow::GetExpanderImage() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559168)

Комментарий исходника

```
@return the name of an image that should be shown as the expander arrow
```

<a id="sym-1564861"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 85 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnSortModeChanged,EColumnSortPriority::Type,const FName &,EColumnSortMode::Type)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSortModeChanged,EColumnSortPriority::Type,const FName &,EColumnSortMode::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1564862"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 88 · prototype

```
DECLARE_DELEGATE_OneParam(FOnWidthChanged,float)
```

Явное объявление · строки 88–88

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWidthChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1564863"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 91 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FVector2D,FOnGetMaxRowSizeForColumn,const FName &,EOrientation)
```

Явное объявление · строки 91–91

```
Объявляет одноадресный делегат. Аргументы объявления — (FVector2D,FOnGetMaxRowSizeForColumn,const FName &,EOrientation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1564864"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 96 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–96

```
96 Возвращает true
```

<a id="sym-1564865"></a>

## SHeaderRow::FColumn::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 110 · function

```
SHeaderRow::FColumn::SLATE_BEGIN_ARGS(FColumn)
```

AST · строки 110–134

```
111 Инициализирует — : _ColumnId() , _DefaultLabel() , _DefaultTooltip() , _ToolTip() , _FillWidth( 1.0f ) , _FixedWidth() , _ManualWidth() , _OnWidthChanged() , _MinSize( 0.0f ) , _HeaderContent() , _HAlignHeader( HAlign_Fill ) , _VAlignHeader( VAlign_Fill ) , _HeaderContentPadding() , _HeaderComboVisibility(EHeaderComboVisibility::OnHover) , _MenuContent() , _HAlignCell( HAlign_Fill ) , _VAlignCell( VAlign_Fill ) , _InitialSortMode( EColumnSortMode::Ascending ) , _SortMode( EColumnSortMode::None ) , _IsSorting( false ) , _CanManuallySort(true) , _OnSort() , _OverflowPolicy( ETextOverflowPolicy::Clip)
134 Пустое тело функции.
```

<a id="sym-1564866"></a>

## SHeaderRow::FColumn::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 135 · function

```
SHeaderRow::FColumn::SLATE_ARGUMENT(FName,ColumnId)
```

Границы Ctags · строки 135–233

```
211 Если ( InArgs._FixedWidth.IsSet() )
213   Записывает в Width значение InArgs._FixedWidth.GetValue()
214   Записывает в SizeRule значение EColumnSizeMode::Fixed
216 Иначе
216   Если ( InArgs._ManualWidth.IsSet() )
218     Записывает в Width значение InArgs._ManualWidth
219     Записывает в SizeRule значение EColumnSizeMode::Manual
221   Иначе
221     Если ( InArgs._FillSized.IsSet() )
223       Записывает в Width значение InArgs._FillSized.GetValue()
224       Записывает в SizeRule значение EColumnSizeMode::FillSized
226     Иначе
228       Записывает в Width значение InArgs._FillWidth
229       Записывает в SizeRule значение EColumnSizeMode::Fill
232 Записывает в DefaultWidth значение Width.Get()
```

<a id="sym-1564867"></a>

## SHeaderRow::FColumn::SetWidth

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 237 · function

```
void SHeaderRow::FColumn::SetWidth(float NewWidth)
```

AST · строки 237–247

```
239 Если ( OnWidthChanged.IsBound() )
241   Вызывает OnWidthChanged.Execute( NewWidth )
243 Иначе
245   Записывает в Width значение NewWidth
```

<a id="sym-1564868"></a>

## SHeaderRow::FColumn::GetWidth

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 249 · function

```
float SHeaderRow::FColumn::GetWidth() const
```

Возвращает результат Width.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает Width.Get()
```

<a id="sym-1564869"></a>

## SHeaderRow::Column

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 308 · function

```
FColumn::FArguments SHeaderRow::Column(const FName & InColumnId)
```

AST · строки 308–313

```
310 Объявляет — FColumn::FArguments NewArgs;
311 Вызывает NewArgs.ColumnId( InColumnId )
312 Возвращает NewArgs
```

<a id="sym-1564870"></a>

## SHeaderRow::DECLARE_EVENT_OneParam

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 315 · prototype

```
SHeaderRow::DECLARE_EVENT_OneParam(SHeaderRow,FColumnsChanged,const TSharedRef<SHeaderRow> &)
```

Явное объявление · строки 315–315

```
Объявляет событие. Аргументы объявления — (SHeaderRow,FColumnsChanged,const TSharedRef<SHeaderRow> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1564871"></a>

## SHeaderRow::OnColumnsChanged

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 316 · function

```
FColumnsChanged * SHeaderRow::OnColumnsChanged()
```

Применяет унарный оператор & к ColumnsChanged и возвращает результат.

AST · строки 316–316

```
316 Возвращает &ColumnsChanged
```

<a id="sym-1564872"></a>

## SHeaderRow::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 318 · function

```
SHeaderRow::SLATE_BEGIN_ARGS(SHeaderRow)
```

AST · строки 318–322

```
319 Инициализирует — : _Style( &FAppStyle::Get().GetWidgetStyle<FHeaderRowStyle>("TableView.Header") ) , _ResizeMode(ESplitterResizeMode::Fill) , _CanSelectGeneratedColumn(false)
322 Пустое тело функции.
```

<a id="sym-1564873"></a>

## SHeaderRow::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 324 · prototype

```
SHeaderRow::SLATE_STYLE_ARGUMENT(FHeaderRowStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-1564874"></a>

## SHeaderRow::ResetColumnWidths

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 345 · prototype

```
void SHeaderRow::ResetColumnWidths()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559193)

Комментарий исходника

```
Restore the columns to their original width
```

<a id="sym-1564875"></a>

## SHeaderRow::GetColumns

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 348 · prototype

```
const TIndirectArray<FColumn> & SHeaderRow::GetColumns() const
```

Комментарий исходника

```
@return the Columns driven by the column headers
```

<a id="sym-1564876"></a>

## SHeaderRow::FindColumnIndex

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 351 · prototype

```
int32 SHeaderRow::FindColumnIndex(const FName & InColumnId) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559195)

Комментарий исходника

```
@return the index of the column associated to the specified name
```

<a id="sym-1564877"></a>

## SHeaderRow::AddColumn

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 354 · prototype

```
void SHeaderRow::AddColumn(const FColumn::FArguments & NewColumnArgs)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559196)

Комментарий исходника

```
Adds a column to the header
```

<a id="sym-1564878"></a>

## SHeaderRow::AddColumns

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 355 · prototype

```
void SHeaderRow::AddColumns(TConstArrayView<FColumn::FArguments> NewColumns)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559197)

<a id="sym-1564879"></a>

## SHeaderRow::AddColumn

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 356 · prototype

```
void SHeaderRow::AddColumn(FColumn & NewColumn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1564880"></a>

## SHeaderRow::InsertColumn

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 359 · prototype

```
void SHeaderRow::InsertColumn(const FColumn::FArguments & NewColumnArgs,int32 InsertIdx)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559199)

Комментарий исходника

```
Inserts a column at the specified index in the header
```

<a id="sym-1564881"></a>

## SHeaderRow::InsertColumn

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 360 · prototype

```
void SHeaderRow::InsertColumn(FColumn & NewColumn,int32 InsertIdx)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559200)

<a id="sym-1564882"></a>

## SHeaderRow::RemoveColumn

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 363 · prototype

```
void SHeaderRow::RemoveColumn(const FName & InColumnId)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559201)

Комментарий исходника

```
Removes a column from the header
```

<a id="sym-1564883"></a>

## SHeaderRow::RemoveColumns

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 364 · prototype

```
void SHeaderRow::RemoveColumns(const int32 StartIdx,const int32 Count)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559202)

<a id="sym-1564884"></a>

## SHeaderRow::SwapColumns

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 367 · prototype

```
void SHeaderRow::SwapColumns(const int32 FirstColumnIdx,const int32 SecondColumnIdx)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559203)

Комментарий исходника

```
Swap two columns at the specified indices
```

<a id="sym-1564885"></a>

## SHeaderRow::RefreshColumns

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 370 · prototype

```
void SHeaderRow::RefreshColumns()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559204)

Комментарий исходника

```
Force refreshing of the column widgets
```

<a id="sym-1564886"></a>

## SHeaderRow::ClearColumns

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 373 · prototype

```
void SHeaderRow::ClearColumns()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559205)

Комментарий исходника

```
Removes all columns from the header
```

<a id="sym-1564887"></a>

## SHeaderRow::SetAssociatedVerticalScrollBar

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 375 · prototype

```
void SHeaderRow::SetAssociatedVerticalScrollBar(const TSharedRef<SScrollBar> & ScrollBar,const float ScrollBarSize)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559206)

<a id="sym-1564888"></a>

## SHeaderRow::SetColumnWidth

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 378 · prototype

```
void SHeaderRow::SetColumnWidth(const FName & InColumnId,float InWidth)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559207)

Комментарий исходника

```
Sets the column, with the specified name, to the desired width
```

<a id="sym-1564889"></a>

## SHeaderRow::GetRowSizeForSlotIndex

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 381 · prototype

```
FVector2D SHeaderRow::GetRowSizeForSlotIndex(int32 SlotIndex) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559208)

Комментарий исходника

```
Will return the size for this row at the specified slot index
```

<a id="sym-1564890"></a>

## SHeaderRow::SetOnGetMaxRowSizeForColumn

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 384 · function

```
void SHeaderRow::SetOnGetMaxRowSizeForColumn(const FOnGetMaxRowSizeForColumn & Delegate)
```

Выполняет присваивание OnGetMaxRowSizeForColumn из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 384–384

```
384 Записывает в OnGetMaxRowSizeForColumn значение Delegate
```

<a id="sym-1564891"></a>

## SHeaderRow::GetHiddenColumnIds

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 387 · prototype

```
TArray<FName> SHeaderRow::GetHiddenColumnIds() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559209)

Комментарий исходника

```
@return The columns id of the header widgets that were not generated
```

<a id="sym-1564892"></a>

## SHeaderRow::ShouldGeneratedColumn

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 390 · prototype

```
bool SHeaderRow::ShouldGeneratedColumn(const FName & InColumnId) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559210)

Комментарий исходника

```
@return is the header widget should be generated
```

<a id="sym-1564893"></a>

## SHeaderRow::ShouldGenerateEmptyColumnForSpacing

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 393 · prototype

```
bool SHeaderRow::ShouldGenerateEmptyColumnForSpacing(const FName & InColumnId) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559211)

Комментарий исходника

```
@return if we should generate this column even if empty, some users want to skip this to allow for large headers
```

<a id="sym-1564894"></a>

## SHeaderRow::IsColumnGenerated

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 396 · prototype

```
bool SHeaderRow::IsColumnGenerated(const FName & InColumnId) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559212)

Комментарий исходника

```
@return is the header widget with the column id is generated
```

<a id="sym-1564895"></a>

## SHeaderRow::IsColumnVisible

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 399 · prototype

```
bool SHeaderRow::IsColumnVisible(const FName & InColumnId) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559213)

Комментарий исходника

```
@return true if the header widget with the column id is visible
```

<a id="sym-1564896"></a>

## SHeaderRow::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 402 · prototype

```
FReply SHeaderRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559214)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-1564897"></a>

## SHeaderRow::SetShowGeneratedColumn

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 406 · prototype

```
void SHeaderRow::SetShowGeneratedColumn(const FName & InColumnIdm,bool InShow=true)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559229)

Комментарий исходника

```
Show or Hide a generated column
```

<a id="sym-1564898"></a>

## SHeaderRow::RegenerateWidgets

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 412 · prototype

```
void SHeaderRow::RegenerateWidgets()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559215)

Комментарий исходника

```
Regenerates all widgets in the header
```

<a id="sym-1564899"></a>

## SHeaderRow::ToggleAllColumns

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 414 · prototype

```
void SHeaderRow::ToggleAllColumns()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559221)

<a id="sym-1564900"></a>

## SHeaderRow::CanToggleAllColumns

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 415 · prototype

```
bool SHeaderRow::CanToggleAllColumns() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559222)

<a id="sym-1564901"></a>

## SHeaderRow::GetSelectAllColumnsCheckState

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 416 · prototype

```
ECheckBoxState SHeaderRow::GetSelectAllColumnsCheckState() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559223)

<a id="sym-1564902"></a>

## SHeaderRow::GetToggleAllColumnsText

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 417 · prototype

```
FText SHeaderRow::GetToggleAllColumnsText() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559224)

<a id="sym-1564903"></a>

## SHeaderRow::OnGenerateSelectColumnsSubMenu

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 419 · prototype

```
void SHeaderRow::OnGenerateSelectColumnsSubMenu(FMenuBuilder & InSubMenuBuilder)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559225)

<a id="sym-1564904"></a>

## SHeaderRow::ToggleGeneratedColumn

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 420 · prototype

```
void SHeaderRow::ToggleGeneratedColumn(FName ColumnId)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559227)

<a id="sym-1564905"></a>

## SHeaderRow::GetGeneratedColumnCheckedState

Source/Runtime/Slate/Public/Widgets/Views/SHeaderRow.h, строка 421 · prototype

```
ECheckBoxState SHeaderRow::GetGeneratedColumnCheckedState(FName ColumnId) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559228)

<a id="sym-1564906"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 42 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-1564907"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 54 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-1564908"></a>

## UE::Slate::Private::FListViewNavigationContext::SLATE_METADATA_TYPE

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 79 · prototype

```
UE::Slate::Private::FListViewNavigationContext::SLATE_METADATA_TYPE(FListViewNavigationContext,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1564909"></a>

## UE::Slate::Private::SListViewPinnedRowWidget::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 96 · function

```
UE::Slate::Private::SListViewPinnedRowWidget::SLATE_BEGIN_ARGS(SListViewPinnedRowWidget)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1564910"></a>

## UE::Slate::Private::SListViewPinnedRowWidget::SLATE_END_ARGS

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 98 · function

```
UE::Slate::Private::SListViewPinnedRowWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 98–162

```
102 Записывает в PinnedItemRow значение InPinnedItemRow
103 Записывает в OwnerListView значение InOwnerListView
105 Объявляет — TSharedPtr<STableRow<ItemType>> PinnedRow = StaticCastSharedPtr<STableRow<ItemType>>(InPinnedItemRow);
109 Если (PinnedRow.IsValid())
111   Вызывает PinnedRow->SetBorderImage(FAppStyle::Get().GetBrush("NoBrush"))
112   Вызывает PinnedRow->SetExpanderArrowVisibility(EVisibility::Hidden)
115 Объявляет — TSharedRef<SWidget> InPinnedItemRowWidget = InPinnedItemRow->AsWidget();
116 Вызывает InPinnedItemRowWidget->SetVisibility(EVisibility::HitTestInvisible)
118 Операция — ChildSlot [ SNew(SOverlay) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SListViewPinnedRowWidget::SetPinnedItemVisibility, ItemIndex, NumPinnedItems)) + SOverlay::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SBorder) .BorderImage_Lambda([this]() { return this->IsHovered() ? FAppStyle::Get().GetBrush("Brushes.Hover") : FAppStyle::Get().GetBrush("Brushes.Header"); }) .Padding(0.f) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ InPinnedItemRowWidget ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.0f, 2.0f, 0.0f, 0.0f) [ // Text Block for ellipses, shows up when some items in the pinned list are collapsed when the number of items > MaxPinnedItems SNew(STextBlock).Text(NSLOCTEXT("SListView", "Ellipses", "...")) .Visibility(this, &SListViewPinnedRowWidget::SetPinnedItemEllipsesVisibility, ItemIndex) ] ] ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ // A shadow to indicate parent/child relationship SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image(FAppStyle::Get().GetBrush("ListView.PinnedItemShadow")) ] ]
```

<a id="sym-1564911"></a>

## UE::Slate::Private::SListViewPinnedRowWidget::SLATE_END_ARGS::__anonf12e5d510102

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 128 · function

```
UE::Slate::Private::SListViewPinnedRowWidget::SLATE_END_ARGS::__anonf12e5d510102()
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [this]
129 Возвращает this->IsHovered() ? FAppStyle::Get().GetBrush("Brushes.Hover") : FAppStyle::Get().GetBrush("Brushes.Header")
```

<a id="sym-1564912"></a>

## UE::Slate::Private::SListViewPinnedRowWidget::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 166 · function

```
FReply UE::Slate::Private::SListViewPinnedRowWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 166–181

```
168 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
170   Объявляет — const TObjectPtrWrapTypeOf<ItemType>* PinnedItem = OwnerListView->ItemFromWidget(PinnedItemRow.Get());
172   Если (PinnedItem)
175     Вызывает OwnerListView->NavigationSelect(*PinnedItem, MouseEvent)
176     Возвращает FReply::Handled()
180 Возвращает FReply::Unhandled()
```

<a id="sym-1564913"></a>

## UE::Slate::Private::SListViewPinnedRowWidget::SetPinnedItemVisibility

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 185 · function

```
EVisibility UE::Slate::Private::SListViewPinnedRowWidget::SetPinnedItemVisibility(const int32 IndexInList,const int32 NumPinnedItems) const
```

AST · строки 185–207

```
188 Если (!OwnerListView->bIsHierarchyCollapsed)
190   Возвращает EVisibility::Visible
193 Объявляет — int32 CurrentMaxPinnedItems = OwnerListView->GetMaxPinnedItems();
196 Если (IndexInList == NumPinnedItems - 1)
198   Возвращает EVisibility::Visible
201 Иначе
201   Если (IndexInList < CurrentMaxPinnedItems - 1)
203     Возвращает EVisibility::Visible
206 Возвращает EVisibility::Collapsed
```

<a id="sym-1564914"></a>

## UE::Slate::Private::SListViewPinnedRowWidget::SetPinnedItemEllipsesVisibility

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 209 · function

```
EVisibility UE::Slate::Private::SListViewPinnedRowWidget::SetPinnedItemEllipsesVisibility(const int32 IndexInList) const
```

AST · строки 209–221

```
212 Если (!OwnerListView->bIsHierarchyCollapsed)
214   Возвращает EVisibility::Collapsed
217 Объявляет — int32 CurrentMaxPinnedItems = OwnerListView->GetMaxPinnedItems();
220 Возвращает IndexInList == CurrentMaxPinnedItems - 2 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1564915"></a>

## SListView::DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 284 · prototype

```
SListView::DECLARE_DELEGATE_OneParam(FOnWidgetToBeRemoved,const TSharedRef<ITableRow> &)
```

Явное объявление · строки 284–284

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWidgetToBeRemoved,const TSharedRef<ITableRow> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1564916"></a>

## SListView::DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 286 · prototype

```
SListView::DECLARE_DELEGATE_TwoParams(FOnEntryInitialized,ItemType,const TSharedRef<ITableRow> &)
```

Явное объявление · строки 286–286

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEntryInitialized,ItemType,const TSharedRef<ITableRow> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1564917"></a>

## SListView::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 289 · function

```
SListView::SLATE_BEGIN_ARGS(SListView<ItemType>)
```

AST · строки 289–327

```
290 Инициализирует — : _ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("ListView")) , _bEnableShadowBoxStyle(false) , _OnGenerateRow() , _OnGeneratePinnedRow() , _OnRefreshRow() , _OnEntryInitialized() , _OnRowReleased() , _MaxPinnedItems(6) , _OnContextMenuOpening() , _OnItemsRebuilt() , _OnMouseButtonClick() , _OnMouseButtonDoubleClick() , _OnSelectionChanged() , _OnIsSelectableOrNavigable() , _SelectionMode(ESelectionMode::Multi) , _ClearSelectionOnClick(true) , _ExternalScrollbar() , _Orientation(Orient_Vertical) , _EnableAnimatedScrolling(false) , _ScrollbarDragFocusCause(EFocusCause::Mouse) , _AllowOverscroll(EAllowOverscroll::Yes) , _ScrollBarStyle(&FAppStyle::Get().GetWidgetStyle<FScrollBarStyle>("ScrollBar")) , _PreventThrottling(false) , _ConsumeMouseWheel(EConsumeMouseWheel::WhenScrollingPossible) , _WheelScrollMultiplier(GetGlobalScrollAmount()) , _NavigationScrollOffset(0.5f) , _ScrollBarPadding(0.0f) , _HandleGamepadEvents( true ) , _HandleDirectionalNavigation( true ) , _HandleSpacebarSelection(false) , _IsFocusable(true) , _ReturnFocusToSelection() , _ClearScrollVelocityOnSelection(true) , _OnItemToString_Debug() , _OnEnteredBadState()
326 Записывает в this->_Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1564918"></a>

## SListView::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 329 · prototype

```
SListView::SLATE_STYLE_ARGUMENT(FTableViewStyle,ListViewStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-1564919"></a>

## SListView::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 397 · prototype

```
SListView::SLATE_STYLE_ARGUMENT(FScrollBarStyle,ScrollBarStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-1564920"></a>

## SListView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 399 · prototype

```
SListView::SLATE_ARGUMENT(bool,PreventThrottling)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1564921"></a>

## SListView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 401 · prototype

```
SListView::SLATE_ARGUMENT(EConsumeMouseWheel,ConsumeMouseWheel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1564922"></a>

## SListView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 403 · prototype

```
SListView::SLATE_ARGUMENT(float,WheelScrollMultiplier)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1564923"></a>

## SListView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 405 · prototype

```
SListView::SLATE_ARGUMENT(float,NavigationScrollOffset)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1564924"></a>

## SListView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 407 · prototype

```
SListView::SLATE_ARGUMENT(FMargin,ScrollBarPadding)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1564925"></a>

## SListView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 409 · prototype

```
SListView::SLATE_ARGUMENT(bool,HandleGamepadEvents)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1564926"></a>

## SListView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 411 · prototype

```
SListView::SLATE_ARGUMENT(bool,HandleDirectionalNavigation)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1564927"></a>

## SListView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 413 · prototype

```
SListView::SLATE_ARGUMENT(bool,HandleSpacebarSelection)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1564928"></a>

## SListView::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 415 · prototype

```
SListView::SLATE_ATTRIBUTE(bool,IsFocusable)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1564929"></a>

## SListView::SLATE_EVENT

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 434 · function

```
SListView::SLATE_EVENT(FOnKeyDown,OnKeyDownHandler)
```

Границы Ctags · строки 434–541

```
445 Записывает в this->Clipping значение InArgs._Clipping
447 Записывает в this->OnGenerateRow значение InArgs._OnGenerateRow
448 Записывает в this->OnGeneratePinnedRow значение InArgs._OnGeneratePinnedRow
449 Записывает в this->OnRefreshRow значение InArgs._OnRefreshRow
450 Записывает в this->OnEntryInitialized значение InArgs._OnEntryInitialized
451 Записывает в this->OnRowReleased значение InArgs._OnRowReleased
452 Записывает в this->OnItemScrolledIntoView значение InArgs._OnItemScrolledIntoView
453 Записывает в this->OnFinishedScrolling значение InArgs._OnFinishedScrolling
454 Записывает в this->OnTouchStart значение InArgs._OnTouchStart
455 Записывает в this->OnTouchMove значение InArgs._OnTouchMove
456 Записывает в this->OnTouchEnd значение InArgs._OnTouchEnd
458 Вызывает this->SetItemsSource(InArgs.MakeListItemsSource(this->SharedThis(this)))
459 Записывает в this->OnContextMenuOpening значение InArgs._OnContextMenuOpening
460 Записывает в this->OnItemsRebuilt значение InArgs._OnItemsRebuilt
461 Записывает в this->OnClick значение InArgs._OnMouseButtonClick
462 Записывает в this->OnDoubleClick значение InArgs._OnMouseButtonDoubleClick
463 Записывает в this->OnSelectionChanged значение InArgs._OnSelectionChanged
464 Записывает в this->OnIsSelectableOrNavigable значение InArgs._OnIsSelectableOrNavigable
465 Вызывает this->SetSelectionMode(InArgs._SelectionMode)
467 Записывает в this->bClearSelectionOnClick значение InArgs._ClearSelectionOnClick
469 Записывает в this->AllowOverscroll значение InArgs._AllowOverscroll
470 Записывает в this->ConsumeMouseWheel значение InArgs._ConsumeMouseWheel
471 Записывает в this->WheelScrollMultiplier значение InArgs._WheelScrollMultiplier
472 Записывает в this->NavigationScrollOffset значение InArgs._NavigationScrollOffset
474 Записывает в this->bHandleGamepadEvents значение InArgs._HandleGamepadEvents
475 Записывает в this->bHandleDirectionalNavigation значение InArgs._HandleDirectionalNavigation
476 Записывает в this->bHandleSpacebarSelection значение InArgs._HandleSpacebarSelection
477 Записывает в this->IsFocusable значение InArgs._IsFocusable
479 Записывает в this->bReturnFocusToSelection значение InArgs._ReturnFocusToSelection
480 Записывает в this->bEnableProximateEntryNavigation значение InArgs._EnableProximateEntryNavigation
482 Записывает в this->bClearScrollVelocityOnSelection значение InArgs._ClearScrollVelocityOnSelection
484 Записывает в this->bEnableAnimatedScrolling значение InArgs._EnableAnimatedScrolling
485 Записывает в this->FixedLineScrollOffset значение InArgs._FixedLineScrollOffset
486 Записывает в this->ScrollIntoViewAlignment значение InArgs._ScrollIntoViewAlignment
488 Записывает в this->OnItemToString_Debug значение InArgs._OnItemToString_Debug.IsBound() ? InArgs._OnItemToString_Debug : SListView< ItemType >::GetDefaultDebugDelegate()
491 Записывает в this->OnEnteredBadState значение InArgs._OnEnteredBadState
493 Записывает в this->OnKeyDownHandler значение InArgs._OnKeyDownHandler
495 Вызывает this->SetStyle(InArgs._ListViewStyle)
497 Записывает в this->bShouldUseShadowBoxStyle значение InArgs._bEnableShadowBoxStyle
499 Вызывает this->SetShadowBoxStyle(InArgs._ShadowBoxStyle)
501 Вызывает this->SetMaxPinnedItems(InArgs._MaxPinnedItems)
502 Записывает в this->DefaultMaxPinnedItems значение InArgs._MaxPinnedItems
503 Записывает в this->ScrollBarSlotPadding значение InArgs._ScrollBarPadding
506 Объявляет — FString ErrorString;
508 Если ( !this->OnGenerateRow.IsBound() )
510   Обновляет ErrorString операцией += с TEXT("Please specify an OnGenerateRow. \n")
513 Если ( !this->HasValidItemsSource() )
515   Обновляет ErrorString операцией += с TEXT("Please specify a ListItemsSource. \n")
519 Если (ErrorString.Len() > 0)
522   Операция — this->ChildSlot .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(ErrorString)) ]
530 Иначе
533   Вызывает ConstructChildren( 0.0f, 0.0f, EListItemAlignment::LeftAligned, InArgs._HeaderRow, InArgs._ExternalScrollbar, InArgs._Orientation, InArgs._OnListViewScrolled, InArgs._ScrollBarStyle, InArgs._PreventThrottling )
534   Если (this->ScrollBar.IsValid())
536     Вызывает this->ScrollBar->SetDragFocusCause(InArgs._ScrollbarDragFocusCause)
537     Вызывает this->ScrollBar->SetUserVisibility(InArgs._ScrollbarVisibility)
539   Вызывает this->AddMetadata(MakeShared<TTableViewMetadata<ItemType>>(this->SharedThis(this)))
```

<a id="sym-1564930"></a>

## SListView::SListView

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 544 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS SListView::SListView(ETableViewMode::Type InListMode=ETableViewMode::List)
```

AST · строки 544–562

```
545 Инициализирует — : STableViewBase(InListMode) , WidgetGenerator(this) , PinnedWidgetGenerator(this) , SelectorItem(TListTypeTraits<ItemType>::MakeNullPtr()) , RangeSelectionStart(TListTypeTraits<ItemType>::MakeNullPtr()) , ItemsSource(nullptr) , ItemToScrollIntoView(TListTypeTraits<ItemType>::MakeNullPtr()) , UserRequestingScrollIntoView(0) , ItemToNotifyWhenInView(TListTypeTraits<ItemType>::MakeNullPtr()) , ScrollIntoViewAlignment(EScrollIntoViewAlignment::CenterAligned) , IsFocusable(true) , MaxPinnedItemsAttribute(*this, 6)
558 Ветка препроцессора — #if WITH_ACCESSIBILITY
559   Записывает в AccessibleBehavior значение EAccessibleBehavior::Auto
560   Записывает в bCanChildrenBeAccessible значение true
```

<a id="sym-1564931"></a>

## SListView::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 569 · function

```
bool SListView::SupportsKeyboardFocus() const
```

Возвращает результат IsFocusable.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–572

```
571 Возвращает IsFocusable.Get()
```

<a id="sym-1564932"></a>

## SListView::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 574 · function

```
FReply SListView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 574–585

```
576 Если (OnKeyDownHandler.IsBound())
578   Объявляет — FReply Reply = OnKeyDownHandler.Execute(MyGeometry, InKeyEvent);
579   Если (Reply.IsEventHandled())
581     Возвращает Reply
584 Возвращает OnKeyDown_Internal(MyGeometry, InKeyEvent)
```

<a id="sym-1564933"></a>

## SListView::OnKeyDown_Internal

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 588 · function

```
FReply SListView::OnKeyDown_Internal(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 588–727

```
590 Объявляет — const TArrayView<const ItemType> ItemsSourceRef = GetItems();
593 Если ( ItemsSourceRef.Num() > 0 && !InKeyEvent.IsAltDown() )
595   Объявляет — bool bWasHandled = false;
596   Объявляет — NullableItemType ItemNavigatedTo = TListTypeTraits<ItemType>::MakeNullPtr();
599   Если ( InKeyEvent.GetKey() == EKeys::Home )
602     Записывает в ItemNavigatedTo значение ItemsSourceRef[0]
603     Записывает в bWasHandled значение true
605   Иначе
605     Если ( InKeyEvent.GetKey() == EKeys::End )
608       Записывает в ItemNavigatedTo значение ItemsSourceRef.Last()
609       Записывает в bWasHandled значение true
611     Иначе
611       Если ( InKeyEvent.GetKey() == EKeys::PageUp )
613         Объявляет — int32 SelectionIndex = 0;
614         Если ( TListTypeTraits<ItemType>::IsPtrValid(SelectorItem) )
616           Записывает в SelectionIndex значение ItemsSourceRef.Find( TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType( SelectorItem ) )
619         Объявляет — int32 NumItemsInAPage = FMath::TruncToInt(GetNumLiveWidgets());
620         Объявляет — int32 Remainder = NumItemsInAPage % GetNumItemsPerLine();
621         Обновляет NumItemsInAPage операцией -= с Remainder
623         Если ( SelectionIndex >= NumItemsInAPage )
626           Записывает в ItemNavigatedTo значение ItemsSourceRef[SelectionIndex - NumItemsInAPage]
628         Иначе
630           Записывает в ItemNavigatedTo значение ItemsSourceRef[0]
633         Записывает в bWasHandled значение true
635       Иначе
635         Если ( InKeyEvent.GetKey() == EKeys::PageDown )
637           Объявляет — int32 SelectionIndex = 0;
638           Если ( TListTypeTraits<ItemType>::IsPtrValid(SelectorItem) )
640             Записывает в SelectionIndex значение ItemsSourceRef.Find( TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType( SelectorItem ) )
643           Объявляет — int32 NumItemsInAPage = FMath::TruncToInt(GetNumLiveWidgets());
644           Объявляет — int32 Remainder = NumItemsInAPage % GetNumItemsPerLine();
645           Обновляет NumItemsInAPage операцией -= с Remainder
647           Если ( SelectionIndex < ItemsSourceRef.Num() - NumItemsInAPage )
650             Записывает в ItemNavigatedTo значение ItemsSourceRef[SelectionIndex + NumItemsInAPage]
652           Иначе
654             Записывает в ItemNavigatedTo значение ItemsSourceRef.Last()
657           Записывает в bWasHandled значение true
660   Если ( TListTypeTraits<ItemType>::IsPtrValid(ItemNavigatedTo) )
662     Объявляет — ItemType ItemToSelect( TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType( ItemNavigatedTo ) );
663     Вызывает NavigationSelect( ItemToSelect, InKeyEvent )
665   Иначе
668     Если (bHandleSpacebarSelection && TListTypeTraits<ItemType>::IsPtrValid(SelectorItem) && InKeyEvent.GetKey() == EKeys::SpaceBar)
670       Объявляет — ItemType SelectorItemDereference(TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType(SelectorItem));
673       Если (InKeyEvent.IsControlDown() || GetSelectionMode() == ESelectionMode::SingleToggle)
675         Вызывает this->Private_SetItemSelection(SelectorItemDereference, !(this->Private_IsItemSelected(SelectorItemDereference)), true)
676         Вызывает this->Private_SignalSelectionChanged(ESelectInfo::OnKeyPress)
677         Записывает в bWasHandled значение true
679       Иначе
682         Если (this->Private_IsItemSelected(SelectorItemDereference))
684           Записывает в bWasHandled значение false
687         Иначе
689           Вызывает this->Private_SetItemSelection(SelectorItemDereference, true, true)
690           Вызывает this->Private_SignalSelectionChanged(ESelectInfo::OnKeyPress)
691           Записывает в bWasHandled значение true
695       Записывает в RangeSelectionStart значение SelectorItem
698       Объявляет — TSharedPtr<ITableRow> WidgetForItem = this->WidgetGenerator.GetWidgetForItem(SelectorItemDereference);
699       Если (!WidgetForItem.IsValid())
701         Вызывает this->RequestScrollIntoView(SelectorItemDereference, InKeyEvent.GetUserIndex())
705     Иначе
705       Если ( (!InKeyEvent.IsShiftDown() && !InKeyEvent.IsAltDown() && InKeyEvent.IsControlDown() && InKeyEvent.GetKey() == EKeys::A) && GetSelectionMode() == ESelectionMode::Multi )
707         Вызывает this->Private_ClearSelection()
709         Цикл — for ( int32 ItemIdx = 0; ItemIdx < ItemsSourceRef.Num(); ++ItemIdx )
711           Вызывает this->Private_SetItemSelection( ItemsSourceRef[ItemIdx], true )
714         Вызывает this->Private_SignalSelectionChanged(ESelectInfo::OnKeyPress)
716         Записывает в bWasHandled значение true
720   Если (bWasHandled)
722     Возвращает FReply::Handled()
726 Возвращает STableViewBase::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1564934"></a>

## SListView::OnNavigation

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 730 · function

```
FNavigationReply SListView::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 730–834

```
732 Записывает в NavigationTypeOnScrollIntoView значение EUINavigation::Invalid
734 Если (this->HasValidItemsSource() && this->bHandleDirectionalNavigation && (this->bHandleGamepadEvents || InNavigationEvent.GetNavigationGenesis() != ENavigationGenesis::Controller))
736   Объявляет — const TArrayView<const ItemType> ItemsSourceRef = this->GetItems();
737   Объявляет — const int32 NumItems = ItemsSourceRef.Num();
739   Объявляет — const int32 NumItemsPerLine = GetNumItemsPerLine();
740   Объявляет — const int32 CurSelectionIndex = (!TListTypeTraits<ItemType>::IsPtrValid(SelectorItem)) ? -1 : ItemsSourceRef.Find(TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType(SelectorItem));
741   Объявляет — int32 AttemptSelectIndex = -1;
743   Объявляет — const EUINavigation NavType = InNavigationEvent.GetNavigationType();
744   Объявляет — const bool bNavBackward = (Orientation == Orient_Vertical && NavType == EUINavigation::Up) || (Orientation == Orient_Horizontal && NavType == EUINavigation::Left);
746   Объявляет — const bool bNavForward = (Orientation == Orient_Vertical && NavType == EUINavigation::Down) || (Orientation == Orient_Horizontal && NavType == EUINavigation::Right);
750   Объявляет — const bool bIsAnyDirectionalNav = NavType == EUINavigation::Up || NavType == EUINavigation::Down || NavType == EUINavigation::Left || NavType == EUINavigation::Right;
753   Если (bNavBackward)
756     Записывает в AttemptSelectIndex значение CurSelectionIndex - NumItemsPerLine
758   Иначе
758     Если (bNavForward)
760       Записывает в AttemptSelectIndex значение CurSelectionIndex + NumItemsPerLine
763       Если (!ItemsSourceRef.IsValidIndex(AttemptSelectIndex))
765         Если (NumItems > 0)
768           Вызывает ensure(NumItemsPerLine > 0)
771           Объявляет — const int32 NumLines = FMath::CeilToInt((float)NumItems / (float)NumItemsPerLine);
772           Объявляет — const int32 CurLine = FMath::CeilToInt((float)(CurSelectionIndex + 1) / (float)NumItemsPerLine);
775           Если (CurLine < NumLines)
777             Записывает в AttemptSelectIndex значение NumItems - 1
784   Если (bEnableProximateEntryNavigation && CurSelectionIndex == -1 && bIsAnyDirectionalNav && NumItems > 0)
786     Вызывает ensure(NumItemsPerLine > 0)
787     Объявляет — const TSharedPtr<UE::Slate::Private::FListViewNavigationContext> NavContext = FSlateApplication::Get().GetPendingNavigationContext<UE::Slate::Private::FListViewNavigationContext>(InNavigationEvent.GetUserIndex());
788     Если (NavContext.IsValid())
790       Объявляет — const bool bNavForwardForBoundary = NavType == EUINavigation::Down || NavType == EUINavigation::Right;
791       Записывает в AttemptSelectIndex значение FindProximateBoundaryItem(NavContext->SourceWidget.Pin(), NavContext->NavigationType, ItemsSourceRef, NumItems, NumItemsPerLine, bNavForwardForBoundary)
792       Вызывает FSlateApplication::Get().ClearPendingNavigationContext(InNavigationEvent.GetUserIndex())
794     Иначе
794       Если (NavType == EUINavigation::Up || NavType == EUINavigation::Left)
797         Записывает в AttemptSelectIndex значение ((NumItems - 1) / NumItemsPerLine) * NumItemsPerLine
804   Если (ItemsSourceRef.IsValidIndex(AttemptSelectIndex) && this->bIsGamepadScrollingEnabled)
806     Объявляет — TOptional<ItemType> ItemToSelect = Private_FindNextSelectableOrNavigableWithIndexAndDirection(ItemsSourceRef[AttemptSelectIndex], AttemptSelectIndex, AttemptSelectIndex >= CurSelectionIndex);
807     Если (ItemToSelect.IsSet())
809       Вызывает NavigationSelect(ItemToSelect.GetValue(), InNavigationEvent)
810       Возвращает FNavigationReply::Explicit(nullptr)
815   Если (bEnableProximateEntryNavigation && bIsAnyDirectionalNav)
817     Объявляет — TSharedRef<UE::Slate::Private::FListViewNavigationContext> NavContext = MakeShared<UE::Slate::Private::FListViewNavigationContext>();
818     Записывает в NavContext->NavigationType значение NavType
821     Если (TListTypeTraits<ItemType>::IsPtrValid(SelectorItem))
823       Объявляет — const ItemType CurrentItem = TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType(SelectorItem);
824       Если (const TSharedPtr<ITableRow> SelectedRow = this->WidgetFromItem(CurrentItem))
826         Записывает в NavContext->SourceWidget значение SelectedRow->AsWidget()
829     Вызывает FSlateApplication::Get().SetPendingNavigationContext(InNavigationEvent.GetUserIndex(), NavContext)
833 Возвращает STableViewBase::OnNavigation(MyGeometry, InNavigationEvent)
```

<a id="sym-1564935"></a>

## SListView::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 836 · function

```
FReply SListView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 836–857

```
838 Если ( bClearSelectionOnClick && GetSelectionMode() != ESelectionMode::None && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && !MouseEvent.IsControlDown() && !MouseEvent.IsShiftDown() )
847   Если ( this->Private_GetNumSelectedItems() > 0 )
849     Вызывает this->Private_ClearSelection()
850     Вызывает this->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
853   Возвращает FReply::Handled()
856 Возвращает STableViewBase::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-1564936"></a>

## SListView::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 859 · function

```
FReply SListView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 859–879

```
861 Если ( bClearSelectionOnClick && GetSelectionMode() != ESelectionMode::None && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && !MouseEvent.IsControlDown() && !MouseEvent.IsShiftDown() && !this->IsRightClickScrolling() )
871   Если ( this->Private_GetNumSelectedItems() > 0 )
873     Вызывает this->Private_ClearSelection()
874     Вызывает this->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
878 Возвращает STableViewBase::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1564937"></a>

## SListView::FSlateAccessibleListView::FSlateAccessibleListView

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 894 · function

```
SListView::FSlateAccessibleListView::FSlateAccessibleListView(TWeakPtr<SWidget> InWidget,EAccessibleWidgetType InWidgetType)
```

AST · строки 894–898

```
895 Инициализирует — : FSlateAccessibleWidget(InWidget, InWidgetType)
896 Пустое тело функции.
```

<a id="sym-1564938"></a>

## SListView::FSlateAccessibleListView::AsTable

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 901 · function

```
IAccessibleTable * SListView::FSlateAccessibleListView::AsTable()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 901–904

```
903 Возвращает this
```

<a id="sym-1564939"></a>

## SListView::FSlateAccessibleListView::GetSelectedItems

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 908 · function

```
TArray<TSharedPtr<IAccessibleWidget>> SListView::FSlateAccessibleListView::GetSelectedItems() const
```

AST · строки 908–934

```
910 Объявляет — TArray<TSharedPtr<IAccessibleWidget>> SelectedItemsArray;
911 Если (Widget.IsValid())
913   Объявляет — TSharedPtr<SListView<ItemType>> ListView = StaticCastSharedPtr<SListView<ItemType>>(Widget.Pin());
914   Вызывает SelectedItemsArray.Empty(ListView ->SelectedItems.Num())
915   Цикл — for (typename TItemSet::TConstIterator SelectedItemIt(ListView ->SelectedItems); SelectedItemIt; ++SelectedItemIt)
917     Объявляет — const ItemType& CurrentItem = *SelectedItemIt;
919     Объявляет — TSharedPtr < ITableRow> TableRow = ListView->WidgetGenerator.GetWidgetForItem(CurrentItem);
920     Если (TableRow.IsValid())
922       Объявляет — TSharedPtr<SWidget> TableRowWidget = TableRow->AsWidget();
923       Объявляет — TSharedPtr<IAccessibleWidget> AccessibleTableRow = FSlateAccessibleWidgetCache::GetAccessibleWidgetChecked(TableRowWidget);
926       Если (AccessibleTableRow.IsValid())
928         Вызывает SelectedItemsArray.Add(AccessibleTableRow)
933 Возвращает SelectedItemsArray
```

<a id="sym-1564940"></a>

## SListView::FSlateAccessibleListView::CanSupportMultiSelection

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 936 · function

```
bool SListView::FSlateAccessibleListView::CanSupportMultiSelection() const
```

AST · строки 936–944

```
938 Если (Widget.IsValid())
940   Объявляет — TSharedPtr<SListView<ItemType>> ListView = StaticCastSharedPtr<SListView<ItemType>>(Widget.Pin());
941   Возвращает ListView->GetSelectionMode() == ESelectionMode::Multi
943 Возвращает false
```

<a id="sym-1564941"></a>

## SListView::FSlateAccessibleListView::IsSelectionRequired

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 946 · function

```
bool SListView::FSlateAccessibleListView::IsSelectionRequired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 946–949

```
948 Возвращает false
```

<a id="sym-1564942"></a>

## SListView::CreateAccessibleWidget

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 953 · function

```
TSharedRef<FSlateAccessibleWidget> SListView::CreateAccessibleWidget()
```

AST · строки 953–959

```
957 Объявляет — EAccessibleWidgetType WidgetType = EAccessibleWidgetType::List;
958 Возвращает MakeShareable<FSlateAccessibleWidget>(new SListView<ItemType>::FSlateAccessibleListView(SharedThis(this), WidgetType))
```

<a id="sym-1564943"></a>

## SListView::GetDefaultAccessibleText

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 961 · function

```
TOptional<FText> SListView::GetDefaultAccessibleText(EAccessibleType AccessibleType) const
```

AST · строки 961–968

```
966 Объявляет — static FString Name("List");
967 Возвращает FText::FromString(Name)
```

<a id="sym-1564944"></a>

## SListView::FWidgetGenerator::FWidgetGenerator

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 981 · function

```
SListView::FWidgetGenerator::FWidgetGenerator(SListView<ItemType> * InOwnerList)
```

AST · строки 981–984

```
982 Инициализирует — : OwnerList(InOwnerList)
983 Пустое тело функции.
```

<a id="sym-1564945"></a>

## SListView::FWidgetGenerator::GetWidgetForItem

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 992 · function

```
TSharedPtr<ITableRow> SListView::FWidgetGenerator::GetWidgetForItem(const ItemType & Item) const
```

AST · строки 992–996

```
994 Объявляет — const TSharedRef<ITableRow>* LookupResult = ItemToWidgetMap.Find(Item);
995 Возвращает LookupResult ? TSharedPtr<ITableRow>(*LookupResult) : TSharedPtr<ITableRow>(nullptr)
```

<a id="sym-1564946"></a>

## SListView::FWidgetGenerator::OnItemSeen

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1004 · function

```
void SListView::FWidgetGenerator::OnItemSeen(ItemType InItem,TSharedRef<ITableRow> InGeneratedWidget)
```

AST · строки 1004–1023

```
1006 Вызывает ensure(TListTypeTraits<ItemType>::IsPtrValid(InItem))
1007 Объявляет — TSharedRef<ITableRow>* LookupResult = ItemToWidgetMap.Find( InItem );
1008 Объявляет — const bool bWidgetIsNewlyGenerated = (LookupResult == nullptr);
1009 Если ( bWidgetIsNewlyGenerated )
1012   Вызывает ItemToWidgetMap.Add( InItem, InGeneratedWidget )
1013   Вызывает WidgetMapToItem.Add( &InGeneratedWidget.Get(), InItem )
1016   Вызывает InGeneratedWidget->InitializeRow()
1017   Вызывает OwnerList->Private_OnEntryInitialized(InItem, InGeneratedWidget)
1021 Вызывает ItemsToBeCleanedUp.Remove(InItem)
1022 Вызывает ItemsWithGeneratedWidgets.Add(InItem)
```

<a id="sym-1564947"></a>

## SListView::FWidgetGenerator::OnBeginGenerationPass

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1031 · function

```
void SListView::FWidgetGenerator::OnBeginGenerationPass()
```

AST · строки 1031–1036

```
1034 Записывает в ItemsToBeCleanedUp значение ItemsWithGeneratedWidgets
1035 Вызывает ItemsWithGeneratedWidgets.Empty()
```

<a id="sym-1564948"></a>

## SListView::FWidgetGenerator::OnEndGenerationPass

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1042 · function

```
void SListView::FWidgetGenerator::OnEndGenerationPass()
```

AST · строки 1042–1046

```
1044 Вызывает ProcessItemCleanUp()
1045 Вызывает ValidateWidgetGeneration()
```

<a id="sym-1564949"></a>

## SListView::FWidgetGenerator::Clear

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1049 · function

```
void SListView::FWidgetGenerator::Clear()
```

AST · строки 1049–1054

```
1051 Записывает в ItemsToBeCleanedUp значение ItemsWithGeneratedWidgets
1052 Вызывает ItemsWithGeneratedWidgets.Empty()
1053 Вызывает ProcessItemCleanUp()
```

<a id="sym-1564950"></a>

## SListView::FWidgetGenerator::ProcessItemCleanUp

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1056 · function

```
void SListView::FWidgetGenerator::ProcessItemCleanUp()
```

AST · строки 1056–1098

```
1059 Цикл — for (int32 ItemIndex = 0; ItemIndex < ItemsToBeCleanedUp.Num(); ++ItemIndex)
1061   Объявляет — ItemType ItemToBeCleanedUp = ItemsToBeCleanedUp[ItemIndex];
1062   Объявляет — const TSharedRef<ITableRow>* FindResult = ItemToWidgetMap.Find(ItemToBeCleanedUp);
1063   Если (FindResult != nullptr)
1065     Объявляет — const TSharedRef<ITableRow> WidgetToCleanUp = *FindResult;
1066     Вызывает ItemToWidgetMap.Remove(ItemToBeCleanedUp)
1067     Вызывает WidgetMapToItem.Remove(&WidgetToCleanUp.Get())
1069     Если (ensureMsgf(OwnerList, TEXT("OwnerList is null, something is wrong.")))
1071       Вызывает WidgetToCleanUp->ResetRow()
1072       Вызывает OwnerList->OnRowReleased.ExecuteIfBound(WidgetToCleanUp)
1075   Иначе
1075     Если (!TListTypeTraits<ItemType>::IsPtrValid(ItemToBeCleanedUp))
1079       Объявляет — auto Widget = WidgetMapToItem.FindKey(ItemToBeCleanedUp);
1080       Если (Widget != nullptr)
1082         Цикл — for (auto WidgetItemPair = ItemToWidgetMap.CreateIterator(); WidgetItemPair; ++WidgetItemPair)
1084           Объявляет — const ITableRow* Item = &(WidgetItemPair.Value().Get());
1085           Если (Item == *Widget)
1087             Вызывает WidgetItemPair.RemoveCurrent()
1088             Выходит из ближайшего цикла или switch — break;
1092         Вызывает WidgetMapToItem.Remove(*Widget)
1097 Вызывает ItemsToBeCleanedUp.Reset()
```

<a id="sym-1564951"></a>

## SListView::FWidgetGenerator::ValidateWidgetGeneration

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1100 · function

```
void SListView::FWidgetGenerator::ValidateWidgetGeneration()
```

AST с фрагментами · строки 1100–1156

```
1102 Объявляет — const bool bMapsMismatch = ItemToWidgetMap.Num() != WidgetMapToItem.Num();
1103 Объявляет — const bool bGeneratedWidgetsSizeMismatch = WidgetMapToItem.Num() != ItemsWithGeneratedWidgets.Num();
1104 Если (bMapsMismatch)
1106   Вызывает UE_LOGF(LogSlate, Warning, "ItemToWidgetMap length (%d) does not match WidgetMapToItem length (%d) in %ls. Diagnostics follow. ", ItemToWidgetMap.Num(), WidgetMapToItem.Num(), OwnerList ? *OwnerList->ToString() : TEXT("null"))
1112 Если (bGeneratedWidgetsSizeMismatch)
1114   Вызывает UE_LOGF(LogSlate, Warning, "WidgetMapToItem length (%d) does not match ItemsWithGeneratedWidgets length (%d). This is often because the same item is in the list more than once in %ls. Diagnostics follow.", WidgetMapToItem.Num(), ItemsWithGeneratedWidgets.Num(), OwnerList ? *OwnerList->ToString() : TEXT("null"))
1121 Если (bMapsMismatch || bGeneratedWidgetsSizeMismatch)
1123   Если (OwnerList->OnItemToString_Debug.IsBound())
1125     Вызывает UE_LOGF(LogSlate, Warning, "")
1126     Вызывает UE_LOGF(LogSlate, Warning, "ItemToWidgetMap :")
1127     Цикл — for (auto ItemWidgetPair = ItemToWidgetMap.CreateConstIterator(); ItemWidgetPair; ++ItemWidgetPair)
1129       Объявляет — const TSharedRef<SWidget> RowAsWidget = ItemWidgetPair.Value()->AsWidget();
1130       Вызывает UE_LOG(LogSlate, Warning, TEXT("%s -> 0x%08" UPTRINT_x_FMT " @ %s"), *OwnerList->OnItemToString_Debug.Execute(ItemWidgetPair.Key()), &RowAsWidget.Get(), *RowAsWidget->ToString() )
1133     Вызывает UE_LOGF(LogSlate, Warning, "")
1134     Вызывает UE_LOGF(LogSlate, Warning, "WidgetMapToItem:")
1135     Цикл — for (auto WidgetItemPair = WidgetMapToItem.CreateConstIterator(); WidgetItemPair; ++WidgetItemPair)
1137       Вызывает UE_LOG(LogSlate, Warning, TEXT("0x%08" UPTRINT_x_FMT " -> %s"), WidgetItemPair.Key(), *OwnerList->OnItemToString_Debug.Execute(WidgetItemPair.Value()) )
1140     Вызывает UE_LOGF(LogSlate, Warning, "")
1141     Вызывает UE_LOGF(LogSlate, Warning, "ItemsWithGeneratedWidgets:")
1142     Цикл — for (int i = 0; i < ItemsWithGeneratedWidgets.Num(); ++i)
1144       Вызывает UE_LOGF(LogSlate, Warning, "[%d] %ls",i, *OwnerList->OnItemToString_Debug.Execute(ItemsWithGeneratedWidgets[i]))
1147   Иначе
1149     Вызывает UE_LOGF(LogSlate, Warning, "Provide custom 'OnItemToString_Debug' for diagnostics dump.")
1152   Вызывает OwnerList->OnEnteredBadState.ExecuteIfBound()
1154   Вызывает checkf( false, TEXT("%s detected a critical error. See diagnostic dump above. Provide a custom 'OnItemToString_Debug' for more detailed diagnostics."), *OwnerList->ToString() )
```

<a id="sym-1564952"></a>

## SListView::Private_OnEntryInitialized

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1184 · function

```
void SListView::Private_OnEntryInitialized(ItemType TheItem,const TSharedRef<ITableRow> & TableRow)
```

Передаёт управление OnEntryInitialized.ExecuteIfBound с аргументами TheItem, TableRow. Сам вызов записан как отдельная инструкция.

AST · строки 1184–1187

```
1186 Вызывает OnEntryInitialized.ExecuteIfBound(TheItem, TableRow)
```

<a id="sym-1564953"></a>

## SListView::Private_SetItemSelection

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1189 · function

```
void SListView::Private_SetItemSelection(ItemType TheItem,bool bShouldBeSelected,bool bWasUserDirected=false)
```

AST · строки 1189–1235

```
1191 Если ( GetSelectionMode() == ESelectionMode::None )
1193   Завершает вызов без значения
1196 Если ( bShouldBeSelected )
1198   Вызывает SelectedItems.Add( TheItem )
1200 Иначе
1202   Вызывает SelectedItems.Remove( TheItem )
1206 Если ( bWasUserDirected || GetSelectionMode() == ESelectionMode::Single || GetSelectionMode() == ESelectionMode::SingleToggle )
1208   Записывает в SelectorItem значение TheItem
1209   Записывает в RangeSelectionStart значение TheItem
1212 Если (bClearScrollVelocityOnSelection)
1214   Вызывает this->InertialScrollManager.ClearScrollVelocity()
1217 Ветка препроцессора — #if WITH_ACCESSIBILITY
1221   Если (bShouldBeSelected)
1223     Объявляет — TSharedPtr<ITableRow> TableRow = WidgetFromItem(TheItem);
1224     Если (TableRow.IsValid())
1226       Объявляет — TSharedRef<SWidget> TableRowWidget = TableRow->AsWidget();
1231       Вызывает FSlateApplicationBase::Get().GetAccessibleMessageHandler()->OnWidgetEventRaised(FSlateAccessibleMessageHandler::FSlateWidgetAccessibleEventArgs(TableRowWidget, EAccessibleEvent::FocusChange, false, true))
```

<a id="sym-1564954"></a>

## SListView::Private_ClearSelection

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1237 · function

```
void SListView::Private_ClearSelection()
```

AST · строки 1237–1245

```
1239 Вызывает SelectedItems.Empty()
1241 Если (bClearScrollVelocityOnSelection)
1243   Вызывает this->InertialScrollManager.ClearScrollVelocity()
```

<a id="sym-1564955"></a>

## SListView::Private_SelectRangeFromCurrentTo

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1247 · function

```
void SListView::Private_SelectRangeFromCurrentTo(ItemType InRangeSelectionEnd)
```

AST · строки 1247–1286

```
1249 Если ( GetSelectionMode() == ESelectionMode::None )
1251   Завершает вызов без значения
1254 Объявляет — const TArrayView<const ItemType> ItemsSourceRef = GetItems();
1257 Если (ItemsSourceRef.Num() != 0)
1259   Объявляет — int32 RangeStartIndex = 0;
1260   Если ( TListTypeTraits<ItemType>::IsPtrValid(RangeSelectionStart) )
1262     Записывает в RangeStartIndex значение ItemsSourceRef.Find( TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType( RangeSelectionStart ) )
1265   Объявляет — int32 RangeEndIndex = ItemsSourceRef.Find( InRangeSelectionEnd );
1267   Записывает в RangeStartIndex значение FMath::Clamp(RangeStartIndex, 0, ItemsSourceRef.Num()-1)
1268   Записывает в RangeEndIndex значение FMath::Clamp(RangeEndIndex, 0, ItemsSourceRef.Num()-1)
1271   Объявляет — const int32 Direction = (RangeEndIndex > RangeStartIndex) ? 1 : -1;
1273   Объявляет — int32 ItemIndex = RangeStartIndex;
1274   Цикл — for (; ItemIndex != RangeEndIndex; ItemIndex += Direction)
1276     Вызывает SelectedItems.Add(ItemsSourceRef[ItemIndex])
1279   Вызывает SelectedItems.Add(ItemsSourceRef[ItemIndex])
1282 Если (bClearScrollVelocityOnSelection)
1284   Вызывает this->InertialScrollManager.ClearScrollVelocity()
```

<a id="sym-1564956"></a>

## SListView::Private_SignalSelectionChanged

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1288 · function

```
void SListView::Private_SignalSelectionChanged(ESelectInfo::Type SelectInfo)
```

AST с фрагментами · строки 1288–1303

```
1290 Если ( GetSelectionMode() == ESelectionMode::None )
1292   Завершает вызов без значения
1295 Если ( OnSelectionChanged.IsBound() )
1297   Объявляет — TObjectPtrWrapTypeOf<NullableItemType> SelectedItem = (SelectedItems.Num() > 0) ? (*typename TItemSet::TIterator(SelectedItems)) : TListTypeTraits< TObjectPtrWrapTypeOf<ItemType> >::MakeNullPtr();
1301   Вызывает OnSelectionChanged.ExecuteIfBound(SelectedItem, SelectInfo )
```

<a id="sym-1564957"></a>

## SListView::Private_ItemFromWidget

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1305 · function

```
const TObjectPtrWrapTypeOf<ItemType> * SListView::Private_ItemFromWidget(const ITableRow * TheWidget) const
```

AST · строки 1305–1309

```
1307 Объявляет — const TObjectPtrWrapTypeOf<ItemType>* LookupResult = WidgetGenerator.WidgetMapToItem.Find( TheWidget );
1308 Возвращает LookupResult == nullptr ? PinnedWidgetGenerator.WidgetMapToItem.Find(TheWidget) : LookupResult
```

<a id="sym-1564958"></a>

## SListView::Private_UsesSelectorFocus

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1311 · function

```
bool SListView::Private_UsesSelectorFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1311–1314

```
1313 Возвращает true
```

<a id="sym-1564959"></a>

## SListView::Private_HasSelectorFocus

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1316 · function

```
bool SListView::Private_HasSelectorFocus(const ItemType & TheItem) const
```

Результат определяет оператор == для левого операнда SelectorItem и правого операнда TheItem.

AST · строки 1316–1319

```
1318 Возвращает SelectorItem == TheItem
```

<a id="sym-1564960"></a>

## SListView::Private_IsItemSelected

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1321 · function

```
bool SListView::Private_IsItemSelected(const ItemType & TheItem) const
```

AST · строки 1321–1324

```
1323 Возвращает nullptr != SelectedItems.Find(TheItem)
```

<a id="sym-1564961"></a>

## SListView::Private_IsItemHighlighted

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1326 · function

```
bool SListView::Private_IsItemHighlighted(const ItemType & TheItem) const
```

AST · строки 1326–1329

```
1328 Возвращает nullptr != HighlightedItems.Find(TheItem)
```

<a id="sym-1564962"></a>

## SListView::Private_IsItemExpanded

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1331 · function

```
bool SListView::Private_IsItemExpanded(const ItemType & TheItem) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1331–1335

```
1334 Возвращает false
```

<a id="sym-1564963"></a>

## SListView::Private_IsItemSelectableOrNavigable

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1337 · function

```
bool SListView::Private_IsItemSelectableOrNavigable(const ItemType & TheItem) const
```

AST · строки 1337–1340

```
1339 Возвращает OnIsSelectableOrNavigable.IsBound() ? OnIsSelectableOrNavigable.Execute(TheItem) : true
```

<a id="sym-1564964"></a>

## SListView::Private_SetItemExpansion

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1342 · function

```
void SListView::Private_SetItemExpansion(ItemType TheItem,bool bShouldBeExpanded)
```

AST · строки 1342–1345

```
1343 Пустое тело функции.
```

<a id="sym-1564965"></a>

## SListView::Private_OnExpanderArrowShiftClicked

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1347 · function

```
void SListView::Private_OnExpanderArrowShiftClicked(ItemType TheItem,bool bShouldBeExpanded)
```

AST · строки 1347–1350

```
1348 Пустое тело функции.
```

<a id="sym-1564966"></a>

## SListView::Private_DoesItemHaveChildren

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1352 · function

```
bool SListView::Private_DoesItemHaveChildren(int32 ItemIndexInList) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1352–1356

```
1355 Возвращает false
```

<a id="sym-1564967"></a>

## SListView::Private_GetNumSelectedItems

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1358 · function

```
int32 SListView::Private_GetNumSelectedItems() const
```

Возвращает результат SelectedItems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1358–1361

```
1360 Возвращает SelectedItems.Num()
```

<a id="sym-1564968"></a>

## SListView::Private_SetItemHighlighted

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1363 · function

```
void SListView::Private_SetItemHighlighted(ItemType TheItem,bool bShouldBeHighlighted)
```

AST · строки 1363–1373

```
1365 Если (bShouldBeHighlighted)
1367   Вызывает HighlightedItems.Add(TheItem)
1369 Иначе
1371   Вызывает HighlightedItems.Remove(TheItem)
```

<a id="sym-1564969"></a>

## SListView::Private_ClearHighlightedItems

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1375 · function

```
void SListView::Private_ClearHighlightedItems()
```

Передаёт управление HighlightedItems.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1375–1378

```
1377 Вызывает HighlightedItems.Empty()
```

<a id="sym-1564970"></a>

## SListView::Private_GetNestingDepth

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1380 · function

```
int32 SListView::Private_GetNestingDepth(int32 ItemIndexInList) const
```

AST · строки 1380–1384

```
1383 Возвращает 0
```

<a id="sym-1564971"></a>

## SListView::Private_GetWiresNeededByDepth

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1386 · function

```
const TBitArray<> & SListView::Private_GetWiresNeededByDepth(int32 ItemIndexInList) const
```

Возвращает результат TableViewHelpers::GetEmptyBitArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1386–1389

```
1388 Возвращает TableViewHelpers::GetEmptyBitArray()
```

<a id="sym-1564972"></a>

## SListView::Private_IsLastChild

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1391 · function

```
bool SListView::Private_IsLastChild(int32 ItemIndexInList) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1391–1394

```
1393 Возвращает false
```

<a id="sym-1564973"></a>

## SListView::Private_GetSelectionMode

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1396 · function

```
ESelectionMode::Type SListView::Private_GetSelectionMode() const
```

Возвращает результат GetSelectionMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1396–1399

```
1398 Возвращает GetSelectionMode()
```

<a id="sym-1564974"></a>

## SListView::Private_GetOrientation

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1401 · function

```
EOrientation SListView::Private_GetOrientation() const
```

AST · строки 1401–1404

```
1403 Возвращает Orientation
```

<a id="sym-1564975"></a>

## SListView::Private_IsPendingRefresh

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1406 · function

```
bool SListView::Private_IsPendingRefresh() const
```

Возвращает результат IsPendingRefresh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1406–1409

```
1408 Возвращает IsPendingRefresh()
```

<a id="sym-1564976"></a>

## SListView::Private_OnItemRightClicked

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1411 · function

```
void SListView::Private_OnItemRightClicked(ItemType TheItem,const FPointerEvent & MouseEvent)
```

Передаёт управление this->OnRightMouseButtonUp с аргументами  MouseEvent . Сам вызов записан как отдельная инструкция.

AST · строки 1411–1414

```
1413 Вызывает this->OnRightMouseButtonUp( MouseEvent )
```

<a id="sym-1564977"></a>

## SListView::Private_OnItemClicked

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1416 · function

```
bool SListView::Private_OnItemClicked(ItemType TheItem)
```

AST · строки 1416–1424

```
1418 Если (OnClick.ExecuteIfBound(TheItem))
1420   Возвращает true
1423 Возвращает false
```

<a id="sym-1564978"></a>

## SListView::Private_OnItemDoubleClicked

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1426 · function

```
bool SListView::Private_OnItemDoubleClicked(ItemType TheItem)
```

AST · строки 1426–1434

```
1428 Если ( OnDoubleClick.ExecuteIfBound( TheItem ) )
1430   Возвращает true
1433 Возвращает false
```

<a id="sym-1564979"></a>

## SListView::GetTableViewMode

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1436 · function

```
ETableViewMode::Type SListView::GetTableViewMode() const
```

AST · строки 1436–1439

```
1438 Возвращает TableViewMode
```

<a id="sym-1564980"></a>

## SListView::AsWidget

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1441 · function

```
TSharedRef<SWidget> SListView::AsWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1441–1444

```
1443 Возвращает SharedThis(this)
```

<a id="sym-1564981"></a>

## SListView::SetStyle

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1452 · function

```
void SListView::SetStyle(const FTableViewStyle * InStyle)
```

AST · строки 1452–1456

```
1454 Записывает в Style значение InStyle
1455 Вызывает SetBackgroundBrush( Style != nullptr ? &Style->BackgroundBrush : FStyleDefaults::GetNoBrush() )
```

<a id="sym-1564982"></a>

## SListView::SetOnEntryInitialized

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1459 · function

```
void SListView::SetOnEntryInitialized(const FOnEntryInitialized & Delegate)
```

Выполняет присваивание OnEntryInitialized из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1459–1462

```
1461 Записывает в OnEntryInitialized значение Delegate
```

<a id="sym-1564983"></a>

## SListView::UpdateSelectionSet

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1467 · function

```
void SListView::UpdateSelectionSet()
```

AST · строки 1467–1508

```
1470 Если ( TableViewMode != ETableViewMode::Tree )
1472   Объявляет — bool bSelectionChanged = false;
1473   Если ( !HasValidItemsSource() )
1476     Вызывает this->Private_ClearSelection()
1477     Записывает в bSelectionChanged значение true
1479   Иначе
1483     Объявляет — TItemSet NewSelectedItems;
1484     Объявляет — const TArrayView<const ItemType> Items = GetItems();
1485     Цикл — for ( int32 ItemIndex = 0; ItemIndex < Items.Num(); ++ItemIndex )
1487       Объявляет — ItemType CurItem = Items[ItemIndex];
1488       Объявляет — const bool bItemIsSelected = ( nullptr != SelectedItems.Find( CurItem ) );
1489       Если ( bItemIsSelected )
1491         Вызывает NewSelectedItems.Add( CurItem )
1496     Объявляет — TItemSet SetDifference = SelectedItems.Difference( NewSelectedItems );
1497     Записывает в bSelectionChanged значение (SetDifference.Num()) > 0
1500     Записывает в SelectedItems значение NewSelectedItems
1503   Если (bSelectionChanged)
1505     Вызывает Private_SignalSelectionChanged(ESelectInfo::Direct)
```

<a id="sym-1564984"></a>

## SListView::ReGenerateItems

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1514 · function

```
FReGenerateResults SListView::ReGenerateItems(const FGeometry & MyGeometry)
```

AST · строки 1514–1652

```
1516 Объявляет — auto DoubleFractional = [](double Value) -> double { return Value - FMath::TruncToDouble(Value); };
1522 Вызывает this->ClearWidgets()
1525 Объявляет — FGenerationPassGuard GenerationPassGuard(WidgetGenerator);
1527 Объявляет — const TArrayView<const ItemType> Items = GetItems();
1528 Если (Items.Num() > 0)
1531   Объявляет — float ItemsInView = 0.0f;
1534   Объявляет — float LengthGeneratedSoFar = 0.0f;
1537   Объявляет — float ViewLengthUsedSoFar = 0.0f;
1541   Объявляет — int32 StartIndex = FMath::Clamp( (int32)(FMath::FloorToDouble(CurrentScrollOffset)), 0, Items.Num() - 1 );
1544   Объявляет — float FirstItemLength = 0.0f;
1547   Объявляет — bool bHasFilledAvailableArea = false;
1548   Объявляет — bool bAtEndOfList = false;
1550   Объявляет — const float LayoutScaleMultiplier = MyGeometry.GetAccumulatedLayoutTransform().GetScale();
1551   Объявляет — FTableViewDimensions MyDimensions(this->Orientation, MyGeometry.GetLocalSize());
1553   Цикл — for( int32 ItemIndex = StartIndex; !bHasFilledAvailableArea && ItemIndex < Items.Num(); ++ItemIndex )
1555     Объявляет — const ItemType& CurItem = Items[ItemIndex];
1557     Если (!TListTypeTraits<ItemType>::IsPtrValid(CurItem))
1560       Переходит к следующей итерации — continue;
1563     Объявляет — const float ItemLength = GenerateWidgetForItem(CurItem, ItemIndex, StartIndex, LayoutScaleMultiplier);
1565     Объявляет — const bool bIsFirstItem = ItemIndex == StartIndex;
1567     Если (bIsFirstItem)
1569       Записывает в FirstItemLength значение ItemLength
1573     Если (bIsFirstItem)
1577       Объявляет — const float FirstItemFractionScrolledIntoView = 1.0f - (float)FMath::Max(DoubleFractional(CurrentScrollOffset), 0.0);
1580       Объявляет — const float FirstItemLengthScrolledIntoView = ItemLength * FirstItemFractionScrolledIntoView;
1583       Объявляет — const float FirstItemVisibleFraction = FMath::Min(MyDimensions.ScrollAxis / FirstItemLengthScrolledIntoView, FirstItemFractionScrolledIntoView);
1585       Обновляет ItemsInView операцией += с FirstItemVisibleFraction
1587     Иначе
1587       Если (ViewLengthUsedSoFar + ItemLength > MyDimensions.ScrollAxis)
1590         Обновляет ItemsInView операцией += с (MyDimensions.ScrollAxis - ViewLengthUsedSoFar) / ItemLength
1592       Иначе
1594         Обновляет ItemsInView операцией += с 1
1597     Обновляет LengthGeneratedSoFar операцией += с ItemLength
1599     Обновляет ViewLengthUsedSoFar операцией += с (bIsFirstItem) ? ItemLength * ItemsInView // For the first item, ItemsInView <= 1.0f : ItemLength
1603     Записывает в bAtEndOfList значение ItemIndex >= Items.Num() - 1
1605     Если (bIsFirstItem && ViewLengthUsedSoFar >= MyDimensions.ScrollAxis)
1609       Записывает в bHasFilledAvailableArea значение true
1611     Иначе
1615       Объявляет — const float FloatPrecisionOffset = 0.001f;
1616       Записывает в bHasFilledAvailableArea значение ViewLengthUsedSoFar >= MyDimensions.ScrollAxis + FloatPrecisionOffset
1622   Если (bAtEndOfList && !bHasFilledAvailableArea)
1624     Объявляет — double NewScrollOffsetForBackfill = static_cast<double>(StartIndex) + (LengthGeneratedSoFar - MyDimensions.ScrollAxis) / FirstItemLength;
1626     Цикл — for (int32 ItemIndex = StartIndex - 1; LengthGeneratedSoFar < MyDimensions.ScrollAxis && ItemIndex >= 0; --ItemIndex)
1628       Объявляет — const ItemType& CurItem = Items[ItemIndex];
1629       Если (TListTypeTraits<ItemType>::IsPtrValid(CurItem))
1631         Объявляет — const float ItemLength = GenerateWidgetForItem(CurItem, ItemIndex, StartIndex, LayoutScaleMultiplier);
1633         Если (LengthGeneratedSoFar + ItemLength > MyDimensions.ScrollAxis && ItemLength > 0.f)
1637           Записывает в NewScrollOffsetForBackfill значение static_cast<double>(ItemIndex) + (LengthGeneratedSoFar + ItemLength - MyDimensions.ScrollAxis) / ItemLength
1641         Обновляет LengthGeneratedSoFar операцией += с ItemLength
1645     Возвращает FReGenerateResults(NewScrollOffsetForBackfill, LengthGeneratedSoFar, Items.Num() - NewScrollOffsetForBackfill, true)
1648   Возвращает FReGenerateResults(CurrentScrollOffset, LengthGeneratedSoFar, ItemsInView, false)
1651 Возвращает FReGenerateResults(0.0f, 0.0f, 0.0f, false)
```

<a id="sym-1564985"></a>

## SListView::ReGenerateItems::__anonf12e5d510202

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1517 · function

```
double SListView::ReGenerateItems::__anonf12e5d510202(double Value)
```

Лямбда AST · строки 1517–1519

```
1516 Захват лямбды — []
1518 Возвращает Value - FMath::TruncToDouble(Value)
```

<a id="sym-1564986"></a>

## SListView::GenerateWidgetForItem

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1654 · function

```
float SListView::GenerateWidgetForItem(const ItemType & CurItem,int32 ItemIndex,int32 StartIndex,float LayoutScaleMultiplier)
```

AST · строки 1654–1700

```
1656 Вызывает ensure(TListTypeTraits<ItemType>::IsPtrValid(CurItem))
1658 Объявляет — TSharedPtr<ITableRow> WidgetForItem = WidgetGenerator.GetWidgetForItem( CurItem );
1659 Если ( !WidgetForItem.IsValid() )
1663   Записывает в WidgetForItem значение this->GenerateNewWidget(CurItem)
1665 Иначе
1667   Если (OnRefreshRow.IsBound())
1669     Вызывает OnRefreshRow.Execute(CurItem)
1675 Вызывает WidgetForItem->SetIndexInList(ItemIndex)
1678 Вызывает WidgetGenerator.OnItemSeen( CurItem, WidgetForItem.ToSharedRef() )
1681 Объявляет — const TSharedRef<SWidget> NewlyGeneratedWidget = WidgetForItem->AsWidget();
1682 Вызывает NewlyGeneratedWidget->MarkPrepassAsDirty()
1683 Вызывает NewlyGeneratedWidget->SlatePrepass(LayoutScaleMultiplier)
1686 Если (ItemIndex >= StartIndex)
1689   Вызывает this->AppendWidget( WidgetForItem.ToSharedRef() )
1691 Иначе
1694   Вызывает this->InsertWidget( WidgetForItem.ToSharedRef() )
1697 Объявляет — const bool bIsVisible = NewlyGeneratedWidget->GetVisibility().IsVisible();
1698 Объявляет — FTableViewDimensions GeneratedWidgetDimensions(this->Orientation, bIsVisible ? NewlyGeneratedWidget->GetDesiredSize() : FVector2D::ZeroVector);
1699 Возвращает GeneratedWidgetDimensions.ScrollAxis
```

<a id="sym-1564987"></a>

## SListView::ReGeneratePinnedItems

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1702 · function

```
void SListView::ReGeneratePinnedItems(const TArray<ItemType> & InItems,const FGeometry & MyGeometry,int32 MaxPinnedItemsOverride=-1)
```

AST · строки 1702–1751

```
1704 Объявляет — const float LayoutScaleMultiplier = MyGeometry.GetAccumulatedLayoutTransform().GetScale();
1706 Вызывает ClearPinnedWidgets()
1709 Объявляет — FGenerationPassGuard GenerationPassGuard(PinnedWidgetGenerator);
1712 Если (MaxPinnedItemsOverride != -1)
1714   Вызывает SetMaxPinnedItems(MaxPinnedItemsOverride)
1716 Иначе
1719   Вызывает SetMaxPinnedItems(DefaultMaxPinnedItems)
1722 Объявляет — int32 CurrentMaxPinnedItems = MaxPinnedItemsAttribute.Get();
1724 Если (InItems.Num() > CurrentMaxPinnedItems)
1726   Записывает в bIsHierarchyCollapsed значение true
1728 Иначе
1730   Записывает в bIsHierarchyCollapsed значение false
1734 Объявляет — const TArrayView<const ItemType> ItemsSourceRef = this->GetItems();
1736 Цикл — for (int32 ItemIndex = 0; ItemIndex < InItems.Num(); ++ItemIndex)
1738   Вызывает GeneratePinnedWidgetForItem(InItems[ItemIndex], ItemIndex, InItems.Num(), LayoutScaleMultiplier)
1741   Если (TListTypeTraits<ItemType>::IsPtrValid(SelectorItem))
1743     Если (InItems[ItemIndex] == SelectorItem)
1745       Вызывает TListTypeTraits<ItemType>::ResetPtr(SelectorItem)
```

<a id="sym-1564988"></a>

## SListView::GeneratePinnedWidgetForItem

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1753 · function

```
void SListView::GeneratePinnedWidgetForItem(const ItemType & CurItem,int32 ItemIndex,int32 NumPinnedItems,float LayoutScaleMultiplier)
```

AST · строки 1753–1779

```
1755 Вызывает ensure(TListTypeTraits<ItemType>::IsPtrValid(CurItem))
1757 Объявляет — TSharedPtr<ITableRow> WidgetForItem = PinnedWidgetGenerator.GetWidgetForItem(CurItem);
1758 Если (!WidgetForItem.IsValid())
1762   Записывает в WidgetForItem значение this->GenerateNewPinnedWidget(CurItem, ItemIndex, NumPinnedItems)
1767 Вызывает WidgetForItem->SetIndexInList(ItemIndex)
1770 Вызывает PinnedWidgetGenerator.OnItemSeen(CurItem, WidgetForItem.ToSharedRef())
1773 Объявляет — TSharedRef< SWidget > NewListItemWidget = SNew(SListViewPinnedRowWidget, WidgetForItem, SharedThis(this), ItemIndex, NumPinnedItems);
1774 Вызывает NewListItemWidget->MarkPrepassAsDirty()
1775 Вызывает NewListItemWidget->SlatePrepass(LayoutScaleMultiplier)
1778 Вызывает this->AppendPinnedWidget(NewListItemWidget)
```

<a id="sym-1564989"></a>

## SListView::GetNumItemsBeingObserved

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1782 · function

```
int32 SListView::GetNumItemsBeingObserved() const
```

AST · строки 1782–1785

```
1784 Возвращает GetItems().Num()
```

<a id="sym-1564990"></a>

## SListView::GenerateNewPinnedWidget

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1787 · function

```
TSharedRef<ITableRow> SListView::GenerateNewPinnedWidget(ItemType InItem,const int32 ItemIndex,const int32 NumPinnedItems)
```

AST · строки 1787–1806

```
1789 Если (OnGeneratePinnedRow.IsBound())
1791   Возвращает OnGeneratePinnedRow.Execute(InItem, SharedThis(this))
1793 Иначе
1796   Объявляет — TSharedRef< STableRow<ItemType> > NewListItemWidget = SNew(STableRow<ItemType>, SharedThis(this)) .Content() [ SNew(STextBlock).Text(NSLOCTEXT("SListView", "OnGeneratePinnedRowNotAssignedMessage", "OnGeneratePinnedRow() not assigned.")) ];
1803   Возвращает NewListItemWidget
```

<a id="sym-1564991"></a>

## SListView::GenerateNewWidget

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1815 · function

```
TSharedRef<ITableRow> SListView::GenerateNewWidget(ItemType InItem)
```

AST · строки 1815–1834

```
1817 Если ( OnGenerateRow.IsBound() )
1819   Возвращает OnGenerateRow.Execute( InItem, SharedThis(this) )
1821 Иначе
1824   Объявляет — TSharedRef< STableRow<ItemType> > NewListItemWidget = SNew( STableRow<ItemType>, SharedThis(this) ) .Content() [ SNew(STextBlock) .Text( NSLOCTEXT("SListView", "OnGenerateWidgetNotAssignedMessage", "OnGenerateWidget() not assigned.") ) ];
1831   Возвращает NewListItemWidget
```

<a id="sym-1564992"></a>

## SListView::SetItemsSource

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1840 · function

```
void SListView::SetItemsSource(const TArray<ItemType> * InListItemsSource)
```

AST · строки 1840–1854

```
1842 Вызывает ensureMsgf(InListItemsSource, TEXT("The ListItems is invalid."))
1843 Если (ViewSource == nullptr || !ViewSource->IsSame(reinterpret_cast<const void*>(InListItemsSource)))
1845   Если (InListItemsSource)
1847     Вызывает SetItemsSource(MakeUnique<UE::Slate::ItemsSource::FArrayPointer<ItemType>>(InListItemsSource))
1849   Иначе
1851     Вызывает ClearItemsSource()
```

<a id="sym-1564993"></a>

## SListView::SetItemsSource

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1861 · function

```
void SListView::SetItemsSource(TSharedRef<::UE::Slate::Containers::TObservableArray<ItemType>> InListItemsSource)
```

AST · строки 1861–1867

```
1863 Если (ViewSource == nullptr || !ViewSource->IsSame(reinterpret_cast<const void*>(&InListItemsSource.Get())))
1865   Вызывает SetItemsSource(MakeUnique<UE::Slate::ItemsSource::FSharedObservableArray<ItemType>>(SharedThis(this), MoveTemp(InListItemsSource)))
```

<a id="sym-1564994"></a>

## SListView::SetItemsSource

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1873 · function

```
void SListView::SetItemsSource(TUniquePtr<UE::Slate::ItemsSource::IItemsSource<ItemType>> Provider)
```

AST · строки 1873–1889

```
1875 Если (IsConstructed())
1877   Вызывает Private_ClearSelection()
1878   Вызывает CancelScrollIntoView()
1879   Вызывает ClearWidgets()
1881   Записывает в ViewSource значение MoveTemp(Provider)
1883   Вызывает RebuildList()
1885 Иначе
1887   Записывает в ViewSource значение MoveTemp(Provider)
```

<a id="sym-1564995"></a>

## SListView::ClearItemsSource

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1891 · function

```
void SListView::ClearItemsSource()
```

AST · строки 1891–1894

```
1893 Вызывает SetItemsSource(TUniquePtr<UE::Slate::ItemsSource::IItemsSource<ItemType>>())
```

<a id="sym-1564996"></a>

## SListView::BindToRefreshRow

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1896 · function

```
void SListView::BindToRefreshRow(const FOnRefreshRow & Binding)
```

Выполняет присваивание OnRefreshRow из Binding. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1896–1899

```
1898 Записывает в OnRefreshRow значение Binding
```

<a id="sym-1564997"></a>

## SListView::SetListItemsSource

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1904 · function

```
void SListView::SetListItemsSource(const TArray<ItemType> & InListItemsSource)
```

Передаёт управление SetItemsSource с аргументами &InListItemsSource. Сам вызов записан как отдельная инструкция.

AST · строки 1904–1907

```
1906 Вызывает SetItemsSource(&InListItemsSource)
```

<a id="sym-1564998"></a>

## SListView::HasValidItemsSource

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1909 · function

```
bool SListView::HasValidItemsSource() const
```

Результат определяет оператор != для левого операнда ViewSource и правого операнда nullptr.

AST · строки 1909–1912

```
1911 Возвращает ViewSource != nullptr
```

<a id="sym-1564999"></a>

## SListView::GetItems

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1914 · function

```
TArrayView<const ItemType> SListView::GetItems() const
```

AST · строки 1914–1917

```
1916 Возвращает ViewSource ? ViewSource->GetItems() : TArrayView<const ItemType>()
```

<a id="sym-1565000"></a>

## SListView::ItemFromWidget

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1926 · function

```
const TObjectPtrWrapTypeOf<ItemType> * SListView::ItemFromWidget(const ITableRow * WidgetToFind) const
```

Возвращает результат Private_ItemFromWidget с аргументами  WidgetToFind . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1926–1929

```
1928 Возвращает Private_ItemFromWidget( WidgetToFind )
```

