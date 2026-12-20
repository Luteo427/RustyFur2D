# Записи 1556001–1557000

[По модулям](README.md) · [Предыдущий том](symbols-1556.md) · [Следующий том](symbols-1558.md)

<a id="sym-1556001"></a>

## SButtonRowBlock::BuildMultiBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.cpp, строка 72 · function

```
void SButtonRowBlock::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

AST · строки 72–218

```
74 Объявляет — TSharedRef< const FMultiBox > MultiBox( OwnerMultiBoxWidget.Pin()->GetMultiBox() );
76 Объявляет — TSharedRef< const FButtonRowBlock > ButtonRowBlock = StaticCastSharedRef< const FButtonRowBlock >( MultiBlock.ToSharedRef() );
79 Объявляет — TAttribute<FText> ActualLabel = ButtonRowBlock->GetAction()->GetLabel();
80 Если (ButtonRowBlock->LabelOverride.IsSet())
82   Записывает в ActualLabel значение ButtonRowBlock->LabelOverride
84 Объявляет — TAttribute<FText> ActualToolTip = ButtonRowBlock->GetAction()->GetDescription();
85 Если (ButtonRowBlock->ToolTipOverride.IsSet())
87   Записывает в ActualToolTip значение ButtonRowBlock->ToolTipOverride
91 Вызывает OwnerMultiBoxWidget.Pin()->AddElement(this->AsWidget(), ActualLabel.Get(), MultiBlock->GetSearchable())
94 Объявляет — const FSlateIcon& ActualIcon = !ButtonRowBlock->IconOverride.IsSet() && ButtonRowBlock->GetAction().IsValid() ? ButtonRowBlock->GetAction()->GetIcon() : ButtonRowBlock->IconOverride;
97 Объявляет — TSharedRef< SWidget > IconWidget = SNullWidget::NullWidget;
98 Объявляет — TSharedRef< SWidget > SmallIconWidget = SNullWidget::NullWidget;
99 Если ( ActualIcon.IsSet() )
101   Объявляет — const FSlateBrush* IconBrush = ActualIcon.GetIcon();
102   Объявляет — const FSlateBrush* SmallIconBrush = ActualIcon.GetSmallIcon();
104   Если ( IconBrush->GetResourceName() != NAME_None )
106     Записывает в IconWidget значение SNew( SImage ) .Visibility(this, &SButtonRowBlock::GetIconVisibility, false) .Image( IconBrush )
111   Если ( SmallIconBrush->GetResourceName() != NAME_None )
113     Записывает в SmallIconWidget значение SNew( SImage ) .Visibility(this, &SButtonRowBlock::GetIconVisibility, true) .Image( SmallIconBrush )
121 Объявляет — TSharedRef< SWidget > ButtonContent = SNew( SVerticalBox ) // Icon image + SVerticalBox::Slot() .AutoHeight() .Padding( 1.0f ) // Center the icon horizontally, so that large labels don't stretch out the artwork .HAlign( HAlign_Center ) [ IconWidget ] + SVerticalBox::Slot() .AutoHeight() .Padding( 1.0f ) .HAlign( HAlign_Center ) [ SmallIconWidget ] // Label text + SVerticalBox::Slot() .AutoHeight() .Padding( 1.0f ) .HAlign( HAlign_Center ) // Center the label text horizontally [ SNew( STextBlock ) .Text( ActualLabel ) .Visibility( this, &SButtonRowBlock::GetIconVisibility, false ) // Smaller font for tool tip labels .TextStyle( StyleSet, ISlateStyle::Join( StyleName, ".Label" ) ) ] ;
158 Объявляет — const EUserInterfaceActionType UserInterfaceType = ButtonRowBlock->GetAction().IsValid() ? ButtonRowBlock->GetAction()->GetUserInterfaceType() : ButtonRowBlock->UserInterfaceActionTypeOverride;
159 Если ( UserInterfaceType == EUserInterfaceActionType::Button )
161   Операция — ChildSlot [ // Create a button SNew( SButton ) // Use the tool bar item style for this button .ButtonStyle( StyleSet, ISlateStyle::Join( StyleName, ".Button" ) ) // Pass along the block's tool-tip string
				.ToolTipText( ActualToolTip )

				.ContentPadding( 0.0f )

				.ForegroundColor( FSlateColor::UseForeground() )

				[
					ButtonContent
				]

				// Bind the button's "on clicked" event to our object's method for this .OnClicked( this, &SButtonRowBlock::OnClicked ) ]
184 Иначе
184   Если ( ensure( UserInterfaceType == EUserInterfaceActionType::ToggleButton ) )
186     Операция — ChildSlot [ // Create a check box SAssignNew( ToggleButton, SCheckBox ) // Use the tool bar style for this check box .Style(StyleSet, ISlateStyle::Join( StyleName, ".ToggleButton" )) // Pass along the block's tool-tip string
 				.ToolTipText( ActualToolTip )
 
 				// Put some space between the content and the checkbox border
 				.Padding( 2.0f )
		
				[
					ButtonContent
				]

				// Bind the button's "on checked" event to our object's method for this
				.OnCheckStateChanged( this, &SButtonRowBlock::OnCheckStateChanged )

				// Bind the check box's "checked" state to our user interface action .IsChecked( this, &SButtonRowBlock::OnIsChecked ) ]
214 Вызывает SetEnabled( TAttribute< bool >( this, &SButtonRowBlock::IsEnabled ) )
217 Вызывает SetVisibility( TAttribute<EVisibility>(this, &SButtonRowBlock::GetVisibility) )
```

<a id="sym-1556002"></a>

## SButtonRowBlock::OnClicked

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.cpp, строка 225 · function

```
FReply SButtonRowBlock::OnClicked()
```

AST · строки 225–241

```
228 Объявляет — TSharedPtr< const FUICommandList > ActionList = MultiBlock->GetActionList();
229 Вызывает ActionList->ExecuteAction( MultiBlock->GetAction().ToSharedRef() )
231 Объявляет — TSharedRef< const FMultiBox > MultiBox( OwnerMultiBoxWidget.Pin()->GetMultiBox() );
234 Если ( MultiBox->ShouldCloseWindowAfterMenuSelection() )
236   Объявляет — TSharedRef<SWindow> ParentContextMenuWindow = FSlateApplication::Get().FindWidgetWindow( AsShared() ).ToSharedRef();
237   Вызывает FSlateApplication::Get().RequestDestroyWindow( ParentContextMenuWindow )
240 Возвращает FReply::Handled()
```

<a id="sym-1556003"></a>

## SButtonRowBlock::OnCheckStateChanged

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.cpp, строка 248 · function

```
void SButtonRowBlock::OnCheckStateChanged(const ECheckBoxState NewCheckedState)
```

Передаёт управление OnClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает OnClicked()
```

<a id="sym-1556004"></a>

## SButtonRowBlock::OnIsChecked

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.cpp, строка 258 · function

```
ECheckBoxState SButtonRowBlock::OnIsChecked() const
```

AST · строки 258–276

```
260 Объявляет — TSharedPtr< const FUICommandList > ActionList = MultiBlock->GetActionList();
261 Объявляет — TSharedPtr< const FUICommandInfo > Action = MultiBlock->GetAction();
262 Объявляет — const FUIAction& DirectActions = MultiBlock->GetDirectActions();
264 Объявляет — ECheckBoxState CheckState = ECheckBoxState::Unchecked;
265 Если ( ActionList.IsValid() && Action.IsValid() )
267   Записывает в CheckState значение ActionList->GetCheckState( Action.ToSharedRef() )
269 Иначе
272   Записывает в CheckState значение DirectActions.GetCheckState()
275 Возвращает CheckState
```

<a id="sym-1556005"></a>

## SButtonRowBlock::IsEnabled

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.cpp, строка 283 · function

```
bool SButtonRowBlock::IsEnabled() const
```

AST · строки 283–301

```
285 Объявляет — TSharedPtr< const FUICommandList > ActionList = MultiBlock->GetActionList();
286 Объявляет — TSharedPtr< const FUICommandInfo > Action = MultiBlock->GetAction();
287 Объявляет — const FUIAction& DirectActions = MultiBlock->GetDirectActions();
289 Объявляет — bool bEnabled = true;
290 Если ( ActionList.IsValid() && Action.IsValid() )
292   Записывает в bEnabled значение ActionList->CanExecuteAction( Action.ToSharedRef() )
294 Иначе
297   Записывает в bEnabled значение DirectActions.CanExecute()
300 Возвращает bEnabled
```

<a id="sym-1556006"></a>

## SButtonRowBlock::GetVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.cpp, строка 309 · function

```
EVisibility SButtonRowBlock::GetVisibility() const
```

AST · строки 309–323

```
311 Объявляет — TSharedPtr< const FUICommandList > ActionList = MultiBlock->GetActionList();
312 Объявляет — TSharedPtr< const FUICommandInfo > Action = MultiBlock->GetAction();
313 Объявляет — const FUIAction& DirectActions = MultiBlock->GetDirectActions();
315 Если (ActionList.IsValid() && Action.IsValid())
317   Возвращает ActionList->GetVisibility( Action.ToSharedRef() )
319 Иначе
321   Возвращает DirectActions.IsVisible()
```

<a id="sym-1556007"></a>

## SButtonRowBlock::GetIconVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.cpp, строка 325 · function

```
EVisibility SButtonRowBlock::GetIconVisibility(bool bIsASmallIcon) const
```

AST · строки 325–328

```
327 Возвращает (FMultiBoxSettings::UseSmallToolBarIcons.Get() ^ bIsASmallIcon) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1556008"></a>

## SButtonRowBlock::InvertOnHover

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.cpp, строка 331 · function

```
FSlateColor SButtonRowBlock::InvertOnHover() const
```

AST · строки 331–341

```
333 Если ( this->IsHovered() || (ToggleButton.IsValid() && ToggleButton->IsChecked()) )
335   Возвращает FLinearColor::Black
337 Иначе
339   Возвращает FSlateColor::UseForeground()
```

<a id="sym-1556009"></a>

## FButtonRowBlock::FButtonRowBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.h, строка 36 · prototype

```
FButtonRowBlock::FButtonRowBlock(const TSharedPtr<const FUICommandInfo> InCommand,TSharedPtr<const FUICommandList> InCommandList,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const FSlateIcon & InIconOverride=FSlateIcon ())
```

[Разбор связанной реализации](symbols-1556.md#sym-1555996)

Комментарий исходника

```
Constructor

@param	InCommand					The command associated with this tool bar button
@param	InCommandList				The list of commands that are mapped to delegates so that we know what to execute for this button
@param	InLabelOverride				Optional label override.  If omitted, then the action's label will be used instead.
@param	InToolTipOverride			Optional tool tip override.	 If omitted, then the action's label will be used instead.
@param	InOverride					Optional icon to use for the tool bar image.  If omitted, then the action's icon will be used instead.
```

<a id="sym-1556010"></a>

## FButtonRowBlock::FButtonRowBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.h, строка 47 · prototype

```
FButtonRowBlock::FButtonRowBlock(const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FSlateIcon & InIcon,const FUIAction & UIAction,const EUserInterfaceActionType InUserInterfaceActionType)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555997)

Комментарий исходника

```
Constructor

@param	InLabel					The button label to display
@param	InToolTip				The tooltip for the button
@param	InIcon					The icon to use
@param	UIAction				Action to execute when the button is clicked or when state should be checked
@param	UserInterfaceActionType	The style of button to display
```

<a id="sym-1556011"></a>

## FButtonRowBlock::HasIcon

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.h, строка 50 · prototype

```
bool FButtonRowBlock::HasIcon() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555998)

Комментарий исходника

```
FMultiBlock interface
```

<a id="sym-1556012"></a>

## FButtonRowBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.h, строка 59 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FButtonRowBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555999)

Комментарий исходника

```
Allocates a widget for this type of MultiBlock.  Override this in derived classes.

@return  MultiBlock widget object
```

<a id="sym-1556013"></a>

## SButtonRowBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.h, строка 90 · function

```
SButtonRowBlock::SLATE_BEGIN_ARGS(SButtonRowBlock)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1556014"></a>

## SButtonRowBlock::SLATE_END_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.h, строка 91 · prototype

```
SButtonRowBlock::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1556015"></a>

## SButtonRowBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.h, строка 104 · prototype

```
void SButtonRowBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1556.md#sym-1556000)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1556016"></a>

## SButtonRowBlock::OnClicked

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.h, строка 113 · prototype

```
FReply SButtonRowBlock::OnClicked()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556002)

Комментарий исходника

```
Called by Slate when this tool bar button's button is clicked
```

<a id="sym-1556017"></a>

## SButtonRowBlock::OnCheckStateChanged

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.h, строка 119 · prototype

```
void SButtonRowBlock::OnCheckStateChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556003)

Комментарий исходника

```
Called by Slate when this tool bar check box button is toggled
```

<a id="sym-1556018"></a>

## SButtonRowBlock::OnIsChecked

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.h, строка 126 · prototype

```
ECheckBoxState SButtonRowBlock::OnIsChecked() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556004)

Комментарий исходника

```
Called by slate to determine if this button should appear checked

@return ECheckBoxState::Checked if it should be checked, ECheckBoxState::Unchecked if not.
```

<a id="sym-1556019"></a>

## SButtonRowBlock::IsEnabled

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.h, строка 133 · prototype

```
bool SButtonRowBlock::IsEnabled() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556005)

Комментарий исходника

```
Called by Slate to determine if this button is enabled

@return True if the menu entry is enabled, false otherwise
```

<a id="sym-1556020"></a>

## SButtonRowBlock::GetVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.h, строка 140 · prototype

```
EVisibility SButtonRowBlock::GetVisibility() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556006)

Комментарий исходника

```
Called by Slate to determine if this button is visible

@return EVisibility::Visible or EVisibility::Collapsed, depending on if the button should be displayed
```

<a id="sym-1556021"></a>

## SButtonRowBlock::GetIconVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.h, строка 147 · prototype

```
EVisibility SButtonRowBlock::GetIconVisibility(bool bIsASmallIcon) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556007)

Комментарий исходника

```
Called by Slate to determine whether icons/labels are visible
```

<a id="sym-1556022"></a>

## SButtonRowBlock::InvertOnHover

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.h, строка 150 · prototype

```
FSlateColor SButtonRowBlock::InvertOnHover() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556008)

Комментарий исходника

```
@return inverted foreground color when this widget is hovered.
```

<a id="sym-1556023"></a>

## UE::Slate::PrioritizedResize

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 16 · function

```
void UE::Slate::PrioritizedResize(float InAllottedWidth,float InWrapButtonWidth,const FMargin & InWrapButtonPadding,int32 InWrapButtonIndex,TArray<FClippingInfo> & InOutClippingInfos,TOptional<float> & OutWrapButtonX)
```

AST · строки 16–243

```
25 Объявляет — double WidthOfAllChildren = 0.0;
26 Объявляет — double NonClippingWidgetWidths = 0.0;
27 Перебор — for (const UE::Slate::FClippingInfo& Info : InOutClippingInfos)
29   Обновляет WidthOfAllChildren операцией += с Info.Width
32   Если (!Info.ResizeParams.AllowClipping.Get(FMenuEntryResizeParams::DefaultAllowClipping))
34     Обновляет NonClippingWidgetWidths операцией += с Info.Width
40 Если (const bool bNeedsClipping = FMath::CeilToInt(WidthOfAllChildren - UE_KINDA_SMALL_NUMBER) > FMath::CeilToInt(InAllottedWidth - UE_KINDA_SMALL_NUMBER); !bNeedsClipping)
44   Завершает вызов без значения
48 Перебор — for (UE::Slate::FClippingInfo& Info : InOutClippingInfos)
50   Записывает в Info.bAppearsInOverflow значение Info.ResizeParams.VisibleInOverflow.Get(FMenuEntryResizeParams::DefaultVisibleInOverflow)
53 Объявляет — const double PaddedWidthOfWrapButton = InWrapButtonWidth + InWrapButtonPadding.Left + InWrapButtonPadding.Right;
55 Объявляет — bool bNeedsWrapButton = false;
60 Объявляет — TArray<UE::Slate::FClippingInfo*> PrioritySortedClippingInfos;
61 Перебор — for (UE::Slate::FClippingInfo& Info : InOutClippingInfos)
63   Вызывает PrioritySortedClippingInfos.Add(&Info)
65 Вызывает PrioritySortedClippingInfos.StableSort( [](const UE::Slate::FClippingInfo& A, const UE::Slate::FClippingInfo& B) -> bool { return A.ResizeParams.ClippingPriority.Get(FMenuEntryResizeParams::DefaultClippingPriority) > B.ResizeParams.ClippingPriority.Get(FMenuEntryResizeParams::DefaultClippingPriority); } )
80 Цикл — for (int32 NumClippingAttemptsLeft = 1; NumClippingAttemptsLeft > 0; --NumClippingAttemptsLeft)
82   Объявляет — double WidthAccumulator = NonClippingWidgetWidths;
84   Если (bNeedsWrapButton)
86     Обновляет WidthAccumulator операцией += с PaddedWidthOfWrapButton
89   Цикл — for (int32 InfoIndex = 0; InfoIndex < PrioritySortedClippingInfos.Num(); ++InfoIndex)
91     Объявляет — UE::Slate::FClippingInfo& Info = *PrioritySortedClippingInfos[InfoIndex];
94     Если (!Info.ResizeParams.AllowClipping.Get(FMenuEntryResizeParams::DefaultAllowClipping))
96       Переходит к следующей итерации — continue;
99     Обновляет WidthAccumulator операцией += с Info.Width
102     Если (WidthAccumulator > InAllottedWidth)
104       Записывает в Info.bWasClipped значение true
108       Если (Info.bAppearsInOverflow && !bNeedsWrapButton)
110         Записывает в bNeedsWrapButton значение true
112         Операция — ++NumClippingAttemptsLeft
113         Выходит из ближайшего цикла или switch — break;
121 Вызывает InOutClippingInfos.StableSort( [](const UE::Slate::FClippingInfo& A, const UE::Slate::FClippingInfo& B) -> bool { return A.X < B.X; } )
129 Объявляет — double WidthOfRemovedWidgets = 0.0;
130 Перебор — for (UE::Slate::FClippingInfo& Info : InOutClippingInfos)
132   Если (Info.bWasClipped)
134     Обновляет WidthOfRemovedWidgets операцией += с Info.Width
135     Переходит к следующей итерации — continue;
137   Обновляет Info.X операцией -= с WidthOfRemovedWidgets
147 Объявляет — const int32 NumStretchWidgets = InOutClippingInfos .FilterByPredicate( [](const UE::Slate::FClippingInfo& Info) { return Info.bIsStretchable && !Info.bWasClipped; } ) .Num();
156 Если (NumStretchWidgets > 0)
159   Объявляет — const double ExtraSpace = InAllottedWidth - WidthOfAllChildren - (bNeedsWrapButton ? PaddedWidthOfWrapButton : 0.0) + WidthOfRemovedWidgets;
161   Объявляет — const double ExtraSpacePerStretchChild = ExtraSpace / NumStretchWidgets;
163   Если (ExtraSpace > 0.0)
165     Объявляет — double StretchSpaceAdded = 0.0;
166     Перебор — for (UE::Slate::FClippingInfo& Info : InOutClippingInfos)
168       Если (Info.bWasClipped)
170         Переходит к следующей итерации — continue;
173       Обновляет Info.X операцией += с StretchSpaceAdded
174       Если (Info.bIsStretchable)
176         Обновляет Info.Width операцией += с ExtraSpacePerStretchChild
177         Обновляет StretchSpaceAdded операцией += с ExtraSpacePerStretchChild
185 Объявляет — const bool bHasSpaceForWrapButton = InWrapButtonWidth <= InAllottedWidth;
186 Если (bNeedsWrapButton && bHasSpaceForWrapButton)
190   Объявляет — TArray<FClippingInfo*> NonClippedInfos;
191   Перебор — for (FClippingInfo& Info : InOutClippingInfos)
193     Если (!Info.bWasClipped)
195       Вызывает NonClippedInfos.Add(&Info)
199   Объявляет — const bool bIsIndexingFromLeft = InWrapButtonIndex >= 0;
201   Объявляет — const int32 StolenIndex = FMath::Clamp( bIsIndexingFromLeft ? InWrapButtonIndex : NonClippedInfos.Num() + InWrapButtonIndex, 0, NonClippedInfos.Num() - 1 );
206   Объявляет — double WidthOfWidgetsBeforeStolenIndex = 0.0;
207   Цикл — for (int32 Index = 0; Index < StolenIndex; ++Index)
209     Обновляет WidthOfWidgetsBeforeStolenIndex операцией += с NonClippedInfos[Index]->Width
212   Записывает в OutWrapButtonX значение 0.0
213   Объявляет — int32 IndexFromWhichToPushToTheRight = 0;
215   Если (bIsIndexingFromLeft)
217     Записывает в OutWrapButtonX значение WidthOfWidgetsBeforeStolenIndex + InWrapButtonPadding.Left
218     Записывает в IndexFromWhichToPushToTheRight значение StolenIndex
221   Иначе
223     Объявляет — const double WidthOfWidgetAtStolenIndex = StolenIndex < NonClippedInfos.Num() ? NonClippedInfos[StolenIndex]->Width : 0.0;
226     Записывает в OutWrapButtonX значение WidthOfWidgetsBeforeStolenIndex + WidthOfWidgetAtStolenIndex + InWrapButtonPadding.Left
227     Записывает в IndexFromWhichToPushToTheRight значение StolenIndex + 1
232   Если (InWrapButtonIndex == -1)
234     Записывает в OutWrapButtonX значение InAllottedWidth - InWrapButtonWidth - InWrapButtonPadding.Right
237   Цикл — for (int32 Index = IndexFromWhichToPushToTheRight; !NonClippedInfos.IsEmpty() && Index < NonClippedInfos.Num(); ++Index)
240     Обновляет NonClippedInfos[Index]->X операцией += с PaddedWidthOfWrapButton
```

<a id="sym-1556024"></a>

## UE::Slate::PrioritizedResize::__anon9329ef770102

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 67 · function

```
bool UE::Slate::PrioritizedResize::__anon9329ef770102(const UE::Slate::FClippingInfo& A, const UE::Slate::FClippingInfo& B)
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — []
68 Возвращает A.ResizeParams.ClippingPriority.Get(FMenuEntryResizeParams::DefaultClippingPriority) > B.ResizeParams.ClippingPriority.Get(FMenuEntryResizeParams::DefaultClippingPriority)
```

<a id="sym-1556025"></a>

## UE::Slate::PrioritizedResize::__anon9329ef770202

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 123 · function

```
bool UE::Slate::PrioritizedResize::__anon9329ef770202(const UE::Slate::FClippingInfo& A, const UE::Slate::FClippingInfo& B)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — []
124 Возвращает A.X < B.X
```

<a id="sym-1556026"></a>

## UE::Slate::PrioritizedResize::__anon9329ef770302

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 150 · function

```
UE::Slate::PrioritizedResize::__anon9329ef770302(const UE::Slate::FClippingInfo& Info)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — []
151 Возвращает Info.bIsStretchable && !Info.bWasClipped
```

<a id="sym-1556027"></a>

## SClippingHorizontalBox::OnArrangeChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 247 · function

```
void SClippingHorizontalBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 247–412

```
251 Вызывает check(WrapButton.IsValid())
253 Вызывает SHorizontalBox::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
256 Вызывает ClippedWidgets.Reset()
259 Объявляет — TArray<UE::Slate::FClippingInfo> ClippingInfos;
260 Цикл — for (int i = 0; i < ArrangedChildren.Num() - 1 /* Skip the wrap button. */; ++i)
262   Объявляет — const FArrangedWidget& Child = ArrangedChildren[i];
264   Объявляет — UE::Slate::FClippingInfo& Info = ClippingInfos.AddDefaulted_GetRef();
266   Записывает в Info.Widget значение Child.Widget
267   Если (OnGetWidgetResizeParams.IsBound())
269     Записывает в Info.ResizeParams значение OnGetWidgetResizeParams.Execute(Child.Widget)
271   Записывает в Info.X значение Child.Geometry.GetLocalPositionAtCoordinates(FVector2f::ZeroVector).X
272   Записывает в Info.Width значение Child.Geometry.GetLocalSize().X
275   Цикл — for (int32 ChildrenIndex = Children.Num() - 1; ChildrenIndex >= 0; --ChildrenIndex)
277     Если (Info.Widget == Children[ChildrenIndex].GetWidget())
279       Если (Children[ChildrenIndex].GetSizeRule() == FSizeParam::SizeRule_Stretch || Children[ChildrenIndex].GetSizeRule() == FSizeParam::SizeRule_StretchContent)
282         Записывает в Info.bIsStretchable значение true
283         Выходит из ближайшего цикла или switch — break;
289 Объявляет — const float InAllottedWidth = AllottedGeometry.GetLocalSize().X;
290 Объявляет — const FToolBarStyle& ToolBarStyle = StyleSet->GetWidgetStyle<FToolBarStyle>(StyleName);
291 Объявляет — TOptional<float> WrapButtonX;
293 Если (bAllowWrapButton)
295   Вызывает UE::Slate::PrioritizedResize( InAllottedWidth, WrapButtonWidth, ToolBarStyle.WrapButtonStyle.Padding, WrapButtonIndex, ClippingInfos, WrapButtonX )
299 Иначе
302   Вызывает UE::Slate::PrioritizedResize( InAllottedWidth, 0.0, FMargin(0.0f), 0, ClippingInfos, WrapButtonX )
307 Объявляет — const int32 NumClippedWidgets = ClippingInfos .FilterByPredicate( [](const UE::Slate::FClippingInfo& Info) { return Info.bWasClipped; } ) .Num();
316 Если (NumClippedWidgets == 0)
319   Объявляет — const int32 ArrangedWrapButtonIndex = ArrangedChildren.Num() - 1;
321   Вызывает check(ArrangedChildren.Num() > 0 && ArrangedChildren[ArrangedWrapButtonIndex].Widget == Children[Children.Num() - 1].GetWidget())
322   Вызывает const_cast<SClippingHorizontalBox*>(this)->InvalidateChildRemovedFromTree(ArrangedChildren[ArrangedWrapButtonIndex].Widget.Get())
323   Вызывает ArrangedChildren.Remove(ArrangedWrapButtonIndex)
325   Вызывает RebuildFastPathChildren(ArrangedChildren)
326   Завершает вызов без значения
329 Перебор — for (const UE::Slate::FClippingInfo& Info : ClippingInfos)
331   Если (Info.bWasClipped && Info.bAppearsInOverflow)
333     Вызывает ClippedWidgets.Add(Info.Widget.ToWeakPtr())
338 Цикл — for (int32 Index = 0; Index < ArrangedChildren.Num() - 1; ++Index)
340   Объявляет — const UE::Slate::FClippingInfo* const Info = ClippingInfos.FindByPredicate( [Widget = ArrangedChildren[Index].Widget](const UE::Slate::FClippingInfo& Info) { return Info.Widget == Widget; } );
347   Вызывает check(Info)
350   Если (Info->bWasClipped)
353     Вызывает const_cast<SClippingHorizontalBox*>(this)->InvalidateChildRemovedFromTree(ArrangedChildren[Index].Widget.Get())
354     Вызывает ArrangedChildren.Remove(Index)
355     Операция — --Index
356     Переходит к следующей итерации — continue;
359   Объявляет — FGeometry& Geometry = ArrangedChildren[Index].Geometry;
360   Объявляет — const FVector2D WrapButtonSize = FVector2D(Info->Width, Geometry.GetLocalSize().Y);
361   Записывает в Geometry значение AllottedGeometry.MakeChild(WrapButtonSize, FSlateLayoutTransform(FVector2f(Info->X, 0)))
365 Если (const float* WrapX = WrapButtonX.GetPtrOrNull())
367   Объявляет — const FMargin& Padding = ToolBarStyle.WrapButtonStyle.Padding;
369   Объявляет — const int32 ArrangedWrapButtonIndex = ArrangedChildren.Num() - 1;
371   Вызывает check(ArrangedChildren.Num() > 0 && ArrangedChildren[ArrangedWrapButtonIndex].Widget == Children[Children.Num() - 1].GetWidget())
372   Объявляет — FGeometry& WrapButtonGeometry = ArrangedChildren[ArrangedWrapButtonIndex].Geometry;
373   Объявляет — FVector2f WrapButtonSize(WrapButtonWidth, WrapButtonGeometry.GetLocalSize().Y);
374   Объявляет — FVector2f WrapButtonPosition(*WrapX, 0.0f);
377   Если (Padding.Left < 0.f)
379     Обновляет WrapButtonSize.X операцией -= с Padding.Left
380     Обновляет WrapButtonPosition.X операцией -= с Padding.Left
383   Если (Padding.Right < 0.f)
385     Обновляет WrapButtonSize.X операцией -= с Padding.Right
388   Если (Padding.Top < 0.f)
390     Обновляет WrapButtonSize.Y операцией -= с Padding.Top
391     Обновляет WrapButtonPosition.Y операцией += с Padding.Top
394   Если (Padding.Bottom < 0.f)
396     Обновляет WrapButtonSize.Y операцией -= с Padding.Bottom
399   Записывает в WrapButtonGeometry значение AllottedGeometry.MakeChild(WrapButtonSize, FSlateLayoutTransform(WrapButtonPosition))
401 Иначе
404   Объявляет — const int32 ArrangedWrapButtonIndex = ArrangedChildren.Num() - 1;
406   Вызывает check(ArrangedChildren.Num() > 0 && ArrangedChildren[ArrangedWrapButtonIndex].Widget == Children[Children.Num() - 1].GetWidget())
407   Вызывает const_cast<SClippingHorizontalBox*>(this)->InvalidateChildRemovedFromTree(ArrangedChildren[ArrangedWrapButtonIndex].Widget.Get())
408   Вызывает ArrangedChildren.Remove(ArrangedWrapButtonIndex)
411 Вызывает RebuildFastPathChildren(ArrangedChildren)
```

<a id="sym-1556028"></a>

## SClippingHorizontalBox::OnArrangeChildren::__anon9329ef770402

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 310 · function

```
SClippingHorizontalBox::OnArrangeChildren::__anon9329ef770402(const UE::Slate::FClippingInfo& Info)
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — []
311 Возвращает Info.bWasClipped
```

<a id="sym-1556029"></a>

## SClippingHorizontalBox::OnArrangeChildren::__anon9329ef770502

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 342 · function

```
SClippingHorizontalBox::OnArrangeChildren::__anon9329ef770502(const UE::Slate::FClippingInfo& Info)
```

Лямбда AST · строки 342–344

```
341 Захват лямбды — [Widget = ArrangedChildren[Index].Widget]
343 Возвращает Info.Widget == Widget
```

<a id="sym-1556030"></a>

## SClippingHorizontalBox::GetAllChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 414 · function

```
FChildren * SClippingHorizontalBox::GetAllChildren()
```

Применяет унарный оператор & к FastPathChildren и возвращает результат.

AST · строки 414–417

```
416 Возвращает &FastPathChildren
```

<a id="sym-1556031"></a>

## SClippingHorizontalBox::RebuildFastPathChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 419 · function

```
void SClippingHorizontalBox::RebuildFastPathChildren(const FArrangedChildren & ArrangedChildren) const
```

AST · строки 419–448

```
423 Объявляет — bool bChanged = ArrangedChildren.Num() != FastPathChildren.Num();
424 Если (!bChanged)
426   Цикл — for (int32 Index = 0; Index < ArrangedChildren.Num(); ++Index)
428     Если (FastPathChildren[Index] != ArrangedChildren[Index].Widget)
430       Записывает в bChanged значение true
431       Выходит из ближайшего цикла или switch — break;
436 Если (!bChanged)
438   Завершает вызов без значения
441 Вызывает FastPathChildren.Empty(ArrangedChildren.Num())
442 Цикл — for (int32 Index = 0; Index < ArrangedChildren.Num(); ++Index)
444   Вызывает FastPathChildren.Add(ArrangedChildren[Index].Widget)
447 Вызывает const_cast<SClippingHorizontalBox*>(this)->Invalidate(EInvalidateWidgetReason::ChildOrder)
```

<a id="sym-1556032"></a>

## SClippingHorizontalBox::OnPaint

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 450 · function

```
int32 SClippingHorizontalBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Возвращает результат SHorizontalBox::OnPaint с аргументами Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает SHorizontalBox::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1556033"></a>

## SClippingHorizontalBox::ComputeDesiredSize

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 455 · function

```
FVector2D SClippingHorizontalBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 455–465

```
457 Объявляет — FVector2D Size = SBoxPanel::ComputeDesiredSize(LayoutScaleMultiplier);
460 Объявляет — const SBoxPanel::FSlot& Child = Children[Children.Num() - 1];
461 Объявляет — const FVector2D& ChildDesiredSize = Child.GetWidget()->GetDesiredSize();
462 Обновляет Size.X операцией -= с ChildDesiredSize.X
464 Возвращает Size
```

<a id="sym-1556034"></a>

## SClippingHorizontalBox::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 467 · function

```
void SClippingHorizontalBox::Construct(const FArguments & InArgs)
```

AST · строки 467–477

```
469 Записывает в OnWrapButtonClicked значение InArgs._OnWrapButtonClicked
470 Записывает в StyleSet значение InArgs._StyleSet
471 Записывает в StyleName значение InArgs._StyleName
472 Записывает в bIsFocusable значение InArgs._IsFocusable
473 Записывает в OnGetWidgetResizeParams значение InArgs._OnGetWidgetResizeParams
475 Объявляет — const FToolBarStyle& ToolBarStyle = StyleSet->GetWidgetStyle<FToolBarStyle>(StyleName);
476 Записывает в bAllowWrapButton значение InArgs._AllowWrapButton.Get(ToolBarStyle.bAllowWrapButton)
```

<a id="sym-1556035"></a>

## SClippingHorizontalBox::AddWrapButton

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 479 · function

```
void SClippingHorizontalBox::AddWrapButton()
```

AST · строки 479–566

```
481 Объявляет — const FToolBarStyle& ToolBarStyle = StyleSet->GetWidgetStyle<FToolBarStyle>(StyleName);
486 Объявляет — const FWrapButtonStyle& WrapButtonStyle = ToolBarStyle.WrapButtonStyle;
488 Объявляет — const FComboButtonStyle* ComboButtonStyle = WrapButtonStyle.ComboButtonStyle.GetPtrOrNull();
489 Объявляет — const FButtonStyle* ButtonStyle = nullptr;
490 Если (!ComboButtonStyle)
492   Записывает в ComboButtonStyle значение &FAppStyle::Get().GetWidgetStyle< FComboButtonStyle >( "ComboButton" )
493   Записывает в ButtonStyle значение &ToolBarStyle.ButtonStyle
496 Записывает в WrapButton значение SNew( SComboButton ) .HasDownArrow( WrapButtonStyle.bHasDownArrow ) .ComboButtonStyle(ComboButtonStyle) .ButtonStyle(ButtonStyle) .ToolTipText( NSLOCTEXT("Slate", "ExpandToolbar", "Click to expand toolbar") ) .OnGetMenuContent( OnWrapButtonClicked ) .Cursor( EMouseCursor::Default ) .OnMenuOpenChanged(this, &SClippingHorizontalBox::OnWrapButtonOpenChanged) .IsFocusable(true) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(&WrapButtonStyle.ExpandBrush) ]
513 Объявляет — TSharedRef<SWidget> RootWidget = WrapButton.ToSharedRef();
515 Если (WrapButtonStyle.bIncludeSeparator)
517   Объявляет — TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox);
519   Если (WrapButtonStyle.WrapButtonIndex != 0)
522     Операция — Box->AddSlot() .AutoWidth() .Padding(WrapButtonStyle.SeparatorPadding.Get(ToolBarStyle.SeparatorPadding)) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(WrapButtonStyle.SeparatorThickness.Get(ToolBarStyle.SeparatorThickness)) .SeparatorImage(&WrapButtonStyle.SeparatorBrush.Get(ToolBarStyle.SeparatorBrush)) ]
533   Операция — Box->AddSlot() .AutoWidth() [ RootWidget ]
539   Если (WrapButtonStyle.WrapButtonIndex != -1)
542     Операция — Box->AddSlot() [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(WrapButtonStyle.SeparatorThickness.Get(ToolBarStyle.SeparatorThickness)) .SeparatorImage(&WrapButtonStyle.SeparatorBrush.Get(ToolBarStyle.SeparatorBrush)) ]
551   Записывает в RootWidget значение Box
555 Вызывает RootWidget->SlatePrepass(1.0f)
556 Записывает в WrapButtonWidth значение bAllowWrapButton ? RootWidget->GetDesiredSize().X : 0.0f
557 Записывает в WrapButtonIndex значение WrapButtonStyle.WrapButtonIndex
560 Операция — AddSlot() .FillWidth(0.0f) // Effectively makes this widget 0 width, so it exists as a slot/child, but isn't considered for layout .Padding(0.f) [ RootWidget ]
```

<a id="sym-1556036"></a>

## SClippingHorizontalBox::OnWrapButtonOpenChanged

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 568 · function

```
void SClippingHorizontalBox::OnWrapButtonOpenChanged(bool bIsOpen)
```

AST · строки 568–579

```
570 Если (bIsOpen && !WrapButtonOpenTimer.IsValid())
572   Записывает в WrapButtonOpenTimer значение RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SClippingHorizontalBox::UpdateWrapButtonStatus))
574 Иначе
574   Если (!bIsOpen && WrapButtonOpenTimer.IsValid())
576     Вызывает UnRegisterActiveTimer(WrapButtonOpenTimer.ToSharedRef())
577     Вызывает WrapButtonOpenTimer.Reset()
```

<a id="sym-1556037"></a>

## SClippingHorizontalBox::UpdateWrapButtonStatus

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.cpp, строка 581 · function

```
EActiveTimerReturnType SClippingHorizontalBox::UpdateWrapButtonStatus(double CurrentTime,float DeltaTime)
```

AST · строки 581–591

```
583 Если (!WrapButton->IsOpen())
585   Вызывает WrapButton->SetIsOpen(false)
586   Вызывает WrapButtonOpenTimer.Reset()
587   Возвращает EActiveTimerReturnType::Stop
590 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1556038"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.h, строка 17 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FMenuEntryResizeParams,FOnGetWidgetResizeParams,const TSharedRef<SWidget> &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FMenuEntryResizeParams,FOnGetWidgetResizeParams,const TSharedRef<SWidget> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1556039"></a>

## UE::Slate::PrioritizedResize

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.h, строка 33 · prototype

```
void UE::Slate::PrioritizedResize(float InAllottedWidth,float InWrapButtonWidth,const FMargin & InWrapButtonPadding,int32 InWrapButtonIndex,TArray<FClippingInfo> & InOutClippingInfos,TOptional<float> & OutWrapButtonX)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556023)

<a id="sym-1556040"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.h, строка 48 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-1556041"></a>

## SClippingHorizontalBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.h, строка 55 · function

```
SClippingHorizontalBox::SLATE_BEGIN_ARGS(SClippingHorizontalBox)
```

AST · строки 55–59

```
56 Инициализирует — : _AllowWrapButton(true) , _StyleSet(&FCoreStyle::Get()) , _StyleName(NAME_None) , _IsFocusable(true)
59 Пустое тело функции.
```

<a id="sym-1556042"></a>

## SClippingHorizontalBox::SLATE_ARGUMENT

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.h, строка 60 · prototype

```
SClippingHorizontalBox::SLATE_ARGUMENT(TOptional<bool>,AllowWrapButton)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1556043"></a>

## SClippingHorizontalBox::ComputeDesiredSize

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.h, строка 70 · prototype

```
FVector2D SClippingHorizontalBox::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556033)

<a id="sym-1556044"></a>

## SClippingHorizontalBox::GetAllChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.h, строка 71 · prototype

```
FChildren * SClippingHorizontalBox::GetAllChildren()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556030)

<a id="sym-1556045"></a>

## SClippingHorizontalBox::OnArrangeChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.h, строка 74 · prototype

```
void SClippingHorizontalBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556027)

Комментарий исходника

```
SPanel interface
```

<a id="sym-1556046"></a>

## SClippingHorizontalBox::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.h, строка 77 · prototype

```
void SClippingHorizontalBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556034)

Комментарий исходника

```
Construct this widget
```

<a id="sym-1556047"></a>

## SClippingHorizontalBox::AddWrapButton

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.h, строка 80 · prototype

```
void SClippingHorizontalBox::AddWrapButton()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556035)

Комментарий исходника

```
Adds the wrap button
```

<a id="sym-1556048"></a>

## SClippingHorizontalBox::GetClippedWidgets

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.h, строка 82 · function

```
TArray<TWeakPtr<SWidget>> SClippingHorizontalBox::GetClippedWidgets() const
```

AST · строки 82–85

```
84 Возвращает ClippedWidgets
```

<a id="sym-1556049"></a>

## SClippingHorizontalBox::OnWrapButtonOpenChanged

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.h, строка 88 · prototype

```
void SClippingHorizontalBox::OnWrapButtonOpenChanged(bool bIsOpen)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556036)

<a id="sym-1556050"></a>

## SClippingHorizontalBox::UpdateWrapButtonStatus

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.h, строка 89 · prototype

```
EActiveTimerReturnType SClippingHorizontalBox::UpdateWrapButtonStatus(double CurrentTime,float DeltaTime)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556037)

<a id="sym-1556051"></a>

## SClippingHorizontalBox::RebuildFastPathChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingHorizontalBox.h, строка 95 · prototype

```
void SClippingHorizontalBox::RebuildFastPathChildren(const FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556031)

Комментарий исходника

```
Rebuilds the fast-path child view (returned by GetAllChildren) so it mirrors the post-clip kept set,
raising ChildOrder when that set changes.
```

<a id="sym-1556052"></a>

## SClippingVerticalBox::OnArrangeChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.cpp, строка 19 · function

```
void SClippingVerticalBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 19–92

```
23 Вызывает check(WrapButton.IsValid())
25 Вызывает ClippedWidgets.Empty()
26 Вызывает ClippedIndices.Empty()
28 Объявляет — const FToolBarStyle& ToolBarStyle = StyleSet->GetWidgetStyle<FToolBarStyle>(StyleName);
30 Вызывает SVerticalBox::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
33 Объявляет — const int32 NumChildren = ArrangedChildren.Num();
34 Объявляет — const int32 OverflowButtonIndex = NumChildren - 1;
35 Записывает в LastToolBarButtonIndex значение OverflowButtonIndex - 1
37 Объявляет — const int32 OverflowButtonSize = ToolBarStyle.ButtonContentMaxWidth;
39 Цикл — for (int32 ChildIdx = LastToolBarButtonIndex; ChildIdx >= 0; --ChildIdx)
41   Объявляет — const FArrangedWidget& CurrentWidget = ArrangedChildren[ChildIdx];
42   Объявляет — const FVector2D CurrentWidgetLocalPosition = CurrentWidget.Geometry.GetLocalPositionAtCoordinates(FVector2D::ZeroVector);
46   Объявляет — const int32 CurrentWidgetMaxY = LastToolBarButtonIndex != ChildIdx ? CurrentWidgetLocalPosition.Y + CurrentWidget.Geometry.Size.Y + OverflowButtonSize : CurrentWidgetLocalPosition.Y + CurrentWidget.Geometry.Size.Y;
50   Если ( CurrentWidgetMaxY > AllottedGeometry.Size.Y)
54     Вызывает ClippedWidgets.Insert(CurrentWidget.Widget.ToWeakPtr(), 0)
55     Вызывает ClippedIndices.Add(ChildIdx)
58     Вызывает const_cast<SClippingVerticalBox*>(this)->InvalidateChildRemovedFromTree(CurrentWidget.Widget.Get())
59     Вызывает ArrangedChildren.Remove(ChildIdx)
61   Иначе
61     Если (LastToolBarButtonIndex == ChildIdx)
64       Выходит из ближайшего цикла или switch — break;
69 Если (!ClippedIndices.IsEmpty())
72   Объявляет — const int32 ArrangedWrapButtonIndex = ArrangedChildren.Num() - 1;
73   Вызывает check(ArrangedChildren.Num() > 0 && ArrangedChildren[ArrangedWrapButtonIndex].Widget == Children[Children.Num() - 1].GetWidget())
74   Объявляет — FArrangedWidget& ArrangedButton = ArrangedChildren[ArrangedWrapButtonIndex];
75   Объявляет — FVector2D Size = ArrangedButton.Geometry.GetLocalSize();
76   Записывает в Size.Y значение OverflowButtonSize
77   Записывает в ArrangedButton.Geometry значение AllottedGeometry.MakeChild(Size, FSlateLayoutTransform(AllottedGeometry.GetLocalSize() - Size))
80   Вызывает WrapButtonBorder->UpdateAllAttributes()
82 Иначе
85   Объявляет — const int32 ArrangedWrapButtonIndex = ArrangedChildren.Num() - 1;
86   Вызывает check(ArrangedChildren.Num() > 0 && ArrangedChildren[ArrangedWrapButtonIndex].Widget == Children[Children.Num() - 1].GetWidget())
87   Вызывает const_cast<SClippingVerticalBox*>(this)->InvalidateChildRemovedFromTree(ArrangedChildren[ArrangedWrapButtonIndex].Widget.Get())
88   Вызывает ArrangedChildren.Remove(ArrangedWrapButtonIndex)
91 Вызывает RebuildFastPathChildren(ArrangedChildren)
```

<a id="sym-1556053"></a>

## SClippingVerticalBox::GetAllChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.cpp, строка 94 · function

```
FChildren * SClippingVerticalBox::GetAllChildren()
```

Применяет унарный оператор & к FastPathChildren и возвращает результат.

AST · строки 94–97

```
96 Возвращает &FastPathChildren
```

<a id="sym-1556054"></a>

## SClippingVerticalBox::RebuildFastPathChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.cpp, строка 99 · function

```
void SClippingVerticalBox::RebuildFastPathChildren(const FArrangedChildren & ArrangedChildren) const
```

AST · строки 99–128

```
103 Объявляет — bool bChanged = ArrangedChildren.Num() != FastPathChildren.Num();
104 Если (!bChanged)
106   Цикл — for (int32 Index = 0; Index < ArrangedChildren.Num(); ++Index)
108     Если (FastPathChildren[Index] != ArrangedChildren[Index].Widget)
110       Записывает в bChanged значение true
111       Выходит из ближайшего цикла или switch — break;
116 Если (!bChanged)
118   Завершает вызов без значения
121 Вызывает FastPathChildren.Empty(ArrangedChildren.Num())
122 Цикл — for (int32 Index = 0; Index < ArrangedChildren.Num(); ++Index)
124   Вызывает FastPathChildren.Add(ArrangedChildren[Index].Widget)
127 Вызывает const_cast<SClippingVerticalBox*>(this)->Invalidate(EInvalidateWidgetReason::ChildOrder)
```

<a id="sym-1556055"></a>

## SClippingVerticalBox::OnPaint

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.cpp, строка 130 · function

```
int32 SClippingVerticalBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Возвращает результат SVerticalBox::OnPaint с аргументами Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает SVerticalBox::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1556056"></a>

## SClippingVerticalBox::ComputeDesiredSize

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.cpp, строка 135 · function

```
FVector2D SClippingVerticalBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 135–145

```
137 Объявляет — FVector2D Size = SBoxPanel::ComputeDesiredSize(LayoutScaleMultiplier);
140 Объявляет — const SBoxPanel::FSlot& Child = Children[Children.Num() - 1];
141 Объявляет — const FVector2D& ChildDesiredSize = Child.GetWidget()->GetDesiredSize();
142 Обновляет Size.Y операцией -= с ChildDesiredSize.Y
144 Возвращает Size
```

<a id="sym-1556057"></a>

## SClippingVerticalBox::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.cpp, строка 147 · function

```
void SClippingVerticalBox::Construct(const FArguments & InArgs)
```

AST · строки 147–154

```
149 Записывает в OnWrapButtonClicked значение InArgs._OnWrapButtonClicked
150 Записывает в StyleSet значение InArgs._StyleSet
151 Записывает в StyleName значение InArgs._StyleName
152 Записывает в bIsFocusable значение InArgs._IsFocusable
153 Записывает в SelectedIndex значение InArgs._SelectedIndex
```

<a id="sym-1556058"></a>

## SClippingVerticalBox::AddWrapButton

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.cpp, строка 156 · function

```
void SClippingVerticalBox::AddWrapButton()
```

AST · строки 156–165

```
158 Вызывает InitializeWrapButton()
160 Операция — AddSlot() .Padding( 0.f ) [ WrapButton.ToSharedRef() ]
```

<a id="sym-1556059"></a>

## SClippingVerticalBox::InitializeWrapButton

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.cpp, строка 167 · function

```
void SClippingVerticalBox::InitializeWrapButton()
```

AST · строки 167–233

```
169 Объявляет — const FToolBarStyle& ToolBarStyle = StyleSet->GetWidgetStyle<FToolBarStyle>(StyleName);
170 Объявляет — const TSharedRef<SImage> IconWidget = SNew( SImage ) .Visibility(EVisibility::HitTestInvisible) .Image( &ToolBarStyle.WrapButtonStyle.ExpandBrush );
176 Записывает в Style значение ToolBarStyle.ButtonStyle
177 Вызывает Style.SetNormalPadding(0 )
178 Вызывает Style.SetPressedPadding( 0 )
181 Записывает в SelectedBackgroundBrush значение FSlateRoundedBoxBrush( FStyleColors::Primary, 4.f, FLinearColor(0, 0, 0, .8f), 0.5)
187 Записывает в WrapButton значение SNew( SComboButton ) .HasDownArrow( false ) .ButtonStyle( &Style ) .ContentPadding( FMargin(0.f) ) .VAlign( VAlign_Fill ) .ToolTipText( NSLOCTEXT("Slate", "ExpandToolbar", "Click to expand toolbar") ) .OnGetMenuContent_Lambda( [ this ] () { TSharedRef<SWidget> Widget = OnWrapButtonClicked.Execute(); return Widget; }) .Cursor( EMouseCursor::Default ) .OnMenuOpenChanged(this, &SClippingVerticalBox::OnWrapButtonOpenChanged) .IsFocusable(true) .ButtonContent() [ SAssignNew(WrapButtonBorder, SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding( FMargin(2.f, 8.f) ) .BorderImage_Lambda( [this] () -> const FSlateBrush* { return ClippedIndices.Contains(SelectedIndex.Get()) ? &SelectedBackgroundBrush : FStyleDefaults::GetNoBrush(); }) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding( ToolBarStyle.bShowLabels ? ToolBarStyle.IconPaddingWithVisibleLabel : ToolBarStyle.IconPadding ) .AutoHeight() .HAlign(HAlign_Center) // Center the icon horizontally, so that large labels don't stretch out the artwork [ IconWidget ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .Visibility( ToolBarStyle.bShowLabels ? EVisibility::Visible : EVisibility::Collapsed ) .Text( LOCTEXT("ClippingVerticalBox.Icon.More", "More") ) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) ] ] ]
```

<a id="sym-1556060"></a>

## SClippingVerticalBox::InitializeWrapButton::__anon716daba70102

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.cpp, строка 195 · function

```
SClippingVerticalBox::InitializeWrapButton::__anon716daba70102()
```

Лямбда AST · строки 195–198

```
194 Захват лямбды — [ this ]
196 Объявляет — TSharedRef<SWidget> Widget = OnWrapButtonClicked.Execute();
197 Возвращает Widget
```

<a id="sym-1556061"></a>

## SClippingVerticalBox::InitializeWrapButton::__anon716daba70202

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.cpp, строка 209 · function

```
const FSlateBrush * SClippingVerticalBox::InitializeWrapButton::__anon716daba70202()
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [this]
210 Возвращает ClippedIndices.Contains(SelectedIndex.Get()) ? &SelectedBackgroundBrush : FStyleDefaults::GetNoBrush()
```

<a id="sym-1556062"></a>

## SClippingVerticalBox::OnWrapButtonOpenChanged

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.cpp, строка 235 · function

```
void SClippingVerticalBox::OnWrapButtonOpenChanged(bool bIsOpen)
```

AST · строки 235–246

```
237 Если (bIsOpen && !WrapButtonOpenTimer.IsValid())
239   Записывает в WrapButtonOpenTimer значение RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SClippingVerticalBox::UpdateWrapButtonStatus))
241 Иначе
241   Если (!bIsOpen && WrapButtonOpenTimer.IsValid())
243     Вызывает UnRegisterActiveTimer(WrapButtonOpenTimer.ToSharedRef())
244     Вызывает WrapButtonOpenTimer.Reset()
```

<a id="sym-1556063"></a>

## SClippingVerticalBox::UpdateWrapButtonStatus

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.cpp, строка 248 · function

```
EActiveTimerReturnType SClippingVerticalBox::UpdateWrapButtonStatus(double CurrentTime,float DeltaTime)
```

AST · строки 248–258

```
250 Если (!WrapButton->IsOpen())
252   Вызывает WrapButton->SetIsOpen(false)
253   Вызывает WrapButtonOpenTimer.Reset()
254   Возвращает EActiveTimerReturnType::Stop
257 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1556064"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.h, строка 21 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1556065"></a>

## SClippingVerticalBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.h, строка 28 · function

```
SClippingVerticalBox::SLATE_BEGIN_ARGS(SClippingVerticalBox)
```

AST · строки 28–34

```
29 Инициализирует — : _StyleSet(&FCoreStyle::Get()) , _StyleName(NAME_None) , _LabelVisibility(EVisibility::Visible) , _IsFocusable(true) , _SelectedIndex(INDEX_NONE )
34 Пустое тело функции.
```

<a id="sym-1556066"></a>

## SClippingVerticalBox::SLATE_ARGUMENT

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.h, строка 36 · prototype

```
SClippingVerticalBox::SLATE_ARGUMENT(FOnGetContent,OnWrapButtonClicked)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1556067"></a>

## SClippingVerticalBox::ComputeDesiredSize

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.h, строка 46 · prototype

```
FVector2D SClippingVerticalBox::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556056)

<a id="sym-1556068"></a>

## SClippingVerticalBox::GetAllChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.h, строка 47 · prototype

```
FChildren * SClippingVerticalBox::GetAllChildren()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556053)

<a id="sym-1556069"></a>

## SClippingVerticalBox::OnArrangeChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.h, строка 50 · prototype

```
void SClippingVerticalBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556052)

Комментарий исходника

```
SPanel interface
```

<a id="sym-1556070"></a>

## SClippingVerticalBox::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.h, строка 53 · prototype

```
void SClippingVerticalBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556057)

Комментарий исходника

```
Construct this widget
```

<a id="sym-1556071"></a>

## SClippingVerticalBox::AddWrapButton

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.h, строка 56 · prototype

```
void SClippingVerticalBox::AddWrapButton()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556058)

Комментарий исходника

```
Adds the wrap button
```

<a id="sym-1556072"></a>

## SClippingVerticalBox::GetClippedWidgets

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.h, строка 58 · function

```
TArray<TWeakPtr<SWidget>> SClippingVerticalBox::GetClippedWidgets() const
```

AST · строки 58–61

```
60 Возвращает ClippedWidgets
```

<a id="sym-1556073"></a>

## SClippingVerticalBox::OnWrapButtonOpenChanged

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.h, строка 64 · prototype

```
void SClippingVerticalBox::OnWrapButtonOpenChanged(bool bIsOpen)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556062)

<a id="sym-1556074"></a>

## SClippingVerticalBox::UpdateWrapButtonStatus

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.h, строка 65 · prototype

```
EActiveTimerReturnType SClippingVerticalBox::UpdateWrapButtonStatus(double CurrentTime,float DeltaTime)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556063)

<a id="sym-1556075"></a>

## SClippingVerticalBox::InitializeWrapButton

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.h, строка 68 · prototype

```
void SClippingVerticalBox::InitializeWrapButton()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556059)

Комментарий исходника

```
Initializes the wrap button that opens the overflow menu when the toolbar is clipped.
```

<a id="sym-1556076"></a>

## SClippingVerticalBox::RebuildFastPathChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SClippingVerticalBox.h, строка 74 · prototype

```
void SClippingVerticalBox::RebuildFastPathChildren(const FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556054)

Комментарий исходника

```
Rebuilds the fast-path child view (returned by GetAllChildren) so it mirrors the post-clip kept set,
raising ChildOrder when that set changes.
```

<a id="sym-1556077"></a>

## FEditableTextBlock::FEditableTextBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SEditableTextBlock.cpp, строка 11 · function

```
FEditableTextBlock::FEditableTextBlock(const FText & InLabel,const FText & InToolTip,const FSlateIcon & InIcon,const TAttribute<FText> & InTextAttribute,bool bInReadOnly,const FOnTextCommitted & InOnTextCommitted,const FOnTextChanged & InOnTextChanged,const FOnVerifyTextChanged & InOnVerifyTextChanged)
```

AST · строки 11–21

```
12 Инициализирует — : FMultiBlock( FUIAction(), NAME_None, EMultiBlockType::EditableText ), LabelOverride( InLabel ), ToolTipOverride( InToolTip ), IconOverride( InIcon ), TextAttribute( InTextAttribute ), OnTextCommitted( InOnTextCommitted ), OnTextChanged( InOnTextChanged ), OnVerifyTextChanged( InOnVerifyTextChanged ), bReadOnly( bInReadOnly )
21 Пустое тело функции.
```

<a id="sym-1556078"></a>

## FEditableTextBlock::HasIcon

Source/Runtime/Slate/Private/Framework/MultiBox/SEditableTextBlock.cpp, строка 23 · function

```
bool FEditableTextBlock::HasIcon() const
```

AST · строки 23–37

```
25 Объявляет — const TSharedPtr< const FUICommandInfo >& UICommand = GetAction();
26 Объявляет — const FSlateIcon ActionIcon = UICommand.IsValid() ? UICommand->GetIcon() : FSlateIcon();
28 Объявляет — const FSlateIcon& ActualIcon = !IconOverride.IsSet() ? ActionIcon : IconOverride;
30 Если (ActualIcon.IsSet())
32   Объявляет — const FSlateBrush* IconBrush = ActualIcon.GetIcon();
33   Возвращает (IconBrush->GetResourceName() != NAME_None)
36 Возвращает false
```

<a id="sym-1556079"></a>

## FEditableTextBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SEditableTextBlock.cpp, строка 40 · function

```
TSharedRef<class IMultiBlockBaseWidget> FEditableTextBlock::ConstructWidget() const
```

AST · строки 40–44

```
42 Возвращает SNew( SEditableTextBlock ) .Cursor(EMouseCursor::Default)
```

<a id="sym-1556080"></a>

## SEditableTextBlock::BuildMultiBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SEditableTextBlock.cpp, строка 47 · function

```
void SEditableTextBlock::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

AST · строки 47–148

```
49 Объявляет — TSharedPtr< const FMultiBox > MultiBox = OwnerMultiBoxWidget.Pin()->GetMultiBox();
50 Объявляет — TSharedPtr< const FEditableTextBlock > EditableTextBlock = StaticCastSharedRef< const FEditableTextBlock >( MultiBlock.ToSharedRef() );
54 Объявляет — const TSharedPtr< const FUICommandInfo >& UICommand = EditableTextBlock->GetAction();
56 Объявляет — const TAttribute<FText>& Label = !EditableTextBlock->LabelOverride.IsBound() && EditableTextBlock->LabelOverride.Get().IsEmpty() && UICommand.IsValid() ? UICommand->GetLabel() : EditableTextBlock->LabelOverride;
57 Объявляет — const TAttribute<FText>& TextBlockToolTip = !EditableTextBlock->ToolTipOverride.IsBound() && EditableTextBlock->ToolTipOverride.Get().IsEmpty() && UICommand.IsValid() ? UICommand->GetDescription() : EditableTextBlock->ToolTipOverride;
58 Объявляет — const bool bHasLabel = !Label.Get().IsEmpty();
61 Вызывает OwnerMultiBoxWidget.Pin()->AddElement(this->AsWidget(), Label.Get(), MultiBlock->GetSearchable())
64 Объявляет — const FSlateIcon ActionIcon = UICommand.IsValid() ? UICommand->GetIcon() : FSlateIcon();
67 Объявляет — const FSlateIcon& ActualIcon = !EditableTextBlock->IconOverride.IsSet() ? ActionIcon : EditableTextBlock->IconOverride;
70 Объявляет — TSharedRef< SWidget > IconWidget = SNullWidget::NullWidget;
71 Если ( ActualIcon.IsSet() )
73   Объявляет — const FSlateBrush* IconBrush = ActualIcon.GetIcon();
74   Если ( IconBrush->GetResourceName() != NAME_None )
76     Записывает в IconWidget значение SNew( SImage ) .Image( IconBrush )
81 Объявляет — const float MenuIconSize = StyleSet->GetFloat(StyleName, ".MenuIconSize", 16.f);
83 Операция — ChildSlot [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size( FVector2D(MenuIconSize + 3, MenuIconSize) ) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew( SBox ) .Visibility(IconWidget != SNullWidget::NullWidget ? EVisibility::Visible : EVisibility::Collapsed) .WidthOverride(MenuIconSize + 2 ) .HeightOverride(MenuIconSize) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SBox ) .WidthOverride(MenuIconSize) .HeightOverride(MenuIconSize) [ IconWidget ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew( SBox ) .Visibility(bHasLabel ? EVisibility::Visible : EVisibility::Collapsed) .Padding(FMargin(1, 0, 10, 0)) .VAlign( VAlign_Center ) [ SNew( STextBlock ) .TextStyle( StyleSet, ISlateStyle::Join(StyleName, ".Label") ) .Text( Label ) .ToolTipText( TextBlockToolTip ) ] ] +SHorizontalBox::Slot() .HAlign( HAlign_Fill ) .FillWidth( 1.0f ) .Padding( FMargin( 2.0f, 1.0f ) ) [ SNew( SEditableTextBox ) .Style( StyleSet, ISlateStyle::Join(StyleName, ".EditableText") ) .Text( EditableTextBlock->TextAttribute ) .IsReadOnly( EditableTextBlock->bReadOnly ) .SelectAllTextWhenFocused( true ) .RevertTextOnEscape( true ) .MinDesiredWidth( MultiBoxConstants::EditableTextMinWidth ) .OnTextChanged( EditableTextBlock->OnTextChanged ) .OnVerifyTextChanged( EditableTextBlock->OnVerifyTextChanged ) .OnTextCommitted( EditableTextBlock->OnTextCommitted ) .ToolTipText( TextBlockToolTip ) ] ]
147 Вызывает SetEnabled( TAttribute<bool>( this, &SEditableTextBlock::IsEnabled ) )
```

<a id="sym-1556081"></a>

## SEditableTextBlock::IsEnabled

Source/Runtime/Slate/Private/Framework/MultiBox/SEditableTextBlock.cpp, строка 151 · function

```
bool SEditableTextBlock::IsEnabled() const
```

AST · строки 151–169

```
153 Объявляет — TSharedPtr< const FUICommandList > ActionList = MultiBlock->GetActionList();
154 Объявляет — TSharedPtr< const FUICommandInfo > Action = MultiBlock->GetAction();
155 Объявляет — const FUIAction& DirectActions = MultiBlock->GetDirectActions();
157 Объявляет — bool bEnabled = true;
158 Если ( ActionList.IsValid() && Action.IsValid() )
160   Записывает в bEnabled значение ActionList->CanExecuteAction( Action.ToSharedRef() )
162 Иначе
165   Записывает в bEnabled значение DirectActions.CanExecute()
168 Возвращает bEnabled
```

<a id="sym-1556082"></a>

## FEditableTextBlock::FEditableTextBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SEditableTextBlock.h, строка 31 · prototype

```
FEditableTextBlock::FEditableTextBlock(const FText & InLabel,const FText & InToolTip,const FSlateIcon & InIcon,const TAttribute<FText> & InTextAttribute,bool bInReadOnly,const FOnTextCommitted & InOnTextCommitted,const FOnTextChanged & InOnTextChanged,const FOnVerifyTextChanged & InOnVerifyTextChanged=FOnVerifyTextChanged ())
```

[Разбор связанной реализации](symbols-1557.md#sym-1556077)

Комментарий исходника

```
Constructor

@param	InLabel					The label to display in the menu
@param	InToolTip				The tool tip to display when the menu entry is hovered over
@param	InIcon					The icon to display to the left of the label
@param	InTextAttribute			The text string we're editing (often, a delegate will be bound to the attribute)
@param	bInReadOnly				Whether or not the text block should be read only
@param	InOnTextCommitted		Called when the user commits their change to the editable text control
@param	InOnTextChanged			Called when the text is changed interactively
@param	InOnVerifyTextChanged	Called to verify when the text is changed interactively
```

<a id="sym-1556083"></a>

## FEditableTextBlock::HasIcon

Source/Runtime/Slate/Private/Framework/MultiBox/SEditableTextBlock.h, строка 34 · prototype

```
bool FEditableTextBlock::HasIcon() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556078)

Комментарий исходника

```
FMultiBlock interface
```

<a id="sym-1556084"></a>

## FEditableTextBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SEditableTextBlock.h, строка 43 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FEditableTextBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556079)

Комментарий исходника

```
Allocates a widget for this type of MultiBlock.  Override this in derived classes.

@return  MultiBlock widget object
```

<a id="sym-1556085"></a>

## SEditableTextBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SEditableTextBlock.h, строка 85 · function

```
SEditableTextBlock::SLATE_BEGIN_ARGS(SEditableTextBlock)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1556086"></a>

## SEditableTextBlock::SLATE_END_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SEditableTextBlock.h, строка 86 · prototype

```
SEditableTextBlock::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1556087"></a>

## SEditableTextBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SEditableTextBlock.h, строка 98 · function

```
void SEditableTextBlock::Construct(const FArguments & InArgs)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1556088"></a>

## SEditableTextBlock::IsEnabled

Source/Runtime/Slate/Private/Framework/MultiBox/SEditableTextBlock.h, строка 107 · prototype

```
bool SEditableTextBlock::IsEnabled() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556081)

Комментарий исходника

```
Called by Slate to determine if this widget is enabled

@return true if the widget is enabled, false otherwise
```

<a id="sym-1556089"></a>

## FGroupStartBlock::FGroupStartBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SGroupMarkerBlock.cpp, строка 8 · function

```
FGroupStartBlock::FGroupStartBlock()
```

AST · строки 8–11

```
9 Инициализирует — : FMultiBlock( NULL, NULL )
10 Пустое тело функции.
```

<a id="sym-1556090"></a>

## FGroupStartBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SGroupMarkerBlock.cpp, строка 18 · function

```
TSharedRef<class IMultiBlockBaseWidget> FGroupStartBlock::ConstructWidget() const
```

Возвращает результат SNew с аргументами  SGroupMarkerBlock . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает SNew( SGroupMarkerBlock )
```

<a id="sym-1556091"></a>

## FGroupEndBlock::FGroupEndBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SGroupMarkerBlock.cpp, строка 26 · function

```
FGroupEndBlock::FGroupEndBlock()
```

AST · строки 26–29

```
27 Инициализирует — : FMultiBlock( NULL, NULL )
28 Пустое тело функции.
```

<a id="sym-1556092"></a>

## FGroupEndBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SGroupMarkerBlock.cpp, строка 36 · function

```
TSharedRef<class IMultiBlockBaseWidget> FGroupEndBlock::ConstructWidget() const
```

Возвращает результат SNew с аргументами  SGroupMarkerBlock . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает SNew( SGroupMarkerBlock )
```

<a id="sym-1556093"></a>

## SGroupMarkerBlock::BuildMultiBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SGroupMarkerBlock.cpp, строка 45 · function

```
void SGroupMarkerBlock::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

AST · строки 45–54

```
47 Операция — ChildSlot [ SNullWidget::NullWidget ]
53 Вызывает OwnerMultiBoxWidget.Pin()->AddElement(this->AsWidget(), FText::GetEmpty(), MultiBlock->GetSearchable())
```

<a id="sym-1556094"></a>

## FGroupStartBlock::FGroupStartBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SGroupMarkerBlock.h, строка 16 · prototype

```
FGroupStartBlock::FGroupStartBlock()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556089)

<a id="sym-1556095"></a>

## FGroupStartBlock::IsGroupStartBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SGroupMarkerBlock.h, строка 19 · function

```
bool FGroupStartBlock::IsGroupStartBlock() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1556096"></a>

## FGroupStartBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SGroupMarkerBlock.h, строка 23 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FGroupStartBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556090)

Комментарий исходника

```
FMultiBlock private interface
```

<a id="sym-1556097"></a>

## FGroupEndBlock::FGroupEndBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SGroupMarkerBlock.h, строка 34 · prototype

```
FGroupEndBlock::FGroupEndBlock()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556091)

<a id="sym-1556098"></a>

## FGroupEndBlock::IsGroupEndBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SGroupMarkerBlock.h, строка 37 · function

```
bool FGroupEndBlock::IsGroupEndBlock() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1556099"></a>

## FGroupEndBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SGroupMarkerBlock.h, строка 41 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FGroupEndBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556092)

Комментарий исходника

```
FMultiBlock private interface
```

<a id="sym-1556100"></a>

## SGroupMarkerBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SGroupMarkerBlock.h, строка 53 · function

```
SGroupMarkerBlock::SLATE_BEGIN_ARGS(SGroupMarkerBlock)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1556101"></a>

## SGroupMarkerBlock::SLATE_END_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SGroupMarkerBlock.h, строка 54 · prototype

```
SGroupMarkerBlock::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1556102"></a>

## SGroupMarkerBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SGroupMarkerBlock.h, строка 64 · function

```
void SGroupMarkerBlock::Construct(const FArguments & InArgs)
```

Границы Ctags · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1556103"></a>

## FHeadingBlock::FHeadingBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SHeadingBlock.cpp, строка 13 · function

```
FHeadingBlock::FHeadingBlock(const FName & InExtensionHook,const FText & InHeadingText)
```

AST · строки 13–18

```
14 Инициализирует — : FMultiBlock( NULL, NULL, InExtensionHook, EMultiBlockType::Heading, /* bInIsPartOfHeading=*/ true ) , HeadingText( InHeadingText )
17 Вызывает SetSearchable(false)
```

<a id="sym-1556104"></a>

## FHeadingBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SHeadingBlock.cpp, строка 26 · function

```
TSharedRef<class IMultiBlockBaseWidget> FHeadingBlock::ConstructWidget() const
```

Возвращает результат SNew с аргументами  SHeadingBlock . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает SNew( SHeadingBlock )
```

<a id="sym-1556105"></a>

## SHeadingBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SHeadingBlock.cpp, строка 37 · function

```
void SHeadingBlock::Construct(const FArguments & InArgs)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1556106"></a>

## SHeadingBlock::BuildMultiBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SHeadingBlock.cpp, строка 46 · function

```
void SHeadingBlock::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

AST · строки 46–79

```
48 Объявляет — TSharedRef< const FHeadingBlock > HeadingBlock = StaticCastSharedRef< const FHeadingBlock >( MultiBlock.ToSharedRef() );
51 Вызывает OwnerMultiBoxWidget.Pin()->AddElement(this->AsWidget(), FText::GetEmpty(), MultiBlock->GetSearchable())
53 Операция — ChildSlot .Padding(StyleSet->GetMargin(StyleName, ".Heading.Padding")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew( STextBlock ) .Text( HeadingBlock->HeadingText.ToUpper() ) .TextStyle( StyleSet, ISlateStyle::Join( StyleName, ".Heading" ) ) ] + SHorizontalBox::Slot() .Padding(FMargin(14.f, 0.f, 0.f, 0.f)) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(1.0f) .SeparatorImage(StyleSet->GetBrush(StyleName, ".Separator") ) ] ]
78 Вызывает SetVisibility(MultiBlock->GetVisibilityOverride())
```

<a id="sym-1556107"></a>

## FHeadingBlock::FHeadingBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SHeadingBlock.h, строка 24 · prototype

```
FHeadingBlock::FHeadingBlock(const FName & InExtensionHook,const FText & InHeadingText)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556103)

Комментарий исходника

```
Constructor

@param	InHeadingText	Heading text
```

<a id="sym-1556108"></a>

## FHeadingBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SHeadingBlock.h, строка 30 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FHeadingBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556104)

Комментарий исходника

```
FMultiBlock private interface
```

<a id="sym-1556109"></a>

## SHeadingBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SHeadingBlock.h, строка 54 · function

```
SHeadingBlock::SLATE_BEGIN_ARGS(SHeadingBlock)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1556110"></a>

## SHeadingBlock::SLATE_END_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SHeadingBlock.h, строка 56 · prototype

```
SHeadingBlock::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1556111"></a>

## SHeadingBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SHeadingBlock.h, строка 70 · prototype

```
void SHeadingBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556105)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1556112"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 19 · function

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const TSharedPtr<const FUICommandInfo> InCommand,TSharedPtr<const FUICommandList> InCommandList,const TAttribute<FText> & InLabelOverride,const TAttribute<FText> & InToolTipOverride,const FSlateIcon & InIconOverride,bool bInCloseSelfOnly,bool bInShouldCloseWindowAfterMenuSelection)
```

AST · строки 19–31

```
20 Инициализирует — : FMultiBlock( InCommand, InCommandList, InExtensionHook, EMultiBlockType::MenuEntry ) , LabelOverride( InLabelOverride ) , ToolTipOverride( InToolTipOverride ) , IconOverride( InIconOverride ) , bIsSubMenu( false ) , bIsRecursivelySearchable( true ) , bOpenSubMenuOnClick( false ) , UserInterfaceActionType( EUserInterfaceActionType::Button ) , bCloseSelfOnly( bInCloseSelfOnly ) , bShouldCloseWindowAfterMenuSelection( bInShouldCloseWindowAfterMenuSelection )
30 Пустое тело функции.
```

<a id="sym-1556113"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 34 · function

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FNewMenuDelegate & InEntryBuilder,TSharedPtr<FExtender> InExtender,bool bInSubMenu,bool bInSubMenuOnClick,const FSlateIcon & InIcon,const FUIAction & InUIAction,const EUserInterfaceActionType InUserInterfaceActionType,bool bInCloseSelfOnly,bool bInShouldCloseWindowAfterMenuSelection,TSharedPtr<const FUICommandList> InCommandList,const TAttribute<FText> & InInputBindingOverride)
```

AST · строки 34–49

```
35 Инициализирует — : FMultiBlock( InUIAction, InExtensionHook, EMultiBlockType::MenuEntry, /* bInIsPartOfHeading = */ false, InCommandList ) , LabelOverride( InLabel ) , ToolTipOverride( InToolTip ) , InputBindingOverride(InInputBindingOverride) , IconOverride( InIcon ) , EntryBuilder( InEntryBuilder ) , bIsSubMenu( bInSubMenu ) , bIsRecursivelySearchable( true ) , bOpenSubMenuOnClick( bInSubMenuOnClick ) , UserInterfaceActionType( InUserInterfaceActionType ) , bCloseSelfOnly( bInCloseSelfOnly ) , Extender( InExtender ) , bShouldCloseWindowAfterMenuSelection( bInShouldCloseWindowAfterMenuSelection )
48 Пустое тело функции.
```

<a id="sym-1556114"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 52 · function

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FSlateIcon & InIcon,const FUIAction & UIAction,const EUserInterfaceActionType InUserInterfaceActionType,bool bInCloseSelfOnly,bool bInShouldCloseWindowAfterMenuSelection,const TAttribute<FText> & InInputBindingOverride)
```

AST · строки 52–65

```
53 Инициализирует — : FMultiBlock( UIAction, InExtensionHook, EMultiBlockType::MenuEntry ) , LabelOverride( InLabel ) , ToolTipOverride( InToolTip ) , InputBindingOverride( InInputBindingOverride) , IconOverride( InIcon ) , bIsSubMenu( false ) , bIsRecursivelySearchable( true ) , bOpenSubMenuOnClick( false ) , UserInterfaceActionType( InUserInterfaceActionType ) , bCloseSelfOnly( bInCloseSelfOnly ) , bShouldCloseWindowAfterMenuSelection( bInShouldCloseWindowAfterMenuSelection )
64 Пустое тело функции.
```

<a id="sym-1556115"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 68 · function

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FNewMenuDelegate & InEntryBuilder,TSharedPtr<FExtender> InExtender,bool bInSubMenu,bool bInSubMenuOnClick,TSharedPtr<const FUICommandList> InCommandList,bool bInCloseSelfOnly,const FSlateIcon & InIcon,bool bInShouldCloseWindowAfterMenuSelection)
```

AST · строки 68–82

```
69 Инициализирует — : FMultiBlock( nullptr, InCommandList, InExtensionHook, EMultiBlockType::MenuEntry ) , LabelOverride( InLabel ) , ToolTipOverride( InToolTip ) , IconOverride( InIcon ) , EntryBuilder( InEntryBuilder ) , bIsSubMenu( bInSubMenu ) , bIsRecursivelySearchable( true ) , bOpenSubMenuOnClick( bInSubMenuOnClick ) , UserInterfaceActionType( EUserInterfaceActionType::Button ) , bCloseSelfOnly( bInCloseSelfOnly ) , Extender( InExtender ) , bShouldCloseWindowAfterMenuSelection( bInShouldCloseWindowAfterMenuSelection )
81 Пустое тело функции.
```

<a id="sym-1556116"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 85 · function

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FOnGetContent & InMenuBuilder,TSharedPtr<FExtender> InExtender,bool bInSubMenu,bool bInSubMenuOnClick,TSharedPtr<const FUICommandList> InCommandList,bool bInCloseSelfOnly,const FSlateIcon & InIcon,bool bInShouldCloseWindowAfterMenuSelection)
```

AST · строки 85–99

```
86 Инициализирует — : FMultiBlock( nullptr, InCommandList, InExtensionHook, EMultiBlockType::MenuEntry ) , LabelOverride( InLabel ) , ToolTipOverride( InToolTip ) , IconOverride( InIcon ) , MenuBuilder( InMenuBuilder ) , bIsSubMenu( bInSubMenu ) , bIsRecursivelySearchable( true ) , bOpenSubMenuOnClick( bInSubMenuOnClick ) , UserInterfaceActionType( EUserInterfaceActionType::Button ) , bCloseSelfOnly( bInCloseSelfOnly ) , Extender( InExtender ) , bShouldCloseWindowAfterMenuSelection( bInShouldCloseWindowAfterMenuSelection )
98 Пустое тело функции.
```

<a id="sym-1556117"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 102 · function

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const TSharedPtr<SWidget> & InEntryWidget,TSharedPtr<FExtender> InExtender,bool bInSubMenu,bool bInSubMenuOnClick,TSharedPtr<const FUICommandList> InCommandList,bool bInCloseSelfOnly,const FSlateIcon & InIcon,bool bInShouldCloseWindowAfterMenuSelection)
```

AST · строки 102–116

```
103 Инициализирует — : FMultiBlock( nullptr, InCommandList, InExtensionHook, EMultiBlockType::MenuEntry ) , LabelOverride( InLabel ) , ToolTipOverride( InToolTip ) , IconOverride( InIcon ) , EntryWidget( InEntryWidget ) , bIsSubMenu( bInSubMenu ) , bIsRecursivelySearchable( true ) , bOpenSubMenuOnClick( bInSubMenuOnClick ) , UserInterfaceActionType( EUserInterfaceActionType::Button ) , bCloseSelfOnly( bInCloseSelfOnly ) , Extender( InExtender ) , bShouldCloseWindowAfterMenuSelection( bInShouldCloseWindowAfterMenuSelection )
115 Пустое тело функции.
```

<a id="sym-1556118"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 118 · function

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const FUIAction & UIAction,const TSharedRef<SWidget> Contents,const TAttribute<FText> & InToolTip,const EUserInterfaceActionType InUserInterfaceActionType,bool bInCloseSelfOnly,bool bInShouldCloseWindowAfterMenuSelection)
```

AST · строки 118–129

```
119 Инициализирует — : FMultiBlock( UIAction, InExtensionHook, EMultiBlockType::MenuEntry ) , ToolTipOverride( InToolTip ) , EntryWidget( Contents ) , bIsSubMenu( false ) , bIsRecursivelySearchable( true ) , bOpenSubMenuOnClick( false ) , UserInterfaceActionType( InUserInterfaceActionType ) , bCloseSelfOnly( bInCloseSelfOnly ) , bShouldCloseWindowAfterMenuSelection( bInShouldCloseWindowAfterMenuSelection )
128 Пустое тело функции.
```

<a id="sym-1556119"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 132 · function

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const TSharedRef<SWidget> Contents,const FNewMenuDelegate & InEntryBuilder,TSharedPtr<FExtender> InExtender,bool bInSubMenu,bool bInSubMenuOnClick,TSharedPtr<const FUICommandList> InCommandList,bool bInCloseSelfOnly,bool bInShouldCloseWindowAfterMenuSelection)
```

AST · строки 132–144

```
133 Инициализирует — : FMultiBlock( nullptr, InCommandList, InExtensionHook, EMultiBlockType::MenuEntry ) , EntryBuilder( InEntryBuilder ) , EntryWidget( Contents ) , bIsSubMenu( bInSubMenu ) , bIsRecursivelySearchable( true ) , bOpenSubMenuOnClick( bInSubMenuOnClick ) , UserInterfaceActionType( EUserInterfaceActionType::Button ) , bCloseSelfOnly( bInCloseSelfOnly ) , Extender( InExtender ) , bShouldCloseWindowAfterMenuSelection( bInShouldCloseWindowAfterMenuSelection )
143 Пустое тело функции.
```

<a id="sym-1556120"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 147 · function

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const FUIAction & UIAction,const TSharedRef<SWidget> Contents,const FNewMenuDelegate & InEntryBuilder,TSharedPtr<FExtender> InExtender,bool bInSubMenu,TSharedPtr<const FUICommandList> InCommandList,bool bInCloseSelfOnly,bool bInShouldCloseWindowAfterMenuSelection)
```

AST · строки 147–159

```
148 Инициализирует — : FMultiBlock( UIAction, InExtensionHook, EMultiBlockType::MenuEntry ) , EntryBuilder( InEntryBuilder ) , EntryWidget( Contents ) , bIsSubMenu( bInSubMenu ) , bIsRecursivelySearchable( true ) , bOpenSubMenuOnClick( false ) , UserInterfaceActionType( EUserInterfaceActionType::Button ) , bCloseSelfOnly( bInCloseSelfOnly ) , Extender( InExtender ) , bShouldCloseWindowAfterMenuSelection( bInShouldCloseWindowAfterMenuSelection )
158 Пустое тело функции.
```

<a id="sym-1556121"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 161 · function

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const FUIAction & UIAction,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FOnGetContent & InMenuBuilder,TSharedPtr<FExtender> InExtender,bool bInSubMenu,bool bInSubMenuOnClick,bool bInCloseSelfOnly,const FSlateIcon & InIcon,bool bInShouldCloseWindowAfterMenuSelection)
```

AST · строки 161–175

```
162 Инициализирует — : FMultiBlock( UIAction, InExtensionHook, EMultiBlockType::MenuEntry ) , LabelOverride( InLabel ) , ToolTipOverride( InToolTip ) , IconOverride( InIcon ) , MenuBuilder( InMenuBuilder ) , bIsSubMenu( bInSubMenu ) , bIsRecursivelySearchable( true ) , bOpenSubMenuOnClick( bInSubMenuOnClick ) , UserInterfaceActionType( EUserInterfaceActionType::Button ) , bCloseSelfOnly( bInCloseSelfOnly ) , Extender( InExtender ) , bShouldCloseWindowAfterMenuSelection( bInShouldCloseWindowAfterMenuSelection )
174 Пустое тело функции.
```

<a id="sym-1556122"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 177 · function

```
FMenuEntryBlock::FMenuEntryBlock(const FMenuEntryParams & InMenuEntryParams)
```

AST · строки 177–194

```
178 Инициализирует — : FMultiBlock(InMenuEntryParams) , LabelOverride(InMenuEntryParams.LabelOverride) , ToolTipOverride(InMenuEntryParams.ToolTipOverride) , InputBindingOverride(InMenuEntryParams.InputBindingOverride) , IconOverride(InMenuEntryParams.IconOverride) , EntryBuilder(InMenuEntryParams.EntryBuilder) , MenuBuilder(InMenuEntryParams.MenuBuilder) , EntryWidget(InMenuEntryParams.EntryWidget) , bIsSubMenu(InMenuEntryParams.bIsSubMenu) , bIsRecursivelySearchable(InMenuEntryParams.bIsRecursivelySearchable) , bOpenSubMenuOnClick(InMenuEntryParams.bOpenSubMenuOnClick) , UserInterfaceActionType(InMenuEntryParams.UserInterfaceActionType) , bCloseSelfOnly(InMenuEntryParams.bCloseSelfOnly) , Extender(InMenuEntryParams.Extender) , bShouldCloseWindowAfterMenuSelection(InMenuEntryParams.bShouldCloseWindowAfterMenuSelection)
193 Пустое тело функции.
```

<a id="sym-1556123"></a>

## FMenuEntryBlock::CreateMenuEntry

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 196 · function

```
void FMenuEntryBlock::CreateMenuEntry(FMenuBuilder & InMenuBuilder) const
```

AST · строки 196–199

```
198 Вызывает InMenuBuilder.AddSubMenu(LabelOverride.Get(), ToolTipOverride.Get(), EntryBuilder, false, IconOverride)
```

<a id="sym-1556124"></a>

## FMenuEntryBlock::HasIcon

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 202 · function

```
bool FMenuEntryBlock::HasIcon() const
```

AST · строки 202–214

```
204 Объявляет — const FSlateIcon ActionIcon = GetAction().IsValid() ? GetAction()->GetIcon() : FSlateIcon();
205 Объявляет — const FSlateIcon& ActualIcon = !IconOverride.IsSet() ? ActionIcon : IconOverride;
207 Если (ActualIcon.IsSet())
209   Объявляет — const FSlateBrush* IconBrush = ActualIcon.GetIcon();
210   Возвращает IconBrush->GetResourceName() != NAME_None
213 Возвращает false
```

<a id="sym-1556125"></a>

## FMenuEntryBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 222 · function

```
TSharedRef<class IMultiBlockBaseWidget> FMenuEntryBlock::ConstructWidget() const
```

Возвращает результат SNew с аргументами  SMenuEntryBlock . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает SNew( SMenuEntryBlock )
```

<a id="sym-1556126"></a>

## SMenuEntryBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 232 · function

```
void SMenuEntryBlock::Construct(const FArguments & InArgs)
```

AST · строки 232–245

```
238 Записывает в MenuBarButtonStyle значение nullptr
241 Записывает в CheckedImage значение nullptr
242 Записывает в UncheckedImage значение nullptr
244 Вызывает this->SetForegroundColor(TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateRaw(this, &SMenuEntryBlock::InvertOnHover)))
```

<a id="sym-1556127"></a>

## SMenuEntryBlock::BuildMenuBarWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 248 · function

```
TSharedRef<SWidget> SMenuEntryBlock::BuildMenuBarWidget(const FMenuEntryBuildParams & InBuildParams)
```

AST · строки 248–299

```
250 Объявляет — const TAttribute<FText>& Label = InBuildParams.Label;
251 Объявляет — const TAttribute<FText>& EntryToolTip = InBuildParams.ToolTip;
253 Вызывает check( OwnerMultiBoxWidget.IsValid() )
255 Объявляет — const ISlateStyle* const StyleSet = InBuildParams.StyleSet;
256 Объявляет — const FName& StyleName = InBuildParams.StyleName;
258 Объявляет — TSharedPtr< SMenuAnchor > NewMenuAnchor;
259 Записывает в MenuBarButtonStyle значение &StyleSet->GetWidgetStyle<FButtonStyle>(ISlateStyle::Join(StyleName, ".Button"))
262 Объявляет — TSharedRef<SWidget> Widget = SAssignNew( NewMenuAnchor, SMenuAnchor ) .Placement( MenuPlacement_BelowAnchor ) // When the menu is summoned, this callback will fire to generate content for the menu window .OnGetMenuContent( this, &SMenuEntryBlock::MakeNewMenuWidget ) [ SNew(SBorder) .BorderImage(this, &SMenuEntryBlock::GetMenuBarButtonBorder) .Padding(0.0f) [ // Create a button SNew(SButton) // Use the menu bar item style for this button .ButtonStyle(StyleSet, "NoBorder") // Pull-down menu bar items always activate on mouse-down, not mouse-up .ClickMethod(EButtonClickMethod::MouseDown) // Pass along the block's tool-tip string
				.ToolTipText(this, &SMenuEntryBlock::GetFilteredToolTipText, EntryToolTip)
				// Add horizontal padding between the edge of the button and the content.  Also add a bit of vertical
				// padding to push the text down from the top of the menu bar a bit.
				.ContentPadding(StyleSet->GetMargin(StyleName, ".MenuBar.Padding"))
				.ForegroundColor(this, &SMenuEntryBlock::GetMenuBarForegroundColor)
				.VAlign(VAlign_Center)
				[
					SNew(STextBlock)
					.TextStyle(StyleSet, ISlateStyle::Join(StyleName, ".Label"))
					.Text(Label)
					.HighlightText(OwnerMultiBoxWidget.Pin().Get(), &SMultiBoxWidget::GetSearchText)
				]
				// Bind the button's "on clicked" event to our object's method for this .OnClicked(this, &SMenuEntryBlock::OnMenuItemButtonClicked) ] ];
296 Записывает в MenuAnchor значение NewMenuAnchor
298 Возвращает Widget
```

<a id="sym-1556128"></a>

## SMenuEntryBlock::FindTextBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 302 · function

```
TSharedRef<SWidget> SMenuEntryBlock::FindTextBlockWidget(TSharedRef<SWidget> Content)
```

AST · строки 302–321

```
304 Если (Content->GetType() == FName("STextBlock"))
306   Возвращает Content
309 Объявляет — FChildren* Children = Content->GetChildren();
310 Объявляет — int32 NumChildren = Children->Num();
312 Цикл — for( int32 Index = 0; Index < NumChildren; ++Index )
314   Объявляет — TSharedRef<SWidget> Found = FindTextBlockWidget( Children->GetChildAt( Index ));
315   Если (Found != SNullWidget::NullWidget)
317     Возвращает Found
320 Возвращает SNullWidget::NullWidget
```

<a id="sym-1556129"></a>

## SMenuEntryBlock::GetFilteredToolTipText

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 324 · function

```
FText SMenuEntryBlock::GetFilteredToolTipText(TAttribute<FText> ToolTipText) const
```

AST · строки 324–334

```
328 Если ( OwnerMultiBoxWidget.Pin()->GetOpenMenu().IsValid() )
330   Возвращает FText::GetEmpty()
333 Возвращает ToolTipText.Get()
```

<a id="sym-1556130"></a>

## SMenuEntryBlock::GetVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 336 · function

```
EVisibility SMenuEntryBlock::GetVisibility() const
```

AST · строки 336–360

```
340 Если (MultiBlock->GetVisibilityOverride().IsSet())
342   Объявляет — const EVisibility OverrideVisibility = MultiBlock->GetVisibilityOverride().Get();
343   Если (OverrideVisibility != EVisibility::Visible)
345     Возвращает OverrideVisibility
349 Объявляет — TSharedPtr<const FUICommandList> ActionList = MultiBlock->GetActionList();
350 Объявляет — TSharedPtr< const FUICommandInfo > Action = MultiBlock->GetAction();
351 Объявляет — const FUIAction& DirectActions = MultiBlock->GetDirectActions();
353 Если (ActionList.IsValid() && Action.IsValid())
355   Возвращает ActionList->GetVisibility(Action.ToSharedRef())
359 Возвращает DirectActions.IsVisible()
```

<a id="sym-1556131"></a>

## SMenuEntryButton::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 368 · function

```
SMenuEntryButton::SLATE_BEGIN_ARGS(SMenuEntryButton)
```

AST · строки 368–372

```
369 Инициализирует — : _Content() , _ButtonStyle(nullptr) , _ClickMethod(EButtonClickMethod::DownAndUp)
372 Пустое тело функции.
```

<a id="sym-1556132"></a>

## SMenuEntryButton::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 394 · function

```
void SMenuEntryButton::Construct(const FArguments & InArgs)
```

AST · строки 394–410

```
396 Объявляет — SButton::FArguments ButtonArgs;
397 Вызывает ButtonArgs.ButtonStyle(InArgs._ButtonStyle)
398 Вызывает ButtonArgs.ClickMethod(InArgs._ClickMethod)
399 Вызывает ButtonArgs.ToolTip(InArgs._ToolTip)
400 Вызывает ButtonArgs.ContentPadding(InArgs._ContentPadding)
401 Вызывает ButtonArgs.ForegroundColor(FSlateColor::UseStyle())
402 Операция — ButtonArgs.OnClicked(InArgs._OnClicked) [ InArgs._Content.Widget ]
407 Вызывает SButton::Construct(ButtonArgs)
409 Записывает в ResponseToMouseUp значение EResponseToMouseUp::Undetermined
```

<a id="sym-1556133"></a>

## SMenuEntryButton::Tick

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 412 · function

```
void SMenuEntryButton::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 412–432

```
415 Если (ResponseToMouseUp == EResponseToMouseUp::Undetermined)
417   Объявляет — FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
419   Если (AllottedGeometry.IsUnderLocation(CursorPos))
422     Записывает в ResponseToMouseUp значение EResponseToMouseUp::DoNotHandle
424   Иначе
427     Записывает в ResponseToMouseUp значение EResponseToMouseUp::Handle
431 Вызывает SButton::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1556134"></a>

## SMenuEntryButton::OnMouseButtonUp

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 434 · function

```
FReply SMenuEntryButton::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 434–447

```
436 Если (ResponseToMouseUp == EResponseToMouseUp::Handle)
438   Если (IsEnabled())
440     Вызывает Press()
444 Объявляет — FReply Reply = SButton::OnMouseButtonUp(MyGeometry, MouseEvent);
446 Возвращает Reply
```

<a id="sym-1556135"></a>

## SMenuEntryButton::OnMouseLeave

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 449 · function

```
void SMenuEntryButton::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 449–459

```
451 Если (ResponseToMouseUp == EResponseToMouseUp::DoNotHandle)
453   Записывает в ResponseToMouseUp значение EResponseToMouseUp::Handle
456 Вызывает Release()
458 Вызывает SButton::OnMouseLeave(MouseEvent)
```

<a id="sym-1556136"></a>

## FMenuEntryBlock::SetCheckBoxStyle

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 465 · function

```
void FMenuEntryBlock::SetCheckBoxStyle(FName InCheckBoxStyle)
```

Выполняет присваивание this->CheckBoxStyle из InCheckBoxStyle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 465–468

```
467 Записывает в this->CheckBoxStyle значение InCheckBoxStyle
```

<a id="sym-1556137"></a>

## SMenuEntryBlock::BuildMenuEntryWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 470 · function

```
TSharedRef<SWidget> SMenuEntryBlock::BuildMenuEntryWidget(const FMenuEntryBuildParams & InBuildParams)
```

AST · строки 470–674

```
472 Объявляет — const TAttribute<FText>& Label = InBuildParams.Label;
473 Объявляет — const TAttribute<FText>& EntryToolTip = InBuildParams.ToolTip;
474 Объявляет — const TAttribute<FText>& InputBinding = InBuildParams.InputBinding;
475 Объявляет — const TSharedPtr< const FMenuEntryBlock > MenuEntryBlock = InBuildParams.MenuEntryBlock;
476 Объявляет — const TSharedPtr< const FMultiBox > MultiBox = InBuildParams.MultiBox;
477 Объявляет — const TSharedPtr< const FUICommandInfo >& UICommand = InBuildParams.UICommand;
480 Объявляет — const FSlateIcon ActionIcon = UICommand.IsValid() ? UICommand->GetIcon() : FSlateIcon();
483 Объявляет — const FSlateIcon& ActualIcon = !MenuEntryBlock->IconOverride.IsSet() ? ActionIcon : MenuEntryBlock->IconOverride;
485 Вызывает check( OwnerMultiBoxWidget.IsValid() )
487 Объявляет — const ISlateStyle* const StyleSet = InBuildParams.StyleSet;
488 Объявляет — const FName& StyleName = InBuildParams.StyleName;
493 Объявляет — const EButtonClickMethod::Type ButtonClickMethod = MultiBox->ShouldCloseWindowAfterMenuSelection() ? EButtonClickMethod::MouseUp : EButtonClickMethod::DownAndUp;
498 Объявляет — TSharedRef< SWidget > IconWidget = SNullWidget::NullWidget;
499 Если ( ActualIcon.IsSet() )
501   Объявляет — const FSlateBrush* IconBrush = ActualIcon.GetIcon();
502   Если ( IconBrush->GetResourceName() != NAME_None )
504     Записывает в IconWidget значение SNew( SImage ) .ColorAndOpacity( FSlateColor::UseSubduedForeground() ) .Image( IconBrush )
510 Объявляет — const float MenuIconSize = StyleSet->GetFloat(StyleName, ".MenuIconSize", 16.f);
512 Если (bSectionContainsIcons && (IconWidget == SNullWidget::NullWidget))
515   Если (FMultiBoxSettings::DisplayMultiboxHooks.Get())
517     Записывает в IconWidget значение SNew(SColorBlock) .Color(FColorList::Magenta) .Size(FVector2D(MenuIconSize, MenuIconSize)) .ToolTipText(NSLOCTEXT("SMenuEntryBlock", "MissingIconInMenu", "This menu entry is missing an icon and should be fixed (consistency within each section is required, either every entry in the section has an icon or no entries have an icon)"))
522   Иначе
531 Объявляет — EUserInterfaceActionType UserInterfaceType = MenuEntryBlock->UserInterfaceActionType;
532 Если ( UICommand.IsValid() )
535   Записывает в UserInterfaceType значение UICommand->GetUserInterfaceType()
538 Объявляет — EVisibility CheckBoxVisibility = ( UserInterfaceType == EUserInterfaceActionType::ToggleButton || UserInterfaceType == EUserInterfaceActionType::RadioButton || UserInterfaceType == EUserInterfaceActionType::Check ) ? EVisibility::Visible : EVisibility::Collapsed;
546 Если ((MenuEntryBlock->EntryWidget.IsValid() && UserInterfaceType == EUserInterfaceActionType::Button) || UserInterfaceType == EUserInterfaceActionType::CollapsedButton)
549   Записывает в CheckBoxVisibility значение EVisibility::Collapsed
551 Иначе
551   Если (MultiBox->IsInEditMode())
554     Записывает в CheckBoxVisibility значение EVisibility::Collapsed
557 Объявляет — TAttribute<FSlateColor> CheckBoxForegroundColor = FSlateColor::UseStyle();
558 Объявляет — FName CheckBoxStyle = ISlateStyle::Join( StyleName, ".CheckBox" );
560 Если (MenuEntryBlock->CheckBoxStyle != NAME_None)
562   Записывает в CheckBoxStyle значение MenuEntryBlock->CheckBoxStyle
564 Иначе
564   Если (UserInterfaceType == EUserInterfaceActionType::Check)
566     Записывает в CheckBoxStyle значение ISlateStyle::Join( StyleName, ".Check" )
568   Иначе
568     Если (UserInterfaceType == EUserInterfaceActionType::RadioButton)
570       Записывает в CheckBoxStyle значение ISlateStyle::Join( StyleName, ".RadioButton" )
576 Объявляет — TSharedPtr< SWidget > ButtonContent = MenuEntryBlock->EntryWidget;
577 Если ( !ButtonContent.IsValid() )
580   Записывает в ButtonContent значение SNew( SHorizontalBox ) // Whatever we have in the icon area goes first + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2, 0, 6, 0)) [ SNew( SBox ) .Visibility(IconWidget != SNullWidget::NullWidget ? EVisibility::Visible : EVisibility::Collapsed) .WidthOverride(MenuIconSize + 2 ) .HeightOverride(MenuIconSize) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SBox ) .WidthOverride(MenuIconSize) .HeightOverride(MenuIconSize) [ IconWidget ] ] ] + SHorizontalBox::Slot() .FillWidth( 1.0f ) .Padding(FMargin(2, 0, 6, 0)) .VAlign( VAlign_Center ) [ SNew( STextBlock ) .TextStyle( StyleSet, ISlateStyle::Join( StyleName, ".Label" ) ) .Text( Label ) .HighlightText( OwnerMultiBoxWidget.Pin().Get(), &SMultiBoxWidget::GetSearchText ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(25,0,0,0)) .VAlign( VAlign_Center ) .HAlign( HAlign_Right ) [ SNew( SBox ) .Visibility(InputBinding.Get().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible) .Padding(FMargin(16,0,4,0)) [ SNew( STextBlock ) .TextStyle( StyleSet, ISlateStyle::Join( StyleName, ".Keybinding" ) ) .ColorAndOpacity( FSlateColor::UseSubduedForeground() ) .Text( InputBinding ) ] ]
630 Объявляет — TSharedRef< SWidget > CheckBoxAndButtonContent = SNew( SHorizontalBox ) +SHorizontalBox::Slot() .Padding(FMargin(2, 0, 8, 0)) .AutoWidth() [ SNew(SLinkedBox, OwnerMultiBoxWidget.Pin()->GetLinkedBoxManager()) [ // For check style menus, use an image instead of a CheckBox because it can't really be checked. UserInterfaceType == EUserInterfaceActionType::Check ? StaticCastSharedRef<SWidget>(SNew(SImage) .Visibility(CheckBoxVisibility) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SMenuEntryBlock::GetCheckBoxImageBrushFromStyle, &StyleSet->GetWidgetStyle<FCheckBoxStyle>(CheckBoxStyle))) : StaticCastSharedRef<SWidget>(SNew(SCheckBox) .Visibility(CheckBoxVisibility) .ForegroundColor( CheckBoxForegroundColor ) .IsChecked( this, &SMenuEntryBlock::IsChecked ) .Style( StyleSet, CheckBoxStyle ) .OnCheckStateChanged( this, &SMenuEntryBlock::OnCheckStateChanged )) ] ] +SHorizontalBox::Slot() .Padding(FMargin(2, 0, 0, 0)) [ ButtonContent.ToSharedRef() ];
659 Объявляет — TSharedPtr<SWidget> MenuEntryWidget = SNew(SMenuEntryButton) // Use the menu item style for this button .ButtonStyle( StyleSet, ISlateStyle::Join( StyleName, ".Button" ) ) // Set our click method for this menu item. It will be different for pull-down/context menus. .ClickMethod( ButtonClickMethod ) .ContentPadding(StyleSet->GetMargin(StyleName,".Block.Padding")) // Pass along the block's tool-tip string
		.ToolTip( FMultiBoxSettings::ToolTipConstructor.Execute(EntryToolTip, nullptr, UICommand, /*ShowActionShortcut=*/ false ) )
		// Bind the button's "on clicked" event to our object's method for this .OnClicked(this, &SMenuEntryBlock::OnMenuItemButtonClicked) [ CheckBoxAndButtonContent ];
673 Возвращает MenuEntryWidget.ToSharedRef()
```

<a id="sym-1556138"></a>

## SSubMenuButton::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 685 · function

```
SSubMenuButton::SLATE_BEGIN_ARGS(SSubMenuButton)
```

AST · строки 685–688

```
686 Инициализирует — : _ShouldAppearHovered( false ) , _ButtonStyle( nullptr )
688 Пустое тело функции.
```

<a id="sym-1556139"></a>

## SSubMenuButton::SLATE_ATTRIBUTE

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 690 · function

```
SSubMenuButton::SLATE_ATTRIBUTE(FText,Label)
```

Границы Ctags · строки 690–729

```
705 Записывает в bHovered значение false
706 Записывает в ShouldAppearHovered значение InArgs._ShouldAppearHovered
708 Вызывает SetHover(TAttribute<bool>::CreateSP(this, &SSubMenuButton::HandleShouldAppearHovered))
710 Объявляет — SButton::FArguments ButtonArgs;
711 Вызывает ButtonArgs.Text(InArgs._Label)
712 Вызывает ButtonArgs.ForegroundColor( this, &SSubMenuButton::InvertOnHover )
713 Вызывает ButtonArgs.HAlign(HAlign_Fill)
714 Вызывает ButtonArgs.VAlign(VAlign_Fill)
715 Вызывает ButtonArgs.ContentPadding(InArgs._ContentPadding)
717 Если ( InArgs._ButtonStyle )
719   Вызывает ButtonArgs.ButtonStyle( InArgs._ButtonStyle )
722 Вызывает ButtonArgs.OnClicked(InArgs._OnClicked)
723 Операция — ButtonArgs.ClickMethod(EButtonClickMethod::MouseDown) [ InArgs._Content.Widget ]
728 Вызывает SButton::Construct( ButtonArgs )
```

<a id="sym-1556140"></a>

## SSubMenuButton::OnMouseEnter

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 731 · function

```
void SSubMenuButton::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 731–735

```
733 Записывает в bHovered значение true
734 Вызывает SButton::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-1556141"></a>

## SSubMenuButton::OnMouseLeave

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 737 · function

```
void SSubMenuButton::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 737–741

```
739 Записывает в bHovered значение false
740 Вызывает SButton::OnMouseLeave(MouseEvent)
```

<a id="sym-1556142"></a>

## SSubMenuButton::HandleShouldAppearHovered

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 744 · function

```
bool SSubMenuButton::HandleShouldAppearHovered() const
```

AST · строки 744–748

```
747 Возвращает bHovered || ShouldAppearHovered.Get()
```

<a id="sym-1556143"></a>

## SSubMenuButton::InvertOnHover

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 750 · function

```
FSlateColor SSubMenuButton::InvertOnHover() const
```

AST · строки 750–760

```
752 Если ( this->IsHovered() )
754   Возвращает FStyleColors::ForegroundHover
756 Иначе
758   Возвращает FSlateColor::UseStyle()
```

<a id="sym-1556144"></a>

## SMenuEntryBlock::BuildSubMenuWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 770 · function

```
TSharedRef<SWidget> SMenuEntryBlock::BuildSubMenuWidget(const FMenuEntryBuildParams & InBuildParams)
```

AST · строки 770–968

```
772 Объявляет — const TAttribute<FText>& Label = InBuildParams.Label;
773 Объявляет — const TAttribute<FText>& EntryToolTip = InBuildParams.ToolTip;
774 Объявляет — const TAttribute<FText>& InputBinding = InBuildParams.InputBinding;
776 Объявляет — const TSharedPtr< const FMenuEntryBlock > MenuEntryBlock = InBuildParams.MenuEntryBlock;
777 Объявляет — const TSharedPtr< const FMultiBox > MultiBox = InBuildParams.MultiBox;
778 Объявляет — const TSharedPtr< const FUICommandInfo >& UICommand = InBuildParams.UICommand;
781 Объявляет — const FSlateIcon ActionIcon = UICommand.IsValid() ? UICommand->GetIcon() : FSlateIcon();
784 Объявляет — const FSlateIcon& ActualIcon = !MenuEntryBlock->IconOverride.IsSet() ? ActionIcon : MenuEntryBlock->IconOverride;
786 Вызывает check( OwnerMultiBoxWidget.IsValid() )
788 Объявляет — const ISlateStyle* const StyleSet = InBuildParams.StyleSet;
789 Объявляет — const FName& StyleName = InBuildParams.StyleName;
794 Объявляет — const EButtonClickMethod::Type ButtonClickMethod = MultiBox->ShouldCloseWindowAfterMenuSelection() ? EButtonClickMethod::MouseUp : EButtonClickMethod::DownAndUp;
799 Объявляет — TSharedRef< SWidget > IconWidget = SNullWidget::NullWidget;
800 Если ( ActualIcon.IsSet() )
802   Объявляет — const FSlateBrush* IconBrush = ActualIcon.GetIcon();
803   Если ( IconBrush->GetResourceName() != NAME_None )
805     Записывает в IconWidget значение SNew( SImage ) .ColorAndOpacity( FSlateColor::UseSubduedForeground() ) .Image( IconBrush )
813 Объявляет — EUserInterfaceActionType UserInterfaceType = MenuEntryBlock->UserInterfaceActionType;
814 Если ( UICommand.IsValid() )
817   Записывает в UserInterfaceType значение UICommand->GetUserInterfaceType()
820 Объявляет — EVisibility CheckBoxVisibility = ( UserInterfaceType == EUserInterfaceActionType::ToggleButton || UserInterfaceType == EUserInterfaceActionType::RadioButton || UserInterfaceType == EUserInterfaceActionType::Check ) ? EVisibility::Visible : EVisibility::Collapsed;
827 Объявляет — TAttribute<FSlateColor> CheckBoxForegroundColor = FSlateColor::UseForeground();
828 Объявляет — FName CheckBoxStyle = ISlateStyle::Join( StyleName, ".CheckBox" );
829 Если (UserInterfaceType == EUserInterfaceActionType::Check)
831   Записывает в CheckBoxStyle значение ISlateStyle::Join( StyleName, ".Check" )
833 Иначе
833   Если (UserInterfaceType == EUserInterfaceActionType::RadioButton)
835     Записывает в CheckBoxStyle значение ISlateStyle::Join( StyleName, ".RadioButton" )
836     Записывает в CheckBoxForegroundColor значение TAttribute<FSlateColor>::Create( TAttribute<FSlateColor>::FGetter::CreateRaw( this, &SMenuEntryBlock::TintOnHover ) )
839 Объявляет — const float MenuIconSize = StyleSet->GetFloat(StyleName, ".MenuIconSize", 16.f);
841 Объявляет — TSharedPtr< SWidget > ButtonContent = MenuEntryBlock->EntryWidget;
842 Если ( !ButtonContent.IsValid() )
845   Записывает в ButtonContent значение SNew( SHorizontalBox ) // Whatever we have in the icon area goes first + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2, 0, 6, 0)) [ SNew( SBox ) .Visibility(IconWidget != SNullWidget::NullWidget ? EVisibility::Visible : EVisibility::Collapsed) .WidthOverride(MenuIconSize + 2) .HeightOverride(MenuIconSize) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SBox ) .WidthOverride(MenuIconSize) .HeightOverride(MenuIconSize) [ IconWidget ] ] ] + SHorizontalBox::Slot() .FillWidth( 1.0f ) .Padding(FMargin(2, 0, 6, 0)) .VAlign( VAlign_Center ) [ SNew( STextBlock ) .TextStyle( StyleSet, ISlateStyle::Join( StyleName, ".Label" ) ) .Text( Label ) .HighlightText( OwnerMultiBoxWidget.Pin().Get(), &SMultiBoxWidget::GetSearchText ) ]
879 Объявляет — TSharedRef< SWidget > CheckBoxAndButtonContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(2, 0, 8, 0)) .AutoWidth() [ SNew(SLinkedBox, OwnerMultiBoxWidget.Pin()->GetLinkedBoxManager()) [ // For check style menus, use an image instead of a CheckBox because it can't really be checked. UserInterfaceType == EUserInterfaceActionType::Check ? StaticCastSharedRef<SWidget>(SNew(SImage) .Visibility(CheckBoxVisibility) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SMenuEntryBlock::GetCheckBoxImageBrushFromStyle, &StyleSet->GetWidgetStyle<FCheckBoxStyle>(CheckBoxStyle))) : StaticCastSharedRef<SWidget>(SNew(SCheckBox) .ForegroundColor(CheckBoxForegroundColor) .Visibility(CheckBoxVisibility) .IsChecked(this, &SMenuEntryBlock::IsChecked) .Style(StyleSet, CheckBoxStyle) .OnCheckStateChanged(this, &SMenuEntryBlock::OnCheckStateChanged)) ] ] + SHorizontalBox::Slot() .Padding(FMargin(2, 0, 0, 0)) [ ButtonContent.ToSharedRef() ];
907 Объявляет — TSharedPtr< SMenuAnchor > NewMenuAnchorPtr;
908 Объявляет — TSharedRef< SWidget > Widget = SAssignNew( NewMenuAnchorPtr, SMenuAnchor ) .Placement( MenuPlacement_MenuRight ) // When the menu is summoned, this callback will fire to generate content for the menu window .OnGetMenuContent( this, &SMenuEntryBlock::MakeNewMenuWidget ) [ // Create a button SNew( SSubMenuButton ) // Pass along the block's tool-tip string
			.ToolTip( FMultiBoxSettings::ToolTipConstructor.Execute(EntryToolTip, nullptr, UICommand, /*ShowActionShortcut=*/ false) )
			// Style to use
			.ButtonStyle( &StyleSet->GetWidgetStyle<FButtonStyle>( ISlateStyle::Join( StyleName, ".Button" ) ) )
			.ContentPadding(StyleSet->GetMargin(StyleName, ".Block.Padding"))
			// Allow the button to change its state depending on the state of the submenu
			.ShouldAppearHovered( this, &SMenuEntryBlock::ShouldSubMenuAppearHovered )
			[
				SNew( SHorizontalBox )
				+ SHorizontalBox::Slot()
				.FillWidth( 1.0f )
				[
					CheckBoxAndButtonContent
				]
				+ SHorizontalBox::Slot()
				.AutoWidth()
				.Padding(FMargin(25,0,0,0))
				.VAlign( VAlign_Center )
				.HAlign( HAlign_Right )
				[
					SNew( SBox )
					.Visibility(InputBinding.Get().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible)
					.Padding(FMargin(16,0,4,0))
					[
						SNew( STextBlock )
						.TextStyle( StyleSet, ISlateStyle::Join( StyleName, ".Keybinding" ) )
						.ColorAndOpacity( FSlateColor::UseSubduedForeground() )
						.Text( InputBinding )
					]
				]
				+ SHorizontalBox::Slot()
				.AutoWidth()
				.VAlign( VAlign_Center )
				.HAlign( HAlign_Right )
				[
					SNew( SBox )
					.Padding(FMargin(7,0,0,0))
					[
						SNew( SImage )
						.ColorAndOpacity(FSlateColor::UseForeground())
						.Image( StyleSet->GetBrush( StyleName, ".SubMenuIndicator" ) )
					]
				]
			]

			// Bind the button's "on clicked" event to our object's method for this .OnClicked( this, &SMenuEntryBlock::OnMenuItemButtonClicked ) ];
965 Записывает в MenuAnchor значение NewMenuAnchorPtr
967 Возвращает Widget
```

<a id="sym-1556145"></a>

## SMenuEntryBlock::BuildMultiBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 973 · function

```
void SMenuEntryBlock::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

AST · строки 973–1110

```
975 Объявляет — FMenuEntryBuildParams BuildParams;
976 Объявляет — TSharedPtr< const FMultiBox > MultiBox = OwnerMultiBoxWidget.Pin()->GetMultiBox();
977 Объявляет — TSharedPtr< const FMenuEntryBlock > MenuEntryBlock = StaticCastSharedRef< const FMenuEntryBlock >( MultiBlock.ToSharedRef() );
978 Записывает в BuildParams.MultiBox значение MultiBox
980 Записывает в BuildParams.MenuEntryBlock значение MenuEntryBlock
981 Записывает в BuildParams.UICommand значение BuildParams.MenuEntryBlock->GetAction()
982 Записывает в BuildParams.StyleSet значение StyleSet
983 Записывает в BuildParams.StyleName значение StyleName
985 Если (MenuEntryBlock->LabelOverride.IsSet())
987   Записывает в BuildParams.Label значение MenuEntryBlock->LabelOverride
989 Иначе
991   Записывает в BuildParams.Label значение BuildParams.UICommand.IsValid() ? BuildParams.UICommand->GetLabel() : FText::GetEmpty()
994 Объявляет — const bool bIsEditing = MultiBox->IsInEditMode();
995 Если (bIsEditing)
998   Если (BuildParams.Label.IsBound())
1000     Записывает в BuildParams.Label значение BuildParams.Label.Get()
1006 Объявляет — TSharedPtr< SWidget > ButtonContent = MenuEntryBlock->EntryWidget;
1007 Если ( ButtonContent.IsValid() )
1009   Объявляет — TSharedRef<SWidget> TextBlock = FindTextBlockWidget(ButtonContent.ToSharedRef());
1010   Если (TextBlock != SNullWidget::NullWidget )
1012     Объявляет — TSharedRef<STextBlock> TheTextBlock = StaticCastSharedRef<STextBlock>(TextBlock);
1015     Объявляет — TAttribute<FText> HighlightText;
1016     Вызывает HighlightText.Bind(OwnerMultiBoxWidget.Pin().Get(), &SMultiBoxWidget::GetSearchText)
1017     Вызывает TheTextBlock->SetHighlightText(HighlightText)
1019     Вызывает OwnerMultiBoxWidget.Pin()->AddElement( this->AsWidget(), TheTextBlock.Get().GetText(), MultiBlock->GetSearchable())
1021   Иначе
1026 Иначе
1028   Вызывает OwnerMultiBoxWidget.Pin()->AddElement( this->AsWidget(), BuildParams.Label.Get(), MultiBlock->GetSearchable())
1032 Если (MenuEntryBlock->ToolTipOverride.IsSet())
1034   Записывает в BuildParams.ToolTip значение MenuEntryBlock->ToolTipOverride
1036 Иначе
1038   Записывает в BuildParams.ToolTip значение BuildParams.UICommand.IsValid() ? BuildParams.UICommand->GetDescription() : FText::GetEmpty()
1042 Если (MenuEntryBlock->InputBindingOverride.IsSet())
1044   Записывает в BuildParams.InputBinding значение MenuEntryBlock->InputBindingOverride.Get().ToUpper()
1046 Иначе
1048   Записывает в BuildParams.InputBinding значение BuildParams.UICommand.IsValid() ? BuildParams.UICommand->GetInputText().ToUpper() : FText::GetEmpty()
1051 Если (bIsEditing)
1054   Если (BuildParams.ToolTip.IsBound())
1056     Записывает в BuildParams.ToolTip значение BuildParams.ToolTip.Get()
1060 Если ( MultiBox->GetType() == EMultiBoxType::Menu )
1062   Если ( MenuEntryBlock->bIsSubMenu )
1065     Вызывает ChildSlot.AttachWidget( BuildSubMenuWidget( BuildParams ) )
1067   Иначе
1070     Вызывает ChildSlot.AttachWidget( BuildMenuEntryWidget( BuildParams ) )
1073 Иначе
1073   Если ( ensure( MultiBox->GetType() == EMultiBoxType::MenuBar) )
1076     Вызывает check( !MenuEntryBlock->bIsSubMenu )
1078     Операция — ChildSlot [ BuildMenuBarWidget( BuildParams ) ]
1084 Если (!bIsEditing)
1087   Объявляет — FName TutorialName = MenuEntryBlock->GetTutorialHighlightName();
1088   Если (TutorialName != NAME_None)
1090     Объявляет — TSharedRef<SWidget> ChildWidget = ChildSlot.GetWidget();
1091     Вызывает ChildWidget->AddMetadata<FTagMetaData>(MakeShared<FTagMetaData>(TutorialName))
1095 Если (bIsEditing)
1097   Вызывает SetEnabled(TAttribute<bool>(this, &SMenuEntryBlock::IsEnabledDuringEditMode))
1099 Иначе
1102   Вызывает SetEnabled(TAttribute<bool>(this, &SMenuEntryBlock::IsEnabled))
1105 Если (!bIsEditing)
1108   Вызывает SetVisibility(TAttribute<EVisibility>(this, &SMenuEntryBlock::GetVisibility))
```

<a id="sym-1556146"></a>

## SMenuEntryBlock::RequestSubMenuToggle

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1112 · function

```
void SMenuEntryBlock::RequestSubMenuToggle(bool bOpenMenu,const bool bClobber)
```

AST · строки 1112–1122

```
1115 Объявляет — float TimeToSubMenuOpen = bClobber ? MultiBoxConstants::SubMenuClobberTime : MultiBoxConstants::SubMenuOpenTime;
1117 Если (!ActiveTimerHandle.IsValid())
1119   Записывает в ActiveTimerHandle значение RegisterActiveTimer(TimeToSubMenuOpen, FWidgetActiveTimerDelegate::CreateSP(this, &SMenuEntryBlock::UpdateSubMenuState, bOpenMenu))
```

<a id="sym-1556147"></a>

## SMenuEntryBlock::CancelPendingSubMenu

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1124 · function

```
void SMenuEntryBlock::CancelPendingSubMenu()
```

AST · строки 1124–1134

```
1129 Объявляет — auto PinnedActiveTimerHandle = ActiveTimerHandle.Pin();
1130 Если (PinnedActiveTimerHandle.IsValid())
1132   Вызывает UnRegisterActiveTimer(PinnedActiveTimerHandle.ToSharedRef())
```

<a id="sym-1556148"></a>

## SMenuEntryBlock::ShouldSubMenuAppearHovered

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1136 · function

```
bool SMenuEntryBlock::ShouldSubMenuAppearHovered() const
```

AST · строки 1136–1141

```
1140 Возвращает MenuAnchor.IsValid() && MenuAnchor.Pin()->IsOpen() && !OwnerMultiBoxWidget.Pin()->IsHovered()
```

<a id="sym-1556149"></a>

## SMenuEntryBlock::OnMenuItemButtonClicked

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1143 · function

```
FReply SMenuEntryBlock::OnMenuItemButtonClicked()
```

AST · строки 1143–1149

```
1146 Объявляет — const bool bCheckBoxClicked = false;
1147 Вызывает OnClicked( bCheckBoxClicked )
1148 Возвращает FReply::Handled()
```

<a id="sym-1556150"></a>

## SMenuEntryBlock::OnClicked

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1154 · function

```
void SMenuEntryBlock::OnClicked(bool bCheckBoxClicked)
```

AST · строки 1154–1229

```
1157 Объявляет — TSharedRef< const FMenuEntryBlock > MenuEntryBlock = StaticCastSharedRef< const FMenuEntryBlock >( MultiBlock.ToSharedRef() );
1159 Объявляет — TSharedPtr< const FUICommandList > ActionList = MultiBlock->GetActionList();
1161 Объявляет — TSharedRef< const FMultiBox > MultiBox( OwnerMultiBoxWidget.Pin()->GetMultiBox() );
1166 Объявляет — const bool ClosingMenu = MultiBox->ShouldCloseWindowAfterMenuSelection() && ( !MenuEntryBlock->bIsSubMenu || ( MenuEntryBlock->bIsSubMenu && MenuEntryBlock->GetDirectActions().IsBound() ) );
1169 Если ( !bCheckBoxClicked )
1171   Если ( ClosingMenu )
1173     Если ( MenuEntryBlock->bCloseSelfOnly )
1176       Вызывает FSlateApplication::Get().DismissMenuByWidget(AsShared())
1178     Иначе
1181       Вызывает FSlateApplication::Get().DismissAllMenus()
1186 Если ( ActionList.IsValid() && MultiBlock->GetAction().IsValid() )
1188   Вызывает ActionList->ExecuteAction( MultiBlock->GetAction().ToSharedRef() )
1190 Иначе
1193   Вызывает MenuEntryBlock->GetDirectActions().Execute()
1197 Если ( !ClosingMenu && ( MenuEntryBlock->EntryBuilder.IsBound() || MenuEntryBlock->MenuBuilder.IsBound() || MenuEntryBlock->EntryWidget.IsValid() ) )
1200   Объявляет — TSharedPtr< SMenuAnchor > PinnedMenuAnchor( MenuAnchor.Pin() );
1203   Если ( PinnedMenuAnchor.IsValid() && PinnedMenuAnchor->ShouldOpenDueToClick() )
1205     Объявляет — FWidgetPath WidgetPath;
1206     Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(PinnedMenuAnchor->AsShared(), WidgetPath)
1207     Если ( WidgetPath.IsValid() )
1210       Если ( !FSlateApplication::Get().IsWindowInDestroyQueue(WidgetPath.GetWindow()) )
1213         Вызывает OwnerMultiBoxWidget.Pin()->CloseSummonedMenus()
1215         Вызывает PinnedMenuAnchor->SetIsOpen(true)
1218         Вызывает OwnerMultiBoxWidget.Pin()->SetSummonedMenu(PinnedMenuAnchor.ToSharedRef())
1221         Вызывает OwnerMultiBoxWidget.Pin()->SetSummonedMenuTime(0.0)
1228 Вызывает CancelPendingSubMenu()
```

<a id="sym-1556151"></a>

## SMenuEntryBlock::IsEnabled

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1237 · function

```
bool SMenuEntryBlock::IsEnabled() const
```

AST · строки 1237–1255

```
1239 Объявляет — TSharedPtr< const FUICommandList > ActionList = MultiBlock->GetActionList();
1240 Объявляет — TSharedPtr< const FUICommandInfo > Action = MultiBlock->GetAction();
1241 Объявляет — const FUIAction& DirectActions = MultiBlock->GetDirectActions();
1243 Объявляет — bool bEnabled = true;
1244 Если ( ActionList.IsValid() && Action.IsValid() )
1246   Записывает в bEnabled значение ActionList->CanExecuteAction( Action.ToSharedRef() )
1248 Иначе
1251   Записывает в bEnabled значение DirectActions.CanExecute()
1254 Возвращает bEnabled
```

<a id="sym-1556152"></a>

## SMenuEntryBlock::IsEnabledDuringEditMode

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1257 · function

```
bool SMenuEntryBlock::IsEnabledDuringEditMode() const
```

AST · строки 1257–1307

```
1259 Объявляет — const FName EntryName = MultiBlock->GetExtensionHook();
1260 Если (EntryName != NAME_None && OwnerMultiBoxWidget.IsValid())
1262   Объявляет — TSharedRef< const FMultiBox > MultiBox = OwnerMultiBoxWidget.Pin()->GetMultiBox();
1263   Если (UToolMenuBase* ToolMenu = MultiBox->GetToolMenu())
1265     Объявляет — FCustomizedToolMenuHierarchy CustomizationHierarchy = ToolMenu->GetMenuCustomizationHierarchy();
1266     Если (CustomizationHierarchy.Hierarchy.Num() > 0)
1268       Объявляет — FCustomizedToolMenu FlattenedCustomization = CustomizationHierarchy.GenerateFlattened();
1270       Если (MultiBlock->GetType() == EMultiBlockType::Heading)
1272         Если (FlattenedCustomization.GetSectionVisiblity(EntryName) == ECustomizedToolMenuVisibility::Hidden)
1274           Возвращает false
1277       Иначе
1279         Если (FlattenedCustomization.GetEntryVisiblity(EntryName) == ECustomizedToolMenuVisibility::Hidden)
1281           Возвращает false
1284         Объявляет — FName SectionName = FlattenedCustomization.GetEntrySectionName(EntryName);
1285         Если (SectionName == NAME_None)
1287           Записывает в SectionName значение ToolMenu->GetSectionName(EntryName)
1290         Если (SectionName != NAME_None)
1292           Если (FlattenedCustomization.GetSectionVisiblity(SectionName) == ECustomizedToolMenuVisibility::Hidden)
1294             Возвращает false
1301 Иначе
1303   Возвращает false
1306 Возвращает true
```

<a id="sym-1556153"></a>

## SMenuEntryBlock::OnCheckStateChanged

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1312 · function

```
void SMenuEntryBlock::OnCheckStateChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 1312–1317

```
1315 Объявляет — const bool bCheckBoxClicked = true;
1316 Вызывает OnClicked( bCheckBoxClicked )
```

<a id="sym-1556154"></a>

## SMenuEntryBlock::IsChecked

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1324 · function

```
ECheckBoxState SMenuEntryBlock::IsChecked() const
```

AST · строки 1324–1342

```
1326 Объявляет — TSharedPtr< const FUICommandList > ActionList = MultiBlock->GetActionList();
1327 Объявляет — TSharedPtr< const FUICommandInfo > Action = MultiBlock->GetAction();
1328 Объявляет — const FUIAction& DirectActions = MultiBlock->GetDirectActions();
1330 Объявляет — ECheckBoxState CheckState = ECheckBoxState::Unchecked;
1331 Если ( ActionList.IsValid() && Action.IsValid() )
1333   Записывает в CheckState значение ActionList->GetCheckState( Action.ToSharedRef() )
1335 Иначе
1338   Записывает в CheckState значение DirectActions.GetCheckState()
1341 Возвращает CheckState
```

<a id="sym-1556155"></a>

## SMenuEntryBlock::OnGetCheckImage

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1344 · function

```
const FSlateBrush * SMenuEntryBlock::OnGetCheckImage() const
```

AST · строки 1344–1347

```
1346 Возвращает IsChecked() == ECheckBoxState::Checked ? CheckedImage : UncheckedImage
```

<a id="sym-1556156"></a>

## SMenuEntryBlock::OnMouseEnter

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1355 · function

```
void SMenuEntryBlock::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1355–1428

```
1358 Вызывает SMultiBlockBaseWidget::OnMouseEnter( MyGeometry, MouseEvent )
1361 Объявляет — TSharedRef< const FMenuEntryBlock > MenuEntryBlock = StaticCastSharedRef< const FMenuEntryBlock >( MultiBlock.ToSharedRef() );
1363 Объявляет — TSharedPtr< SMultiBoxWidget > PinnedOwnerMultiBoxWidget( OwnerMultiBoxWidget.Pin() );
1364 Вызывает check( PinnedOwnerMultiBoxWidget.IsValid() )
1371 Объявляет — const TSharedPtr< const SMenuAnchor > OpenedMenuAnchor( PinnedOwnerMultiBoxWidget->GetOpenMenu() );
1372 Объявляет — const bool bSubMenuAlreadyOpen = ( OpenedMenuAnchor.IsValid() && OpenedMenuAnchor->IsOpen());
1373 Объявляет — const bool bClobberMinLifetimeElapsed = FPlatformTime::Seconds() > PinnedOwnerMultiBoxWidget->GetSummonedMenuTime() + MultiBoxConstants::SubMenuClobberMinLifetime;
1374 Объявляет — bool bMouseEnteredTowardSubMenu = false;
1376 Если ( bSubMenuAlreadyOpen )
1378   Объявляет — const FVector2D& SubMenuPosition = OpenedMenuAnchor->GetMenuPosition();
1379   Объявляет — const bool bIsMenuTowardRight = MouseEvent.GetScreenSpacePosition().X < SubMenuPosition.X;
1380   Объявляет — const bool bDidMouseEnterTowardRight = MouseEvent.GetCursorDelta().X >= 0.0f;
1381   Записывает в bMouseEnteredTowardSubMenu значение ( bIsMenuTowardRight == bDidMouseEnterTowardRight )
1387 Если ( MenuEntryBlock->EntryBuilder.IsBound() || MenuEntryBlock->MenuBuilder.IsBound() || MenuEntryBlock->EntryWidget.IsValid() )
1390   Объявляет — TSharedPtr< SMenuAnchor > PinnedMenuAnchor( MenuAnchor.Pin() );
1391   Если ( MenuEntryBlock->bIsSubMenu )
1393     Если ( MenuEntryBlock->bOpenSubMenuOnClick == false )
1395       Если ( PinnedOwnerMultiBoxWidget->GetOpenMenu() != PinnedMenuAnchor )
1397         Объявляет — const bool bClobber = bSubMenuAlreadyOpen && bMouseEnteredTowardSubMenu && bClobberMinLifetimeElapsed;
1398         Вызывает RequestSubMenuToggle( true, bClobber )
1402   Иначе
1402     Если ( bSubMenuAlreadyOpen && OpenedMenuAnchor != PinnedMenuAnchor )
1405       Вызывает PinnedOwnerMultiBoxWidget->CloseSummonedMenus()
1408       Если ( PinnedMenuAnchor.IsValid() )
1410         Вызывает PinnedMenuAnchor->SetIsOpen( true )
1413         Вызывает PinnedOwnerMultiBoxWidget->SetSummonedMenu( PinnedMenuAnchor.ToSharedRef())
1416         Вызывает PinnedOwnerMultiBoxWidget->SetSummonedMenuTime(0.0)
1421 Иначе
1421   Если ( bSubMenuAlreadyOpen )
1424     Объявляет — const bool bClobber = bSubMenuAlreadyOpen && bMouseEnteredTowardSubMenu && bClobberMinLifetimeElapsed;
1425     Вызывает RequestSubMenuToggle( false, bClobber)
```

<a id="sym-1556157"></a>

## SMenuEntryBlock::OnMouseLeave

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1430 · function

```
void SMenuEntryBlock::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 1430–1436

```
1432 Вызывает SMultiBlockBaseWidget::OnMouseLeave( MouseEvent )
1435 Вызывает CancelPendingSubMenu()
```

<a id="sym-1556158"></a>

## SMenuEntryBlock::OnKeyDown

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1438 · function

```
FReply SMenuEntryBlock::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 1438–1454

```
1440 Вызывает SMultiBlockBaseWidget::OnKeyDown(MyGeometry, KeyEvent)
1443 Если (KeyEvent.GetKey() == EKeys::Up || KeyEvent.GetKey() == EKeys::Down)
1446   Объявляет — EUINavigation MoveDirection = (KeyEvent.GetKey() == EKeys::Up) ? EUINavigation::Previous : EUINavigation::Next;
1450   Возвращает SMultiBoxWidget::FocusNextWidget(MoveDirection)
1453 Возвращает FReply::Unhandled()
```

<a id="sym-1556159"></a>

## SMenuEntryBlock::UpdateSubMenuState

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1506 · function

```
EActiveTimerReturnType SMenuEntryBlock::UpdateSubMenuState(double InCurrentTime,float InDeltaTime,bool bWantsOpen)
```

AST · строки 1506–1550

```
1512 Объявляет — TSharedRef< const FMenuEntryBlock > MenuEntryBlock = StaticCastSharedRef< const FMenuEntryBlock >(MultiBlock.ToSharedRef());
1514 Объявляет — TSharedPtr< SMultiBoxWidget > PinnedOwnerMultiBoxWidget(OwnerMultiBoxWidget.Pin());
1515 Вызывает check(PinnedOwnerMultiBoxWidget.IsValid())
1517 Если (bWantsOpen)
1521   Вызывает check(MenuEntryBlock->EntryBuilder.IsBound() || MenuEntryBlock->MenuBuilder.IsBound() || MenuEntryBlock->EntryWidget.IsValid())
1525   Объявляет — TSharedPtr< SMenuAnchor > PinnedMenuAnchor(MenuAnchor.Pin());
1526   Если (PinnedOwnerMultiBoxWidget->GetOpenMenu() != PinnedMenuAnchor)
1528     Вызывает PinnedOwnerMultiBoxWidget->CloseSummonedMenus()
1531     Если (PinnedMenuAnchor.IsValid())
1533       Вызывает PinnedMenuAnchor->SetIsOpen(true)
1537     Вызывает PinnedOwnerMultiBoxWidget->SetSummonedMenu(PinnedMenuAnchor.ToSharedRef())
1541     Вызывает PinnedOwnerMultiBoxWidget->SetSummonedMenuTime(InCurrentTime - InDeltaTime)
1544 Иначе
1546   Вызывает PinnedOwnerMultiBoxWidget->CloseSummonedMenus()
1549 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1556160"></a>

## SMenuEntryBlock::MakeNewMenuWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1562 · function

```
TSharedRef<SWidget> SMenuEntryBlock::MakeNewMenuWidget() const
```

AST · строки 1562–1620

```
1564 Объявляет — TSharedRef< const FMenuEntryBlock > MenuEntryBlock = StaticCastSharedRef< const FMenuEntryBlock >( MultiBlock.ToSharedRef() );
1566 Вызывает check( OwnerMultiBoxWidget.IsValid() )
1568 Объявляет — TSharedPtr<SMultiBoxWidget> MultiBoxWidget = OwnerMultiBoxWidget.Pin();
1569 Объявляет — const ISlateStyle* const StyleSet = MultiBoxWidget->GetStyleSet();
1573 Если (MenuEntryBlock->EntryBuilder.IsBound())
1575   Объявляет — const bool bCloseSelfOnly = false;
1577   Объявляет — FName SubMenuCustomizationName;
1578   Если (MenuEntryBlock->GetExtensionHook() != NAME_None)
1580     Объявляет — FName CustomizationName = MultiBoxWidget->GetMultiBox()->GetCustomizationName();
1581     Если (CustomizationName != NAME_None)
1583       Записывает в SubMenuCustomizationName значение *(CustomizationName.ToString() + TEXT(".") + MenuEntryBlock->GetExtensionHook().ToString())
1587   Объявляет — FMenuBuilder MenuBuilder(MenuEntryBlock->bShouldCloseWindowAfterMenuSelection, MultiBlock->GetActionList(), MenuEntryBlock->Extender, bCloseSelfOnly, StyleSet, /*Searchable*/true, // Best guess default. This could be changed by the EntryBuilder delegate where more context is available. SubMenuCustomizationName, MenuEntryBlock->IsRecursivelySearchable());
1596   Вызывает MenuEntryBlock->EntryBuilder.Execute( MenuBuilder )
1598   Возвращает MenuBuilder.MakeWidget()
1600 Иначе
1600   Если (MenuEntryBlock->MenuBuilder.IsBound())
1602     Возвращает MenuEntryBlock->MenuBuilder.Execute()
1604   Иначе
1604     Если (MenuEntryBlock->EntryWidget.IsValid())
1606       Объявляет — static constexpr bool bCloseSelfOnly = false;
1607       Объявляет — FMenuBuilder MenuBuilder(MenuEntryBlock->bShouldCloseWindowAfterMenuSelection, nullptr, TSharedPtr<FExtender>(), bCloseSelfOnly, StyleSet );
1609       Вызывает MenuBuilder.AddWidget( MenuEntryBlock->EntryWidget.ToSharedRef(), FText::GetEmpty(), FMenuEntryStyleParams() )
1612       Возвращает MenuBuilder.MakeWidget()
1614     Иначе
1617       Вызывает check(false)
1618       Возвращает SNullWidget::NullWidget
```

<a id="sym-1556161"></a>

## SMenuEntryBlock::GetMenuBarButtonBorder

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1628 · function

```
const FSlateBrush * SMenuEntryBlock::GetMenuBarButtonBorder() const
```

AST · строки 1628–1644

```
1630 Объявляет — TSharedPtr<SMenuAnchor> MenuAnchorSharedPtr = MenuAnchor.Pin();
1632 Если (MenuAnchorSharedPtr.IsValid() && MenuAnchorSharedPtr->IsOpen())
1634   Возвращает &MenuBarButtonStyle->Pressed
1636 Иначе
1636   Если (IsHovered())
1638     Возвращает &MenuBarButtonStyle->Hovered
1640   Иначе
1642     Возвращает &MenuBarButtonStyle->Normal
```

<a id="sym-1556162"></a>

## SMenuEntryBlock::GetMenuBarForegroundColor

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1646 · function

```
FSlateColor SMenuEntryBlock::GetMenuBarForegroundColor() const
```

AST · строки 1646–1662

```
1648 Объявляет — TSharedPtr<SMenuAnchor> MenuAnchorSharedPtr = MenuAnchor.Pin();
1650 Если (MenuAnchorSharedPtr.IsValid() && MenuAnchorSharedPtr->IsOpen())
1652   Возвращает MenuBarButtonStyle->PressedForeground
1654 Иначе
1654   Если (IsHovered())
1656     Возвращает MenuBarButtonStyle->HoveredForeground
1658   Иначе
1660     Возвращает MenuBarButtonStyle->NormalForeground
```

<a id="sym-1556163"></a>

## SMenuEntryBlock::TintOnHover

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1664 · function

```
FSlateColor SMenuEntryBlock::TintOnHover() const
```

AST · строки 1664–1680

```
1666 Если ( this->IsHovered() )
1668   Вызывает check( OwnerMultiBoxWidget.IsValid() )
1670   Объявляет — TSharedPtr<SMultiBoxWidget> MultiBoxWidget = OwnerMultiBoxWidget.Pin();
1671   Объявляет — const ISlateStyle* const StyleSet = MultiBoxWidget->GetStyleSet();
1673   Объявляет — static const FName SelectionColorName("SelectionColor");
1674   Возвращает StyleSet->GetSlateColor(SelectionColorName)
1676 Иначе
1678   Возвращает FSlateColor::UseForeground()
```

<a id="sym-1556164"></a>

## SMenuEntryBlock::InvertOnHover

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1682 · function

```
FSlateColor SMenuEntryBlock::InvertOnHover() const
```

AST · строки 1682–1696

```
1684 Если (ShouldSubMenuAppearHovered())
1686   Возвращает FLinearColor::Black
1688 Иначе
1688   Если (this->IsHovered())
1690     Возвращает FSlateColor::UseStyle()
1692   Иначе
1694     Возвращает FSlateColor::UseStyle()
```

<a id="sym-1556165"></a>

## SMenuEntryBlock::GetCheckBoxImageBrushFromStyle

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.cpp, строка 1706 · function

```
const FSlateBrush * SMenuEntryBlock::GetCheckBoxImageBrushFromStyle(const FCheckBoxStyle * Style) const
```

AST · строки 1706–1726

```
1708 Если (IsHovered())
1710   Выбор ветви — switch (IsChecked())
1712     Ветка ECheckBoxState::Checked
1712       Возвращает &Style->CheckedHoveredImage
1713     Ветка ECheckBoxState::Unchecked
1713       Возвращает &Style->UncheckedHoveredImage
1714     Ветка default
1714       Возвращает &Style->UndeterminedHoveredImage
1717 Иначе
1719   Выбор ветви — switch (IsChecked())
1721     Ветка ECheckBoxState::Checked
1721       Возвращает &Style->CheckedImage
1722     Ветка ECheckBoxState::Unchecked
1722       Возвращает &Style->UncheckedImage
1723     Ветка default
1723       Возвращает &Style->UndeterminedImage
```

<a id="sym-1556166"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 23 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1556167"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 46 · prototype

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const TSharedPtr<const FUICommandInfo> InCommand,TSharedPtr<const FUICommandList> InCommandList,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const FSlateIcon & InIconOverride=FSlateIcon (),bool bInCloseSelfOnly=false,bool bInShouldCloseWindowAfterMenuSelection=true)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556112)

Комментарий исходника

```
Constructor

@param	InCommand			The command associated with this menu entry
@param	InCommandList		The list of commands that are mapped to delegates so that we know what to execute when this menu entry is activated
@param	InLabelOverride		Optional label override.  If omitted, then the action's label will be used instead.
@param	InToolTipOverride	Optional tool tip override.	 If omitted, then the action's label will be used instead.
@param	InIconOverride		Optional icon to use for the tool bar image.  If omitted, then the action's icon will be used instead.
@param	bInShouldCloseWindowAfterMenuSelection	In the case of a submenu, whether it should close after an item is selected
@param	bInInvertLabelOnHover	Whether to invert the label text's color on hover
```

<a id="sym-1556168"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 63 · prototype

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FNewMenuDelegate & InEntryBuilder,TSharedPtr<FExtender> InExtender,bool bInSubMenu,bool bInSubMenuOnClick,TSharedPtr<const FUICommandList> InCommandList,bool bInCloseSelfOnly,const FSlateIcon & InIcon=FSlateIcon (),bool bInShouldCloseWindowAfterMenuSelection=true)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556115)

Комментарий исходника

```
Constructor

@param	InLabel				The label to display in the menu
@param	InToolTip			The tool tip to display when the menu entry is hovered over
@param	InEntryBuilder		Menu builder object for the menu to add.
@param	InExtender			The menu extender class to pass down to child menus
@param	bInSubMenu			True if this menu entry spawns a sub-menu instead of activating a command
@param	bInSubMenuOnClick	True if this menu entry spawns a sub-menu only by clicking on it
@param	InCommandList		The list of commands bound to delegates that should be executed for menu entries
@param	InIcon				The icon to display to the left of the label
@param	bInShouldCloseWindowAfterMenuSelection	In the case of a submenu, whether it should close after an item is selected
@param	bInInvertLabelOnHover	Whether to invert the label text's color on hover
```

<a id="sym-1556169"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 80 · prototype

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FOnGetContent & InMenuBuilder,TSharedPtr<FExtender> InExtender,bool bInSubMenu,bool bInSubMenuOnClick,TSharedPtr<const FUICommandList> InCommandList,bool bInCloseSelfOnly,const FSlateIcon & InIcon=FSlateIcon (),bool bInShouldCloseWindowAfterMenuSelection=true)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556116)

Комментарий исходника

```
Constructor

@param	InLabel				The label to display in the menu
@param	InToolTip			The tool tip to display when the menu entry is hovered over
@param	InMenuBuilder		Menu widget object to add.
@param	InExtender			The menu extender class to pass down to child menus
@param	bInSubMenu			True if this menu entry spawns a sub-menu instead of activating a command
@param	bInSubMenuOnClick	True if this menu entry spawns a sub-menu only by clicking on it
@param	InCommandList		The list of commands bound to delegates that should be executed for menu entries
@param	InIcon				The icon to display to the left of the label
@param	bInShouldCloseWindowAfterMenuSelection	In the case of a submenu, whether it should close after an item is selected
@param	bInInvertLabelOnHover	Whether to invert the label text's color on hover
```

<a id="sym-1556170"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 96 · prototype

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const TSharedPtr<SWidget> & InEntryWidget,TSharedPtr<FExtender> InExtender,bool bInSubMenu,bool bInSubMenuOnClick,TSharedPtr<const FUICommandList> InCommandList,bool bInCloseSelfOnly,const FSlateIcon & InIcon=FSlateIcon (),bool bInShouldCloseWindowAfterMenuSelection=true)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556117)

Комментарий исходника

```
Constructor

@param	InLabel				The label to display in the menu
@param	InToolTip			The tool tip to display when the menu entry is hovered over
@param	InEntryWidget		Menu widget object to add.
@param	InExtender			The menu extender class to pass down to child menus
@param	bInSubMenu			True if this menu entry spawns a sub-menu instead of activating a command
@param	bInSubMenuOnClick	True if this menu entry spawns a sub-menu only by clicking on it
@param	InCommandList		The list of commands bound to delegates that should be executed for menu entries
@param	InIcon				The icon to display to the left of the label
@param	bInShouldCloseWindowAfterMenuSelection	In the case of a submenu, whether it should close after an item is selected
@param	bInInvertLabelOnHover	Whether to invert the label text's color on hover
```

<a id="sym-1556171"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 112 · prototype

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FNewMenuDelegate & InEntryBuilder,TSharedPtr<FExtender> InExtender,bool bInSubMenu,bool bInSubMenuOnClick,const FSlateIcon & InIcon,const FUIAction & InUIAction,const EUserInterfaceActionType InUserInterfaceActionType,bool bInCloseSelfOnly,bool bInShouldCloseWindowAfterMenuSelection=true,TSharedPtr<const FUICommandList> InCommandList=nullptr,const TAttribute<FText> & InInputBindingOverride=TAttribute<FText> ())
```

[Разбор связанной реализации](symbols-1557.md#sym-1556113)

Комментарий исходника

```
Constructor for use with dynamic menu entries that do not have commands

@param	InLabel				The label to display in the menu
@param	InToolTip			The tool tip to display when the menu entry is hovered over
@param	InIcon				The icon to display to the left of the label
@param	InUIAction			UI action to take when this menu item is clicked as well as to determine if the menu entry can be executed or appears "checked"
@param	InUserInterfaceActionType	Type of interface action
@param	bInShouldCloseWindowAfterMenuSelection	In the case of a submenu, whether it should close after an item is selected
@param	bInInvertLabelOnHover	Whether to invert the label text's color on hover
@param	InCommandList		The list of commands bound to delegates that should be executed for menu entries
@param	InInputBindingOverride		Optional overridden input binding text for this menu entry
```

<a id="sym-1556172"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 114 · prototype

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FSlateIcon & InIcon,const FUIAction & InUIAction,const EUserInterfaceActionType InUserInterfaceActionType,bool bInCloseSelfOnly,bool bInShouldCloseWindowAfterMenuSelection=true,const TAttribute<FText> & InInputBindingOverride=TAttribute<FText> ())
```

[Разбор связанной реализации](symbols-1557.md#sym-1556114)

<a id="sym-1556173"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 116 · prototype

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const FUIAction & UIAction,const TSharedRef<SWidget> Contents,const TAttribute<FText> & InToolTip,const EUserInterfaceActionType InUserInterfaceActionType,bool bInCloseSelfOnly,bool bInShouldCloseWindowAfterMenuSelection=true)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556118)

<a id="sym-1556174"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 118 · prototype

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const TSharedRef<SWidget> Contents,const FNewMenuDelegate & InEntryBuilder,TSharedPtr<FExtender> InExtender,bool bInSubMenu,bool bInSubMenuOnClick,TSharedPtr<const FUICommandList> InCommandList,bool bInCloseSelfOnly,bool bInShouldCloseWindowAfterMenuSelection=true)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556119)

<a id="sym-1556175"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 120 · prototype

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const FUIAction & UIAction,const TSharedRef<SWidget> Contents,const FNewMenuDelegate & InEntryBuilder,TSharedPtr<FExtender> InExtender,bool bInSubMenu,TSharedPtr<const FUICommandList> InCommandList,bool bInCloseSelfOnly,bool bInShouldCloseWindowAfterMenuSelection=true)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556120)

<a id="sym-1556176"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 122 · prototype

```
FMenuEntryBlock::FMenuEntryBlock(const FName & InExtensionHook,const FUIAction & UIAction,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FOnGetContent & InMenuBuilder,TSharedPtr<FExtender> InExtender,bool bInSubMenu,bool bInSubMenuOnClick,bool bInCloseSelfOnly,const FSlateIcon & InIcon=FSlateIcon (),bool bInShouldCloseWindowAfterMenuSelection=true)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556121)

<a id="sym-1556177"></a>

## FMenuEntryBlock::FMenuEntryBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 125 · prototype

```
FMenuEntryBlock::FMenuEntryBlock(const FMenuEntryParams & InMenuEntryParams)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556122)

Комментарий исходника

```
Construct a menu entry given param struct
```

<a id="sym-1556178"></a>

## FMenuEntryBlock::CreateMenuEntry

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 128 · prototype

```
void FMenuEntryBlock::CreateMenuEntry(class FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556123)

Комментарий исходника

```
FMultiBlock interface
```

<a id="sym-1556179"></a>

## FMenuEntryBlock::HasIcon

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 129 · prototype

```
bool FMenuEntryBlock::HasIcon() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556124)

<a id="sym-1556180"></a>

## FMenuEntryBlock::SetCheckBoxStyle

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 132 · prototype

```
void FMenuEntryBlock::SetCheckBoxStyle(FName InCheckBoxStyle)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556136)

Комментарий исходника

```
the override for the checkbox style
```

<a id="sym-1556181"></a>

## FMenuEntryBlock::IsSubMenu

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 135 · function

```
bool FMenuEntryBlock::IsSubMenu() const
```

AST · строки 135–135

```
135 Возвращает bIsSubMenu
```

<a id="sym-1556182"></a>

## FMenuEntryBlock::SetRecursivelySearchable

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 138 · function

```
void FMenuEntryBlock::SetRecursivelySearchable(bool bInRecursivelySearchable)
```

Выполняет присваивание bIsRecursivelySearchable из bInRecursivelySearchable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в bIsRecursivelySearchable значение bInRecursivelySearchable
```

<a id="sym-1556183"></a>

## FMenuEntryBlock::IsRecursivelySearchable

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 141 · function

```
bool FMenuEntryBlock::IsRecursivelySearchable() const
```

AST · строки 141–141

```
141 Возвращает bIsRecursivelySearchable
```

<a id="sym-1556184"></a>

## FMenuEntryBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 146 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FMenuEntryBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556125)

Комментарий исходника

```
FMultiBlock private interface
```

<a id="sym-1556185"></a>

## SMenuEntryBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 216 · function

```
SMenuEntryBlock::SLATE_BEGIN_ARGS(SMenuEntryBlock)
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-1556186"></a>

## SMenuEntryBlock::SLATE_END_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 218 · prototype

```
SMenuEntryBlock::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1556187"></a>

## SMenuEntryBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 231 · prototype

```
void SMenuEntryBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556126)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1556188"></a>

## SMenuEntryBlock::MakeNewMenuWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 238 · prototype

```
TSharedRef<SWidget> SMenuEntryBlock::MakeNewMenuWidget() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556160)

Комментарий исходника

```
Called to create content for a pull-down or sub-menu window when it's summoned by the user

@return	The widget content for the new menu
```

<a id="sym-1556189"></a>

## SMenuEntryBlock::OnMenuItemButtonClicked

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 267 · prototype

```
FReply SMenuEntryBlock::OnMenuItemButtonClicked()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556149)

Комментарий исходника

```
Called by Slate when this menu entry's button is clicked
```

<a id="sym-1556190"></a>

## SMenuEntryBlock::OnClicked

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 274 · prototype

```
void SMenuEntryBlock::OnClicked(bool bCheckBoxClicked)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556150)

Комментарий исходника

```
Called when a checkbox in the menu item or the menu item itself is clicked

@param bCheckBoxClicked	true if a check box was clicked and not the menu item.  We dont close the menu when a check box is clicked
```

<a id="sym-1556191"></a>

## SMenuEntryBlock::IsEnabled

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 281 · prototype

```
bool SMenuEntryBlock::IsEnabled() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556151)

Комментарий исходника

```
Called by Slate to determine if this menu entry is enabled

@return True if the menu entry is enabled, false otherwise
```

<a id="sym-1556192"></a>

## SMenuEntryBlock::IsEnabledDuringEditMode

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 288 · prototype

```
bool SMenuEntryBlock::IsEnabledDuringEditMode() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556152)

Комментарий исходника

```
Called by Slate to determine if this menu entry is enabled (during menu editing)

@return True if the menu entry is enabled, false otherwise
```

<a id="sym-1556193"></a>

## SMenuEntryBlock::OnCheckStateChanged

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 293 · prototype

```
void SMenuEntryBlock::OnCheckStateChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556153)

Комментарий исходника

```
Called by Slate when this check box button is toggled in a menu entry
```

<a id="sym-1556194"></a>

## SMenuEntryBlock::IsChecked

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 300 · prototype

```
ECheckBoxState SMenuEntryBlock::IsChecked() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556154)

Комментарий исходника

```
Called by slate to determine if this menu entry should appear checked

@return true if it should be checked, false if not.
```

<a id="sym-1556195"></a>

## SMenuEntryBlock::OnGetCheckImage

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 306 · prototype

```
const FSlateBrush * SMenuEntryBlock::OnGetCheckImage() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556155)

Комментарий исходника

```
In the case that we have an icon to show.  This function is called to get the image that indicates the menu item should appear checked
If we can show an actual check box, this function is not called
```

<a id="sym-1556196"></a>

## SMenuEntryBlock::OnMouseEnter

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 309 · prototype

```
void SMenuEntryBlock::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556156)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1556197"></a>

## SMenuEntryBlock::OnMouseLeave

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 310 · prototype

```
void SMenuEntryBlock::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556157)

<a id="sym-1556198"></a>

## SMenuEntryBlock::OnKeyDown

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 311 · prototype

```
FReply SMenuEntryBlock::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556158)

<a id="sym-1556199"></a>

## SMenuEntryBlock::GetMenuBarButtonBorder

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 321 · prototype

```
const FSlateBrush * SMenuEntryBlock::GetMenuBarButtonBorder() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556161)

Комментарий исходника

```
Called to get the appropriate border for Buttons on Menu Bars based on whether or not submenu is open

@return	The appropriate border to use
```

<a id="sym-1556200"></a>

## SMenuEntryBlock::GetMenuBarForegroundColor

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 322 · prototype

```
FSlateColor SMenuEntryBlock::GetMenuBarForegroundColor() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556162)

<a id="sym-1556201"></a>

## SMenuEntryBlock::BuildMenuBarWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 330 · prototype

```
TSharedRef<SWidget> SMenuEntryBlock::BuildMenuBarWidget(const FMenuEntryBuildParams & InBuildParams)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556127)

Комментарий исходника

```
Called to create content for a pull-down menu widget

@param InBuildParams	Parameters for how to build the widget
@return	The widget content for the new menu
```

<a id="sym-1556202"></a>

## SMenuEntryBlock::FindTextBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 338 · prototype

```
TSharedRef<SWidget> SMenuEntryBlock::FindTextBlockWidget(TSharedRef<SWidget> Content)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556128)

Комментарий исходника

```
Finds the STextBlock that gets displayed in the UI

@param Content	Widget to check for an STextBlock
@return	The STextBlock widget found
```

<a id="sym-1556203"></a>

## SMenuEntryBlock::BuildMenuEntryWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 346 · prototype

```
TSharedRef<SWidget> SMenuEntryBlock::BuildMenuEntryWidget(const FMenuEntryBuildParams & InBuildParams)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556137)

Комментарий исходника

```
Called to create content for a menu entry inside a pull-down, context, or sub-menu

@param InBuildParams	Parameters for how to build the widget
@return The widget content for the new menu
```

<a id="sym-1556204"></a>

## SMenuEntryBlock::BuildSubMenuWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 354 · prototype

```
TSharedRef<SWidget> SMenuEntryBlock::BuildSubMenuWidget(const FMenuEntryBuildParams & InBuildParams)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556144)

Комментарий исходника

```
Called to create content for a sub-menu widget (entry in a menu that opens another menu to the right of it)

@param InBuildParams	Parameters for how to build the widget
@return The widget content for the new menu
```

<a id="sym-1556205"></a>

## SMenuEntryBlock::RequestSubMenuToggle

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 363 · prototype

```
void SMenuEntryBlock::RequestSubMenuToggle(bool bOpenMenu,const bool bClobber)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556146)

Комментарий исходника

```
Requests that the sub-menu associated with this widget be toggled on or off.
It does not immediately toggle the menu.  After a set amount of time is passed the menu will toggle

@param bOpenMenu	true to open the menu, false to close the menu if one is currently open
@param bClobber true if we want to open a menu when another menu is already open
```

<a id="sym-1556206"></a>

## SMenuEntryBlock::CancelPendingSubMenu

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 368 · prototype

```
void SMenuEntryBlock::CancelPendingSubMenu()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556147)

Комментарий исходника

```
Cancels any open requests to toggle a sub-menu
```

<a id="sym-1556207"></a>

## SMenuEntryBlock::ShouldSubMenuAppearHovered

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 374 · prototype

```
bool SMenuEntryBlock::ShouldSubMenuAppearHovered() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556148)

Комментарий исходника

```
Returns whether or the sub-menu entry should appear hovered.  If the sub-menu is open we will always show the menu as hovered to indicate which sub-menu is open
In the case that the user is interacting in this menu we do not show the menu as hovered because we need to show what the user is actually selecting
```

<a id="sym-1556208"></a>

## SMenuEntryBlock::GetFilteredToolTipText

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 384 · prototype

```
FText SMenuEntryBlock::GetFilteredToolTipText(TAttribute<FText> ToolTipText) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556129)

Комментарий исходника

```
Called to query the tool tip text for this widget, but will return an empty text for menu bar items
when a menu for that menu bar is already open

@param	ToolTipText	Tool tip text to display, if possible

@return	Tool tip text, or an empty text if filtered out
```

<a id="sym-1556209"></a>

## SMenuEntryBlock::GetVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 388 · prototype

```
EVisibility SMenuEntryBlock::GetVisibility() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556130)

Комментарий исходника

```
Gets the visibility of the menu item
```

<a id="sym-1556210"></a>

## SMenuEntryBlock::TintOnHover

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 391 · prototype

```
FSlateColor SMenuEntryBlock::TintOnHover() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556163)

Комментарий исходника

```
Get the selection color when the entry is hovered
```

<a id="sym-1556211"></a>

## SMenuEntryBlock::InvertOnHover

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 394 · prototype

```
FSlateColor SMenuEntryBlock::InvertOnHover() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556164)

Комментарий исходника

```
Get the inverted foreground color when the entry is hovered
```

<a id="sym-1556212"></a>

## SMenuEntryBlock::GetCheckBoxImageBrushFromStyle

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 400 · prototype

```
const FSlateBrush * SMenuEntryBlock::GetCheckBoxImageBrushFromStyle(const FCheckBoxStyle * Style) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556165)

<a id="sym-1556213"></a>

## SMenuEntryBlock::UpdateSubMenuState

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuEntryBlock.h, строка 403 · prototype

```
EActiveTimerReturnType SMenuEntryBlock::UpdateSubMenuState(double InCurrentTime,float InDeltaTime,bool bWantsOpen)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556159)

Комментарий исходника

```
One-off delayed active timer to update the open/closed state of the sub menu.
```

<a id="sym-1556214"></a>

## FMenuSeparatorBlock::FMenuSeparatorBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSeparatorBlock.cpp, строка 11 · function

```
FMenuSeparatorBlock::FMenuSeparatorBlock(const FName & InExtensionHook,bool bInIsPartOfHeading)
```

AST · строки 11–15

```
12 Инициализирует — : FMultiBlock( nullptr, nullptr, InExtensionHook, EMultiBlockType::Separator, bInIsPartOfHeading )
14 Вызывает SetSearchable(false)
```

<a id="sym-1556215"></a>

## FMenuSeparatorBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSeparatorBlock.cpp, строка 23 · function

```
TSharedRef<class IMultiBlockBaseWidget> FMenuSeparatorBlock::ConstructWidget() const
```

Возвращает результат SNew с аргументами  SMenuSeparatorBlock . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает SNew( SMenuSeparatorBlock )
```

<a id="sym-1556216"></a>

## SMenuSeparatorBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSeparatorBlock.cpp, строка 35 · function

```
void SMenuSeparatorBlock::Construct(const FArguments & InArgs)
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1556217"></a>

## SMenuSeparatorBlock::BuildMultiBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSeparatorBlock.cpp, строка 44 · function

```
void SMenuSeparatorBlock::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

AST · строки 44–64

```
46 Операция — ChildSlot [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() .Padding(StyleSet->GetMargin(StyleName, ".Separator.Padding")) [ SNew( SSeparator ) .SeparatorImage(StyleSet->GetBrush(StyleName, ".Separator")) .Thickness(1.0f) ] ]
60 Вызывает SetVisibility(MultiBlock->GetVisibilityOverride())
63 Вызывает OwnerMultiBoxWidget.Pin()->AddElement(this->AsWidget(), FText::GetEmpty(), MultiBlock->GetSearchable())
```

<a id="sym-1556218"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSeparatorBlock.h, строка 12 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 12–12

```
12 Возвращает true
```

<a id="sym-1556219"></a>

## FMenuSeparatorBlock::FMenuSeparatorBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSeparatorBlock.h, строка 27 · prototype

```
FMenuSeparatorBlock::FMenuSeparatorBlock(const FName & InExtensionHook,bool bInIsPartOfHeading)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556214)

Комментарий исходника

```
Constructor
```

<a id="sym-1556220"></a>

## FMenuSeparatorBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSeparatorBlock.h, строка 33 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FMenuSeparatorBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556215)

Комментарий исходника

```
FMultiBlock private interface
```

<a id="sym-1556221"></a>

## SMenuSeparatorBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSeparatorBlock.h, строка 54 · function

```
SMenuSeparatorBlock::SLATE_BEGIN_ARGS(SMenuSeparatorBlock)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1556222"></a>

## SMenuSeparatorBlock::SLATE_END_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSeparatorBlock.h, строка 56 · prototype

```
SMenuSeparatorBlock::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1556223"></a>

## SMenuSeparatorBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSeparatorBlock.h, строка 70 · prototype

```
void SMenuSeparatorBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556216)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1556224"></a>

## FMenuSpacerBlock::FMenuSpacerBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSpacerBlock.cpp, строка 10 · function

```
FMenuSpacerBlock::FMenuSpacerBlock(const FName & InExtensionHook,bool bInIsPartOfHeading)
```

AST · строки 10–21

```
13 Инициализирует — : FMultiBlock( nullptr , nullptr , InExtensionHook , EMultiBlockType::Separator , bInIsPartOfHeading)
20 Вызывает SetSearchable(false)
```

<a id="sym-1556225"></a>

## FMenuSpacerBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSpacerBlock.cpp, строка 28 · function

```
TSharedRef<class IMultiBlockBaseWidget> FMenuSpacerBlock::ConstructWidget() const
```

Возвращает результат SNew с аргументами SMenuSpacerBlock. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает SNew(SMenuSpacerBlock)
```

<a id="sym-1556226"></a>

## SMenuSpacerBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSpacerBlock.cpp, строка 38 · function

```
void SMenuSpacerBlock::Construct(const FArguments & InArgs)
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1556227"></a>

## SMenuSpacerBlock::BuildMultiBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSpacerBlock.cpp, строка 45 · function

```
void SMenuSpacerBlock::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

AST · строки 45–69

```
48 Объявляет — static const FMargin BlockPadding = StyleSet->GetMargin(StyleName, ".Separator.Padding") * FMargin(1.0f, 0.5f);
50 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(BlockPadding) [ SNew(SSeparator) .SeparatorImage(StyleSet->GetBrush(StyleName, ".Separator")) .Visibility(EVisibility::Hidden) .Thickness(1.0f) ] ]
66 Вызывает OwnerMultiBoxWidget.Pin()->AddElement(this->AsWidget(), FText::GetEmpty(), MultiBlock->GetSearchable())
68 Вызывает SetVisibility(MultiBlock->GetVisibilityOverride())
```

<a id="sym-1556228"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSpacerBlock.h, строка 12 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 12–12

```
12 Возвращает true
```

<a id="sym-1556229"></a>

## FMenuSpacerBlock::FMenuSpacerBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSpacerBlock.h, строка 25 · prototype

```
FMenuSpacerBlock::FMenuSpacerBlock(const FName & InExtensionHook,bool bInIsPartOfHeading)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556224)

Комментарий исходника

```
Constructor
```

<a id="sym-1556230"></a>

## FMenuSpacerBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSpacerBlock.h, строка 29 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FMenuSpacerBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556225)

Комментарий исходника

```
FMultiBlock private interface
```

<a id="sym-1556231"></a>

## SMenuSpacerBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSpacerBlock.h, строка 44 · function

```
SMenuSpacerBlock::SLATE_BEGIN_ARGS(SMenuSpacerBlock)
```

AST · строки 44–45

```
45 Пустое тело функции.
```

<a id="sym-1556232"></a>

## SMenuSpacerBlock::SLATE_END_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSpacerBlock.h, строка 46 · prototype

```
SMenuSpacerBlock::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1556233"></a>

## SMenuSpacerBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SMenuSpacerBlock.h, строка 58 · prototype

```
void SMenuSpacerBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556226)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1556234"></a>

## UE::Slate::PrioritizedWrapBox::GetTypeHash

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 11 · function

```
uint32 UE::Slate::PrioritizedWrapBox::GetTypeHash(const SPrioritizedWrapBox::FSlot & InSlot)
```

AST · строки 11–17

```
13 Возвращает HashCombineFast( ::GetTypeHash(InSlot.GetWrapPriority()), ::GetTypeHash(InSlot.GetWrapMode()), ::GetTypeHash(InSlot.GetWidget()))
```

<a id="sym-1556235"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::FSlotProxy::FSlotProxy

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 29 · prototype

```
UE::Slate::PrioritizedWrapBox::FChildArranger::FSlotProxy::FSlotProxy()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1556236"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::FSlotProxy::FSlotProxy

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 31 · function

```
UE::Slate::PrioritizedWrapBox::FChildArranger::FSlotProxy::FSlotProxy(const int32 InSlotIndex,const SlotType & InSlot)
```

AST · строки 31–40

```
32 Инициализирует — : ::FSlotProxy(InSlotIndex, InSlot)
34 Записывает в WrapMode значение InSlot.GetWrapMode()
35 Записывает в VerticalOverflowBehavior значение InSlot.GetVerticalOverflowBehavior()
36 Записывает в VerticalExpansionThreshold значение InSlot.GetVerticalExpansionThreshold()
37 Записывает в WrapPriority значение InSlot.GetWrapPriority()
38 Записывает в bExcludeIfFirstOrLast значение InSlot.GetExcludeIfFirstOrLast()
39 Записывает в bForceNewLine значение InSlot.GetForceNewLine()
```

<a id="sym-1556237"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::FSlotProxy::UpdateFromSlot

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 43 · function

```
bool UE::Slate::PrioritizedWrapBox::FChildArranger::FSlotProxy::UpdateFromSlot(const int32 InSlotIndex,const SlotType & InSlot)
```

AST · строки 43–66

```
45 Объявляет — bool bAnyValueChanged = ::FSlotProxy::UpdateFromSlot<SlotType, true>(InSlotIndex, InSlot);
47 Записывает в bAnyValueChanged значение bAnyValueChanged || (WrapMode != InSlot.GetWrapMode())
48 Записывает в WrapMode значение InSlot.GetWrapMode()
50 Записывает в bAnyValueChanged значение bAnyValueChanged || (VerticalOverflowBehavior != InSlot.GetVerticalOverflowBehavior())
51 Записывает в VerticalOverflowBehavior значение InSlot.GetVerticalOverflowBehavior()
53 Записывает в bAnyValueChanged значение bAnyValueChanged || (VerticalExpansionThreshold != InSlot.GetVerticalExpansionThreshold())
54 Записывает в VerticalExpansionThreshold значение InSlot.GetVerticalExpansionThreshold()
56 Записывает в bAnyValueChanged значение bAnyValueChanged || (WrapPriority != InSlot.GetWrapPriority())
57 Записывает в WrapPriority значение InSlot.GetWrapPriority()
59 Записывает в bAnyValueChanged значение bAnyValueChanged || (bForceNewLine != InSlot.GetForceNewLine())
60 Записывает в bForceNewLine значение InSlot.GetForceNewLine()
62 Записывает в bAnyValueChanged значение bAnyValueChanged || (bExcludeIfFirstOrLast != InSlot.GetExcludeIfFirstOrLast())
63 Записывает в bExcludeIfFirstOrLast значение InSlot.GetExcludeIfFirstOrLast()
65 Возвращает bAnyValueChanged
```

<a id="sym-1556238"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::FBlock::ResetToDefault

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 114 · function

```
void UE::Slate::PrioritizedWrapBox::FChildArranger::FBlock::ResetToDefault()
```

AST · строки 114–128

```
116 Записывает в SequentialIndex значение INDEX_NONE
117 Записывает в WrapPriority значение INDEX_NONE
118 Записывает в bCanWrap значение true
119 Записывает в bForceNewLine значение false
120 Записывает в bHasVerticalExpansion значение false
121 Записывает в bCanVerticallyExpand значение false
122 Записывает в DesiredSize значение FVector2f::Zero()
123 Записывает в AdjustedSize значение FVector2f::Zero()
124 Записывает в ReserveLength значение 0.0f
125 Записывает в MinLength значение 0.0f
126 Записывает в Area значение 0.0f
127 Вызывает SlotIndices.Reset()
```

<a id="sym-1556239"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::FBlock::GetEffectiveLength

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 131 · function

```
FVector2f::FReal UE::Slate::PrioritizedWrapBox::FChildArranger::FBlock::GetEffectiveLength() const
```

Выбирает возвращаемое выражение по условию bHasVerticalExpansion. При истинном условии вычисляется ReserveLength, при ложном — MinLength.

AST · строки 131–134

```
133 Возвращает bHasVerticalExpansion ? ReserveLength : MinLength
```

<a id="sym-1556240"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::operator ==

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 136 · function

```
bool UE::Slate::PrioritizedWrapBox::FChildArranger::operator ==(const FBlock & InLeft,const FBlock & InRight)
```

Результат определяет оператор == для левого операнда InLeft.SequentialIndex и правого операнда InRight.SequentialIndex.

AST · строки 136–136

```
136 Возвращает InLeft.SequentialIndex == InRight.SequentialIndex
```

<a id="sym-1556241"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::operator ==

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 137 · function

```
bool UE::Slate::PrioritizedWrapBox::FChildArranger::operator ==(const uint32 & InLeft,const FBlock & InRight)
```

Результат определяет оператор == для левого операнда InLeft и правого операнда InRight.SequentialIndex.

AST · строки 137–137

```
137 Возвращает InLeft == InRight.SequentialIndex
```

<a id="sym-1556242"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::operator <

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 138 · function

```
bool UE::Slate::PrioritizedWrapBox::FChildArranger::operator <(const FBlock & InLeft,const FBlock & InRight)
```

Результат определяет оператор < для левого операнда InLeft.SequentialIndex и правого операнда InRight.SequentialIndex.

AST · строки 138–138

```
138 Возвращает InLeft.SequentialIndex < InRight.SequentialIndex
```

<a id="sym-1556243"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::FChildArranger

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 152 · prototype

```
UE::Slate::PrioritizedWrapBox::FChildArranger::FChildArranger()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1556244"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 155 · function

```
FVector2D UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize(const SPrioritizedWrapBox & InWidget,const TPanelChildren<SPrioritizedWrapBox::FSlot> & InChildren)
```

AST · строки 155–529

```
161 Объявляет — int32 ParentLineLength = FMath::FloorToInt32(InWidget.GetPaintSpaceGeometry().Size.X);
162 Объявляет — const int32 PreferredLineLength = InWidget.GetPreferredSize();
165 Объявляет — const bool bDoPreferredWrapping = NumPreferredWrappingChildren > 0 && ParentLineLength <= PreferredLineLength;
168 Объявляет — const bool bDoParentWrapping = NumParentWrappingChildren > 0;
170 Объявляет — const float MinLineHeight = InWidget.GetMinLineHeight().Get(0.0f);
171 Объявляет — float MaxLineHeight = std::numeric_limits<float>::max();
173 Если (ParentLineLength == 0)
175   Записывает в LastParentLineLength значение ParentLineLength = std::numeric_limits<uint16>::max()
176   Записывает в LastParentSize значение FVector2f::One()
177   Записывает в MaxLineHeight значение MinLineHeight
180 Объявляет — const bool bSlotsHaveChanged = UpdateChildProxies(InChildren);
182 Если (bSlotsHaveChanged)
184   Вызывает UpdateBlocks(InChildren, MinLineHeight)
187 Объявляет — const FVector2f ParentSize = InWidget.GetTickSpaceGeometry().Size;
188 Объявляет — const bool bParentSizeChanged = (LastParentSize != ParentSize) || (bDoPreferredWrapping && (PreferredLineLength != LastPreferredLineLength)) || (bDoParentWrapping && (ParentLineLength != LastParentLineLength));
192 Объявляет — FVector2f DesiredSize = FVector2f::ZeroVector;
194 Если (bSlotsHaveChanged || bParentSizeChanged)
196   Объявляет — int32 NumArrangedBlocks = 0;
198   Объявляет — TArray<FBlockLine> Lines;
199   Вызывает Lines.Reserve(Blocks.Num())
201   Объявляет — TArray<FBlock> CurrentLineBlocks = Blocks;
203   Объявляет — TArray<FBlock> NextLineBlocks;
204   Вызывает NextLineBlocks.Reserve(Blocks.Num())
206   Объявляет — const float LinePadding = InWidget.GetLinePadding();
207   Объявляет — float LineOffset = 0.0f;
210   Объявляет — TConstArrayView<FBlock> SortedBlockView = MakeConstArrayView(WrappableSortedBlockView.GetData(), WrappableSortedBlockView.Num());
213   Объявляет — auto UpdateLineHeight = [&](FBlockLine& InLine) { InLine.Height = 0.0f; for (int32 BlockIndex = 0; BlockIndex < InLine.Blocks.Num(); ++BlockIndex) { InLine.Height = FMath::Max(InLine.Height, InLine.Blocks[BlockIndex].DesiredSize.Y); } };
222   Объявляет — auto AddBlockToLine = [](FBlockLine& InLine, const FBlock& InBlock) { InLine.MinLength += InBlock.MinLength; InLine.MaxLength += InBlock.ReserveLength; InLine.EffectiveLength += InBlock.GetEffectiveLength(); InLine.Height = FMath::Max(InLine.Height, InBlock.DesiredSize.Y); InLine.Blocks.Emplace(InBlock); };
231   Объявляет — auto RemoveBlockFromLine = [&](FBlockLine& InLine, const FBlock& InBlock) -> bool { if (const int32 FoundIndex = InLine.Blocks.Find(InBlock); FoundIndex != INDEX_NONE) { InLine.EffectiveLength -= InBlock.GetEffectiveLength(); InLine.MinLength -= InBlock.MinLength; InLine.MaxLength -= InBlock.ReserveLength; InLine.Blocks.RemoveAt(FoundIndex, EAllowShrinking::No); UpdateLineHeight(InLine); return true; } return false; };
249   Объявляет — auto MakeBlockLine = [&](FBlockLine& InLine, const TConstArrayView<FBlock> InBlocks) { for (int32 BlockIndex = 0; BlockIndex < InBlocks.Num(); ++BlockIndex) { const FBlock& CurrentBlock = InBlocks[BlockIndex]; AddBlockToLine(InLine, CurrentBlock); } };
258   Объявляет — auto HasMoreRemovableBlocks = [&]() { return !SortedBlockView.IsEmpty(); };
263   Объявляет — auto LineHasMultipleBlocksAndPriorities = [&](const FBlockLine& InLine) { const bool bHasMoreThanOneBlock = InLine.Blocks.Num() > 1; if constexpr (UseGroupedWrapping) { return bHasMoreThanOneBlock; } else { if (bHasMoreThanOneBlock) { int32 PriorityToMatch = InLine.Blocks[0].WrapPriority; return bHasMoreThanOneBlock && !Algo::AllOf(InLine.Blocks, [PriorityToMatch](const FBlock& InBlock) { return PriorityToMatch == InBlock.WrapPriority; }); } return false; } };
286   Объявляет — int32 LineIndex = 0;
287   Цикл с условием — while (NumArrangedBlocks < Blocks.Num() && HasMoreRemovableBlocks())
289     Объявляет — FBlockLine& CurrentLine = Lines.Emplace_GetRef();
290     Записывает в CurrentLine.Index значение LineIndex
292     Вызывает MakeBlockLine(CurrentLine, CurrentLineBlocks)
294     Объявляет — int32 NumSortablesUncheckedForForceNewLine = SortedBlockView.Num();
295     Объявляет — int32 LastSortableCheckedIndex = 0;
298     Цикл с условием — while (NumSortablesUncheckedForForceNewLine > 0 && LineHasMultipleBlocksAndPriorities(CurrentLine) && HasMoreRemovableBlocks())
302       Объявляет — const FBlock& BlockToConsider = SortedBlockView[LastSortableCheckedIndex++];
304       Объявляет — const bool bCanRemoveBlock = BlockToConsider.bForceNewLine && BlockToConsider.WrapPriority != CurrentLine.Blocks[0].WrapPriority;
306       Операция — --NumSortablesUncheckedForForceNewLine
308       Если (bCanRemoveBlock)
310         Объявляет — FVector2f::FReal EffectiveLengthToRemove = BlockToConsider.GetEffectiveLength();
312         Объявляет — FBlock BlockCopy = BlockToConsider;
313         Если (RemoveBlockFromLine(CurrentLine, BlockToConsider))
315           Объявляет — int32 LastForcedPriorityRemoved = BlockCopy.WrapPriority;
318           Если (!FMath::IsNearlyZero(EffectiveLengthToRemove))
320             Вызывает NextLineBlocks.Emplace(BlockCopy)
324           Объявляет — TConstArrayView<FBlock> RemainingBlockView = SortedBlockView.RightChop(LastSortableCheckedIndex);
328           Цикл — for (int32 BlockIndex = RemainingBlockView.Num() - 1; BlockIndex >= 0; --BlockIndex)
330             Объявляет — const FBlock& EndBlockToConsider = RemainingBlockView[BlockIndex];
332             Записывает в EffectiveLengthToRemove значение EndBlockToConsider.GetEffectiveLength()
333             Записывает в BlockCopy значение EndBlockToConsider
334             Если (RemoveBlockFromLine(CurrentLine, EndBlockToConsider))
337               Если (!FMath::IsNearlyZero(EffectiveLengthToRemove))
339                 Вызывает NextLineBlocks.Emplace(BlockCopy)
347     Объявляет — int32 NumSortablesUncheckedForExpansion = SortedBlockView.Num();
350     Цикл с условием — while (NumSortablesUncheckedForExpansion > 0 && CurrentLine.MaxLength > ParentLineLength && LineHasMultipleBlocksAndPriorities(CurrentLine) && HasMoreRemovableBlocks())
355       Объявляет — const FBlock& BlockToConsider = SortedBlockView.Last();
356       Объявляет — const bool bCanRemoveBlock = BlockToConsider.bCanWrap && BlockToConsider.bCanVerticallyExpand && BlockToConsider.WrapPriority != CurrentLine.Blocks[0].WrapPriority;
358       Операция — --NumSortablesUncheckedForExpansion
360       Если (bCanRemoveBlock)
362         Объявляет — bool bShouldRemoveBlock = true;
363         Объявляет — const FVector2f::FReal EffectiveLengthToRemove = BlockToConsider.GetEffectiveLength();
365         Если (BlockToConsider.MinLength != BlockToConsider.ReserveLength)
367           Объявляет — const float LineLengthAfterRemovalOfEffective = CurrentLine.MaxLength - EffectiveLengthToRemove;
368           Если (LineLengthAfterRemovalOfEffective + EffectiveLengthToRemove < ParentLineLength)
371             Записывает в bShouldRemoveBlock значение false
375         Если (bShouldRemoveBlock)
377           Объявляет — FBlock BlockCopy = BlockToConsider;
378           Если (RemoveBlockFromLine(CurrentLine, BlockToConsider))
381             Если (!FMath::IsNearlyZero(EffectiveLengthToRemove))
383               Вызывает NextLineBlocks.Emplace(BlockCopy)
387             Вызывает SortedBlockView.LeftChopInline(1)
394     Цикл с условием — while (CurrentLine.EffectiveLength > ParentLineLength && LineHasMultipleBlocksAndPriorities(CurrentLine) && HasMoreRemovableBlocks())
398       Объявляет — const FBlock& BlockToRemove = SortedBlockView.Last();
399       Объявляет — const bool bCanRemoveBlock = BlockToRemove.bCanWrap || BlockToRemove.WrapPriority != CurrentLine.Blocks[0].WrapPriority;
401       Если (bCanRemoveBlock)
403         Объявляет — bool bShouldRemoveBlock = true;
404         Объявляет — const FVector2f::FReal EffectiveLengthToRemove = BlockToRemove.GetEffectiveLength();
408         Если (!BlockToRemove.bHasVerticalExpansion && BlockToRemove.MinLength != BlockToRemove.ReserveLength)
410           Объявляет — const float LineLengthAfterRemovalOfEffective = CurrentLine.EffectiveLength - EffectiveLengthToRemove;
411           Если (LineLengthAfterRemovalOfEffective + BlockToRemove.MinLength < ParentLineLength)
414             Записывает в bShouldRemoveBlock значение false
418         Если (bShouldRemoveBlock)
420           Объявляет — FBlock BlockCopy = BlockToRemove;
421           Если (RemoveBlockFromLine(CurrentLine, BlockToRemove))
424             Если (!FMath::IsNearlyZero(EffectiveLengthToRemove))
426               Вызывает NextLineBlocks.Emplace(BlockCopy)
433       Вызывает SortedBlockView.LeftChopInline(1)
437     Если (CurrentLine.Blocks.IsEmpty())
440       Выходит из ближайшего цикла или switch — break;
444     Объявляет — FBlock& FirstBlockInCurrentLine = CurrentLine.Blocks[0];
445     Объявляет — FBlock& LastBlockInCurrentLine = CurrentLine.Blocks.Last();
447     Объявляет — int32 FirstSlotIndexInFirstBlock = FirstBlockInCurrentLine.SlotIndices[0];
448     Объявляет — int32 LastSlotIndexInLastBlock = LastBlockInCurrentLine.SlotIndices.Last();
450     Объявляет — const FSlotProxy& FirstChildProxy = ChildProxies[FirstSlotIndexInFirstBlock];
451     Объявляет — const FSlotProxy& LastChildProxy = ChildProxies[LastSlotIndexInLastBlock];
455     Объявляет — const bool bIsSameBlock = FirstBlockInCurrentLine == LastBlockInCurrentLine;
456     Объявляет — const bool bIsSameSlotIndex = FirstSlotIndexInFirstBlock == LastSlotIndexInLastBlock;
458     Если (FirstChildProxy.bExcludeIfFirstOrLast)
460       Вызывает FirstBlockInCurrentLine.SlotIndices.Remove(FirstSlotIndexInFirstBlock)
463     Если (!bIsSameSlotIndex && LastChildProxy.bExcludeIfFirstOrLast)
465       Вызывает LastBlockInCurrentLine.SlotIndices.Remove(LastSlotIndexInLastBlock)
468     Если (FirstChildProxy.bExcludeIfFirstOrLast && FirstBlockInCurrentLine.SlotIndices.IsEmpty() && RemoveBlockFromLine(CurrentLine, FirstBlockInCurrentLine))
473       Операция — NumArrangedBlocks++
477     Если (LastChildProxy.bExcludeIfFirstOrLast && (!bIsSameBlock || (LastBlockInCurrentLine.SlotIndices.IsEmpty() && RemoveBlockFromLine(CurrentLine, LastBlockInCurrentLine))))
482       Операция — NumArrangedBlocks++
486     Вызывает ensureAlways(!CurrentLine.Blocks.IsEmpty())
489     Записывает в CurrentLine.Height значение FMath::Max(MinLineHeight, CurrentLine.Height)
492     Записывает в CurrentLine.Height значение FMath::Min(MaxLineHeight, CurrentLine.Height)
495     Записывает в DesiredSize.X значение FMath::Max(DesiredSize.X, CurrentLine.MaxLength)
496     Записывает в DesiredSize.Y значение FMath::Max(DesiredSize.Y, CurrentLine.Height + LineOffset)
498     Обновляет LineOffset операцией += с CurrentLine.Height + LinePadding
499     Операция — ++LineIndex
501     Обновляет NumArrangedBlocks операцией += с CurrentLine.Blocks.Num()
504     Записывает в CurrentLineBlocks значение NextLineBlocks
505     Вызывает NextLineBlocks.Reset()
507     Вызывает CurrentLineBlocks.StableSort()
509     Записывает в SortedBlockView значение MakeConstArrayView(WrappableSortedBlockView.GetData(), WrappableSortedBlockView.Num())
512     Если (CurrentLine.MaxLength <= 0)
514       Выходит из ближайшего цикла или switch — break;
518   Записывает в LastPreferredLineLength значение PreferredLineLength
519   Записывает в LastParentLineLength значение ParentLineLength
520   Записывает в LastParentSize значение InWidget.GetTickSpaceGeometry().Size
521   Записывает в LastDesiredSize значение DesiredSize
522   Записывает в LastLinePadding значение LinePadding
524   Вызывает Lines.SetNum(LineIndex)
525   Записывает в BlockLines значение Lines
528 Возвращает FVector2D(DesiredSize)
```

<a id="sym-1556245"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize::__anon064666e60102

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 214 · function

```
UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize::__anon064666e60102(FBlockLine& InLine)
```

Лямбда AST · строки 214–220

```
213 Захват лямбды — [&]
215 Записывает в InLine.Height значение 0.0f
216 Цикл — for (int32 BlockIndex = 0; BlockIndex < InLine.Blocks.Num(); ++BlockIndex)
218   Записывает в InLine.Height значение FMath::Max(InLine.Height, InLine.Blocks[BlockIndex].DesiredSize.Y)
```

<a id="sym-1556246"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize::__anon064666e60202

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 223 · function

```
UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize::__anon064666e60202(FBlockLine& InLine, const FBlock& InBlock)
```

Лямбда AST · строки 223–229

```
222 Захват лямбды — []
224 Обновляет InLine.MinLength операцией += с InBlock.MinLength
225 Обновляет InLine.MaxLength операцией += с InBlock.ReserveLength
226 Обновляет InLine.EffectiveLength операцией += с InBlock.GetEffectiveLength()
227 Записывает в InLine.Height значение FMath::Max(InLine.Height, InBlock.DesiredSize.Y)
228 Вызывает InLine.Blocks.Emplace(InBlock)
```

<a id="sym-1556247"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize::__anon064666e60302

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 232 · function

```
bool UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize::__anon064666e60302(FBlockLine& InLine, const FBlock& InBlock)
```

Лямбда AST · строки 232–247

```
231 Захват лямбды — [&]
233 Если (const int32 FoundIndex = InLine.Blocks.Find(InBlock); FoundIndex != INDEX_NONE)
236   Обновляет InLine.EffectiveLength операцией -= с InBlock.GetEffectiveLength()
237   Обновляет InLine.MinLength операцией -= с InBlock.MinLength
238   Обновляет InLine.MaxLength операцией -= с InBlock.ReserveLength
239   Вызывает InLine.Blocks.RemoveAt(FoundIndex, EAllowShrinking::No)
241   Вызывает UpdateLineHeight(InLine)
243   Возвращает true
246 Возвращает false
```

<a id="sym-1556248"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize::__anon064666e60402

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 250 · function

```
UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize::__anon064666e60402(FBlockLine& InLine, const TConstArrayView<FBlock> InBlocks)
```

Лямбда AST · строки 250–256

```
249 Захват лямбды — [&]
251 Цикл — for (int32 BlockIndex = 0; BlockIndex < InBlocks.Num(); ++BlockIndex)
253   Объявляет — const FBlock& CurrentBlock = InBlocks[BlockIndex];
254   Вызывает AddBlockToLine(InLine, CurrentBlock)
```

<a id="sym-1556249"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize::__anon064666e60502

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 259 · function

```
UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize::__anon064666e60502()
```

Лямбда AST · строки 259–261

```
258 Захват лямбды — [&]
260 Возвращает !SortedBlockView.IsEmpty()
```

<a id="sym-1556250"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize::__anon064666e60602

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 264 · function

```
UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize::__anon064666e60602(const FBlockLine& InLine)
```

Лямбда AST · строки 264–284

```
263 Захват лямбды — [&]
265 Объявляет — const bool bHasMoreThanOneBlock = InLine.Blocks.Num() > 1;
266 Если (UseGroupedWrapping)
268   Возвращает bHasMoreThanOneBlock
270 Иначе
272   Если (bHasMoreThanOneBlock)
274     Объявляет — int32 PriorityToMatch = InLine.Blocks[0].WrapPriority;
275     Возвращает bHasMoreThanOneBlock && !Algo::AllOf(InLine.Blocks, [PriorityToMatch](const FBlock& InBlock) { return PriorityToMatch == InBlock.WrapPriority; })
282   Возвращает false
```

<a id="sym-1556251"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize::__anon064666e60602::__anon064666e60702

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 277 · function

```
UE::Slate::PrioritizedWrapBox::FChildArranger::GetDesiredSize::__anon064666e60602::__anon064666e60702(const FBlock& InBlock)
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [PriorityToMatch]
278 Возвращает PriorityToMatch == InBlock.WrapPriority
```

<a id="sym-1556252"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::Arrange

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 531 · function

```
void UE::Slate::PrioritizedWrapBox::FChildArranger::Arrange(const FGeometry & InAllottedGeometry,FArrangedChildren & InOutArrangedChildren)
```

AST · строки 531–608

```
533 Если (BlockLines.IsEmpty())
535   Завершает вызов без значения
539 Объявляет — const FVector2f ParentSize = InAllottedGeometry.GetLocalSize();
542 Объявляет — FVector2f::FReal LineOffset = 0.0f;
543 Объявляет — FVector2f LineOffsetXY = FVector2f::ZeroVector;
544 Объявляет — float LinePadding = LastLinePadding;
546 Объявляет — FVector2f LineSize = ParentSize;
547 Записывает в LineSize.Y значение BlockLines[0].Height
549 Цикл — for (int32 LineIndex = 0; LineIndex < BlockLines.Num(); ++LineIndex)
551   Объявляет — const FBlockLine& Line = BlockLines[LineIndex];
553   Объявляет — float OffsetX = 0.0f;
555   Объявляет — TArray<FSlotProxy> ChildProxiesCurrentLine;
556   Вызывает ChildProxiesCurrentLine.Reserve(ChildProxies.Num())
558   Цикл — for (int32 BlockIndex = 0; BlockIndex < Line.Blocks.Num(); ++BlockIndex)
560     Объявляет — const FBlock& Block = Line.Blocks[BlockIndex];
562     Цикл — for (int32 ChildIndex = 0; ChildIndex < Block.SlotIndices.Num(); ++ChildIndex)
564       Объявляет — const int32 ChildIndexInSlotOrder = Block.SlotIndices[ChildIndex];
566       Объявляет — FSlotProxy& ChildProxy = ChildProxies[ChildIndexInSlotOrder];
567       Записывает в ChildProxy.DesiredSize.Y значение FMath::Min(ChildProxy.DesiredSize.Y, Line.Height)
568       Обновляет OffsetX операцией += с ChildProxy.DesiredSize.X
570       Вызывает ChildProxiesCurrentLine.Emplace(ChildProxy)
574   Записывает в LineSize.Y значение Line.Height
575   Объявляет — FSlateLayoutTransform LayoutTransform = FSlateLayoutTransform(1.0f, LineOffsetXY);
576   Объявляет — FGeometry LineGeometry = InAllottedGeometry.MakeChild(LineSize, LayoutTransform);
579   Объявляет — constexpr FVector2f::FReal Offset = 0.0f;
582   Объявляет — FVector2D ArrangedSize;
583   Вызывает ArrangeChildrenInStack<Orientation>(GSlateFlowDirection, MakeArrayView(ChildProxiesCurrentLine), LineGeometry, InOutArrangedChildren, Offset, true, ArrangedSize)
585   Цикл — for (int32 BlockIndex = 0; BlockIndex < Line.Blocks.Num(); ++BlockIndex)
587     Объявляет — const FBlock& Block = Line.Blocks[BlockIndex];
589     Цикл — for (int32 ChildIndex = 0; ChildIndex < Block.SlotIndices.Num(); ++ChildIndex)
591       Объявляет — const int32 ChildIndexInSlotOrder = Block.SlotIndices[ChildIndex];
592       Записывает в ChildProxies[ChildIndexInSlotOrder].ArrangedSize значение ChildProxiesCurrentLine[ChildIndex].ArrangedSize
597   Если (LineIndex == BlockLines.Num() - 1)
599     Записывает в LinePadding значение 0.0f
602   Иначе
604     Обновляет LineOffset операцией += с ArrangedSize.Y + LinePadding
605     Записывает в LineOffsetXY значение FVector2f(0.0f, LineOffset)
```

<a id="sym-1556253"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::UpdateChildProxies

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 611 · function

```
bool UE::Slate::PrioritizedWrapBox::FChildArranger::UpdateChildProxies(const TPanelChildren<SPrioritizedWrapBox::FSlot> & InChildren)
```

AST · строки 611–667

```
613 Объявляет — bool bAnySlotProxyChanged = false;
615 Объявляет — const int32 NumChildren = InChildren.Num();
617 Записывает в NumPreferredWrappingChildren значение 0
618 Записывает в NumParentWrappingChildren значение 0
621 Если (ChildProxies.IsEmpty())
623   Вызывает ChildProxies.SetNum(NumChildren, EAllowShrinking::No)
625   Цикл — for (int32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
627     Записывает в ChildProxies[ChildIndex] значение FSlotProxy(ChildIndex, InChildren[ChildIndex])
629     Если (ChildProxies[ChildIndex].WrapMode == EWrapMode::Preferred)
631       Операция — ++NumPreferredWrappingChildren
633     Иначе
633       Если (ChildProxies[ChildIndex].WrapMode == EWrapMode::Parent)
635         Операция — ++NumParentWrappingChildren
639   Записывает в bAnySlotProxyChanged значение true
641 Иначе
643   Цикл — for (int32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
645     Если (ChildProxies.IsValidIndex(ChildIndex))
647       Если (ChildProxies[ChildIndex].UpdateFromSlot(ChildIndex, InChildren[ChildIndex]))
649         Записывает в bAnySlotProxyChanged значение true
652       Если (ChildProxies[ChildIndex].WrapMode == EWrapMode::Preferred)
654         Операция — ++NumPreferredWrappingChildren
656       Иначе
656         Если (ChildProxies[ChildIndex].WrapMode == EWrapMode::Parent)
658           Операция — ++NumParentWrappingChildren
663   Вызывает ChildProxies.SetNum(NumChildren, EAllowShrinking::No)
666 Возвращает bAnySlotProxyChanged
```

<a id="sym-1556254"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::UpdateBlocks

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 669 · function

```
void UE::Slate::PrioritizedWrapBox::FChildArranger::UpdateBlocks(const TPanelChildren<SPrioritizedWrapBox::FSlot> & InChildren,const float InMinLineHeight)
```

AST · строки 669–842

```
671 Если (ChildProxies.IsEmpty())
673   Завершает вызов без значения
676 Вызывает Blocks.SetNum(InChildren.Num(), EAllowShrinking::No)
677 Вызывает SortedBlocks.SetNum(InChildren.Num(), EAllowShrinking::No)
679 Объявляет — auto GetAreaRetainingWidthForHeight = [](const FVector2f& InOriginalSize, const int32 InNewHeight) -> FVector2f::FReal { const FVector2f::FReal Area = InOriginalSize.X * InOriginalSize.Y; return FMath::CeilToFloat(Area / InNewHeight); };
685 Объявляет — int32 NumBlocks = 0;
686 Объявляет — FBlock* CurrentBlock = &Blocks[NumBlocks];
687 Вызывает CurrentBlock->ResetToDefault()
688 Записывает в CurrentBlock->SequentialIndex значение NumBlocks
689 Записывает в CurrentBlock->WrapPriority значение ChildProxies[0].WrapPriority
690 Записывает в CurrentBlock->bForceNewLine значение ChildProxies[0].bForceNewLine
692 Операция — NumBlocks++
694 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildProxies.Num(); ++ChildIndex)
696   Объявляет — const SPrioritizedWrapBox::FSlot& Child = InChildren[ChildIndex];
699   Если (CurrentBlock->WrapPriority != Child.GetWrapPriority())
701     Записывает в CurrentBlock значение &Blocks[NumBlocks]
702     Вызывает CurrentBlock->ResetToDefault()
703     Записывает в CurrentBlock->SequentialIndex значение NumBlocks
704     Записывает в CurrentBlock->WrapPriority значение Child.GetWrapPriority()
705     Записывает в CurrentBlock->bForceNewLine значение Child.GetForceNewLine()
707     Операция — NumBlocks++
710   Вызывает CurrentBlock->SlotIndices.Emplace(ChildIndex)
712   Объявляет — TSlotAccessor<SPrioritizedWrapBox::FSlot> SlotAccessor;
714   Если (SlotAccessor.GetVisibility(Child) == EVisibility::Collapsed)
716     Переходит к следующей итерации — continue;
719   Объявляет — const FVector2f ChildDesiredSize = SlotAccessor.GetDesiredSize(Child);
720   Объявляет — FVector2f ChildArrangedSize = SlotAccessor.GetArrangedSize(Child);
722   Объявляет — FVector2f ChildClampedSize = ChildDesiredSize;
725   Объявляет — FVector2f::FReal MinDesiredSizeX = ChildDesiredSize.X;
727   Объявляет — FVector2f::FReal AppendSizeX = 0.0f;
728   Объявляет — FVector2f::FReal PruneSizeX = 0.0f;
730   Если (const FVector2f::FReal MaxSize = SlotAccessor.GetMaxSize(Child); MaxSize > 0)
733     Записывает в ChildClampedSize.X значение FMath::Min(MaxSize, ChildClampedSize.X)
736   Если (const FVector2f::FReal MinSize = SlotAccessor.GetMinSize(Child); MinSize > 0)
739     Записывает в ChildClampedSize.X значение FMath::Max(MinSize, ChildClampedSize.X)
740     Записывает в MinDesiredSizeX значение FMath::Min(MinSize, ChildClampedSize.X)
744   Объявляет — FVector2f::FReal OverflowSizeX = ChildClampedSize.X;
745   Объявляет — FVector2f::FReal OverflowSizeY = ChildClampedSize.Y;
747   Объявляет — const float HorizontalPadding = SlotAccessor.GetPadding(Child).GetTotalSpaceAlong<EOrientation::Orient_Horizontal>();
748   Объявляет — const float VerticalPadding = SlotAccessor.GetPadding(Child).GetTotalSpaceAlong<EOrientation::Orient_Vertical>();
750   Если (Child.GetVerticalOverflowBehavior() == EVerticalOverflowBehavior::ExpandProportional)
752     Записывает в CurrentBlock->bCanVerticallyExpand значение true
755     Объявляет — const float VerticalExpansionThreshold = Child.GetVerticalExpansionThreshold().Get(InMinLineHeight * 1.5f);
756     Если ((ChildClampedSize.Y + VerticalPadding > VerticalExpansionThreshold) && ChildArrangedSize.X > 0.0f)
759       Объявляет — FVector2f OriginalSize = ChildClampedSize;
762       Записывает в OverflowSizeX значение GetAreaRetainingWidthForHeight(OriginalSize, InMinLineHeight + VerticalPadding) + HorizontalPadding * 2
763       Записывает в OverflowSizeY значение InMinLineHeight
763       Операция — ;
765       Записывает в CurrentBlock->bHasVerticalExpansion значение true
769   Объявляет — const FVector2f::FReal Area = ChildClampedSize.X * ChildClampedSize.Y;
771   Записывает в CurrentBlock->DesiredSize значение FVector2f(CurrentBlock->DesiredSize.X + ChildClampedSize.X, FMath::Max(CurrentBlock->DesiredSize.Y, ChildClampedSize.Y))
772   Записывает в CurrentBlock->AdjustedSize значение FVector2f(CurrentBlock->AdjustedSize.X + OverflowSizeX, FMath::Max(CurrentBlock->AdjustedSize.Y, OverflowSizeY))
773   Обновляет CurrentBlock->ReserveLength операцией += с OverflowSizeX
774   Обновляет CurrentBlock->MinLength операцией += с MinDesiredSizeX
775   Записывает в CurrentBlock->bCanWrap значение Child.GetAllowWrapping()
776   Записывает в CurrentBlock->bForceNewLine значение CurrentBlock->bForceNewLine || Child.GetForceNewLine()
777   Обновляет CurrentBlock->Area операцией += с Area
779   Объявляет — FSlotProxy& ChildProxy = ChildProxies[ChildIndex];
780   Записывает в ChildProxy.DesiredSize.X значение CurrentBlock->bHasVerticalExpansion ? OverflowSizeX : ChildClampedSize.X
781   Записывает в ChildProxy.DesiredSize.Y значение InMinLineHeight
784 Вызывает Blocks.SetNum(NumBlocks, EAllowShrinking::No)
786 Записывает в SortedBlocks значение Blocks
789 Вызывает SortedBlocks.StableSort([](const FBlock& A, const FBlock& B) { // A block that's forced to a new line, but can't wrap (to another), is considered to be wrappable const bool bACanEverWrap = A.bCanWrap || A.bForceNewLine; const bool bBCanEverWrap = B.bCanWrap || B.bForceNewLine; // Non-wrappable children are always at the start if (!bACanEverWrap && !bBCanEverWrap) { return A.SequentialIndex < B.SequentialIndex; } // Non-wrappable children come before wrappable ones if (!bACanEverWrap) // B is wrappable { return true; } if (!bBCanEverWrap) // A is wrappable { return false; } // Both are wrappable, with different priorities if (A.WrapPriority != B.WrapPriority) { return A.SequentialIndex < B.SequentialIndex; } // Same Priority, maintain original order return A.SequentialIndex < B.SequentialIndex; })
822 Объявляет — int32 FirstWrappableBlockIndex = INDEX_NONE;
823 Цикл — for (int32 BlockIndex = 0; BlockIndex < SortedBlocks.Num(); ++BlockIndex)
825   Объявляет — const FBlock& SortedBlock = SortedBlocks[BlockIndex];
826   Если (SortedBlock.bCanWrap || SortedBlock.bForceNewLine)
828     Записывает в FirstWrappableBlockIndex значение BlockIndex
829     Выходит из ближайшего цикла или switch — break;
833 Если (FirstWrappableBlockIndex == INDEX_NONE)
836   Записывает в WrappableSortedBlockView значение MakeConstArrayView<FBlock>({ })
838 Иначе
840   Записывает в WrappableSortedBlockView значение MakeConstArrayView(SortedBlocks.GetData() + FirstWrappableBlockIndex, SortedBlocks.Num() - FirstWrappableBlockIndex)
```

<a id="sym-1556255"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::UpdateBlocks::__anon064666e60802

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 680 · function

```
FVector2f::FReal UE::Slate::PrioritizedWrapBox::FChildArranger::UpdateBlocks::__anon064666e60802(const FVector2f& InOriginalSize, const int32 InNewHeight)
```

Лямбда AST · строки 680–683

```
679 Захват лямбды — []
681 Объявляет — const FVector2f::FReal Area = InOriginalSize.X * InOriginalSize.Y;
682 Возвращает FMath::CeilToFloat(Area / InNewHeight)
```

<a id="sym-1556256"></a>

## UE::Slate::PrioritizedWrapBox::FChildArranger::UpdateBlocks::__anon064666e60902

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 790 · function

```
UE::Slate::PrioritizedWrapBox::FChildArranger::UpdateBlocks::__anon064666e60902(const FBlock& A, const FBlock& B)
```

Лямбда AST · строки 790–820

```
789 Захват лямбды — []
792 Объявляет — const bool bACanEverWrap = A.bCanWrap || A.bForceNewLine;
793 Объявляет — const bool bBCanEverWrap = B.bCanWrap || B.bForceNewLine;
796 Если (!bACanEverWrap && !bBCanEverWrap)
798   Возвращает A.SequentialIndex < B.SequentialIndex
802 Если (!bACanEverWrap)
804   Возвращает true
807 Если (!bBCanEverWrap)
809   Возвращает false
813 Если (A.WrapPriority != B.WrapPriority)
815   Возвращает A.SequentialIndex < B.SequentialIndex
819 Возвращает A.SequentialIndex < B.SequentialIndex
```

<a id="sym-1556257"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 869 · function

```
SLATE_IMPLEMENT_WIDGET(SPrioritizedWrapBox)
```

Границы Ctags · строки 869–877

```
872 Объявляет — FSlateWidgetSlotAttributeInitializer SlotInitializer = SLATE_ADD_PANELCHILDREN_DEFINITION(AttributeInitializer, Slots);
873 Вызывает FSlot::RegisterAttributes(SlotInitializer)
875 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, PreferredSize, EInvalidateWidgetReason::Layout)
876 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MinLineHeight, EInvalidateWidgetReason::Layout)
```

<a id="sym-1556258"></a>

## SPrioritizedWrapBox::FSlot::FSlot

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 879 · function

```
SPrioritizedWrapBox::FSlot::FSlot()
```

Границы Ctags · строки 879–889

```
888 Пустое тело функции.
```

<a id="sym-1556259"></a>

## SPrioritizedWrapBox::FSlot::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 891 · function

```
void SPrioritizedWrapBox::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

Границы Ctags · строки 891–915

```
893 Вызывает TBasicLayoutWidgetSlot<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
894 Вызывает TResizingWidgetSlotMixin<FSlot>::ConstructMixin(SlotOwner, MoveTemp(InArgs))
896 Если (InArgs._AllowWrapping.IsSet())
898   Вызывает bAllowWrapping.Assign(*this, MoveTemp(InArgs._AllowWrapping))
901 Если (InArgs._WrapPriority.IsSet())
903   Вызывает WrapPriority.Assign(*this, MoveTemp(InArgs._WrapPriority))
906 Если (InArgs._WrapMode.IsSet())
908   Вызывает WrapMode.Assign(*this, MoveTemp(InArgs._WrapMode))
911 Записывает в VerticalOverflowBehavior значение InArgs._VerticalOverflowBehavior
912 Записывает в VerticalExpansionThreshold значение InArgs._VerticalExpansionThreshold
913 Записывает в bForceNewLine значение InArgs._ForceNewLine
914 Записывает в bExcludeIfFirstOrLast значение InArgs._ExcludeIfFirstOrLast
```

<a id="sym-1556260"></a>

## SPrioritizedWrapBox::FSlot::RegisterAttributes

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 917 · function

```
void SPrioritizedWrapBox::FSlot::RegisterAttributes(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

Границы Ctags · строки 917–925

```
919 Вызывает TBasicLayoutWidgetSlot<FSlot>::RegisterAttributes(AttributeInitializer)
920 Вызывает TResizingWidgetSlotMixin<FSlot>::RegisterAttributesMixin(AttributeInitializer)
922 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION_WITH_NAME(FSlot, AttributeInitializer, "Slot.AllowWrapping", bAllowWrapping, EInvalidateWidgetReason::Layout)
923 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION_WITH_NAME(FSlot, AttributeInitializer, "Slot.WrapPriority", WrapPriority, EInvalidateWidgetReason::Layout)
924 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION_WITH_NAME(FSlot, AttributeInitializer, "Slot.WrapMode", WrapMode, EInvalidateWidgetReason::Layout)
```

<a id="sym-1556261"></a>

## SPrioritizedWrapBox::SPrioritizedWrapBox

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 927 · function

```
SPrioritizedWrapBox::SPrioritizedWrapBox()
```

AST · строки 927–935

```
928 Инициализирует — : PreferredSize(*this, 100.0f) , MinLineHeight(*this, TOptional<float>()) , LinePadding(0.0f) , bGroupedWrapping(false) , Slots(this, GET_MEMBER_NAME_CHECKED(SPrioritizedWrapBox, Slots)) , ChildArranger(MakeUnique<UE::Slate::PrioritizedWrapBox::FChildArranger>())
934 Пустое тело функции.
```

<a id="sym-1556262"></a>

## SPrioritizedWrapBox::~SPrioritizedWrapBox

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 937 · function

```
SPrioritizedWrapBox::~SPrioritizedWrapBox()
```

AST · строки 937–939

```
938 Пустое тело функции.
```

<a id="sym-1556263"></a>

## SPrioritizedWrapBox::AddSlot

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 941 · function

```
SPrioritizedWrapBox::FScopedWidgetSlotArguments SPrioritizedWrapBox::AddSlot()
```

AST · строки 941–944

```
943 Возвращает FScopedWidgetSlotArguments{MakeUnique<FSlot>(), Slots, INDEX_NONE}
```

<a id="sym-1556264"></a>

## SPrioritizedWrapBox::RemoveSlot

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 946 · function

```
int32 SPrioritizedWrapBox::RemoveSlot(const TSharedRef<SWidget> & InSlot)
```

Возвращает результат Slots.Remove с аргументами InSlot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 946–949

```
948 Возвращает Slots.Remove(InSlot)
```

<a id="sym-1556265"></a>

## SPrioritizedWrapBox::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 951 · function

```
void SPrioritizedWrapBox::Construct(const FArguments & InArgs)
```

AST · строки 951–962

```
953 Вызывает PreferredSize.Assign(*this, InArgs._PreferredSize)
954 Вызывает MinLineHeight.Assign(*this, InArgs._MinLineHeight)
955 Записывает в LinePadding значение InArgs._LinePadding
955 Операция — ;
956 Записывает в bGroupedWrapping значение InArgs._GroupedWrapping
958 Вызывает Slots.AddSlots(MoveTemp(const_cast<TArray<FSlot::FSlotArguments>&>(InArgs._Slots)))
960 Вызывает SetCanTick(false)
961 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
```

<a id="sym-1556266"></a>

## SPrioritizedWrapBox::ComputeDesiredSize

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 964 · function

```
FVector2D SPrioritizedWrapBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 964–971

```
966 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPrioritizedWrapBox::ComputeDesiredSize)
968 Вызывает check(ChildArranger.IsValid())
970 Возвращает bGroupedWrapping ? ChildArranger->GetDesiredSize<true>(*this, this->Slots) : ChildArranger->GetDesiredSize<false>(*this, this->Slots)
```

<a id="sym-1556267"></a>

## SPrioritizedWrapBox::OnArrangeChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.cpp, строка 973 · function

```
void SPrioritizedWrapBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 973–980

```
975 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPrioritizedWrapBox::OnArrangeChildren)
977 Вызывает check(ChildArranger.IsValid())
979 Возвращает ChildArranger->Arrange(AllottedGeometry, ArrangedChildren)
```

<a id="sym-1556268"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 17 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FMenuEntryResizeParams,FOnGetWidgetResizeParams,const TSharedRef<SWidget> &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FMenuEntryResizeParams,FOnGetWidgetResizeParams,const TSharedRef<SWidget> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1556269"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 28 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-1556270"></a>

## SPrioritizedWrapBox::FSlot::SLATE_SLOT_BEGIN_ARGS_OneMixin

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 44 · prototype

```
SPrioritizedWrapBox::FSlot::SLATE_SLOT_BEGIN_ARGS_OneMixin(FSlot,TBasicLayoutWidgetSlot<FSlot>,TResizingWidgetSlotMixin<FSlot>)
```

[Одноимённые определения макроса](macros.md#macro-1817)

<a id="sym-1556271"></a>

## SPrioritizedWrapBox::FSlot::SLATE_ARGUMENT

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 49 · prototype

```
SPrioritizedWrapBox::FSlot::SLATE_ARGUMENT(TOptional<float>,VerticalExpansionThreshold)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1556272"></a>

## SPrioritizedWrapBox::FSlot::SLATE_ARGUMENT_DEFAULT

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 51 · prototype

```
SPrioritizedWrapBox::FSlot::SLATE_ARGUMENT_DEFAULT(bool,ExcludeIfFirstOrLast)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-1556273"></a>

## SPrioritizedWrapBox::FSlot::FSlot

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 54 · prototype

```
SLATE_SLOT_END_ARGS () SPrioritizedWrapBox::FSlot::FSlot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1556274"></a>

## SPrioritizedWrapBox::FSlot::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 57 · prototype

```
void SPrioritizedWrapBox::FSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556259)

<a id="sym-1556275"></a>

## SPrioritizedWrapBox::FSlot::RegisterAttributes

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 59 · prototype

```
void SPrioritizedWrapBox::FSlot::RegisterAttributes(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556260)

<a id="sym-1556276"></a>

## SPrioritizedWrapBox::FSlot::GetAllowWrapping

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 62 · function

```
bool SPrioritizedWrapBox::FSlot::GetAllowWrapping() const
```

Возвращает результат bAllowWrapping.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает bAllowWrapping.Get()
```

<a id="sym-1556277"></a>

## SPrioritizedWrapBox::FSlot::GetWrapPriority

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 65 · function

```
int32 SPrioritizedWrapBox::FSlot::GetWrapPriority() const
```

Возвращает результат WrapPriority.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает WrapPriority.Get()
```

<a id="sym-1556278"></a>

## SPrioritizedWrapBox::FSlot::SetWrapPriority

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 68 · function

```
void SPrioritizedWrapBox::FSlot::SetWrapPriority(int32 InPriority)
```

Передаёт управление WrapPriority.Set с аргументами *this, InPriority. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает WrapPriority.Set(*this, InPriority)
```

<a id="sym-1556279"></a>

## SPrioritizedWrapBox::FSlot::GetWrapMode

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 71 · function

```
UE::Slate::PrioritizedWrapBox::EWrapMode SPrioritizedWrapBox::FSlot::GetWrapMode() const
```

Возвращает результат WrapMode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает WrapMode.Get()
```

<a id="sym-1556280"></a>

## SPrioritizedWrapBox::FSlot::GetVerticalOverflowBehavior

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 74 · function

```
UE::Slate::PrioritizedWrapBox::EVerticalOverflowBehavior SPrioritizedWrapBox::FSlot::GetVerticalOverflowBehavior() const
```

AST · строки 74–74

```
74 Возвращает VerticalOverflowBehavior
```

<a id="sym-1556281"></a>

## SPrioritizedWrapBox::FSlot::GetVerticalExpansionThreshold

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 77 · function

```
const TOptional<float> & SPrioritizedWrapBox::FSlot::GetVerticalExpansionThreshold() const
```

Границы Ctags · строки 77–77

```
77 Возвращает VerticalExpansionThreshold
```

<a id="sym-1556282"></a>

## SPrioritizedWrapBox::FSlot::GetForceNewLine

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 83 · function

```
const bool SPrioritizedWrapBox::FSlot::GetForceNewLine() const
```

AST · строки 83–83

```
83 Возвращает bForceNewLine
```

<a id="sym-1556283"></a>

## SPrioritizedWrapBox::FSlot::GetExcludeIfFirstOrLast

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 86 · function

```
bool SPrioritizedWrapBox::FSlot::GetExcludeIfFirstOrLast() const
```

AST · строки 86–86

```
86 Возвращает bExcludeIfFirstOrLast
```

<a id="sym-1556284"></a>

## SPrioritizedWrapBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 107 · function

```
SPrioritizedWrapBox::SLATE_BEGIN_ARGS(SPrioritizedWrapBox)
```

AST · строки 107–112

```
108 Инициализирует — : _PreferredSize(100.0f) , _MinLineHeight(TOptional<float>()) , _LinePadding(0.0f) , _GroupedWrapping(false)
112 Пустое тело функции.
```

<a id="sym-1556285"></a>

## SPrioritizedWrapBox::SLATE_SLOT_ARGUMENT

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 113 · prototype

```
SPrioritizedWrapBox::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

<a id="sym-1556286"></a>

## SPrioritizedWrapBox::Slot

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 131 · function

```
FSlot::FSlotArguments SPrioritizedWrapBox::Slot()
```

AST · строки 131–134

```
133 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1556287"></a>

## SPrioritizedWrapBox::AddSlot

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 137 · prototype

```
FScopedWidgetSlotArguments SPrioritizedWrapBox::AddSlot()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556263)

<a id="sym-1556288"></a>

## SPrioritizedWrapBox::RemoveSlot

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 138 · prototype

```
int32 SPrioritizedWrapBox::RemoveSlot(const TSharedRef<SWidget> & InSlot)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556264)

<a id="sym-1556289"></a>

## SPrioritizedWrapBox::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 140 · prototype

```
void SPrioritizedWrapBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556265)

<a id="sym-1556290"></a>

## SPrioritizedWrapBox::ComputeDesiredSize

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 143 · prototype

```
FVector2D SPrioritizedWrapBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556266)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1556291"></a>

## SPrioritizedWrapBox::OnArrangeChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 147 · prototype

```
void SPrioritizedWrapBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556267)

Комментарий исходника

```
~ Begin SPanel
```

<a id="sym-1556292"></a>

## SPrioritizedWrapBox::GetChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 148 · function

```
FChildren * SPrioritizedWrapBox::GetChildren()
```

Применяет унарный оператор & к Slots и возвращает результат.

AST · строки 148–148

```
148 Возвращает &Slots
```

<a id="sym-1556293"></a>

## SPrioritizedWrapBox::GetPreferredSize

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 151 · function

```
float SPrioritizedWrapBox::GetPreferredSize() const
```

Возвращает результат PreferredSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает PreferredSize.Get()
```

<a id="sym-1556294"></a>

## SPrioritizedWrapBox::GetMinLineHeight

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 152 · function

```
TOptional<float> SPrioritizedWrapBox::GetMinLineHeight() const
```

Возвращает результат MinLineHeight.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает MinLineHeight.Get()
```

<a id="sym-1556295"></a>

## SPrioritizedWrapBox::GetLinePadding

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 153 · function

```
float SPrioritizedWrapBox::GetLinePadding() const
```

AST · строки 153–153

```
153 Возвращает LinePadding
```

<a id="sym-1556296"></a>

## SPrioritizedWrapBox::GetUseGroupedWrapping

Source/Runtime/Slate/Private/Framework/MultiBox/SPrioritizedWrapBox.h, строка 154 · function

```
bool SPrioritizedWrapBox::GetUseGroupedWrapping() const
```

AST · строки 154–154

```
154 Возвращает bGroupedWrapping
```

<a id="sym-1556297"></a>

## FToolBarButtonBlock::FToolBarButtonBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 16 · function

```
FToolBarButtonBlock::FToolBarButtonBlock(FButtonArgs ButtonArgs)
```

AST · строки 16–35

```
17 Инициализирует — : FMultiBlock(ButtonArgs.Command, ButtonArgs.CommandList, NAME_None, EMultiBlockType::ToolBarButton) , LabelOverride(ButtonArgs.LabelOverride) , ToolbarLabelOverride(ButtonArgs.ToolbarLabelOverride) , ToolTipOverride(ButtonArgs.ToolTipOverride) , IconOverride(ButtonArgs.IconOverride) , LabelVisibility() , UserInterfaceActionType( ButtonArgs.UserInterfaceActionType != EUserInterfaceActionType::None ? ButtonArgs.UserInterfaceActionType : EUserInterfaceActionType::Button ) , bIsFocusable(false) , bForceSmallIcons(false) , GetDecoratedButtonDelegate(ButtonArgs.GetDecoratedButtonDelegate)
31 Если (ButtonArgs.VisibilityOverride.IsSet())
33   Вызывает SetVisibilityOverride(ButtonArgs.VisibilityOverride)
```

<a id="sym-1556298"></a>

## FToolBarButtonBlock::FToolBarButtonBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 37 · function

```
FToolBarButtonBlock::FToolBarButtonBlock(const TSharedPtr<const FUICommandInfo> InCommand,TSharedPtr<const FUICommandList> InCommandList,const TAttribute<FText> & InLabelOverride,const TAttribute<FText> & InToolTipOverride,const TAttribute<FSlateIcon> & InIconOverride,TAttribute<FText> InToolbarLabelOverride)
```

AST · строки 37–55

```
45 Инициализирует — : FMultiBlock(InCommand, InCommandList, NAME_None, EMultiBlockType::ToolBarButton) , LabelOverride(InLabelOverride) , ToolbarLabelOverride(InToolbarLabelOverride) , ToolTipOverride(InToolTipOverride) , IconOverride(InIconOverride) , LabelVisibility() , UserInterfaceActionType(EUserInterfaceActionType::Button) , bIsFocusable(false) , bForceSmallIcons(false)
54 Пустое тело функции.
```

<a id="sym-1556299"></a>

## FToolBarButtonBlock::FToolBarButtonBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 57 · function

```
FToolBarButtonBlock::FToolBarButtonBlock(const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const TAttribute<FSlateIcon> & InIcon,const FUIAction & InUIAction,const EUserInterfaceActionType InUserInterfaceActionType,TAttribute<FText> InToolbarLabelOverride)
```

AST · строки 57–75

```
65 Инициализирует — : FMultiBlock(InUIAction) , LabelOverride(InLabel) , ToolbarLabelOverride(InToolbarLabelOverride) , ToolTipOverride(InToolTip) , IconOverride(InIcon) , LabelVisibility() , UserInterfaceActionType(InUserInterfaceActionType) , bIsFocusable(false) , bForceSmallIcons(false)
74 Пустое тело функции.
```

<a id="sym-1556300"></a>

## FToolBarButtonBlock::SetCustomMenuDelegate

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 77 · function

```
void FToolBarButtonBlock::SetCustomMenuDelegate(const FNewMenuDelegate & InCustomMenuDelegate)
```

Выполняет присваивание CustomMenuDelegate из InCustomMenuDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в CustomMenuDelegate значение InCustomMenuDelegate
```

<a id="sym-1556301"></a>

## FToolBarButtonBlock::SetCustomWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 82 · function

```
void FToolBarButtonBlock::SetCustomWidget(const TSharedPtr<SWidget> & InCustomWidget)
```

Выполняет присваивание CustomWidget из InCustomWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в CustomWidget значение InCustomWidget
```

<a id="sym-1556302"></a>

## FToolBarButtonBlock::SetOnGetMenuContent

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 87 · function

```
void FToolBarButtonBlock::SetOnGetMenuContent(const FOnGetContent & InOnGetMenuContent)
```

Выполняет присваивание OnGetMenuContent из InOnGetMenuContent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–90

```
89 Записывает в OnGetMenuContent значение InOnGetMenuContent
```

<a id="sym-1556303"></a>

## FToolBarButtonBlock::SetGetDecoratedButtonDelegate

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 92 · function

```
void FToolBarButtonBlock::SetGetDecoratedButtonDelegate(const FGetDecoratedButtonDelegate & InGetDecoratedButtonDelegate)
```

Выполняет присваивание GetDecoratedButtonDelegate из InGetDecoratedButtonDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в GetDecoratedButtonDelegate значение InGetDecoratedButtonDelegate
```

<a id="sym-1556304"></a>

## FToolBarButtonBlock::CreateMenuEntry

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 97 · function

```
void FToolBarButtonBlock::CreateMenuEntry(FMenuBuilder & MenuBuilder) const
```

AST · строки 97–126

```
100 Объявляет — TSharedPtr<const FUICommandInfo> MenuEntryAction = GetAction();
101 Объявляет — TSharedPtr<const FUICommandList> MenuEntryActionList = GetActionList();
102 Объявляет — bool bHasValidCommand = MenuEntryAction.IsValid() && MenuEntryActionList.IsValid();
103 Если (bHasValidCommand)
105   Вызывает MenuBuilder.PushCommandList(MenuEntryActionList.ToSharedRef())
108 Если ( CustomMenuDelegate.IsBound() )
110   Вызывает CustomMenuDelegate.Execute(MenuBuilder)
112 Иначе
112   Если (bHasValidCommand)
114     Вызывает MenuBuilder.AddMenuEntry(MenuEntryAction)
116   Иначе
116     Если ( LabelOverride.IsSet() )
118       Объявляет — const FUIAction& DirectAction = GetDirectActions();
119       Вызывает MenuBuilder.AddMenuEntry( LabelOverride.Get(), ToolTipOverride.Get(), IconOverride.Get(), DirectAction, NAME_None, UserInterfaceActionType)
122 Если (bHasValidCommand)
124   Вызывает MenuBuilder.PopCommandList()
```

<a id="sym-1556305"></a>

## FToolBarButtonBlock::HasIcon

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 128 · function

```
bool FToolBarButtonBlock::HasIcon() const
```

AST · строки 128–139

```
130 Объявляет — const FSlateIcon ActionIcon = GetAction().IsValid() ? GetAction()->GetIcon() : FSlateIcon();
131 Объявляет — const FSlateIcon& ActualIcon = IconOverride.IsSet() ? IconOverride.Get() : ActionIcon;
133 Если (ActualIcon.IsSet())
135   Возвращает ActualIcon.GetIcon()->GetResourceName() != NAME_None
138 Возвращает false
```

<a id="sym-1556306"></a>

## FToolBarButtonBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 146 · function

```
TSharedRef<class IMultiBlockBaseWidget> FToolBarButtonBlock::ConstructWidget() const
```

AST · строки 146–154

```
148 Возвращает SNew( SToolBarButtonBlock ) .LabelVisibility(LabelVisibility) .IsFocusable(bIsFocusable) .ForceSmallIcons(bForceSmallIcons) .TutorialHighlightName(GetTutorialHighlightName()) .Cursor(EMouseCursor::Default)
```

<a id="sym-1556307"></a>

## SToolBarButtonBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 162 · function

```
void SToolBarButtonBlock::Construct(const FArguments & InArgs)
```

AST · строки 162–168

```
164 Записывает в LabelVisibilityOverride значение InArgs._LabelVisibility
165 Записывает в bIsFocusable значение InArgs._IsFocusable
166 Записывает в bForceSmallIcons значение InArgs._ForceSmallIcons
167 Записывает в TutorialHighlightName значение InArgs._TutorialHighlightName
```

<a id="sym-1556308"></a>

## SToolBarButtonBlock::BuildMultiBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 174 · function

```
void SToolBarButtonBlock::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

AST с фрагментами · строки 174–513

```
176 Объявляет — const FToolBarStyle& ToolBarStyle = StyleSet->GetWidgetStyle<FToolBarStyle>(StyleName);
179 Если (LabelVisibilityOverride.IsSet())
181   Записывает в LabelVisibility значение LabelVisibilityOverride.GetValue()
183 Иначе
183   Если (!ToolBarStyle.bShowLabels)
186     Записывает в LabelVisibility значение EVisibility::Collapsed
188   Иначе
191     Записывает в LabelVisibility значение TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(SharedThis(this), &SToolBarButtonBlock::GetIconVisibility, false))
194 Операция — struct Local { /** Appends the key binding to the end of the provided ToolTip */ static FText AppendKeyBindingToToolTip( const TAttribute<FText> ToolTip, TWeakPtr< const FUICommandInfo> Command ) { TSharedPtr<const FUICommandInfo> CommandPtr = Command.Pin(); if( CommandPtr.IsValid() && (CommandPtr->GetFirstValidChord()->IsValidChord()) ) { FFormatNamedArguments Args; Args.Add( TEXT("ToolTipDescription"), ToolTip.Get() ); Args.Add( TEXT("Keybinding"), CommandPtr->GetInputText() ); return FText::Format( NSLOCTEXT("ToolBar", "ToolTip + Keybinding", "{ToolTipDescription} ({Keybinding})"), Args ); } else { return ToolTip.Get(); } } }
214 Объявляет — TSharedRef<const FMultiBox> MultiBox = OwnerMultiBoxWidget.Pin()->GetMultiBox();
216 Объявляет — TSharedRef<const FToolBarButtonBlock> ToolBarButtonBlock = StaticCastSharedRef<const FToolBarButtonBlock>(MultiBlock.ToSharedRef());
218 Объявляет — TSharedPtr<const FUICommandInfo> UICommand = ToolBarButtonBlock->GetAction();
221 Объявляет — TAttribute<FText> ActualLabel;
222 Если (ToolBarButtonBlock->ToolbarLabelOverride.IsSet())
224   Записывает в ActualLabel значение ToolBarButtonBlock->ToolbarLabelOverride
226 Иначе
226   Если (ToolBarButtonBlock->LabelOverride.IsSet())
228     Записывает в ActualLabel значение ToolBarButtonBlock->LabelOverride
230   Иначе
232     Записывает в ActualLabel значение UICommand.IsValid() ? UICommand->GetLabel() : FText::GetEmpty()
236 Вызывает OwnerMultiBoxWidget.Pin()->AddElement(this->AsWidget(), ActualLabel.Get(), MultiBlock->GetSearchable())
238 Объявляет — TAttribute<FText> ActualToolTip;
239 Если (ToolBarButtonBlock->ToolTipOverride.IsSet())
241   Записывает в ActualToolTip значение ToolBarButtonBlock->ToolTipOverride
243 Иначе
245   Записывает в ActualToolTip значение UICommand.IsValid() ? UICommand->GetDescription() : FText::GetEmpty()
249 Объявляет — TSharedRef<SLayeredImage> IconWidget = SNew(SLayeredImage) .ColorAndOpacity(this, &SToolBarButtonBlock::GetIconForegroundColor) .Visibility(EVisibility::HitTestInvisible) .Image(this, &SToolBarButtonBlock::GetIconBrush);
255 Вызывает IconWidget->AddLayer(TAttribute<const FSlateBrush*>(this, &SToolBarButtonBlock::GetOverlayIconBrush))
256 Объявляет — const bool bIsSlimHorizontalUniformToolBar = MultiBox->GetType() == EMultiBoxType::SlimHorizontalUniformToolBar;
257 Объявляет — const bool bIsSlimWrappingToolBar = MultiBox->GetType() == EMultiBoxType::SlimWrappingToolBar;
259 Объявляет — const TSharedRef<STextBlock> TextBlock = SNew(STextBlock) // Collapse empty labels to prevent them from taking up visible space. .Visibility_Lambda( [WeakBlock = SharedThis(this).ToWeakPtr(), ActualLabel]() -> EVisibility { // Check first if the label is empty, and if so collapse it. if (ActualLabel.IsSet() && ActualLabel.Get().IsEmpty()) { return EVisibility::Collapsed; } // Only now check the set override. else if (TSharedPtr<SToolBarButtonBlock> Block = WeakBlock.Pin()) { return Block->LabelVisibility.Get(); } else { return EVisibility::Visible; } } ) .Text(ActualLabel) .TextStyle(&ToolBarStyle.LabelStyle);
285 Объявляет — TSharedRef<SWidget> ButtonContent = SNullWidget::NullWidget;
287 Если (ToolBarButtonBlock->CustomWidget)
289   Записывает в ButtonContent значение ToolBarButtonBlock->CustomWidget.ToSharedRef()
291 Иначе
291   Если (MultiBox->GetType() == EMultiBoxType::SlimHorizontalToolBar || bIsSlimHorizontalUniformToolBar || bIsSlimWrappingToolBar)
295     Объявляет — const FVector2f IconSize = ToolBarStyle.IconSize;
297     Если (bIsSlimHorizontalUniformToolBar)
299       Вызывает TextBlock->SetOverflowPolicy(ETextOverflowPolicy::Ellipsis)
300       Вызывает TextBlock->SetVisibility(EVisibility::Visible)
303     Вызывает IconWidget->SetDesiredSizeOverride(FVector2D(IconSize))
304     Записывает в ButtonContent значение SNew(SHorizontalBox) .AddMetaData<FTagMetaData>(FTagMetaData(TutorialHighlightName)) + SHorizontalBox::Slot() .AutoWidth() .Padding(ToolBarStyle.IconPadding) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ IconWidget ] // Label text + (bIsSlimHorizontalUniformToolBar ? SHorizontalBox::Slot() .Padding(ToolBarStyle.LabelPadding) .VAlign(VAlign_Center) : SHorizontalBox::Slot() .AutoWidth() .Padding(ToolBarStyle.LabelPadding) .VAlign(VAlign_Center)) .MaxWidth(ToolBarStyle.ButtonTextMaxWidth) .MinWidth(ToolBarStyle.ButtonTextMinWidth) [ TextBlock ]
328   Иначе
330     Объявляет — const FMargin IconPadding = !LabelVisibility.IsSet() ? ToolBarStyle.IconPadding : (LabelVisibility.Get() == EVisibility::Collapsed ? ToolBarStyle.IconPadding : ToolBarStyle.IconPaddingWithVisibleLabel);
334     Объявляет — TAttribute<FMargin> IconPaddingAttribute = TAttribute<FMargin>::Create( TAttribute<FMargin>::FGetter::CreateLambda( [TextBlock, InitialPadding = IconPadding]() -> FMargin { FMargin IconPaddingValue = InitialPadding; // Icon Padding may use a bottom value appropriate for label separation, rather than for the button bounds, // so if the label is empty, we instead use the top padding which will be more appropriate for the button bounds. if (TextBlock->GetText().IsEmpty()) { IconPaddingValue.Bottom = InitialPadding.Top; } return IconPaddingValue; }));
350     Объявляет — const TSharedRef<SVerticalBox> ContentVBox = SNew(SVerticalBox) // Icon image + SVerticalBox::Slot() .AutoHeight() .Padding(IconPaddingAttribute) .HAlign(HAlign_Center) // Center the icon horizontally, so that large labels don't stretch out the artwork [ IconWidget ] // Label text + SVerticalBox::Slot() .AutoHeight() .Padding(ToolBarStyle.LabelPadding) .HAlign(HAlign_Center) // Center the label text horizontally [ TextBlock ];
369     Записывает в ButtonContent значение SNew(SHorizontalBox) .AddMetaData<FTagMetaData>(FTagMetaData(TutorialHighlightName)) + ( MultiBox->GetType() == EMultiBoxType::VerticalToolBar ? SHorizontalBox::Slot() .MaxWidth(ToolBarStyle.ButtonContentMaxWidth) .SizeParam(FStretch()) .VAlign(VAlign_Center) : SHorizontalBox::Slot() .FillWidth(ToolBarStyle.ButtonContentFillWidth) .VAlign(VAlign_Center)) [ ContentVBox ]
385 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EMultiBlockLocation::Type BlockLocation = GetMultiBlockLocation();
387 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // What type of UI should we create for this block? TWeakPtr<const FUICommandInfo> Action = ToolBarButtonBlock->GetAction();
391 Объявляет — EUserInterfaceActionType UserInterfaceType = ToolBarButtonBlock->UserInterfaceActionType;
392 Если ( Action.IsValid() )
395   Записывает в UserInterfaceType значение Action.Pin()->GetUserInterfaceType()
398 Если ( UserInterfaceType == EUserInterfaceActionType::Button )
400   Объявляет — FName BlockStyle = EMultiBlockLocation::ToName(ISlateStyle::Join( StyleName, ".Button" ), BlockLocation);
401   Объявляет — const FButtonStyle* ToolbarButtonStyle = BlockLocation == EMultiBlockLocation::None ? &ToolBarStyle.ButtonStyle : &StyleSet->GetWidgetStyle<FButtonStyle>(BlockStyle);
403   Если (OptionsBlockWidget.IsValid())
405     Записывает в ToolbarButtonStyle значение &ToolBarStyle.SettingsButtonStyle
408   Операция — ChildSlot [ // Create a button SNew(SButton) .ContentPadding(0.f) .ButtonStyle(ToolbarButtonStyle) .IsEnabled(this, &SToolBarButtonBlock::IsEnabled) .OnClicked(this, &SToolBarButtonBlock::OnClicked) .ToolTip(FMultiBoxSettings::ToolTipConstructor.Execute(ActualToolTip, nullptr, Action.Pin(), /*ShowActionShortcut=*/ true)) .IsFocusable(bIsFocusable) [ ButtonContent ] ]
423 Иначе
423   Если ( ensure( UserInterfaceType == EUserInterfaceActionType::ToggleButton || UserInterfaceType == EUserInterfaceActionType::RadioButton ) )
425     Объявляет — FName BlockStyle = EMultiBlockLocation::ToName(ISlateStyle::Join( StyleName, ".ToggleButton" ), BlockLocation);
427     Объявляет — const FCheckBoxStyle* CheckStyle = BlockLocation == EMultiBlockLocation::None ? &ToolBarStyle.ToggleButton : &StyleSet->GetWidgetStyle<FCheckBoxStyle>(BlockStyle);
429     Если (OptionsBlockWidget.IsValid())
431       Записывает в CheckStyle значение &ToolBarStyle.SettingsToggleButton
434     Объявляет — const TSharedPtr<SWidget> CheckBox = SNew(SCheckBox) // Use the tool bar style for this check box .Style(CheckStyle) .CheckBoxContentUsesAutoWidth(false) .IsFocusable(bIsFocusable) .ToolTip( FMultiBoxSettings::ToolTipConstructor.Execute( ActualToolTip, nullptr, Action.Pin(), /*ShowActionShortcut=*/ true)) .OnCheckStateChanged(this, &SToolBarButtonBlock::OnCheckStateChanged ) .OnGetMenuContent( ToolBarButtonBlock->OnGetMenuContent ) .IsChecked(this, &SToolBarButtonBlock::GetCheckState) .IsEnabled(this, &SToolBarButtonBlock::IsEnabled) [ ButtonContent ];
448     Объявляет — TSharedRef<SWidget> CheckBoxWidget = CheckBox.ToSharedRef();
450     Если (!ToolBarButtonBlock->BorderBrushName.Get().IsNone())
452       Объявляет — const FSlateBrush* Brush = FAppStyle::GetBrush(ToolBarButtonBlock->BorderBrushName.Get());
453       Записывает в CheckBoxWidget значение SNew(SBorder) .BorderImage(Brush) .Padding(2.f) [ CheckBox.ToSharedRef() ]
462     Если ( ToolBarButtonBlock->GetDecoratedButtonDelegate.IsBound() )
464       Записывает в CheckBoxWidget значение ToolBarButtonBlock->GetDecoratedButtonDelegate.Execute( CheckBoxWidget )
467     Операция — ChildSlot [ CheckBoxWidget ]
473 Если (OptionsBlockWidget.IsValid())
475   Операция — ChildSlot .Padding(ToolBarStyle.ComboButtonPadding.Left, 0.0f, ToolBarStyle.ComboButtonPadding.Right, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ButtonBorder, SBorder) .Padding(0) .BorderImage(this, &SToolBarButtonBlock::GetOptionsBlockLeftBrush) .VAlign(VAlign_Center) [ ChildSlot.GetWidget() ] ] + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(OptionsBorder, SBorder) .Padding(0) .BorderImage(this, &SToolBarButtonBlock::GetOptionsBlockRightBrush) .VAlign(VAlign_Center) [ OptionsBlockWidget.ToSharedRef() ] ] ]
504 Иначе
508   Вызывает ChildSlot.Padding(EMultiBlockLocation::ToHorizontalMargin(MultiBox->GetType(), BlockLocation, ToolBarStyle.ButtonPadding))
512 Вызывает SetVisibility(TAttribute<EVisibility>(this, &SToolBarButtonBlock::GetBlockVisibility))
```

<a id="sym-1556309"></a>

## SToolBarButtonBlock::BuildMultiBlockWidget::Local::AppendKeyBindingToToolTip

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 197 · function

```
FText SToolBarButtonBlock::BuildMultiBlockWidget::Local::AppendKeyBindingToToolTip(const TAttribute<FText> ToolTip,TWeakPtr<const FUICommandInfo> Command)
```

AST · строки 197–211

```
199 Объявляет — TSharedPtr<const FUICommandInfo> CommandPtr = Command.Pin();
200 Если ( CommandPtr.IsValid() && (CommandPtr->GetFirstValidChord()->IsValidChord()) )
202   Объявляет — FFormatNamedArguments Args;
203   Вызывает Args.Add( TEXT("ToolTipDescription"), ToolTip.Get() )
204   Вызывает Args.Add( TEXT("Keybinding"), CommandPtr->GetInputText() )
205   Возвращает FText::Format( NSLOCTEXT("ToolBar", "ToolTip + Keybinding", "{ToolTipDescription} ({Keybinding})"), Args )
207 Иначе
209   Возвращает ToolTip.Get()
```

<a id="sym-1556310"></a>

## SToolBarButtonBlock::BuildMultiBlockWidget::__anonfdf28e480102

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 264 · function

```
EVisibility SToolBarButtonBlock::BuildMultiBlockWidget::__anonfdf28e480102()
```

Лямбда AST · строки 264–279

```
263 Захват лямбды — [WeakBlock = SharedThis(this).ToWeakPtr(), ActualLabel]
266 Если (ActualLabel.IsSet() && ActualLabel.Get().IsEmpty())
268   Возвращает EVisibility::Collapsed
271 Иначе
271   Если (TSharedPtr<SToolBarButtonBlock> Block = WeakBlock.Pin())
273     Возвращает Block->LabelVisibility.Get()
275   Иначе
277     Возвращает EVisibility::Visible
```

<a id="sym-1556311"></a>

## SToolBarButtonBlock::BuildMultiBlockWidget::__anonfdf28e480202

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 337 · function

```
FMargin SToolBarButtonBlock::BuildMultiBlockWidget::__anonfdf28e480202()
```

Лямбда AST · строки 337–348

```
336 Захват лямбды — [TextBlock, InitialPadding = IconPadding]
338 Объявляет — FMargin IconPaddingValue = InitialPadding;
342 Если (TextBlock->GetText().IsEmpty())
344   Записывает в IconPaddingValue.Bottom значение InitialPadding.Top
347 Возвращает IconPaddingValue
```

<a id="sym-1556312"></a>

## FToolBarButtonBlock::GetIsFocusable

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 515 · function

```
bool FToolBarButtonBlock::GetIsFocusable() const
```

AST · строки 515–518

```
517 Возвращает bIsFocusable
```

<a id="sym-1556313"></a>

## SToolBarButtonBlock::OnClicked

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 524 · function

```
FReply SToolBarButtonBlock::OnClicked()
```

AST · строки 524–551

```
527 Объявляет — TSharedPtr< const FUICommandList > ActionList = MultiBlock->GetActionList();
528 Объявляет — TSharedPtr< const FUICommandInfo > Action = MultiBlock->GetAction();
529 Объявляет — const FUIAction& DirectActions = MultiBlock->GetDirectActions();
531 Если ( ActionList.IsValid() && Action.IsValid() )
533   Вызывает ActionList->ExecuteAction( Action.ToSharedRef() )
535 Иначе
538   Вызывает MultiBlock->GetDirectActions().Execute()
541 Объявляет — TSharedRef< const FMultiBox > MultiBox( OwnerMultiBoxWidget.Pin()->GetMultiBox() );
544 Объявляет — const bool ClosingMenu = MultiBox->ShouldCloseWindowAfterMenuSelection();
545 Если ( ClosingMenu )
547   Вызывает FSlateApplication::Get().DismissMenuByWidget(AsShared())
550 Возвращает FReply::Handled()
```

<a id="sym-1556314"></a>

## SToolBarButtonBlock::OnCheckStateChanged

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 558 · function

```
void SToolBarButtonBlock::OnCheckStateChanged(const ECheckBoxState NewCheckedState)
```

Передаёт управление OnClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 558–561

```
560 Вызывает OnClicked()
```

<a id="sym-1556315"></a>

## SToolBarButtonBlock::GetCheckState

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 568 · function

```
ECheckBoxState SToolBarButtonBlock::GetCheckState() const
```

AST · строки 568–586

```
570 Объявляет — TSharedPtr<const FUICommandList> ActionList = MultiBlock->GetActionList();
571 Объявляет — TSharedPtr<const FUICommandInfo> Action = MultiBlock->GetAction();
572 Объявляет — const FUIAction& DirectActions = MultiBlock->GetDirectActions();
574 Объявляет — ECheckBoxState CheckState = ECheckBoxState::Unchecked;
575 Если ( ActionList.IsValid() && Action.IsValid() )
577   Записывает в CheckState значение ActionList->GetCheckState( Action.ToSharedRef() )
579 Иначе
582   Записывает в CheckState значение DirectActions.GetCheckState()
585 Возвращает CheckState
```

<a id="sym-1556316"></a>

## SToolBarButtonBlock::IsEnabled

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 593 · function

```
bool SToolBarButtonBlock::IsEnabled() const
```

AST · строки 593–611

```
595 Объявляет — TSharedPtr< const FUICommandList > ActionList = MultiBlock->GetActionList();
596 Объявляет — TSharedPtr< const FUICommandInfo > Action = MultiBlock->GetAction();
597 Объявляет — const FUIAction& DirectActions = MultiBlock->GetDirectActions();
599 Объявляет — bool bEnabled = true;
600 Если ( ActionList.IsValid() && Action.IsValid() )
602   Записывает в bEnabled значение ActionList->CanExecuteAction( Action.ToSharedRef() )
604 Иначе
607   Записывает в bEnabled значение DirectActions.CanExecute()
610 Возвращает bEnabled
```

<a id="sym-1556317"></a>

## SToolBarButtonBlock::GetBlockVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 619 · function

```
EVisibility SToolBarButtonBlock::GetBlockVisibility() const
```

AST · строки 619–644

```
623 Если (MultiBlock->GetVisibilityOverride().IsSet())
625   Объявляет — const EVisibility OverrideVisibility = MultiBlock->GetVisibilityOverride().Get();
626   Если (OverrideVisibility != EVisibility::Visible)
628     Возвращает OverrideVisibility
632 Объявляет — TSharedPtr<const FUICommandList> ActionList = MultiBlock->GetActionList();
633 Объявляет — const FUIAction& DirectActions = MultiBlock->GetDirectActions();
634 Если ( ActionList.IsValid() )
636   Возвращает ActionList->GetVisibility( MultiBlock->GetAction().ToSharedRef() )
638 Иначе
638   Если (DirectActions.IsActionVisibleDelegate.IsBound())
640     Возвращает DirectActions.IsActionVisibleDelegate.Execute() ? EVisibility::Visible : EVisibility::Collapsed
643 Возвращает EVisibility::Visible
```

<a id="sym-1556318"></a>

## SToolBarButtonBlock::GetIconVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 646 · function

```
EVisibility SToolBarButtonBlock::GetIconVisibility(bool bIsASmallIcon) const
```

AST · строки 646–649

```
648 Возвращает ((bForceSmallIcons || FMultiBoxSettings::UseSmallToolBarIcons.Get()) ^ bIsASmallIcon) ? EVisibility::Collapsed : EVisibility::HitTestInvisible
```

<a id="sym-1556319"></a>

## SToolBarButtonBlock::GetIconBrush

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 651 · function

```
const FSlateBrush * SToolBarButtonBlock::GetIconBrush() const
```

AST · строки 651–654

```
653 Возвращает bForceSmallIcons || FMultiBoxSettings::UseSmallToolBarIcons.Get() ? GetSmallIconBrush() : GetNormalIconBrush()
```

<a id="sym-1556320"></a>

## SToolBarButtonBlock::GetOverlayIconBrush

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 656 · function

```
const FSlateBrush * SToolBarButtonBlock::GetOverlayIconBrush() const
```

AST · строки 656–669

```
658 Объявляет — TSharedRef<const FToolBarButtonBlock> ToolBarButtonBlock = StaticCastSharedRef<const FToolBarButtonBlock >(MultiBlock.ToSharedRef());
660 Объявляет — const FSlateIcon ActionIcon = ToolBarButtonBlock->GetAction().IsValid() ? ToolBarButtonBlock->GetAction()->GetIcon() : FSlateIcon();
661 Объявляет — const FSlateIcon& ActualIcon = ToolBarButtonBlock->IconOverride.IsSet() ? ToolBarButtonBlock->IconOverride.Get() : ActionIcon;
663 Если (ActualIcon.IsSet())
665   Возвращает ActualIcon.GetOverlayIcon()
668 Возвращает nullptr
```

<a id="sym-1556321"></a>

## SToolBarButtonBlock::GetNormalIconBrush

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 671 · function

```
const FSlateBrush * SToolBarButtonBlock::GetNormalIconBrush() const
```

AST · строки 671–692

```
673 Объявляет — TSharedRef<const FToolBarButtonBlock> ToolBarButtonBlock = StaticCastSharedRef<const FToolBarButtonBlock >(MultiBlock.ToSharedRef());
675 Объявляет — const FSlateIcon ActionIcon = ToolBarButtonBlock->GetAction().IsValid() ? ToolBarButtonBlock->GetAction()->GetIcon() : FSlateIcon();
676 Объявляет — const FSlateIcon& ActualIcon = ToolBarButtonBlock->IconOverride.IsSet() ? ToolBarButtonBlock->IconOverride.Get() : ActionIcon;
678 Если (ActualIcon.IsSet())
680   Возвращает ActualIcon.GetIcon()
682 Иначе
684   Вызывает check(OwnerMultiBoxWidget.IsValid())
686   Объявляет — TSharedPtr<SMultiBoxWidget> MultiBoxWidget = OwnerMultiBoxWidget.Pin();
687   Объявляет — const ISlateStyle* const StyleSet = MultiBoxWidget->GetStyleSet();
689   Объявляет — static const FName IconName("MultiBox.GenericToolBarIcon");
690   Возвращает StyleSet->GetBrush(IconName)
```

<a id="sym-1556322"></a>

## SToolBarButtonBlock::GetSmallIconBrush

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 694 · function

```
const FSlateBrush * SToolBarButtonBlock::GetSmallIconBrush() const
```

AST · строки 694–715

```
696 Объявляет — TSharedRef< const FToolBarButtonBlock > ToolBarButtonBlock = StaticCastSharedRef< const FToolBarButtonBlock >( MultiBlock.ToSharedRef() );
698 Объявляет — const FSlateIcon ActionIcon = ToolBarButtonBlock->GetAction().IsValid() ? ToolBarButtonBlock->GetAction()->GetIcon() : FSlateIcon();
699 Объявляет — const FSlateIcon& ActualIcon = ToolBarButtonBlock->IconOverride.IsSet() ? ToolBarButtonBlock->IconOverride.Get() : ActionIcon;
701 Если ( ActualIcon.IsSet() )
703   Возвращает ActualIcon.GetSmallIcon()
705 Иначе
707   Вызывает check( OwnerMultiBoxWidget.IsValid() )
709   Объявляет — TSharedPtr<SMultiBoxWidget> MultiBoxWidget = OwnerMultiBoxWidget.Pin();
710   Объявляет — const ISlateStyle* const StyleSet = MultiBoxWidget->GetStyleSet();
712   Объявляет — static const FName IconName("MultiBox.GenericToolBarIcon.Small" );
713   Возвращает StyleSet->GetBrush(IconName)
```

<a id="sym-1556323"></a>

## SToolBarButtonBlock::GetIconForegroundColor

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 717 · function

```
FSlateColor SToolBarButtonBlock::GetIconForegroundColor() const
```

AST · строки 717–727

```
720 Объявляет — const FSlateBrush* Brush = GetIconBrush();
721 Если (Brush && Brush->TintColor != FLinearColor::White)
723   Возвращает FLinearColor::White
726 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1556324"></a>

## SToolBarButtonBlock::GetOptionsBlockLeftBrush

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 729 · function

```
const FSlateBrush * SToolBarButtonBlock::GetOptionsBlockLeftBrush() const
```

AST · строки 729–750

```
731 Объявляет — static const FName ToggledLeft("ToolbarSettingsRegion.LeftToggle");
733 Если (ButtonBorder->IsHovered())
735   Объявляет — static const FName LeftHover("ToolbarSettingsRegion.LeftHover");
736   Объявляет — static const FName ToggledLeftHover("ToolbarSettingsRegion.LeftToggleHover");
738   Возвращает GetCheckState() == ECheckBoxState::Checked ? FAppStyle::Get().GetBrush(ToggledLeftHover) : FAppStyle::Get().GetBrush(LeftHover)
740 Иначе
740   Если (OptionsBorder->IsHovered())
742     Объявляет — static const FName Left("ToolbarSettingsRegion.Left");
743     Возвращает GetCheckState() == ECheckBoxState::Checked ? FAppStyle::Get().GetBrush(ToggledLeft) : FAppStyle::Get().GetBrush(Left)
745   Иначе
747     Возвращает GetCheckState() == ECheckBoxState::Checked ? FAppStyle::Get().GetBrush(ToggledLeft) : FStyleDefaults::GetNoBrush()
```

<a id="sym-1556325"></a>

## SToolBarButtonBlock::GetOptionsBlockRightBrush

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 752 · function

```
const FSlateBrush * SToolBarButtonBlock::GetOptionsBlockRightBrush() const
```

AST · строки 752–768

```
754 Если (OptionsBorder->IsHovered())
756   Объявляет — static const FName RightHover("ToolbarSettingsRegion.RightHover");
757   Возвращает FAppStyle::Get().GetBrush(RightHover)
759 Иначе
759   Если (ButtonBorder->IsHovered() || GetCheckState() == ECheckBoxState::Checked)
761     Объявляет — static const FName Right("ToolbarSettingsRegion.Right");
762     Возвращает FAppStyle::Get().GetBrush(Right)
764   Иначе
766     Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-1556326"></a>

## SToolBarButtonBlock::GetOptionsSeparatorVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarButtonBlock.cpp, строка 770 · function

```
EVisibility SToolBarButtonBlock::GetOptionsSeparatorVisibility() const
```

AST · строки 770–773

```
772 Возвращает IsHovered() ? EVisibility::HitTestInvisible : EVisibility::Hidden
```

<a id="sym-1556327"></a>

## FToolBarComboButtonBlock::FToolBarComboButtonBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 18 · function

```
FToolBarComboButtonBlock::FToolBarComboButtonBlock(const FUIAction & InAction,const FOnGetContent & InMenuContentGenerator,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const TAttribute<FSlateIcon> & InIcon,bool bInSimpleComboBox,TAttribute<FText> InToolbarLabelOverride,TAttribute<EMenuPlacement> InPlacementOverride,const EUserInterfaceActionType InUserInterfaceActionType)
```

AST · строки 18–41

```
29 Инициализирует — : FMultiBlock(InAction, NAME_None, EMultiBlockType::ToolBarComboButton) , MenuContentGenerator(InMenuContentGenerator) , Label(InLabel) , ToolbarLabelOverride(InToolbarLabelOverride) , ToolTip(InToolTip) , Icon(InIcon) , PlacementOverride(InPlacementOverride) , LabelVisibility() , UserInterfaceActionType(InUserInterfaceActionType) , bSimpleComboBox(bInSimpleComboBox) , bForceSmallIcons(false)
40 Пустое тело функции.
```

<a id="sym-1556328"></a>

## FToolBarComboButtonBlock::CreateMenuEntry

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 43 · function

```
void FToolBarComboButtonBlock::CreateMenuEntry(FMenuBuilder & MenuBuilder) const
```

AST · строки 43–52

```
45 Объявляет — FText EntryLabel = Label.Get();
46 Если ( EntryLabel.IsEmpty() )
48   Записывает в EntryLabel значение NSLOCTEXT("ToolBar", "CustomControlLabel", "Custom Control")
51 Вызывает MenuBuilder.AddWrapperSubMenu(EntryLabel, ToolTip.Get(), MenuContentGenerator, Icon.Get(), GetDirectActions())
```

<a id="sym-1556329"></a>

## FToolBarComboButtonBlock::HasIcon

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 54 · function

```
bool FToolBarComboButtonBlock::HasIcon() const
```

AST · строки 54–58

```
56 Объявляет — const FSlateIcon& ActualIcon = Icon.Get();
57 Возвращает ActualIcon.GetIcon()->GetResourceName() != NAME_None
```

<a id="sym-1556330"></a>

## FToolBarComboButtonBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 60 · function

```
TSharedRef<class IMultiBlockBaseWidget> FToolBarComboButtonBlock::ConstructWidget() const
```

AST · строки 60–67

```
62 Возвращает SNew( SToolBarComboButtonBlock ) .LabelVisibility( LabelVisibility.IsSet() ? LabelVisibility.GetValue() : TOptional< EVisibility >() ) .Icon(Icon) .ForceSmallIcons( bForceSmallIcons ) .Cursor( EMouseCursor::Default )
```

<a id="sym-1556331"></a>

## SToolBarComboButtonBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 69 · function

```
void SToolBarComboButtonBlock::Construct(const FArguments & InArgs)
```

AST · строки 69–74

```
71 Записывает в LabelVisibilityOverride значение InArgs._LabelVisibility
72 Записывает в Icon значение InArgs._Icon
73 Записывает в bForceSmallIcons значение InArgs._ForceSmallIcons
```

<a id="sym-1556332"></a>

## SToolBarComboButtonBlock::BuildMultiBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 76 · function

```
void SToolBarComboButtonBlock::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

AST с фрагментами · строки 76–391

```
78 Объявляет — TSharedRef< const FMultiBox > MultiBox( OwnerMultiBoxWidget.Pin()->GetMultiBox() );
80 Объявляет — TSharedRef< const FToolBarComboButtonBlock > ToolBarComboButtonBlock = StaticCastSharedRef< const FToolBarComboButtonBlock >( MultiBlock.ToSharedRef() );
82 Объявляет — TSharedPtr<const FUICommandInfo> UICommand = ToolBarComboButtonBlock->GetAction();
84 Объявляет — TAttribute<FText> Label;
86 Объявляет — const FToolBarStyle& ToolBarStyle = StyleSet->GetWidgetStyle<FToolBarStyle>(StyleName);
89 Объявляет — TAttribute<EVisibility> LabelVisibility;
90 Если (LabelVisibilityOverride.IsSet())
92   Записывает в LabelVisibility значение LabelVisibilityOverride.GetValue()
94 Иначе
94   Если (!ToolBarStyle.bShowLabels)
97     Записывает в LabelVisibility значение EVisibility::Collapsed
99   Иначе
101     Записывает в LabelVisibility значение TAttribute< EVisibility >::Create(TAttribute< EVisibility >::FGetter::CreateSP(SharedThis(this), &SToolBarComboButtonBlock::GetIconVisibility, false))
104 Объявляет — TSharedRef<SWidget> IconWidget = SNullWidget::NullWidget;
105 Если (!ToolBarComboButtonBlock->bSimpleComboBox)
107   Если (Icon.IsSet())
109     Объявляет — TSharedRef<SLayeredImage> ActualIconWidget = SNew(SLayeredImage) .ColorAndOpacity(this, &SToolBarComboButtonBlock::GetIconForegroundColor) .Image(this, &SToolBarComboButtonBlock::GetIconBrush);
114     Вызывает ActualIconWidget->AddLayer(TAttribute<const FSlateBrush*>(this, &SToolBarComboButtonBlock::GetOverlayIconBrush))
116     Если (MultiBox->GetType() == EMultiBoxType::SlimHorizontalToolBar || MultiBox->GetType() == EMultiBoxType::SlimHorizontalUniformToolBar || MultiBox->GetType() == EMultiBoxType::SlimWrappingToolBar)
120       Объявляет — const FVector2f IconSize = ToolBarStyle.IconSize;
122       Записывает в IconWidget значение SNew(SBox).WidthOverride(IconSize.X).HeightOverride(IconSize.Y)[ActualIconWidget]
124     Иначе
126       Записывает в IconWidget значение ActualIconWidget
130   Если (ToolBarComboButtonBlock->ToolbarLabelOverride.IsSet())
132     Записывает в Label значение ToolBarComboButtonBlock->ToolbarLabelOverride
134   Иначе
136     Записывает в Label значение ToolBarComboButtonBlock->Label
141 Вызывает OwnerMultiBoxWidget.Pin()->AddElement(this->AsWidget(), Label.Get(), MultiBlock->GetSearchable())
144 Объявляет — FName TagName;
145 Если (ToolBarComboButtonBlock->GetTutorialHighlightName() == NAME_None)
147   Записывает в TagName значение *FString::Printf(TEXT("ToolbarComboButton,%s,0"), *Label.Get().ToString())
149 Иначе
151   Записывает в TagName значение ToolBarComboButtonBlock->GetTutorialHighlightName()
157 Объявляет — const bool bIsSplitButton = HasAction();
160 Объявляет — const bool bHasCustomWidget = ToolBarComboButtonBlock->CustomWidget.IsValid();
163 Объявляет — const bool bIsSplitButtonOrHasCustomWidget = bIsSplitButton || bHasCustomWidget;
166 Объявляет — TSharedRef<SWidget> ButtonContent = SNullWidget::NullWidget;
167 Если (!bIsSplitButton && bHasCustomWidget)
170   Записывает в ButtonContent значение ToolBarComboButtonBlock->CustomWidget.ToSharedRef()
172 Иначе
172   Если (MultiBox->GetType() == EMultiBoxType::SlimHorizontalToolBar || MultiBox->GetType() == EMultiBoxType::SlimHorizontalUniformToolBar || MultiBox->GetType() == EMultiBoxType::SlimWrappingToolBar)
176     Если (bIsSplitButton && Label.Get().IsEmpty())
179       Записывает в ButtonContent значение SNullWidget::NullWidget
181     Иначе
184       Записывает в ButtonContent значение SNew(SHorizontalBox) // Icon image + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ // A split button or custom widget will have the icon or content handled in its own widget bIsSplitButtonOrHasCustomWidget ? SNullWidget::NullWidget : IconWidget ] // Label text + SHorizontalBox::Slot() .AutoWidth() .MinWidth(ToolBarStyle.ComboContentMinWidth) .MaxWidth(ToolBarStyle.ComboContentMaxWidth) .Padding(TAttribute<FMargin>::CreateLambda( [bIsSplitButtonOrHasCustomWidget, Label, ToolBarStyle]() -> FMargin { return bIsSplitButtonOrHasCustomWidget || Label.Get().IsEmpty() ? FMargin(0) : ToolBarStyle.LabelPadding; } )) .HAlign(ToolBarStyle.ComboContentHorizontalAlignment) .VAlign(VAlign_Center) // Center the label text horizontally [ SNew(STextBlock) .Visibility(ToolBarComboButtonBlock->bSimpleComboBox ? EVisibility::Collapsed : LabelVisibility) .Text(Label) // Smaller font for tool tip labels .TextStyle(&ToolBarStyle.LabelStyle) ]
218   Иначе
221     Записывает в ButtonContent значение SNew(SVerticalBox) // Icon image + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) // Center the icon horizontally, so that large labels don't stretch out the artwork [ IconWidget ] // Label text + SVerticalBox::Slot() .AutoHeight() .Padding(TAttribute<FMargin>::CreateLambda( [Label, ToolBarStyle]() -> FMargin { return Label.Get().IsEmpty() ? FMargin(0) : ToolBarStyle.LabelPadding; } )) .HAlign(HAlign_Center) // Center the label text horizontally [ SNew(STextBlock) .Visibility(LabelVisibility) .Text(Label) .TextStyle(&ToolBarStyle.LabelStyle) ]
249 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EMultiBlockLocation::Type BlockLocation = GetMultiBlockLocation();
251 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FName BlockStyle = EMultiBlockLocation::ToName(ISlateStyle::Join(StyleName, ".Button"), BlockLocation);
253 Объявляет — const FButtonStyle* ButtonStyle = BlockLocation == EMultiBlockLocation::None ? &ToolBarStyle.ButtonStyle : &StyleSet->GetWidgetStyle<FButtonStyle>(BlockStyle);
254 Объявляет — const FComboButtonStyle* ComboStyle = &ToolBarStyle.ComboButtonStyle;
255 Если (ToolBarComboButtonBlock->bSimpleComboBox)
257   Записывает в ComboStyle значение &ToolBarStyle.SettingsComboButton
258   Записывает в ButtonStyle значение &ComboStyle->ButtonStyle
261 Записывает в OpenForegroundColor значение ButtonStyle->HoveredForeground
262 Записывает в BlockHovered значение &ToolBarStyle.BlockHovered
264 Объявляет — TAttribute<FText> ActualToolTip;
265 Если (ToolBarComboButtonBlock->ToolTip.IsSet())
267   Записывает в ActualToolTip значение ToolBarComboButtonBlock->ToolTip
269 Иначе
271   Записывает в ActualToolTip значение UICommand.IsValid() ? UICommand->GetDescription() : FText::GetEmpty()
274 Объявляет — EUserInterfaceActionType UserInterfaceType = ToolBarComboButtonBlock->UserInterfaceActionType;
275 Если (UICommand.IsValid())
278   Записывает в UserInterfaceType значение UICommand->GetUserInterfaceType()
281 Объявляет — const FCheckBoxStyle* CheckStyle = GetCheckBoxStyle(StyleSet, StyleName, bIsSplitButton);
283 Записывает в LeftHandSideWidget значение SNullWidget::NullWidget
285 Если (bIsSplitButton)
287   Объявляет — TSharedRef<SWidget> SplitButtonContent = SNullWidget::NullWidget;
288   Если (bHasCustomWidget)
291     Записывает в SplitButtonContent значение ToolBarComboButtonBlock->CustomWidget.ToSharedRef()
293   Иначе
295     Записывает в SplitButtonContent значение SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ IconWidget ]
304   Если (UserInterfaceType == EUserInterfaceActionType::Button)
308     Записывает в ComboStyle значение &ToolBarStyle.SettingsComboButton
309     Записывает в ButtonStyle значение &ComboStyle->ButtonStyle
311   Иначе
314     Записывает в ComboStyle значение &StyleSet->GetWidgetStyle<FComboButtonStyle>(StyleName, ".SplitComboButton", ComboStyle)
315     Записывает в ButtonStyle значение &ComboStyle->ButtonStyle
319   Операция — SAssignNew(LeftHandSideWidget, SCheckBox) .Style(CheckStyle) .CheckBoxContentUsesAutoWidth(false) .OnCheckStateChanged(this, &SToolBarComboButtonBlock::OnCheckStateChanged) .OnGetMenuContent(this, &SToolBarComboButtonBlock::OnGetMenuContent) .IsChecked(this, &SToolBarComboButtonBlock::GetCheckState) .IsEnabled(this, &SToolBarComboButtonBlock::IsEnabled) [ SplitButtonContent ]
331 Иначе
331   Если (HasCheckedState())
335     Записывает в CheckBoxStyle значение CheckStyle
339 Операция — ChildSlot [ SNew(SBorder) .BorderImage( this, &SToolBarComboButtonBlock::GetBorderImage ) .Padding(0.f) [ SNew(SHorizontalBox) .ToolTip(FMultiBoxSettings::ToolTipConstructor.Execute( ActualToolTip, nullptr, UICommand, /*ShowActionShortcut=*/true )) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) [ LeftHandSideWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) [ SAssignNew(ComboButtonWidget, SComboButton) .AddMetaData<FTagMetaData>(FTagMetaData(TagName)) .ContentPadding(0.f) .ComboButtonStyle(ComboStyle) .ButtonStyle(ButtonStyle) .ToolTipText(ToolBarComboButtonBlock->ToolTip) .MenuPlacement(ToolBarComboButtonBlock->PlacementOverride) .ForegroundColor(this, &SToolBarComboButtonBlock::OnGetForegroundColor) // Route the content generator event .OnGetMenuContent(this, &SToolBarComboButtonBlock::OnGetMenuContent) .ButtonContent() [ ButtonContent ] ] ] ]
378 Объявляет — FMargin Padding = ToolBarStyle.ComboButtonPadding;
379 Если (ToolBarComboButtonBlock->bSimpleComboBox)
381   Записывает в Padding значение FMargin(0)
384 Вызывает ChildSlot.Padding(Padding)
387 Вызывает SetEnabled(TAttribute<bool>( this, &SToolBarComboButtonBlock::IsEnabled))
390 Вызывает SetVisibility( TAttribute<EVisibility>(this, &SToolBarComboButtonBlock::GetVisibility) )
```

<a id="sym-1556333"></a>

## SToolBarComboButtonBlock::BuildMultiBlockWidget::__anonb8e7ced80102

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 202 · function

```
FMargin SToolBarComboButtonBlock::BuildMultiBlockWidget::__anonb8e7ced80102()
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — [bIsSplitButtonOrHasCustomWidget, Label, ToolBarStyle]
203 Возвращает bIsSplitButtonOrHasCustomWidget || Label.Get().IsEmpty() ? FMargin(0) : ToolBarStyle.LabelPadding
```

<a id="sym-1556334"></a>

## SToolBarComboButtonBlock::BuildMultiBlockWidget::__anonb8e7ced80202

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 235 · function

```
FMargin SToolBarComboButtonBlock::BuildMultiBlockWidget::__anonb8e7ced80202()
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [Label, ToolBarStyle]
236 Возвращает Label.Get().IsEmpty() ? FMargin(0) : ToolBarStyle.LabelPadding
```

<a id="sym-1556335"></a>

## SToolBarComboButtonBlock::OnGetMenuContent

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 393 · function

```
TSharedRef<SWidget> SToolBarComboButtonBlock::OnGetMenuContent()
```

AST · строки 393–397

```
395 Объявляет — TSharedRef< const FToolBarComboButtonBlock > ToolBarButtonComboBlock = StaticCastSharedRef< const FToolBarComboButtonBlock >( MultiBlock.ToSharedRef() );
396 Возвращает ToolBarButtonComboBlock->MenuContentGenerator.Execute()
```

<a id="sym-1556336"></a>

## SToolBarComboButtonBlock::OnClicked

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 399 · function

```
FReply SToolBarComboButtonBlock::OnClicked()
```

AST · строки 399–425

```
402 Объявляет — TSharedPtr<const FUICommandList> ActionList = MultiBlock->GetActionList();
403 Объявляет — TSharedPtr<const FUICommandInfo> Action = MultiBlock->GetAction();
405 Если (ActionList.IsValid() && Action.IsValid())
407   Вызывает ActionList->ExecuteAction(Action.ToSharedRef())
409 Иначе
412   Вызывает MultiBlock->GetDirectActions().Execute()
415 Объявляет — TSharedRef<const FMultiBox> MultiBox(OwnerMultiBoxWidget.Pin()->GetMultiBox());
418 Объявляет — const bool bClosingMenu = MultiBox->ShouldCloseWindowAfterMenuSelection();
419 Если (bClosingMenu)
421   Вызывает FSlateApplication::Get().DismissMenuByWidget(AsShared())
424 Возвращает FReply::Handled()
```

<a id="sym-1556337"></a>

## SToolBarComboButtonBlock::OnCheckStateChanged

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 427 · function

```
void SToolBarComboButtonBlock::OnCheckStateChanged(const ECheckBoxState NewCheckedState)
```

Передаёт управление OnClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает OnClicked()
```

<a id="sym-1556338"></a>

## SToolBarComboButtonBlock::GetCheckBoxStyle

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 432 · function

```
const FCheckBoxStyle * SToolBarComboButtonBlock::GetCheckBoxStyle(const ISlateStyle * StyleSet,const FName & StyleName,bool bIsSplitButton) const
```

AST · строки 432–464

```
434 Объявляет — const FToolBarStyle& ToolBarStyle = StyleSet->GetWidgetStyle<FToolBarStyle>(StyleName);
435 Объявляет — EMultiBlockLocation::Type BlockLocation = GetMultiBlockLocation();
437 Объявляет — const FCheckBoxStyle* CheckStyle;
439 Если (OptionsBlockWidget.IsValid())
441   Записывает в CheckStyle значение &ToolBarStyle.SettingsToggleButton
443 Иначе
443   Если (!Icon.IsSet())
445     Записывает в CheckStyle значение &FCoreStyle::Get().GetWidgetStyle<FCheckBoxStyle>("Checkbox")
447   Иначе
447     Если (BlockLocation == EMultiBlockLocation::None)
449       Если (bIsSplitButton)
451         Записывает в CheckStyle значение &StyleSet->GetWidgetStyle<FCheckBoxStyle>(StyleName, ".SplitToggleButton", &ToolBarStyle.ToggleButton)
453       Иначе
455         Записывает в CheckStyle значение &ToolBarStyle.ToggleButton
458     Иначе
460       Записывает в CheckStyle значение &StyleSet->GetWidgetStyle<FCheckBoxStyle>(EMultiBlockLocation::ToName(ISlateStyle::Join(StyleName, ".ToggleButton"), BlockLocation))
463 Возвращает CheckStyle
```

<a id="sym-1556339"></a>

## SToolBarComboButtonBlock::GetCheckState

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 466 · function

```
ECheckBoxState SToolBarComboButtonBlock::GetCheckState() const
```

AST · строки 466–484

```
468 Объявляет — TSharedPtr<const FUICommandList> ActionList = MultiBlock->GetActionList();
469 Объявляет — TSharedPtr<const FUICommandInfo> Action = MultiBlock->GetAction();
470 Объявляет — const FUIAction& DirectActions = MultiBlock->GetDirectActions();
472 Объявляет — ECheckBoxState CheckState = ECheckBoxState::Unchecked;
473 Если (ActionList.IsValid() && Action.IsValid())
475   Записывает в CheckState значение ActionList->GetCheckState(Action.ToSharedRef())
477 Иначе
480   Записывает в CheckState значение DirectActions.GetCheckState()
483 Возвращает CheckState
```

<a id="sym-1556340"></a>

## SToolBarComboButtonBlock::IsEnabled

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 486 · function

```
bool SToolBarComboButtonBlock::IsEnabled() const
```

AST · строки 486–495

```
488 Объявляет — const FUIAction& UIAction = MultiBlock->GetDirectActions();
489 Если ( UIAction.CanExecuteAction.IsBound() )
491   Возвращает UIAction.CanExecuteAction.Execute()
494 Возвращает true
```

<a id="sym-1556341"></a>

## SToolBarComboButtonBlock::HasAction

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 497 · function

```
bool SToolBarComboButtonBlock::HasAction() const
```

AST · строки 497–501

```
499 Возвращает (MultiBlock->GetActionList().IsValid() && MultiBlock->GetAction().IsValid()) || MultiBlock->GetDirectActions().IsBound()
```

<a id="sym-1556342"></a>

## SToolBarComboButtonBlock::HasCheckedState

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 503 · function

```
bool SToolBarComboButtonBlock::HasCheckedState() const
```

AST · строки 503–513

```
505 Если (MultiBlock->GetActionList() && MultiBlock->GetAction())
507   Если (const FUIAction* Action = MultiBlock->GetActionList()->GetActionForCommand(MultiBlock->GetAction()))
509     Возвращает Action->GetActionCheckState.IsBound()
512 Возвращает MultiBlock->GetDirectActions().GetActionCheckState.IsBound()
```

<a id="sym-1556343"></a>

## SToolBarComboButtonBlock::GetVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 515 · function

```
EVisibility SToolBarComboButtonBlock::GetVisibility() const
```

AST · строки 515–535

```
519 Если (MultiBlock->GetVisibilityOverride().IsSet())
521   Объявляет — const EVisibility OverrideVisibility = MultiBlock->GetVisibilityOverride().Get();
522   Если (OverrideVisibility != EVisibility::Visible)
524     Возвращает OverrideVisibility
528 Объявляет — const FUIAction& UIAction = MultiBlock->GetDirectActions();
529 Если (UIAction.IsActionVisibleDelegate.IsBound())
531   Возвращает UIAction.IsActionVisibleDelegate.Execute() ? EVisibility::Visible : EVisibility::Collapsed
534 Возвращает EVisibility::Visible
```

<a id="sym-1556344"></a>

## SToolBarComboButtonBlock::HasDynamicIcon

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 537 · function

```
bool SToolBarComboButtonBlock::HasDynamicIcon() const
```

Возвращает результат Icon.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает Icon.IsBound()
```

<a id="sym-1556345"></a>

## SToolBarComboButtonBlock::GetIconBrush

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 542 · function

```
const FSlateBrush * SToolBarComboButtonBlock::GetIconBrush() const
```

AST · строки 542–545

```
544 Возвращает bForceSmallIcons || FMultiBoxSettings::UseSmallToolBarIcons.Get() ? GetSmallIconBrush() : GetNormalIconBrush()
```

<a id="sym-1556346"></a>

## SToolBarComboButtonBlock::GetNormalIconBrush

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 547 · function

```
const FSlateBrush * SToolBarComboButtonBlock::GetNormalIconBrush() const
```

AST · строки 547–551

```
549 Объявляет — const FSlateIcon& ActualIcon = Icon.Get();
550 Возвращает ActualIcon.GetIcon()
```

<a id="sym-1556347"></a>

## SToolBarComboButtonBlock::GetSmallIconBrush

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 553 · function

```
const FSlateBrush * SToolBarComboButtonBlock::GetSmallIconBrush() const
```

AST · строки 553–557

```
555 Объявляет — const FSlateIcon& ActualIcon = Icon.Get();
556 Возвращает ActualIcon.GetSmallIcon()
```

<a id="sym-1556348"></a>

## SToolBarComboButtonBlock::GetIconVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 559 · function

```
EVisibility SToolBarComboButtonBlock::GetIconVisibility(bool bIsASmallIcon) const
```

AST · строки 559–562

```
561 Возвращает ((bForceSmallIcons || FMultiBoxSettings::UseSmallToolBarIcons.Get()) ^ bIsASmallIcon) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1556349"></a>

## SToolBarComboButtonBlock::GetIconForegroundColor

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 564 · function

```
FSlateColor SToolBarComboButtonBlock::GetIconForegroundColor() const
```

AST · строки 564–605

```
567 Объявляет — const FSlateBrush* Brush = GetIconBrush();
568 Если (Brush && Brush->TintColor != FLinearColor::White)
570   Возвращает FLinearColor::White
573 Если (CheckBoxStyle)
575   Объявляет — const ECheckBoxState CheckState = GetCheckState();
576   Объявляет — const bool bIsHovered = LeftHandSideWidget != SNullWidget::NullWidget ? LeftHandSideWidget->IsHovered() : ComboButtonWidget->IsHovered();
578   Если (bIsHovered)
580     Выбор ветви — switch (CheckState)
582       Ветка ECheckBoxState::Unchecked
583         Возвращает CheckBoxStyle->HoveredForeground
584       Ветка ECheckBoxState::Checked
585         Возвращает CheckBoxStyle->CheckedHoveredForeground
586       Ветка ECheckBoxState::Undetermined
587         Возвращает CheckBoxStyle->HoveredForeground
590   Иначе
592     Выбор ветви — switch (CheckState)
594       Ветка ECheckBoxState::Unchecked
595         Возвращает CheckBoxStyle->ForegroundColor
596       Ветка ECheckBoxState::Checked
597         Возвращает CheckBoxStyle->CheckedForeground
598       Ветка ECheckBoxState::Undetermined
599         Возвращает CheckBoxStyle->UndeterminedForeground
604 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1556350"></a>

## SToolBarComboButtonBlock::GetOverlayIconBrush

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 607 · function

```
const FSlateBrush * SToolBarComboButtonBlock::GetOverlayIconBrush() const
```

AST · строки 607–617

```
609 Объявляет — const FSlateIcon& ActualIcon = Icon.Get();
611 Если (ActualIcon.IsSet())
613   Возвращает ActualIcon.GetOverlayIcon()
616 Возвращает nullptr
```

<a id="sym-1556351"></a>

## SToolBarComboButtonBlock::OnGetForegroundColor

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 619 · function

```
FSlateColor SToolBarComboButtonBlock::OnGetForegroundColor() const
```

AST · строки 619–629

```
621 Если (ComboButtonWidget->IsOpen())
623   Возвращает OpenForegroundColor
625 Иначе
627   Возвращает FSlateColor::UseStyle()
```

<a id="sym-1556352"></a>

## SToolBarComboButtonBlock::GetBorderImage

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarComboButtonBlock.cpp, строка 631 · function

```
const FSlateBrush * SToolBarComboButtonBlock::GetBorderImage() const
```

AST · строки 631–642

```
633 Если ((ComboButtonWidget && ComboButtonWidget->IsHovered()) || (LeftHandSideWidget && LeftHandSideWidget->IsHovered()))
636   Возвращает BlockHovered
638 Иначе
640   Возвращает FAppStyle::GetBrush("NoBorder")
```

<a id="sym-1556353"></a>

## FToolBarSeparatorBlock::FToolBarSeparatorBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarSeparatorBlock.cpp, строка 13 · function

```
FToolBarSeparatorBlock::FToolBarSeparatorBlock(const FName & InExtensionHook)
```

AST · строки 13–16

```
14 Инициализирует — : FMultiBlock( nullptr, nullptr, InExtensionHook, EMultiBlockType::Separator )
15 Пустое тело функции.
```

<a id="sym-1556354"></a>

## FToolBarSeparatorBlock::CreateMenuEntry

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarSeparatorBlock.cpp, строка 20 · function

```
void FToolBarSeparatorBlock::CreateMenuEntry(FMenuBuilder & MenuBuilder) const
```

Передаёт управление MenuBuilder.AddSeparator без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает MenuBuilder.AddSeparator()
```

<a id="sym-1556355"></a>

## FToolBarSeparatorBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarSeparatorBlock.cpp, строка 32 · function

```
TSharedRef<class IMultiBlockBaseWidget> FToolBarSeparatorBlock::ConstructWidget() const
```

Возвращает результат SNew с аргументами  SToolBarSeparatorBlock . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает SNew( SToolBarSeparatorBlock )
```

<a id="sym-1556356"></a>

## SToolBarSeparatorBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarSeparatorBlock.cpp, строка 44 · function

```
void SToolBarSeparatorBlock::Construct(const FArguments & InArgs)
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-1556357"></a>

## SToolBarSeparatorBlock::BuildMultiBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarSeparatorBlock.cpp, строка 52 · function

```
void SToolBarSeparatorBlock::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

AST · строки 52–94

```
54 Объявляет — const FToolBarStyle& ToolBarStyle = StyleSet->GetWidgetStyle<FToolBarStyle>(StyleName);
56 Объявляет — const TSharedRef<const FMultiBox> MultiBox = OwnerMultiBoxWidget.Pin()->GetMultiBox();
57 Если (MultiBox->GetType() == EMultiBoxType::VerticalToolBar)
59   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(ToolBarStyle.SeparatorPadding) [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(ToolBarStyle.SeparatorThickness) .SeparatorImage(&ToolBarStyle.SeparatorBrush) ] ]
73 Иначе
75   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(ToolBarStyle.SeparatorPadding) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(ToolBarStyle.SeparatorThickness) .SeparatorImage(&ToolBarStyle.SeparatorBrush) ] ]
91 Вызывает OwnerMultiBoxWidget.Pin()->AddElement(this->AsWidget(), FText::GetEmpty(), MultiBlock->GetSearchable())
93 Вызывает SetVisibility(MultiBlock->GetVisibilityOverride())
```

<a id="sym-1556358"></a>

## FToolBarSeparatorBlock::FToolBarSeparatorBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarSeparatorBlock.h, строка 21 · prototype

```
FToolBarSeparatorBlock::FToolBarSeparatorBlock(const FName & InExtensionHook)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556353)

Комментарий исходника

```
Constructor
```

<a id="sym-1556359"></a>

## FToolBarSeparatorBlock::CreateMenuEntry

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarSeparatorBlock.h, строка 24 · prototype

```
void FToolBarSeparatorBlock::CreateMenuEntry(class FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556354)

Комментарий исходника

```
FMultiBlock interface
```

<a id="sym-1556360"></a>

## FToolBarSeparatorBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarSeparatorBlock.h, строка 30 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FToolBarSeparatorBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556355)

Комментарий исходника

```
FMultiBlock private interface
```

<a id="sym-1556361"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarSeparatorBlock.h, строка 45 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1556362"></a>

## SToolBarSeparatorBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarSeparatorBlock.h, строка 57 · function

```
SToolBarSeparatorBlock::SLATE_BEGIN_ARGS(SToolBarSeparatorBlock)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1556363"></a>

## SToolBarSeparatorBlock::SLATE_END_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarSeparatorBlock.h, строка 59 · prototype

```
SToolBarSeparatorBlock::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1556364"></a>

## SToolBarSeparatorBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarSeparatorBlock.h, строка 73 · prototype

```
void SToolBarSeparatorBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556356)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1556365"></a>

## SCheckBoxStack::OnMouseButtonDown

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 32 · prototype

```
FReply SCheckBoxStack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556372)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-1556366"></a>

## SCheckBoxStack::OnMouseButtonUp

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 33 · prototype

```
FReply SCheckBoxStack::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556373)

<a id="sym-1556367"></a>

## SCheckBoxStack::OnMouseCaptureLost

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 34 · prototype

```
void SCheckBoxStack::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556374)

<a id="sym-1556368"></a>

## SCheckBoxStack::BeginHoldPress

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 40 · prototype

```
void SCheckBoxStack::BeginHoldPress()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556375)

Комментарий исходника

```
Starts countdown for spawning of menu via hold press
```

<a id="sym-1556369"></a>

## SCheckBoxStack::EndHoldPress

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 43 · prototype

```
void SCheckBoxStack::EndHoldPress()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556376)

Комментарий исходника

```
Cancels any existing hold presses
```

<a id="sym-1556370"></a>

## SCheckBoxStack::OnHandleHoldPress

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 46 · prototype

```
bool SCheckBoxStack::OnHandleHoldPress(float DeltaTime)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556377)

Комментарий исходника

```
Callback for after hold press duration has ended
```

<a id="sym-1556371"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 60 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-1556372"></a>

## SCheckBoxStack::OnMouseButtonDown

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 63 · function

```
FReply SCheckBoxStack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 63–109

```
65 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
67   Записывает в bIsPressed значение true
69   Объявляет — EButtonClickMethod::Type InputClickMethod = GetClickMethodFromInputType(MouseEvent);
71   Вызывает BeginHoldPress()
73   Если (InputClickMethod == EButtonClickMethod::MouseDown )
75     Вызывает ToggleCheckedState()
76     Объявляет — const ECheckBoxState State = GetCheckedState();
77     Если (State == ECheckBoxState::Checked)
79       Вызывает PlayCheckedSound()
81     Иначе
81       Если (State == ECheckBoxState::Unchecked)
83         Вызывает PlayUncheckedSound()
87     Записывает в bIsPressed значение false
90     Возвращает FReply::Handled().SetUserFocus(AsShared(), EFocusCause::Mouse)
92   Иначе
95     Возвращает FReply::Handled().CaptureMouse(AsShared()).SetUserFocus(AsShared(), EFocusCause::Mouse)
98 Иначе
98   Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && OnGetMenuContent.IsBound() )
100     Вызывает EndHoldPress()
101     Вызывает OnHandleHoldPress(0.0f)
103     Возвращает FReply::Handled()
105   Иначе
107     Возвращает FReply::Unhandled()
```

<a id="sym-1556373"></a>

## SCheckBoxStack::OnMouseButtonUp

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 111 · function

```
FReply SCheckBoxStack::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 111–116

```
113 Вызывает EndHoldPress()
115 Возвращает Super::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1556374"></a>

## SCheckBoxStack::OnMouseCaptureLost

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 118 · function

```
void SCheckBoxStack::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 118–123

```
120 Вызывает EndHoldPress()
122 Вызывает Super::OnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-1556375"></a>

## SCheckBoxStack::BeginHoldPress

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 125 · function

```
void SCheckBoxStack::BeginHoldPress()
```

AST · строки 125–128

```
127 Записывает в HoldPressHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSP(this, &SCheckBoxStack::OnHandleHoldPress), HoldPressDuration)
```

<a id="sym-1556376"></a>

## SCheckBoxStack::EndHoldPress

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 130 · function

```
void SCheckBoxStack::EndHoldPress()
```

AST · строки 130–137

```
132 Если (HoldPressHandle.IsValid())
134   Вызывает FTSTicker::RemoveTicker(HoldPressHandle)
135   Вызывает HoldPressHandle.Reset()
```

<a id="sym-1556377"></a>

## SCheckBoxStack::OnHandleHoldPress

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 139 · function

```
bool SCheckBoxStack::OnHandleHoldPress(float DeltaTime)
```

AST · строки 139–152

```
142 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), OnGetMenuContent.Execute(), GetTickSpaceGeometry().GetRenderBoundingRect().GetTopRight(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
151 Возвращает false
```

<a id="sym-1556378"></a>

## FToolBarStackButtonBlock::FToolBarStackButtonBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 157 · function

```
FToolBarStackButtonBlock::FToolBarStackButtonBlock(const TSharedRef<const FUICommandInfo> InCommand,TSharedPtr<const FUICommandList> InCommandList,bool bInSimpleStackBox)
```

AST · строки 157–161

```
158 Инициализирует — : FMultiBlock(InCommand, InCommandList) , bSimpleComboBox(bInSimpleStackBox)
160 Пустое тело функции.
```

<a id="sym-1556379"></a>

## FToolBarStackButtonBlock::CreateMenuEntry

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 163 · function

```
void FToolBarStackButtonBlock::CreateMenuEntry(class FMenuBuilder & MenuBuilder) const
```

AST · строки 163–166

```
165 Вызывает MenuBuilder.AddWrapperSubMenu(FText::GetEmpty(), FText::GetEmpty(), GetStackContent()->OnGetContent, FSlateIcon(), GetDirectActions())
```

<a id="sym-1556380"></a>

## FToolBarStackButtonBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 168 · function

```
TSharedRef<class IMultiBlockBaseWidget> FToolBarStackButtonBlock::ConstructWidget() const
```

AST · строки 168–174

```
170 Возвращает SNew( SToolBarStackButtonBlock ) .LabelVisibility( LabelVisibility.IsSet() ? LabelVisibility.GetValue() : TOptional< EVisibility >() ) .ForceSmallIcons( bForceSmallIcons ) .Cursor( EMouseCursor::Default )
```

<a id="sym-1556381"></a>

## FToolBarStackButtonBlock::GetStackIdentifier

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 176 · function

```
const TSharedPtr<FUIIdentifierContext> FToolBarStackButtonBlock::GetStackIdentifier() const
```

AST · строки 176–193

```
178 Если (CachedStackIdentifier.IsValid())
180   Возвращает CachedStackIdentifier.Pin()
183 Если (const FUIActionContext* ActionContext = GetActionList()->GetContextForCommand(GetAction()))
185   Если (TSharedPtr<FUIIdentifierContext> IdentifierContext = StaticCastSharedPtr<FUIIdentifierContext>(ActionContext->FindContext(FUIIdentifierContext::ContextName)))
187     Записывает в CachedStackIdentifier значение IdentifierContext
188     Возвращает IdentifierContext
192 Возвращает nullptr
```

<a id="sym-1556382"></a>

## FToolBarStackButtonBlock::GetStackContent

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 195 · function

```
const TSharedPtr<FUIContentContext> FToolBarStackButtonBlock::GetStackContent() const
```

AST · строки 195–212

```
197 Если (CachedStackContent.IsValid())
199   Возвращает CachedStackContent.Pin()
202 Если (const FUIActionContext* ActionContext = GetActionList()->GetContextForCommand(GetAction()))
204   Если (TSharedPtr<FUIContentContext> IdentifierContext = StaticCastSharedPtr<FUIContentContext>(ActionContext->FindContext(FUIContentContext::ContextName)))
206     Записывает в CachedStackContent значение IdentifierContext
207     Возвращает IdentifierContext
211 Возвращает nullptr
```

<a id="sym-1556383"></a>

## SToolBarStackButtonBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 217 · function

```
void SToolBarStackButtonBlock::Construct(const FArguments & InArgs)
```

AST · строки 217–221

```
219 Записывает в LabelVisibilityOverride значение InArgs._LabelVisibility
220 Записывает в bForceSmallIcons значение InArgs._ForceSmallIcons
```

<a id="sym-1556384"></a>

## SToolBarStackButtonBlock::BuildMultiBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 223 · function

```
void SToolBarStackButtonBlock::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

AST с фрагментами · строки 223–439

```
225 Объявляет — TSharedRef< const FMultiBox > MultiBox( OwnerMultiBoxWidget.Pin()->GetMultiBox() );
227 Объявляет — TSharedRef< const FToolBarStackButtonBlock > ToolBarStackButtonBlock = StaticCastSharedRef< const FToolBarStackButtonBlock >( MultiBlock.ToSharedRef() );
229 Объявляет — TAttribute<FText> Label;
231 Объявляет — const FToolBarStyle& ToolBarStyle = StyleSet->GetWidgetStyle<FToolBarStyle>(StyleName);
234 Если (LabelVisibilityOverride.IsSet())
236   Записывает в LabelVisibility значение LabelVisibilityOverride.GetValue()
238 Иначе
238   Если (!ToolBarStyle.bShowLabels)
241     Записывает в LabelVisibility значение EVisibility::Collapsed
243   Иначе
245     Записывает в LabelVisibility значение TAttribute< EVisibility >::Create(TAttribute< EVisibility >::FGetter::CreateSP(SharedThis(this), &SToolBarStackButtonBlock::GetIconVisibility, false))
248 Объявляет — TSharedRef<SLayeredImage> IconWidget = SNew(SLayeredImage) .ColorAndOpacity(this, &SToolBarStackButtonBlock::GetIconForegroundColor) .Visibility(EVisibility::HitTestInvisible) .Image(this, &SToolBarStackButtonBlock::GetIconBrush);
254 Вызывает IconWidget->AddLayer(TAttribute<const FSlateBrush*>(this, &SToolBarStackButtonBlock::GetNormalIconBrush))
257 Вызывает OwnerMultiBoxWidget.Pin()->AddElement(this->AsWidget(), Label.Get(), MultiBlock->GetSearchable())
260 Объявляет — FName TagName;
261 Если (ToolBarStackButtonBlock->GetTutorialHighlightName().IsNone())
263   Записывает в TagName значение *FString::Printf(TEXT("Stack Button,%s,0"), *Label.Get().ToString())
265 Иначе
267   Записывает в TagName значение ToolBarStackButtonBlock->GetTutorialHighlightName()
271 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EMultiBlockLocation::Type BlockLocation = GetMultiBlockLocation();
273 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FName BlockStyle = EMultiBlockLocation::ToName(ISlateStyle::Join(StyleName, ".Button"), BlockLocation);
275 Объявляет — const FComboButtonStyle* ComboButtonStyle = &FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton");
276 Объявляет — const FButtonStyle* ButtonStyle = BlockLocation == EMultiBlockLocation::None ? &ToolBarStyle.ButtonStyle : &StyleSet->GetWidgetStyle<FButtonStyle>(BlockStyle);
277 Объявляет — const FCheckBoxStyle* CheckStyle = BlockLocation == EMultiBlockLocation::None ? &ToolBarStyle.ToggleButton : &StyleSet->GetWidgetStyle<FCheckBoxStyle>(BlockStyle);
279 Если (ToolBarStackButtonBlock->bSimpleComboBox)
281   Записывает в ComboButtonStyle значение &ToolBarStyle.SettingsComboButton
282   Записывает в ButtonStyle значение &ComboButtonStyle->ButtonStyle
285 Объявляет — const bool bHasDownArrowShadow = !ComboButtonStyle->ShadowOffset.IsZero();
287 Объявляет — FMargin ExtraDropDownPadding = FMargin(0, 0, 4, 0);
288 Объявляет — FMargin ExtraLabelPadding = FMargin(4, 0, 0, 0);
290 Объявляет — TSharedRef<SWidget> ButtonContent = SNullWidget::NullWidget;
291 Если (MultiBox->GetType() == EMultiBoxType::SlimHorizontalToolBar || MultiBox->GetType() == EMultiBoxType::SlimHorizontalUniformToolBar || MultiBox->GetType() == EMultiBoxType::SlimWrappingToolBar)
295   Объявляет — const FVector2f IconSize = ToolBarStyle.IconSize;
297   Вызывает IconWidget->SetDesiredSizeOverride(FVector2D(IconSize))
298   Записывает в ButtonContent значение SNew(SHorizontalBox) .AddMetaData<FTagMetaData>(FTagMetaData(TagName)) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(ExtraLabelPadding) [ IconWidget ] // Label text + SHorizontalBox::Slot() .AutoWidth() .Padding(ToolBarStyle.LabelPadding + ExtraLabelPadding) .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(LabelVisibility) .Text(this, &SToolBarStackButtonBlock::GetLabel) .TextStyle(&ToolBarStyle.LabelStyle) // Smaller font for tool tip labels ] // Drop down arrow +SHorizontalBox::Slot() .AutoWidth() .HAlign( HAlign_Right ) .VAlign(ComboButtonStyle->DownArrowAlign) .Padding(ComboButtonStyle->DownArrowPadding) [ SNew(SOverlay) // drop shadow + SOverlay::Slot() .VAlign(VAlign_Top) .Padding(FMargin(ComboButtonStyle->ShadowOffset.X, ComboButtonStyle->ShadowOffset.Y, 0, 0)) [ SNew(SImage) .Visibility( bHasDownArrowShadow ? EVisibility::Visible : EVisibility::Collapsed ) .Image( &ComboButtonStyle->DownArrowImage ) .ColorAndOpacity( ComboButtonStyle->ShadowColorAndOpacity ) ] + SOverlay::Slot() .VAlign(VAlign_Top) [ SNew(SImage) .Visibility( EVisibility::Visible ) .Image( &ComboButtonStyle->DownArrowImage ) // Inherit tinting from parent .ColorAndOpacity( FSlateColor::UseForeground() ) ] ]
350 Иначе
352   Записывает в ButtonContent значение SNew(SHorizontalBox) .AddMetaData<FTagMetaData>(FTagMetaData(TagName)) + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) .Padding(ExtraLabelPadding) [ SNew(SVerticalBox) // Icon image + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) // Center the icon horizontally, so that large labels don't stretch out the artwork [ IconWidget ] // Label text + SVerticalBox::Slot().AutoHeight() .Padding(ToolBarStyle.LabelPadding) .HAlign(HAlign_Center) // Center the label text horizontally [ SNew(STextBlock) .Visibility(LabelVisibility) .Text(this, &SToolBarStackButtonBlock::GetLabel) .TextStyle(&ToolBarStyle.LabelStyle) // Smaller font for tool tip labels ] ] // Drop down arrow +SHorizontalBox::Slot() .AutoWidth() .HAlign( HAlign_Right ) .VAlign(ComboButtonStyle->DownArrowAlign) .Padding(ComboButtonStyle->DownArrowPadding) [ SNew(SOverlay) // drop shadow + SOverlay::Slot() .VAlign(VAlign_Top) .Padding(FMargin(ComboButtonStyle->ShadowOffset.X, ComboButtonStyle->ShadowOffset.Y, 0, 0)) [ SNew(SImage) .Visibility( bHasDownArrowShadow ? EVisibility::Visible : EVisibility::Collapsed ) .Image( &ComboButtonStyle->DownArrowImage ) .ColorAndOpacity( ComboButtonStyle->ShadowColorAndOpacity ) ] + SOverlay::Slot() .VAlign(VAlign_Top) .Padding(ExtraDropDownPadding) [ SNew(SImage) .Visibility( EVisibility::Visible ) .Image( &ComboButtonStyle->DownArrowImage ) // Inherit tinting from parent .ColorAndOpacity( FSlateColor::UseForeground() ) ] ]
411 Записывает в OpenForegroundColor значение ButtonStyle->HoveredForeground
413 Операция — ChildSlot [ SAssignNew(StackButtonWidget, SCheckBoxStack) .Style(CheckStyle) .ClickMethod(EButtonClickMethod::MouseDown) .ToolTipText(this, &SToolBarStackButtonBlock::GetDescription) .OnCheckStateChanged(this, &SToolBarStackButtonBlock::OnCheckStateChanged) .IsChecked(this, &SToolBarStackButtonBlock::GetCheckState) .IsEnabled(this, &SToolBarStackButtonBlock::IsEnabled) .OnGetMenuContent(this, &SToolBarStackButtonBlock::OnGetMenuContent) [ ButtonContent ] ]
429 Объявляет — FMargin Padding = ToolBarStyle.ComboButtonPadding;
430 Если (ToolBarStackButtonBlock->bSimpleComboBox)
432   Записывает в Padding значение FMargin(0)
435 Вызывает ChildSlot.Padding(Padding)
438 Вызывает SetVisibility( TAttribute<EVisibility>(this, &SToolBarStackButtonBlock::GetVisibility) )
```

<a id="sym-1556385"></a>

## SToolBarStackButtonBlock::OnCheckStateChanged

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 441 · function

```
void SToolBarStackButtonBlock::OnCheckStateChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 441–456

```
443 Объявляет — TSharedPtr< const FUICommandList > ActionList = MultiBlock->GetActionList();
444 Объявляет — TSharedPtr< const FUICommandInfo > Action = MultiBlock->GetAction();
445 Объявляет — const FUIAction& DirectActions = MultiBlock->GetDirectActions();
447 Если (ActionList.IsValid() && Action.IsValid())
449   Вызывает ActionList->ExecuteAction(Action.ToSharedRef())
451 Иначе
454   Вызывает MultiBlock->GetDirectActions().Execute()
```

<a id="sym-1556386"></a>

## SToolBarStackButtonBlock::GetCheckState

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 458 · function

```
ECheckBoxState SToolBarStackButtonBlock::GetCheckState() const
```

AST · строки 458–476

```
460 Объявляет — TSharedPtr<const FUICommandList> ActionList = MultiBlock->GetActionList();
461 Объявляет — TSharedPtr<const FUICommandInfo> Action = MultiBlock->GetAction();
462 Объявляет — const FUIAction& DirectActions = MultiBlock->GetDirectActions();
464 Объявляет — ECheckBoxState CheckState = ECheckBoxState::Unchecked;
465 Если ( ActionList.IsValid() && Action.IsValid() )
467   Записывает в CheckState значение ActionList->GetCheckState( Action.ToSharedRef() )
469 Иначе
472   Записывает в CheckState значение DirectActions.GetCheckState()
475 Возвращает CheckState
```

<a id="sym-1556387"></a>

## SToolBarStackButtonBlock::OnGetMenuContent

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 478 · function

```
TSharedRef<SWidget> SToolBarStackButtonBlock::OnGetMenuContent()
```

AST · строки 478–488

```
480 Объявляет — TSharedRef< const FToolBarStackButtonBlock > ToolBarButtonComboBlock = StaticCastSharedRef< const FToolBarStackButtonBlock >( MultiBlock.ToSharedRef() );
482 Если (const TSharedPtr<FUIContentContext> StackContent = ToolBarButtonComboBlock->GetStackContent())
484   Возвращает StackContent->OnGetContent.Execute()
487 Возвращает SNullWidget::NullWidget
```

<a id="sym-1556388"></a>

## SToolBarStackButtonBlock::IsEnabled

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 490 · function

```
bool SToolBarStackButtonBlock::IsEnabled() const
```

AST · строки 490–499

```
492 Объявляет — const FUIAction& UIAction = MultiBlock->GetDirectActions();
493 Если ( UIAction.CanExecuteAction.IsBound() )
495   Возвращает UIAction.CanExecuteAction.Execute()
498 Возвращает true
```

<a id="sym-1556389"></a>

## SToolBarStackButtonBlock::GetVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 501 · function

```
EVisibility SToolBarStackButtonBlock::GetVisibility() const
```

AST · строки 501–521

```
505 Если (MultiBlock->GetVisibilityOverride().IsSet())
507   Объявляет — const EVisibility OverrideVisibility = MultiBlock->GetVisibilityOverride().Get();
508   Если (OverrideVisibility != EVisibility::Visible)
510     Возвращает OverrideVisibility
514 Объявляет — const FUIAction& UIAction = MultiBlock->GetDirectActions();
515 Если (UIAction.IsActionVisibleDelegate.IsBound())
517   Возвращает UIAction.IsActionVisibleDelegate.Execute() ? EVisibility::Visible : EVisibility::Collapsed
520 Возвращает EVisibility::Visible
```

<a id="sym-1556390"></a>

## SToolBarStackButtonBlock::GetIconBrush

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 523 · function

```
const FSlateBrush * SToolBarStackButtonBlock::GetIconBrush() const
```

AST · строки 523–526

```
525 Возвращает bForceSmallIcons || FMultiBoxSettings::UseSmallToolBarIcons.Get() ? GetSmallIconBrush() : GetNormalIconBrush()
```

<a id="sym-1556391"></a>

## SToolBarStackButtonBlock::GetLabel

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 528 · function

```
FText SToolBarStackButtonBlock::GetLabel() const
```

AST · строки 528–535

```
530 Объявляет — TSharedRef< const FToolBarStackButtonBlock > ToolBarStackButtonBlock = StaticCastSharedRef< const FToolBarStackButtonBlock >(MultiBlock.ToSharedRef());
532 Возвращает ToolBarStackButtonBlock->GetStackIdentifier() ? ToolBarStackButtonBlock->GetStackIdentifier()->OnGetContextabel.Execute() : ToolBarStackButtonBlock->GetAction()->GetLabel()
```

<a id="sym-1556392"></a>

## SToolBarStackButtonBlock::GetDescription

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 537 · function

```
FText SToolBarStackButtonBlock::GetDescription() const
```

AST · строки 537–544

```
539 Объявляет — TSharedRef< const FToolBarStackButtonBlock > ToolBarStackButtonBlock = StaticCastSharedRef< const FToolBarStackButtonBlock >(MultiBlock.ToSharedRef());
541 Возвращает ToolBarStackButtonBlock->GetStackIdentifier() ? ToolBarStackButtonBlock->GetStackIdentifier()->OnGetContextDescription.Execute() : ToolBarStackButtonBlock->GetAction()->GetDescription()
```

<a id="sym-1556393"></a>

## SToolBarStackButtonBlock::GetNormalIconBrush

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 546 · function

```
const FSlateBrush * SToolBarStackButtonBlock::GetNormalIconBrush() const
```

AST · строки 546–566

```
548 Объявляет — TSharedRef< const FToolBarStackButtonBlock > ToolBarStackButtonBlock = StaticCastSharedRef< const FToolBarStackButtonBlock >(MultiBlock.ToSharedRef());
550 Объявляет — const FSlateIcon ActionIcon = ToolBarStackButtonBlock->GetStackIdentifier() ? ToolBarStackButtonBlock->GetStackIdentifier()->OnGetContextIcon.Execute() : FSlateIcon();
552 Если ( ActionIcon.IsSet() )
554   Возвращает ActionIcon.GetSmallIcon()
556 Иначе
558   Вызывает check( OwnerMultiBoxWidget.IsValid() )
560   Объявляет — TSharedPtr<SMultiBoxWidget> MultiBoxWidget = OwnerMultiBoxWidget.Pin();
561   Объявляет — const ISlateStyle* const StyleSet = MultiBoxWidget->GetStyleSet();
563   Объявляет — static const FName IconName("MultiBox.GenericToolBarIcon.Small" );
564   Возвращает StyleSet->GetBrush(IconName)
```

<a id="sym-1556394"></a>

## SToolBarStackButtonBlock::GetSmallIconBrush

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 568 · function

```
const FSlateBrush * SToolBarStackButtonBlock::GetSmallIconBrush() const
```

AST · строки 568–588

```
570 Объявляет — TSharedRef< const FToolBarStackButtonBlock > ToolBarStackButtonBlock = StaticCastSharedRef< const FToolBarStackButtonBlock >(MultiBlock.ToSharedRef());
572 Объявляет — const FSlateIcon ActionIcon = ToolBarStackButtonBlock->GetStackIdentifier() ? ToolBarStackButtonBlock->GetStackIdentifier()->OnGetContextIcon.Execute() : FSlateIcon();
574 Если ( ActionIcon.IsSet() )
576   Возвращает ActionIcon.GetSmallIcon()
578 Иначе
580   Вызывает check( OwnerMultiBoxWidget.IsValid() )
582   Объявляет — TSharedPtr<SMultiBoxWidget> MultiBoxWidget = OwnerMultiBoxWidget.Pin();
583   Объявляет — const ISlateStyle* const StyleSet = MultiBoxWidget->GetStyleSet();
585   Объявляет — static const FName IconName("MultiBox.GenericToolBarIcon.Small" );
586   Возвращает StyleSet->GetBrush(IconName)
```

<a id="sym-1556395"></a>

## SToolBarStackButtonBlock::GetIconVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 590 · function

```
EVisibility SToolBarStackButtonBlock::GetIconVisibility(bool bIsASmallIcon) const
```

AST · строки 590–593

```
592 Возвращает ((bForceSmallIcons || FMultiBoxSettings::UseSmallToolBarIcons.Get()) ^ bIsASmallIcon) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1556396"></a>

## SToolBarStackButtonBlock::GetIconForegroundColor

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 595 · function

```
FSlateColor SToolBarStackButtonBlock::GetIconForegroundColor() const
```

AST · строки 595–605

```
598 Объявляет — const FSlateBrush* Brush = GetIconBrush();
599 Если (Brush && Brush->TintColor != FLinearColor::White)
601   Возвращает FLinearColor::White
604 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1556397"></a>

## SToolBarStackButtonBlock::GetOverlayIconBrush

Source/Runtime/Slate/Private/Framework/MultiBox/SToolBarStackButtonBlock.cpp, строка 607 · function

```
const FSlateBrush * SToolBarStackButtonBlock::GetOverlayIconBrush() const
```

AST · строки 607–617

```
609 Объявляет — const FSlateIcon& ActualIcon = Icon.Get();
611 Если (ActualIcon.IsSet())
613   Возвращает ActualIcon.GetOverlayIcon()
616 Возвращает nullptr
```

<a id="sym-1556398"></a>

## FUniformToolbarButtonBlock::FUniformToolbarButtonBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarButtonBlock.cpp, строка 5 · function

```
FUniformToolbarButtonBlock::FUniformToolbarButtonBlock(FButtonArgs ButtonArgs)
```

AST · строки 5–8

```
5 Инициализирует — : FToolBarButtonBlock(ButtonArgs)
7 Пустое тело функции.
```

<a id="sym-1556399"></a>

## FUniformToolbarButtonBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarButtonBlock.cpp, строка 10 · function

```
TSharedRef<class IMultiBlockBaseWidget> FUniformToolbarButtonBlock::ConstructWidget() const
```

AST · строки 10–18

```
12 Возвращает SNew( SUniformToolbarButtonBlock ) .LabelVisibility(EVisibility::Visible) .IsFocusable(GetIsFocusable()) .ForceSmallIcons(true) .TutorialHighlightName(GetTutorialHighlightName()) .Cursor(EMouseCursor::Default)
```

<a id="sym-1556400"></a>

## SUniformToolbarPanel::SUniformToolbarPanel

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.cpp, строка 9 · function

```
SUniformToolbarPanel::SUniformToolbarPanel()
```

AST · строки 9–12

```
10 Инициализирует — : Children(this)
11 Пустое тело функции.
```

<a id="sym-1556401"></a>

## SUniformToolbarPanel::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.cpp, строка 14 · function

```
void SUniformToolbarPanel::Construct(const FArguments & InArgs)
```

AST · строки 14–48

```
16 Записывает в SlotPadding значение InArgs._SlotPadding
18 Записывает в MinDesiredSlotSize значение InArgs._MinDesiredSlotSize
19 Записывает в MaxUniformSize значение InArgs._MaxUniformSize
20 Записывает в MinUniformSize значение InArgs._MinUniformSize
22 Записывает в StyleSet значение InArgs._StyleSet
23 Записывает в StyleName значение InArgs._StyleName
25 Записывает в Orientation значение InArgs._Orientation
27 Записывает в ClippedIndex значение INDEX_NONE
29 Вызывает Children.AddSlots(MoveTemp(const_cast<TArray<FSlot::FSlotArguments>&>(InArgs._Slots)))
31 Объявляет — const FToolBarStyle& ToolBarStyle = StyleSet->GetWidgetStyle<FToolBarStyle>(StyleName);
34 Вызывает Children.AddSlot(FSlot::FSlotArguments(MakeUnique<FSlot>( SAssignNew(Dropdown, SComboButton) .HasDownArrow(false) .ButtonStyle(&ToolBarStyle.ButtonStyle) .ContentPadding(0.f) .ToolTipText(NSLOCTEXT("Slate", "ExpandToolbar", "Click to expand toolbar")) .OnGetMenuContent(InArgs._OnDropdownOpened) .Cursor(EMouseCursor::Default) .ButtonContent() [ SNew(SImage) .Image(&ToolBarStyle.WrapButtonStyle.ExpandBrush) ] )))
```

<a id="sym-1556402"></a>

## SUniformToolbarPanel::OnArrangeChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.cpp, строка 50 · function

```
void SUniformToolbarPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST с фрагментами · строки 50–159

```
52 Если ( Children.Num() > 0 )
54   Записывает в ClippedIndex значение INDEX_NONE
56   Объявляет — const float MaxUniformSizeVal = MaxUniformSize.Get();
57   Объявляет — const float MinUniformSizeVal = MinUniformSize.Get();
59   Объявляет — const FVector2D UniformCellSize = Orientation == EOrientation::Orient_Horizontal ? FVector2D(MajorAxisUniformDesiredSize, AllottedGeometry.GetLocalSize().Y) : FVector2D(AllottedGeometry.GetLocalSize().X, MajorAxisUniformDesiredSize);
63   Объявляет — const FVector2D SlotPaddingDesiredSize = SlotPadding.Get().GetDesiredSize();
65   Объявляет — const FMargin& CurrentSlotPadding(SlotPadding.Get());
66   Объявляет — FVector2D CurrentOffset = FVector2D::ZeroVector;
68   Объявляет — const int32 ClippedChildrenDropDownIndex = Children.Num() - 1;
70   Объявляет — const FVector2D ClippedChildrenDropDownDesiredSize = Children[ClippedChildrenDropDownIndex].GetWidget()->GetDesiredSize();
72   Цикл — for (int32 ChildIndex=0; ChildIndex < ClippedChildrenDropDownIndex; ++ChildIndex)
74     Объявляет — const FSlot& Child = Children[ChildIndex];
75     Объявляет — const EVisibility ChildVisibility = Child.GetWidget()->GetVisibility();
76     Если ( ArrangedChildren.Accepts(ChildVisibility) )
78       Объявляет — AlignmentArrangeResult XAxisResult(0,0);
79       Объявляет — AlignmentArrangeResult YAxisResult(0,0);
81       Объявляет — const FVector2D ChildDesiredSize = Child.GetWidget()->GetDesiredSize() + SlotPaddingDesiredSize;
82       Объявляет — const float MajorAxisDesiredSize = Orientation == EOrientation::Orient_Horizontal ? ChildDesiredSize.X : ChildDesiredSize.Y;
84       Если ((MaxUniformSizeVal > 0.0f && MajorAxisDesiredSize > MaxUniformSizeVal) || (MinUniformSizeVal > 0.0f && MajorAxisDesiredSize < MinUniformSizeVal))
89         Записывает в XAxisResult значение AlignChild<Orient_Horizontal>(ChildDesiredSize.X, Child, CurrentSlotPadding)
90         Записывает в YAxisResult значение AlignChild<Orient_Vertical>(UniformCellSize.Y, Child, CurrentSlotPadding)
92       Иначе
96         Записывает в XAxisResult значение AlignChild<Orient_Horizontal>(UniformCellSize.X, Child, CurrentSlotPadding)
97         Записывает в YAxisResult значение AlignChild<Orient_Vertical>(UniformCellSize.Y, Child, CurrentSlotPadding)
101       Объявляет — int32 WidgetExtents = 0;
102       Объявляет — int32 AllottedGeometryExtents = 0;
104       Объявляет — FArrangedWidget ArrangedChild = FArrangedWidget::GetNullWidget();
106       Если (Orientation == EOrientation::Orient_Horizontal)
108         Записывает в ArrangedChild значение AllottedGeometry.MakeChild(Child.GetWidget(), FVector2D(CurrentOffset.X + XAxisResult.Offset, YAxisResult.Offset), FVector2D(XAxisResult.Size, YAxisResult.Size) )
114         Записывает в WidgetExtents значение FMath::TruncToInt(ArrangedChild.Geometry.AbsolutePosition.X + ArrangedChild.Geometry.GetLocalSize().X * ArrangedChild.Geometry.Scale)
115         Записывает в AllottedGeometryExtents значение FMath::TruncToInt((AllottedGeometry.AbsolutePosition.X + AllottedGeometry.GetLocalSize().X * AllottedGeometry.Scale) - ClippedChildrenDropDownDesiredSize.X)
118       Иначе
120         Записывает в ArrangedChild значение AllottedGeometry.MakeChild(Child.GetWidget(), FVector2D(XAxisResult.Offset, CurrentOffset.Y + YAxisResult.Offset), FVector2D(XAxisResult.Size, YAxisResult.Size) )
126         Записывает в WidgetExtents значение FMath::TruncToInt(ArrangedChild.Geometry.AbsolutePosition.Y + ArrangedChild.Geometry.GetLocalSize().Y * ArrangedChild.Geometry.Scale)
127         Записывает в AllottedGeometryExtents значение FMath::TruncToInt((AllottedGeometry.AbsolutePosition.Y + AllottedGeometry.GetLocalSize().Y * AllottedGeometry.Scale) - ClippedChildrenDropDownDesiredSize.Y)
131       Если (WidgetExtents > AllottedGeometryExtents)
133         Записывает в ClippedIndex значение ChildIndex
136         Объявляет — TSharedRef<SWidget> Widget = Children[ClippedChildrenDropDownIndex].GetWidget();
138         Объявляет — FVector2D DropdownDesiredSize = Widget->GetDesiredSize();
139         Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild(Widget, FVector2D(CurrentOffset.X, (AllottedGeometry.GetLocalSize().Y - DropdownDesiredSize.Y) / 2.0f), DropdownDesiredSize) )
145         Выходит из ближайшего цикла или switch — break;
147       Иначе
149         Вызывает ArrangedChildren.AddWidget(ChildVisibility, ArrangedChild)
153       Обновляет CurrentOffset операцией += с FVector2D(XAxisResult.Size, YAxisResult.Size)
```

<a id="sym-1556403"></a>

## SUniformToolbarPanel::ComputeDesiredSize

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.cpp, строка 161 · function

```
FVector2D SUniformToolbarPanel::ComputeDesiredSize(float) const
```

AST · строки 161–219

```
163 Объявляет — FVector2D MaxUniformChildDesiredSize = FVector2D::ZeroVector;
164 Объявляет — FVector2D NonUniformChildDesiredSize = FVector2D::ZeroVector;
165 Объявляет — const FVector2D SlotPaddingDesiredSize = SlotPadding.Get().GetDesiredSize();
167 Объявляет — const FVector2D CachedMinDesiredSlotSize = MinDesiredSlotSize.Get();
169 Объявляет — const float MaxUniformSizeVal = MaxUniformSize.Get();
170 Объявляет — const float MinUniformSizeVal = MinUniformSize.Get();
172 Объявляет — int32 NumUniformCells = 0;
174 Объявляет — float MinorAxisUniformDesiredSize = 0;
176 Объявляет — const int32 ClippedChildrenDropDownIndex = Children.Num() - 1;
178 Объявляет — const int32 NumChildren = Children.Num();
179 Цикл — for ( int32 ChildIndex=0; ChildIndex < ClippedChildrenDropDownIndex; ++ChildIndex )
181   Объявляет — const FSlot& Child = Children[ ChildIndex ];
183   Если (Child.GetWidget()->GetVisibility() != EVisibility::Collapsed)
185     Объявляет — FVector2D ChildDesiredSize = Child.GetWidget()->GetDesiredSize() + SlotPaddingDesiredSize;
187     Записывает в ChildDesiredSize.X значение FMath::Max(ChildDesiredSize.X, CachedMinDesiredSlotSize.X)
188     Записывает в ChildDesiredSize.Y значение FMath::Max(ChildDesiredSize.Y, CachedMinDesiredSlotSize.Y)
190     Объявляет — const float MajorAxisDesiredSize = Orientation == EOrientation::Orient_Horizontal ? ChildDesiredSize.X : ChildDesiredSize.Y;
191     Объявляет — const float MinorAxisDesiredSize = Orientation == EOrientation::Orient_Horizontal ? ChildDesiredSize.Y : ChildDesiredSize.X;
193     Если ((MaxUniformSizeVal > 0.0f && MajorAxisDesiredSize > MaxUniformSizeVal) || (MinUniformSizeVal > 0.0f && MajorAxisDesiredSize < MinUniformSizeVal))
196       Обновляет NonUniformChildDesiredSize операцией += с ChildDesiredSize
198     Иначе
200       Операция — ++NumUniformCells
201       Записывает в MajorAxisUniformDesiredSize значение FMath::Max(MajorAxisUniformDesiredSize, MajorAxisDesiredSize)
204     Записывает в MinorAxisUniformDesiredSize значение FMath::Max(MinorAxisUniformDesiredSize, MinorAxisDesiredSize)
209 Объявляет — FVector2D DropdownDesiredSize = FVector2D::ZeroVector;
210 Если (ClippedIndex != INDEX_NONE)
213   Записывает в DropdownDesiredSize значение Dropdown->GetDesiredSize()
216 Возвращает (Orientation == Orient_Horizontal ? FVector2D(NumUniformCells*MajorAxisUniformDesiredSize + NonUniformChildDesiredSize.X, NumChildren*MinorAxisUniformDesiredSize) : FVector2D(NumChildren*MinorAxisUniformDesiredSize, NumUniformCells*MajorAxisUniformDesiredSize + NonUniformChildDesiredSize.Y)) + DropdownDesiredSize
```

<a id="sym-1556404"></a>

## SUniformToolbarPanel::GetChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.cpp, строка 222 · function

```
FChildren * SUniformToolbarPanel::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 222–225

```
224 Возвращает &Children
```

<a id="sym-1556405"></a>

## SUniformToolbarPanel::SetSlotPadding

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.cpp, строка 227 · function

```
void SUniformToolbarPanel::SetSlotPadding(TAttribute<FMargin> InSlotPadding)
```

AST · строки 227–231

```
229 Записывает в SlotPadding значение InSlotPadding
230 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1556406"></a>

## SUniformToolbarPanel::Slot

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.cpp, строка 233 · function

```
SUniformToolbarPanel::FSlot::FSlotArguments SUniformToolbarPanel::Slot()
```

AST · строки 233–236

```
235 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1556407"></a>

## SUniformToolbarPanel::AddSlot

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.cpp, строка 238 · function

```
SUniformToolbarPanel::FScopedWidgetSlotArguments SUniformToolbarPanel::AddSlot()
```

AST · строки 238–241

```
240 Возвращает FScopedWidgetSlotArguments{ MakeUnique<FSlot>(), Children, INDEX_NONE }
```

<a id="sym-1556408"></a>

## SUniformToolbarPanel::RemoveSlot

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.cpp, строка 243 · function

```
bool SUniformToolbarPanel::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

AST · строки 243–255

```
245 Цикл — for (int32 SlotIdx = 0; SlotIdx < Children.Num(); ++SlotIdx)
247   Если ( SlotWidget == Children[SlotIdx].GetWidget() )
249     Вызывает Children.RemoveAt(SlotIdx)
250     Возвращает true
254 Возвращает false
```

<a id="sym-1556409"></a>

## SUniformToolbarPanel::FSlot::FSlot

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.h, строка 30 · function

```
SUniformToolbarPanel::FSlot::FSlot()
```

AST · строки 30–34

```
31 Инициализирует — : TSlotBase<FSlot>() , TAlignmentWidgetSlotMixin<FSlot>(HAlign_Fill, VAlign_Fill)
33 Пустое тело функции.
```

<a id="sym-1556410"></a>

## SUniformToolbarPanel::FSlot::FSlot

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.h, строка 35 · function

```
SUniformToolbarPanel::FSlot::FSlot(const TSharedRef<SWidget> & InWidget)
```

AST · строки 35–39

```
36 Инициализирует — : TSlotBase<FSlot>(InWidget) , TAlignmentWidgetSlotMixin<FSlot>(HAlign_Fill, VAlign_Fill)
38 Пустое тело функции.
```

<a id="sym-1556411"></a>

## SUniformToolbarPanel::FSlot::SLATE_SLOT_BEGIN_ARGS_OneMixin

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.h, строка 41 · function

```
SUniformToolbarPanel::FSlot::SLATE_SLOT_BEGIN_ARGS_OneMixin(FSlot,TSlotBase<FSlot>,TAlignmentWidgetSlotMixin<FSlot>)
```

Границы Ctags · строки 41–48

```
46 Вызывает TSlotBase<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
47 Вызывает TAlignmentWidgetSlotMixin<FSlot>::ConstructMixin(SlotOwner, MoveTemp(InArgs))
```

<a id="sym-1556412"></a>

## SUniformToolbarPanel::SUniformToolbarPanel

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.h, строка 51 · prototype

```
SUniformToolbarPanel::SUniformToolbarPanel()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556400)

<a id="sym-1556413"></a>

## SUniformToolbarPanel::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.h, строка 53 · function

```
SUniformToolbarPanel::SLATE_BEGIN_ARGS(SUniformToolbarPanel)
```

AST · строки 53–61

```
54 Инициализирует — : _Orientation(EOrientation::Orient_Horizontal) , _SlotPadding(FMargin(0.0f)) , _MinDesiredSlotSize(FVector2D(0.0f,0.0f)) , _MaxUniformSize(0.0f) , _MinUniformSize(0.0f)
60 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1556414"></a>

## SUniformToolbarPanel::SLATE_SLOT_ARGUMENT

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.h, строка 64 · prototype

```
SUniformToolbarPanel::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

Комментарий исходника

```
Slot type supported by this panel
```

<a id="sym-1556415"></a>

## SUniformToolbarPanel::OnArrangeChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.h, строка 100 · prototype

```
void SUniformToolbarPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556402)

Комментарий исходника

```
~ Begin SPanel Interface
```

<a id="sym-1556416"></a>

## SUniformToolbarPanel::GetChildren

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.h, строка 101 · prototype

```
FChildren * SUniformToolbarPanel::GetChildren()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556404)

<a id="sym-1556417"></a>

## SUniformToolbarPanel::SetSlotPadding

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.h, строка 105 · prototype

```
void SUniformToolbarPanel::SetSlotPadding(TAttribute<FMargin> InSlotPadding)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556405)

Комментарий исходника

```
See SlotPadding attribute
```

<a id="sym-1556418"></a>

## SUniformToolbarPanel::Slot

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.h, строка 110 · prototype

```
FSlot::FSlotArguments SUniformToolbarPanel::Slot()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556406)

Комментарий исходника

```
Used by declarative syntax to create a Slot in the specified Column, Row.
```

<a id="sym-1556419"></a>

## SUniformToolbarPanel::AddSlot

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.h, строка 118 · prototype

```
FScopedWidgetSlotArguments SUniformToolbarPanel::AddSlot()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556407)

Комментарий исходника

```
Dynamically add a new slot to the Panel

@return A reference to the newly-added slot
```

<a id="sym-1556420"></a>

## SUniformToolbarPanel::RemoveSlot

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.h, строка 126 · prototype

```
bool SUniformToolbarPanel::RemoveSlot(const TSharedRef<SWidget> & SlotWidget)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556408)

Комментарий исходника

```
Removes a slot from this panel which contains the specified SWidget

@param SlotWidget The widget to match when searching through the slots
@returns The true if the slot was removed and false if no slot was found matching the widget
```

<a id="sym-1556421"></a>

## SUniformToolbarPanel::GetClippedIndex

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.h, строка 131 · function

```
int32 SUniformToolbarPanel::GetClippedIndex() const
```

AST · строки 131–131

```
131 Возвращает ClippedIndex
```

<a id="sym-1556422"></a>

## SUniformToolbarPanel::ComputeDesiredSize

Source/Runtime/Slate/Private/Framework/MultiBox/SUniformToolbarPanel.h, строка 134 · prototype

```
FVector2D SUniformToolbarPanel::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556403)

<a id="sym-1556423"></a>

## FWidgetBlock::FWidgetBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.cpp, строка 10 · function

```
FWidgetBlock::FWidgetBlock(TSharedRef<SWidget> InContent,const FText & InLabel,const TAttribute<FText> & InToolTipText,const FMenuEntryStyleParams & InStyleParams,const TAttribute<FSlateIcon> & InIcon)
```

AST · строки 10–18

```
11 Инициализирует — : FMultiBlock(nullptr, nullptr, NAME_None, EMultiBlockType::Widget) , ContentWidget(InContent) , Label(InLabel) , ToolTipText(InToolTipText) , Icon(InIcon) , StyleParams(InStyleParams)
17 Пустое тело функции.
```

<a id="sym-1556424"></a>

## FWidgetBlock::SetCustomMenuDelegate

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.cpp, строка 20 · function

```
void FWidgetBlock::SetCustomMenuDelegate(FNewMenuDelegate & InCustomMenuDelegate)
```

Выполняет присваивание CustomMenuDelegate из InCustomMenuDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в CustomMenuDelegate значение InCustomMenuDelegate
```

<a id="sym-1556425"></a>

## FWidgetBlock::CreateMenuEntry

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.cpp, строка 25 · function

```
void FWidgetBlock::CreateMenuEntry(FMenuBuilder & MenuBuilder) const
```

AST · строки 25–40

```
27 Если ( CustomMenuDelegate.IsBound() )
29   Вызывает CustomMenuDelegate.Execute(MenuBuilder)
31 Иначе
33   Объявляет — FText EntryLabel = (!Label.IsEmpty()) ? Label : NSLOCTEXT("WidgetBlock", "CustomControl", "Custom Control");
35   Объявляет — FMenuEntryStyleParams MenuStyleParams;
36   Записывает в MenuStyleParams.bNoIndent значение true
38   Вызывает MenuBuilder.AddWidget(ContentWidget, FText::GetEmpty(), MenuStyleParams)
```

<a id="sym-1556426"></a>

## FWidgetBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.cpp, строка 47 · function

```
TSharedRef<class IMultiBlockBaseWidget> FWidgetBlock::ConstructWidget() const
```

AST · строки 47–51

```
49 Возвращает SNew( SWidgetBlock ) .Cursor(EMouseCursor::Default)
```

<a id="sym-1556427"></a>

## FWidgetBlock::GetAlignmentOverrides

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.cpp, строка 53 · function

```
bool FWidgetBlock::GetAlignmentOverrides(FMenuEntryStyleParams & OutAlignmentParameters) const
```

AST · строки 53–73

```
55 Записывает в OutAlignmentParameters.HorizontalAlignment значение StyleParams.HorizontalAlignment
56 Записывает в OutAlignmentParameters.VerticalAlignment значение StyleParams.VerticalAlignment.Get(VAlign_Fill)
58 Если (StyleParams.SizeRule.IsSet())
60   Записывает в OutAlignmentParameters.SizeRule значение StyleParams.SizeRule
61   Записывает в OutAlignmentParameters.FillSize значение StyleParams.FillSize
62   Записывает в OutAlignmentParameters.FillSizeMin значение StyleParams.FillSizeMin
64 Иначе
64   Если (StyleParams.HorizontalAlignment == HAlign_Fill)
66     Записывает в OutAlignmentParameters.SizeRule значение FSizeParam::ESizeRule::SizeRule_Auto
69 Записывает в OutAlignmentParameters.MinimumSize значение StyleParams.MinimumSize
70 Записывает в OutAlignmentParameters.MaximumSize значение StyleParams.MaximumSize
72 Возвращает true
```

<a id="sym-1556428"></a>

## SWidgetBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.cpp, строка 80 · function

```
void SWidgetBlock::Construct(const FArguments & InArgs)
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-1556429"></a>

## SWidgetBlock::BuildMultiBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.cpp, строка 87 · function

```
void SWidgetBlock::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

AST · строки 87–243

```
89 Объявляет — const TSharedPtr<SMultiBoxWidget> OwnerMultiBoxWidgetPinned = OwnerMultiBoxWidget.Pin();
91 Объявляет — TSharedPtr< const FMultiBox > MultiBox = OwnerMultiBoxWidgetPinned->GetMultiBox();
92 Объявляет — const TSharedRef<const FWidgetBlock> WidgetBlock = StaticCastSharedRef<const FWidgetBlock>(MultiBlock.ToSharedRef());
94 Объявляет — const bool bHasLabel = !WidgetBlock->Label.IsEmpty();
97 Объявляет — EVerticalAlignment ContentVerticalAlignment = bHasLabel ? VAlign_Center : VAlign_Fill;
100 Объявляет — FMargin Padding;
101 Объявляет — const FTextBlockStyle* LabelStyle = nullptr;
102 Если (StyleSet->HasWidgetStyle<FToolBarStyle>(StyleName))
104   Объявляет — const FToolBarStyle& ToolBarStyle = StyleSet->GetWidgetStyle<FToolBarStyle>(StyleName);
106   Записывает в Padding значение WidgetBlock->StyleParams.bNoIndent ? ToolBarStyle.BlockPadding : ToolBarStyle.IndentedBlockPadding
107   Записывает в LabelStyle значение &ToolBarStyle.LabelStyle
109   Если (ToolBarStyle.VerticalAlignmentOverride.IsSet())
111     Записывает в ContentVerticalAlignment значение ToolBarStyle.VerticalAlignmentOverride.GetValue()
114 Иначе
116   Записывает в Padding значение WidgetBlock->StyleParams.bNoIndent ? StyleSet->GetMargin(StyleName, ".Block.Padding") : StyleSet->GetMargin(StyleName, ".Block.IndentedPadding")
117   Записывает в LabelStyle значение &StyleSet->GetWidgetStyle<FTextBlockStyle>(ISlateStyle::Join(StyleName, ".Label"))
120 Если (WidgetBlock->StyleParams.VerticalAlignment.IsSet())
122   Записывает в ContentVerticalAlignment значение WidgetBlock->StyleParams.VerticalAlignment.GetValue()
125 Если (OwnerMultiBoxWidgetPinned->GetMultiBox()->GetType() == EMultiBoxType::Menu)
128   Записывает в Padding значение Padding + FMargin(14, 0, 8, 0)
131   Если (!bHasLabel)
134     Записывает в Padding значение FMargin(1)
140 Объявляет — FText SearchLabel = WidgetBlock->Label;
141 Объявляет — TAttribute<FText> SearchHighlightText;
143 Если ( OwnerMultiBoxWidgetPinned->GetMultiBox()->GetType() == EMultiBoxType::Menu && OwnerMultiBoxWidgetPinned->GetSearchable())
145   Вызывает SearchHighlightText.Bind(OwnerMultiBoxWidgetPinned.Get(), &SMultiBoxWidget::GetSearchText)
147   Если (!bHasLabel)
149     Объявляет — TSharedRef<SWidget> TextBlock = FindTextBlockWidget(WidgetBlock->ContentWidget);
150     Если (TextBlock != SNullWidget::NullWidget )
153       Объявляет — TSharedRef<STextBlock> TheTextBlock = StaticCastSharedRef<STextBlock>(TextBlock);
154       Вызывает TheTextBlock->SetHighlightText(SearchHighlightText)
156       Записывает в SearchLabel значение TheTextBlock.Get().GetText()
161 Объявляет — const TSharedRef<SWidget> ThisWidget = this->AsWidget();
164 Вызывает OwnerMultiBoxWidgetPinned->AddElement(ThisWidget, SearchLabel, MultiBlock->GetSearchable())
167 Если (OwnerMultiBoxWidgetPinned->GetSearchTextWidget() && OwnerMultiBoxWidgetPinned->GetSearchTextWidget()->GetParentWidget() == WidgetBlock->ContentWidget)
169   Вызывает OwnerMultiBoxWidgetPinned->SetSearchBlockWidget(ThisWidget)
172 Объявляет — static constexpr float IconRightPadding = 4.f;
175 Объявляет — TSharedRef<SWidget> IconWidget = SNullWidget::NullWidget;
176 Если (WidgetBlock->Icon.IsSet())
178   Объявляет — const FSlateIcon& ActualIcon = WidgetBlock->Icon.Get();
179   Объявляет — const FSlateBrush* IconBrush = ActualIcon.GetIcon();
180   Если (IconBrush->GetResourceName() != NAME_None)
182     Записывает в IconWidget значение SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(IconBrush)
188 Объявляет — const float MenuIconSize = StyleSet->GetFloat(StyleName, ".MenuIconSize", 16.f);
191 Операция — ChildSlot .Padding( Padding ) // Large left margin mimics the indent of normal menu items when bNoIndent is false [ SNew(SHorizontalBox) .ToolTip(FMultiBoxSettings::ToolTipConstructor.Execute(WidgetBlock->ToolTipText, nullptr, nullptr, /*ShowActionShortcut=*/ false )) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2, 0, 6, 0)) [ SNew(SBox) .Visibility(IconWidget != SNullWidget::NullWidget ? EVisibility::Visible : EVisibility::Collapsed) .WidthOverride(MenuIconSize + 2) .HeightOverride(MenuIconSize) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(MenuIconSize) .HeightOverride(MenuIconSize) [ IconWidget ] ] ] + SHorizontalBox::Slot() .Padding(FMargin(2, 0, 6, 0)) .AutoWidth() [ SNew(SHorizontalBox) .Visibility(bHasLabel ? EVisibility::Visible : EVisibility::Collapsed) + SHorizontalBox::Slot() .AutoWidth() .Padding(bHasLabel ? FMargin(0.f, 0.f, IconRightPadding, 0.f) : FMargin(0)) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(LabelStyle) .Text(WidgetBlock->Label) .HighlightText(SearchHighlightText) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.ForegroundHover")) ] ] +SHorizontalBox::Slot() .VAlign(ContentVerticalAlignment) .FillWidth(1.f) [ WidgetBlock->ContentWidget ] ]
242 Вызывает SetVisibility(MultiBlock->GetVisibilityOverride())
```

<a id="sym-1556430"></a>

## SWidgetBlock::FindTextBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.cpp, строка 245 · function

```
TSharedRef<SWidget> SWidgetBlock::FindTextBlockWidget(TSharedRef<SWidget> Content)
```

AST · строки 245–264

```
247 Если (Content->GetType() == FName("STextBlock"))
249   Возвращает Content
252 Объявляет — FChildren* Children = Content->GetChildren();
253 Объявляет — int32 NumChildren = Children->Num();
255 Цикл — for( int32 Index = 0; Index < NumChildren; ++Index )
257   Объявляет — TSharedRef<SWidget> Found = FindTextBlockWidget( Children->GetChildAt( Index ));
258   Если (Found != SNullWidget::NullWidget)
260     Возвращает Found
263 Возвращает SNullWidget::NullWidget
```

<a id="sym-1556431"></a>

## SWidgetBlock::OnMouseEnter

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.cpp, строка 266 · function

```
void SWidgetBlock::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 266–280

```
269 Объявляет — TSharedPtr<SMultiBoxWidget> OwnerMultiBoxWidgetPinned = OwnerMultiBoxWidget.Pin();
270 Если (OwnerMultiBoxWidgetPinned->GetMultiBox()->GetType() == EMultiBoxType::Menu)
272   Объявляет — const TSharedPtr< const SMenuAnchor > OpenedMenuAnchor( OwnerMultiBoxWidgetPinned->GetOpenMenu() );
273   Если ( OpenedMenuAnchor.IsValid() && OpenedMenuAnchor->IsOpen() )
275     Вызывает OwnerMultiBoxWidgetPinned->CloseSummonedMenus()
279 Вызывает SMultiBlockBaseWidget::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-1556432"></a>

## FWidgetBlock::FWidgetBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.h, строка 28 · prototype

```
FWidgetBlock::FWidgetBlock(TSharedRef<SWidget> InContent,const FText & InLabel,const TAttribute<FText> & InToolTipText=FText (),const FMenuEntryStyleParams & InStyleParams=FMenuEntryStyleParams (),const TAttribute<FSlateIcon> & InIcon=TAttribute<FSlateIcon> ())
```

[Разбор связанной реализации](symbols-1557.md#sym-1556423)

Комментарий исходника

```
Constructor

@param	InContent					The widget to place in the block
@param	InLabel						Optional label text to be added to the left of the content
@param	InToolTipText				Optional tooltip text to be added to the widget and label
@param	InStyleParams				Optional additional style parameters. @see FMenuEntryStyleParams
@param	InIcon						Optional icon to be shown to the left of the label/content
```

<a id="sym-1556433"></a>

## FWidgetBlock::CreateMenuEntry

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.h, строка 31 · prototype

```
void FWidgetBlock::CreateMenuEntry(class FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556425)

Комментарий исходника

```
FMultiBlock interface
```

<a id="sym-1556434"></a>

## FWidgetBlock::SetCustomMenuDelegate

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.h, строка 34 · prototype

```
void FWidgetBlock::SetCustomMenuDelegate(FNewMenuDelegate & InOnFillMenuDelegate)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556424)

Комментарий исходника

```
Set optional delegate to customize when a menu appears instead of the widget, such as in toolbars
```

<a id="sym-1556435"></a>

## FWidgetBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.h, строка 39 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FWidgetBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556426)

Комментарий исходника

```
FMultiBlock private interface
```

<a id="sym-1556436"></a>

## FWidgetBlock::GetAlignmentOverrides

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.h, строка 40 · prototype

```
bool FWidgetBlock::GetAlignmentOverrides(FMenuEntryStyleParams & OutAlignmentParameters) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556427)

<a id="sym-1556437"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.h, строка 72 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-1556438"></a>

## SWidgetBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.h, строка 84 · function

```
SWidgetBlock::SLATE_BEGIN_ARGS(SWidgetBlock)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1556439"></a>

## SWidgetBlock::SLATE_END_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.h, строка 85 · prototype

```
SWidgetBlock::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1556440"></a>

## SWidgetBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.h, строка 98 · prototype

```
void SWidgetBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556428)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1556441"></a>

## SWidgetBlock::OnMouseEnter

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.h, строка 101 · prototype

```
void SWidgetBlock::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556431)

<a id="sym-1556442"></a>

## SWidgetBlock::FindTextBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SWidgetBlock.h, строка 111 · prototype

```
TSharedRef<SWidget> SWidgetBlock::FindTextBlockWidget(TSharedRef<SWidget> Content)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556430)

Комментарий исходника

```
Finds the STextBlock that gets displayed in the UI

@param Content	Widget to check for an STextBlock
@return	The STextBlock widget found
```

<a id="sym-1556443"></a>

## UE::ToolMenuCustomization::Private::HandleToolMenuProfile

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 7 · function

```
void UE::ToolMenuCustomization::Private::HandleToolMenuProfile(FToolMenuProfile & Result,const FToolMenuProfile * Current)
```

AST · строки 7–51

```
9 Если (!Current)
11   Завершает вызов без значения
14 Если (Current->IsSuppressExtenders() && !Result.IsSuppressExtenders())
16   Записывает в Result.SuppressExtenders значение Current->SuppressExtenders
19 Перебор — for (const auto& EntryIterator : Current->Entries)
21   Если (FCustomizedToolMenuEntry* ExistingEntry = Result.FindEntry(EntryIterator.Key))
23     Если (EntryIterator.Value.Visibility != ECustomizedToolMenuVisibility::None)
25       Записывает в ExistingEntry->Visibility значение EntryIterator.Value.Visibility
28   Иначе
30     Вызывает Result.Entries.Add(EntryIterator.Key, EntryIterator.Value)
34 Перебор — for (const auto& SectionIterator : Current->Sections)
36   Если (FCustomizedToolMenuSection* ExistingSection = Result.FindSection(SectionIterator.Key))
38     Если (SectionIterator.Value.Visibility != ECustomizedToolMenuVisibility::None)
40       Записывает в ExistingSection->Visibility значение SectionIterator.Value.Visibility
43   Иначе
45     Вызывает Result.Sections.Add(SectionIterator.Key, SectionIterator.Value)
49 Вызывает Result.MenuPermissions.Append(Current->MenuPermissions)
```

<a id="sym-1556444"></a>

## UE::ToolMenuCustomization::Private::HandleToolMenuCustomization

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 53 · function

```
void UE::ToolMenuCustomization::Private::HandleToolMenuCustomization(FCustomizedToolMenu & Result,const FCustomizedToolMenu * Current)
```

AST · строки 53–64

```
55 Если (Current->SectionOrder.Num() > 0)
57   Записывает в Result.SectionOrder значение Current->SectionOrder
60 Перебор — for (const auto& SectionEntryOrderIterator : Current->EntryOrder)
62   Вызывает Result.EntryOrder.Add(SectionEntryOrderIterator.Key, SectionEntryOrderIterator.Value)
```

<a id="sym-1556445"></a>

## FToolMenuProfile::FindEntry

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 68 · function

```
FCustomizedToolMenuEntry * FToolMenuProfile::FindEntry(const FName InEntryName)
```

Возвращает результат Entries.Find с аргументами InEntryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–72

```
70 Возвращает Entries.Find(InEntryName)
```

<a id="sym-1556446"></a>

## FToolMenuProfile::FindEntry

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 74 · function

```
const FCustomizedToolMenuEntry * FToolMenuProfile::FindEntry(const FName InEntryName) const
```

Возвращает результат Entries.Find с аргументами InEntryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–78

```
76 Возвращает Entries.Find(InEntryName)
```

<a id="sym-1556447"></a>

## FToolMenuProfile::AddEntry

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 80 · function

```
FCustomizedToolMenuEntry * FToolMenuProfile::AddEntry(const FName InEntryName)
```

AST · строки 80–83

```
82 Возвращает &Entries.FindOrAdd(InEntryName)
```

<a id="sym-1556448"></a>

## FToolMenuProfile::GetEntryVisiblity

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 85 · function

```
ECustomizedToolMenuVisibility FToolMenuProfile::GetEntryVisiblity(const FName InEntryName) const
```

AST · строки 85–93

```
87 Если (const FCustomizedToolMenuEntry* Found = FindEntry(InEntryName))
89   Возвращает Found->Visibility
92 Возвращает ECustomizedToolMenuVisibility::None
```

<a id="sym-1556449"></a>

## FToolMenuProfile::IsEntryHidden

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 95 · function

```
bool FToolMenuProfile::IsEntryHidden(const FName InEntryName) const
```

AST · строки 95–98

```
97 Возвращает GetEntryVisiblity(InEntryName) == ECustomizedToolMenuVisibility::Hidden
```

<a id="sym-1556450"></a>

## FToolMenuProfile::FindSection

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 100 · function

```
FCustomizedToolMenuSection * FToolMenuProfile::FindSection(const FName InSectionName)
```

Возвращает результат Sections.Find с аргументами InSectionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–104

```
102 Возвращает Sections.Find(InSectionName)
```

<a id="sym-1556451"></a>

## FToolMenuProfile::FindSection

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 106 · function

```
const FCustomizedToolMenuSection * FToolMenuProfile::FindSection(const FName InSectionName) const
```

Возвращает результат Sections.Find с аргументами InSectionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–110

```
108 Возвращает Sections.Find(InSectionName)
```

<a id="sym-1556452"></a>

## FToolMenuProfile::AddSection

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 112 · function

```
FCustomizedToolMenuSection * FToolMenuProfile::AddSection(const FName InSectionName)
```

AST · строки 112–115

```
114 Возвращает &Sections.FindOrAdd(InSectionName)
```

<a id="sym-1556453"></a>

## FToolMenuProfile::GetSectionVisiblity

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 117 · function

```
ECustomizedToolMenuVisibility FToolMenuProfile::GetSectionVisiblity(const FName InSectionName) const
```

AST · строки 117–125

```
119 Если (const FCustomizedToolMenuSection* Found = FindSection(InSectionName))
121   Возвращает Found->Visibility
124 Возвращает ECustomizedToolMenuVisibility::None
```

<a id="sym-1556454"></a>

## FToolMenuProfile::IsSectionHidden

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 127 · function

```
bool FToolMenuProfile::IsSectionHidden(const FName InEntryName) const
```

AST · строки 127–130

```
129 Возвращает GetSectionVisiblity(InEntryName) == ECustomizedToolMenuVisibility::Hidden
```

<a id="sym-1556455"></a>

## FToolMenuProfile::SetSuppressExtenders

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 132 · function

```
void FToolMenuProfile::SetSuppressExtenders(const FName InOwnerName,const bool bInSuppress)
```

AST · строки 132–142

```
134 Если (bInSuppress)
136   Вызывает SuppressExtenders.AddUnique(InOwnerName)
138 Иначе
140   Вызывает SuppressExtenders.Remove(InOwnerName)
```

<a id="sym-1556456"></a>

## FToolMenuProfile::IsSuppressExtenders

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 144 · function

```
bool FToolMenuProfile::IsSuppressExtenders() const
```

AST · строки 144–147

```
146 Возвращает !SuppressExtenders.IsEmpty()
```

<a id="sym-1556457"></a>

## FCustomizedToolMenu::GetEntrySectionName

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 149 · function

```
FName FCustomizedToolMenu::GetEntrySectionName(const FName InEntryName) const
```

AST · строки 149–160

```
151 Перебор — for (auto& It : EntryOrder)
153   Если (It.Value.Names.Contains(InEntryName))
155     Возвращает It.Key
159 Возвращает NAME_None
```

<a id="sym-1556458"></a>

## FToolMenuProfileHierarchy::GenerateFlattenedMenuProfile

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 162 · function

```
FToolMenuProfile FToolMenuProfileHierarchy::GenerateFlattenedMenuProfile() const
```

AST · строки 162–179

```
166 Объявляет — FToolMenuProfile Destination;
168 Перебор — for (const FToolMenuProfile* Current : ProfileHierarchy)
170   Вызывает UE::ToolMenuCustomization::Private::HandleToolMenuProfile(Destination, Current)
173 Перебор — for (const FToolMenuProfile* Current : RuntimeProfileHierarchy)
175   Вызывает UE::ToolMenuCustomization::Private::HandleToolMenuProfile(Destination, Current)
178 Возвращает Destination
```

<a id="sym-1556459"></a>

## FCustomizedToolMenuHierarchy::GetEntrySectionName

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 181 · function

```
FName FCustomizedToolMenuHierarchy::GetEntrySectionName(const FName InEntryName) const
```

AST · строки 181–196

```
183 Цикл — for (int32 i = Hierarchy.Num() - 1; i >= 0; --i)
185   Если (Hierarchy[i])
187     Объявляет — FName SectionName = Hierarchy[i]->GetEntrySectionName(InEntryName);
188     Если (SectionName != NAME_None)
190       Возвращает SectionName
195 Возвращает NAME_None
```

<a id="sym-1556460"></a>

## FCustomizedToolMenuHierarchy::IsEntryHidden

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 198 · function

```
bool FCustomizedToolMenuHierarchy::IsEntryHidden(const FName InEntryName) const
```

AST · строки 198–219

```
200 Цикл — for (int32 i = Hierarchy.Num() - 1; i >= 0; --i)
202   Если (Hierarchy[i])
204     Если (const FCustomizedToolMenuEntry* Found = Hierarchy[i]->FindEntry(InEntryName))
206       Если (Found->Visibility == ECustomizedToolMenuVisibility::Hidden)
208         Возвращает true
210       Иначе
210         Если (Found->Visibility == ECustomizedToolMenuVisibility::Visible)
212           Возвращает false
218 Возвращает false
```

<a id="sym-1556461"></a>

## FCustomizedToolMenuHierarchy::IsSectionHidden

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 221 · function

```
bool FCustomizedToolMenuHierarchy::IsSectionHidden(const FName InSectionName) const
```

AST · строки 221–242

```
223 Цикл — for (int32 i = Hierarchy.Num() - 1; i >= 0; --i)
225   Если (Hierarchy[i])
227     Если (const FCustomizedToolMenuSection* Found = Hierarchy[i]->FindSection(InSectionName))
229       Если (Found->Visibility == ECustomizedToolMenuVisibility::Hidden)
231         Возвращает true
233       Иначе
233         Если (Found->Visibility == ECustomizedToolMenuVisibility::Visible)
235           Возвращает false
241 Возвращает false
```

<a id="sym-1556462"></a>

## FCustomizedToolMenuHierarchy::IsSuppressExtenders

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 244 · function

```
bool FCustomizedToolMenuHierarchy::IsSuppressExtenders() const
```

AST · строки 244–258

```
246 Цикл — for (int32 i = Hierarchy.Num() - 1; i >= 0; --i)
248   Если (Hierarchy[i])
250     Если (Hierarchy[i]->IsSuppressExtenders())
252       Возвращает true
257 Возвращает false
```

<a id="sym-1556463"></a>

## FCustomizedToolMenuHierarchy::GenerateFlattened

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 260 · function

```
FCustomizedToolMenu FCustomizedToolMenuHierarchy::GenerateFlattened() const
```

AST · строки 260–334

```
262 Объявляет — static auto HandleCustomizedToolMenu = [](FCustomizedToolMenu& Result, const FCustomizedToolMenu* Current) { if (!Current) { return; } if (Current->IsSuppressExtenders() && !Result.IsSuppressExtenders()) { Result.SuppressExtenders = Current->SuppressExtenders; } if (Current->SectionOrder.Num() > 0) { Result.SectionOrder = Current->SectionOrder; } for (const auto& SectionEntryOrderIterator : Current->EntryOrder) { Result.EntryOrder.Add(SectionEntryOrderIterator.Key, SectionEntryOrderIterator.Value); } for (const auto& EntryIterator : Current->Entries) { if (FCustomizedToolMenuEntry* ExistingEntry = Result.FindEntry(EntryIterator.Key)) { if (EntryIterator.Value.Visibility != ECustomizedToolMenuVisibility::None) { ExistingEntry->Visibility = EntryIterator.Value.Visibility; } } else { Result.Entries.Add(EntryIterator.Key, EntryIterator.Value); } } for (const auto& SectionIterator : Current->Sections) { if (FCustomizedToolMenuSection* ExistingSection = Result.FindSection(SectionIterator.Key)) { if (SectionIterator.Value.Visibility != ECustomizedToolMenuVisibility::None) { ExistingSection->Visibility = SectionIterator.Value.Visibility; } } else { Result.Sections.Add(SectionIterator.Key, SectionIterator.Value); } } Result.MenuPermissions.Append(Current->MenuPermissions); };
319 Объявляет — FCustomizedToolMenu Destination;
321 Перебор — for (const FCustomizedToolMenu* Current : Hierarchy)
323   Вызывает UE::ToolMenuCustomization::Private::HandleToolMenuProfile(Destination, Current)
324   Вызывает UE::ToolMenuCustomization::Private::HandleToolMenuCustomization(Destination, Current)
327 Перебор — for (const FCustomizedToolMenu* Current : RuntimeHierarchy)
329   Вызывает UE::ToolMenuCustomization::Private::HandleToolMenuProfile(Destination, Current)
330   Вызывает UE::ToolMenuCustomization::Private::HandleToolMenuCustomization(Destination, Current)
333 Возвращает Destination
```

<a id="sym-1556464"></a>

## FCustomizedToolMenuHierarchy::GenerateFlattened::__anone1d5fa670102

Source/Runtime/Slate/Private/Framework/MultiBox/ToolMenuCustomization.cpp, строка 263 · function

```
FCustomizedToolMenuHierarchy::GenerateFlattened::__anone1d5fa670102(FCustomizedToolMenu& Result, const FCustomizedToolMenu* Current)
```

Лямбда AST · строки 263–315

```
262 Захват лямбды — []
264 Если (!Current)
266   Завершает вызов без значения
269 Если (Current->IsSuppressExtenders() && !Result.IsSuppressExtenders())
271   Записывает в Result.SuppressExtenders значение Current->SuppressExtenders
274 Если (Current->SectionOrder.Num() > 0)
276   Записывает в Result.SectionOrder значение Current->SectionOrder
279 Перебор — for (const auto& SectionEntryOrderIterator : Current->EntryOrder)
281   Вызывает Result.EntryOrder.Add(SectionEntryOrderIterator.Key, SectionEntryOrderIterator.Value)
284 Перебор — for (const auto& EntryIterator : Current->Entries)
286   Если (FCustomizedToolMenuEntry* ExistingEntry = Result.FindEntry(EntryIterator.Key))
288     Если (EntryIterator.Value.Visibility != ECustomizedToolMenuVisibility::None)
290       Записывает в ExistingEntry->Visibility значение EntryIterator.Value.Visibility
293   Иначе
295     Вызывает Result.Entries.Add(EntryIterator.Key, EntryIterator.Value)
299 Перебор — for (const auto& SectionIterator : Current->Sections)
301   Если (FCustomizedToolMenuSection* ExistingSection = Result.FindSection(SectionIterator.Key))
303     Если (SectionIterator.Value.Visibility != ECustomizedToolMenuVisibility::None)
305       Записывает в ExistingSection->Visibility значение SectionIterator.Value.Visibility
308   Иначе
310     Вызывает Result.Sections.Add(SectionIterator.Key, SectionIterator.Value)
314 Вызывает Result.MenuPermissions.Append(Current->MenuPermissions)
```

<a id="sym-1556465"></a>

## FSlateNotificationManager::FRegionalNotificationList::FRegionalNotificationList

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 20 · function

```
FSlateNotificationManager::FRegionalNotificationList::FRegionalNotificationList(const FSlateRect & InRectangle)
```

Границы Ctags · строки 20–24

```
22 Пустое тело функции.
```

<a id="sym-1556466"></a>

## FSlateNotificationManager::FRegionalNotificationList::RemoveDeadNotifications

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 26 · function

```
void FSlateNotificationManager::FRegionalNotificationList::RemoveDeadNotifications()
```

Границы Ctags · строки 26–42

```
29 Цикл — for (int32 ListIndex = Notifications.Num() - 1; ListIndex >= 0; --ListIndex)
31   Если (Notifications[ListIndex]->bDone)
33     Объявляет — TSharedPtr<SWindow> PinnedWindow = Notifications[ListIndex]->ParentWindowPtr.Pin();
34     Если ( PinnedWindow.IsValid() )
36       Вызывает PinnedWindow->RequestDestroyWindow()
39     Вызывает Notifications.RemoveAt(ListIndex)
```

<a id="sym-1556467"></a>

## FSlateNotificationManager::FRegionalNotificationList::Arrange

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 44 · function

```
void FSlateNotificationManager::FRegionalNotificationList::Arrange()
```

Границы Ctags · строки 44–104

```
47 Объявляет — static const float StausBarHeight = FAppStyle::Get().GetFloat("StatusBar.Height", nullptr, 0.0f);
49 Объявляет — const FVector2D ScaledOffset = NotificationManagerConstants::NotificationOffset;
53 Объявляет — TSharedPtr<SWindow> PinnedAnchorWindow = AnchorWindow.Pin();
54 Объявляет — const bool bAnchorToParent = FPlatformApplicationMisc::RequiresParentedNotifications() && PinnedAnchorWindow.IsValid();
55 Объявляет — const FSlateRect AnchorRect = bAnchorToParent ? PinnedAnchorWindow->GetClientRectInScreen() : Region;
57 Объявляет — FVector2D AnchorPoint( AnchorRect.Right - ScaledOffset.X, AnchorRect.Bottom - (ScaledOffset.Y + StausBarHeight));
61 Цикл — for (int32 ListIndex = Notifications.Num() - 1; ListIndex >= 0; --ListIndex)
63   Объявляет — TSharedPtr<SWindow> PinnedWindow = Notifications[ListIndex]->ParentWindowPtr.Pin();
64   Если ( PinnedWindow.IsValid() )
66     Объявляет — const float StackOffset = ScaledOffset.Y * ((Notifications.Num() - 1) - ListIndex);
68     Ветка препроцессора — #if PLATFORM_MAC
72       Вызывает PinnedWindow->SlatePrepass(FSlateApplicationBase::Get().GetApplicationScale() * PinnedWindow->GetDPIScaleFactor())
74     Объявляет — const FVector2D DesiredSize = PinnedWindow->GetDesiredSize();
76     Объявляет — const FVector2D NewPosition(AnchorPoint.X - DesiredSize.X, AnchorPoint.Y - DesiredSize.Y - StackOffset);
79     Если (AnchorRect.ContainsPoint(NewPosition))
81       Если ( NewPosition != PinnedWindow->GetPositionInScreen() && DesiredSize != PinnedWindow->GetSizeInScreen())
83         Вызывает PinnedWindow->ReshapeWindow( NewPosition, DesiredSize )
85       Иначе
85         Если (NewPosition != PinnedWindow->GetPositionInScreen())
87           Вызывает PinnedWindow->MoveWindowTo(NewPosition)
91       Если (!PinnedWindow->IsVisible())
93         Вызывает PinnedWindow->ShowWindow()
96     Иначе
96       Если (PinnedWindow->IsVisible())
98         Вызывает PinnedWindow->HideWindow()
101     Обновляет AnchorPoint.Y операцией -= с DesiredSize.Y
```

<a id="sym-1556468"></a>

## FSlateNotificationManager::Get

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 107 · function

```
FSlateNotificationManager & FSlateNotificationManager::Get()
```

Границы Ctags · строки 107–111

```
109 Объявляет — static FSlateNotificationManager Instance;
110 Возвращает Instance
```

<a id="sym-1556469"></a>

## FSlateNotificationManager::FSlateNotificationManager

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 113 · function

```
FSlateNotificationManager::FSlateNotificationManager()
```

AST · строки 113–119

```
113 Инициализирует — : CVarAllowNotifications(TEXT("Slate.bAllowNotifications"), bAllowNotifications, *LOCTEXT("AllowDescription", "If false, then notifications will not be displayed to the user.").ToString())
118 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FSlateNotificationManager::ShutdownOnPreExit)
```

<a id="sym-1556470"></a>

## FSlateNotificationManager::ShutdownOnPreExit

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 121 · function

```
void FSlateNotificationManager::ShutdownOnPreExit()
```

AST · строки 121–130

```
123 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
125 Вызывает RegionalLists.Empty()
127 Объявляет — FScopeLock Lock(&StagedNotificationCS);
128 Вызывает StagedNotifications.Empty()
```

<a id="sym-1556471"></a>

## FSlateNotificationManager::SetRootWindow

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 132 · function

```
void FSlateNotificationManager::SetRootWindow(const TSharedRef<SWindow> InRootWindow)
```

Выполняет присваивание RootWindowPtr из InRootWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в RootWindowPtr значение InRootWindow
```

<a id="sym-1556472"></a>

## FSlateNotificationManager::CreateStackForArea

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 137 · function

```
TSharedRef<SNotificationList> FSlateNotificationManager::CreateStackForArea(const FSlateRect & InRectangle,TSharedPtr<SWindow> Window)
```

AST · строки 137–242

```
140 Операция — #define ONE_WINDOW_FOR_NOTIFICATIONS 0
141 Ветка препроцессора — #if ONE_WINDOW_FOR_NOTIFICATIONS
142   Перебор — for (FRegionalNotificationList& List : RegionalLists)
144     Если (FSlateRect::IsRectangleContained(List.Region, InRectangle))
146       Возвращает List.Notifications[0]
150   Объявляет — TSharedRef<SNotificationList> NewNotificationList = SNew(SNotificationList);
151   Объявляет — TSharedRef<SWindow> NotificationWindow = SWindow::MakeNotificationWindow();
152   Вызывает NotificationWindow->SetContent(NewNotificationList)
153   Записывает в NewNotificationList->ParentWindowPtr значение NotificationWindow
155   Если (Window.IsValid())
157     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NotificationWindow, Window.ToSharedRef())
159   Иначе
161     Вызывает FSlateApplication::Get().AddWindow(NotificationWindow)
164   Если (!FSlateApplication::Get().GetActiveModalWindow().IsValid())
166     Если (NotificationWindow->IsActive() || NotificationWindow->HasActiveParent())
168       Вызывает NotificationWindow->BringToFront()
173   Объявляет — FRegionalNotificationList NewList(FSlateApplication::Get().GetWorkArea(InRectangle));
174   Вызывает NewList.Notifications.Add(NewNotificationList)
175   Вызывает RegionalLists.Add(NewList)
177   Возвращает NewNotificationList
178   Ветка препроцессора — #else
179     Объявляет — TSharedRef<SNotificationList> NotificationList = SNew(SNotificationList);
180     Объявляет — TSharedRef<SWindow> NotificationWindow = SWindow::MakeNotificationWindow();
181     Вызывает NotificationWindow->SetContent(NotificationList)
182     Записывает в NotificationList->ParentWindowPtr значение NotificationWindow
190     Объявляет — const bool bParentedToWindow = Window.IsValid() && Window->IsVisible() && !Window->IsWindowMinimized() && Window->GetNativeWindow().IsValid() && Window->GetNativeWindow()->GetOSWindowHandle();
192     Если (bParentedToWindow)
194       Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NotificationWindow, Window.ToSharedRef(), bShowNotificationImmediately)
196     Иначе
198       Вызывает FSlateApplication::Get().AddWindow(NotificationWindow, bShowNotificationImmediately)
201     Если (!FSlateApplication::Get().GetActiveModalWindow().IsValid())
203       Если (NotificationWindow->IsActive() || NotificationWindow->HasActiveParent())
205         Вызывает NotificationWindow->BringToFront()
212     Объявляет — const bool bGroupByAnchorWindow = FPlatformApplicationMisc::RequiresParentedNotifications() && bParentedToWindow;
214     Объявляет — bool bFound = false;
215     Перебор — for (FRegionalNotificationList& List : RegionalLists)
217       Объявляет — const bool bMatches = bGroupByAnchorWindow ? (List.AnchorWindow.Pin() == Window) : FSlateRect::IsRectangleContained(List.Region, InRectangle);
220       Если (bMatches)
222         Вызывает List.Notifications.Add(NotificationList)
223         Записывает в bFound значение true
227     Если (!bFound)
229       Объявляет — FRegionalNotificationList NewList(FSlateApplication::Get().GetWorkArea(InRectangle));
230       Вызывает NewList.Notifications.Add(NotificationList)
231       Если (bGroupByAnchorWindow)
233         Записывает в NewList.AnchorWindow значение Window
235       Вызывает RegionalLists.Add(NewList)
238     Возвращает NotificationList
```

<a id="sym-1556473"></a>

## FSlateNotificationManager::AddNotification

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 244 · function

```
TSharedPtr<SNotificationItem> FSlateNotificationManager::AddNotification(const FNotificationInfo & Info)
```

AST · строки 244–285

```
246 Вызывает checkf(IsInGameThread(), TEXT("FSlateNotificationManager::AddNotification must be called on game thread. Use QueueNotification if necessary."))
249 Если ( FSlateApplication::IsInitialized() )
254   Объявляет — TSharedPtr<SWindow> ParentWindow;
255   Если (Info.ForWindow.IsValid())
257     Записывает в ParentWindow значение Info.ForWindow
259   Иначе
259     Если (RootWindowPtr.IsValid())
261       Записывает в ParentWindow значение RootWindowPtr.Pin()
263     Иначе
263       Если (FPlatformApplicationMisc::RequiresParentedNotifications())
265         Записывает в ParentWindow значение FSlateApplication::Get().GetActiveTopLevelRegularWindow()
268   Объявляет — FSlateRect PreferredWorkArea;
269   Если (ParentWindow.IsValid())
272     Записывает в PreferredWorkArea значение FSlateApplication::Get().GetWorkArea(ParentWindow->GetRectInScreen())
274   Иначе
276     Записывает в PreferredWorkArea значение FSlateApplication::Get().GetPreferredWorkArea()
279   Объявляет — TSharedRef<SNotificationList> List = CreateStackForArea(PreferredWorkArea, ParentWindow);
281   Возвращает List->AddNotification(Info)
284 Возвращает nullptr
```

<a id="sym-1556474"></a>

## FSlateNotificationManager::QueueNotification

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 287 · function

```
void FSlateNotificationManager::QueueNotification(FNotificationInfo * Info)
```

Передаёт управление PendingNotifications.Push с аргументами Info. Сам вызов записан как отдельная инструкция.

AST · строки 287–290

```
289 Вызывает PendingNotifications.Push(Info)
```

<a id="sym-1556475"></a>

## FSlateNotificationManager::StartProgressNotification

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 292 · function

```
FProgressNotificationHandle FSlateNotificationManager::StartProgressNotification(FText DisplayText,int32 TotalWorkToDo)
```

AST · строки 292–303

```
294 Если (ProgressNotificationHandler)
296   Объявляет — FProgressNotificationHandle NewHandle(++ProgressHandleCounter);
297   Вызывает ProgressNotificationHandler->StartProgressNotification(NewHandle, DisplayText, TotalWorkToDo)
299   Возвращает NewHandle
302 Возвращает FProgressNotificationHandle()
```

<a id="sym-1556476"></a>

## FSlateNotificationManager::UpdateProgressNotification

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 305 · function

```
void FSlateNotificationManager::UpdateProgressNotification(FProgressNotificationHandle InHandle,int32 TotalWorkDone,int32 UpdatedTotalWorkToDo,FText UpdatedDisplayText)
```

AST · строки 305–311

```
307 Если (ProgressNotificationHandler)
309   Вызывает ProgressNotificationHandler->UpdateProgressNotification(InHandle, TotalWorkDone, UpdatedTotalWorkToDo, UpdatedDisplayText)
```

<a id="sym-1556477"></a>

## FSlateNotificationManager::CancelProgressNotification

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 313 · function

```
void FSlateNotificationManager::CancelProgressNotification(FProgressNotificationHandle InHandle)
```

AST · строки 313–319

```
315 Если (ProgressNotificationHandler)
317   Вызывает ProgressNotificationHandler->CancelProgressNotification(InHandle)
```

<a id="sym-1556478"></a>

## FSlateNotificationManager::SetProgressNotificationHandler

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 321 · function

```
void FSlateNotificationManager::SetProgressNotificationHandler(IProgressNotificationHandler * NewHandler)
```

Выполняет присваивание ProgressNotificationHandler из NewHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 321–324

```
323 Записывает в ProgressNotificationHandler значение NewHandler
```

<a id="sym-1556479"></a>

## FSlateNotificationManager::GetWindows

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 327 · function

```
void FSlateNotificationManager::GetWindows(TArray<TSharedRef<SWindow>> & OutWindows) const
```

AST · строки 327–340

```
329 Перебор — for (const FRegionalNotificationList& RegionList : RegionalLists)
331   Перебор — for (const auto& NotificationList : RegionList.Notifications)
333     Объявляет — TSharedPtr<SWindow> PinnedWindow = NotificationList->ParentWindowPtr.Pin();
334     Если ( PinnedWindow.IsValid() )
336       Вызывает OutWindows.Add(PinnedWindow.ToSharedRef())
```

<a id="sym-1556480"></a>

## FSlateNotificationManager::Tick

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 342 · function

```
void FSlateNotificationManager::Tick()
```

AST · строки 342–383

```
346 Перебор — for (FRegionalNotificationList& RegionList : RegionalLists)
348   Записывает в RegionList.Region значение FSlateApplication::Get().GetWorkArea(RegionList.Region)
351 Цикл — for (;;)
353   Объявляет — FNotificationInfo* Notification = PendingNotifications.Pop();
354   Если (!Notification)
356     Выходит из ближайшего цикла или switch — break;
359   Вызывает AddNotification(*Notification)
360   Операция — delete Notification
368 Цикл — for (int32 RegionIndex = RegionalLists.Num() - 1; RegionIndex >= 0; --RegionIndex)
370   Вызывает RegionalLists[RegionIndex].RemoveDeadNotifications()
372   Если (RegionalLists[RegionIndex].Notifications.Num() == 0)
375     Вызывает RegionalLists.RemoveAt(RegionIndex)
377   Иначе
380     Вызывает RegionalLists[RegionIndex].Arrange()
```

<a id="sym-1556481"></a>

## FSlateNotificationManager::ForceNotificationsInFront

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 385 · function

```
void FSlateNotificationManager::ForceNotificationsInFront(const TSharedRef<SWindow> InWindow)
```

AST · строки 385–413

```
388 Перебор — for (const auto& RegionList : RegionalLists)
390   Перебор — for (auto& Notification : RegionList.Notifications)
392     Объявляет — TSharedPtr<SWindow> PinnedWindow = Notification->ParentWindowPtr.Pin();
393     Если ( PinnedWindow.IsValid() && InWindow == PinnedWindow )
395       Завершает вызов без значения
400 Объявляет — const bool IsActiveModelWindowNotValid = !FSlateApplication::Get().GetActiveModalWindow().IsValid();
402 Перебор — for (const auto& RegionList : RegionalLists)
404   Перебор — for (auto& Notification : RegionList.Notifications)
406     Объявляет — TSharedPtr<SWindow> PinnedWindow = Notification->ParentWindowPtr.Pin();
407     Если ( PinnedWindow.IsValid() && IsActiveModelWindowNotValid )
409       Вызывает PinnedWindow->BringToFront()
```

<a id="sym-1556482"></a>

## FSlateNotificationManager::RegisterStagedNotification

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 415 · function

```
void FSlateNotificationManager::RegisterStagedNotification(TSharedPtr<IAsyncTaskNotificationImpl> InNotification)
```

AST · строки 415–420

```
417 Объявляет — FScopeLock Lock(&StagedNotificationCS);
419 Вызывает StagedNotifications.Add(InNotification)
```

<a id="sym-1556483"></a>

## FSlateNotificationManager::UnregisterStagedNotification

Source/Runtime/Slate/Private/Framework/Notifications/NotificationManager.cpp, строка 422 · function

```
void FSlateNotificationManager::UnregisterStagedNotification(TSharedPtr<IAsyncTaskNotificationImpl> InNotification)
```

AST · строки 422–427

```
424 Объявляет — FScopeLock Lock(&StagedNotificationCS);
426 Вызывает StagedNotifications.Remove(InNotification)
```

<a id="sym-1556484"></a>

## FSlateAsyncTaskNotificationImpl::FSlateAsyncTaskNotificationImpl

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 27 · function

```
FSlateAsyncTaskNotificationImpl::FSlateAsyncTaskNotificationImpl()
```

AST · строки 27–30

```
28 Инициализирует — : PromptAction(EAsyncTaskNotificationPromptAction::None)
29 Пустое тело функции.
```

<a id="sym-1556485"></a>

## FSlateAsyncTaskNotificationImpl::~FSlateAsyncTaskNotificationImpl

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 32 · function

```
FSlateAsyncTaskNotificationImpl::~FSlateAsyncTaskNotificationImpl()
```

AST · строки 32–38

```
34 Если (TickerHandle.IsValid())
36   Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-1556486"></a>

## FSlateAsyncTaskNotificationImpl::Initialize

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 40 · function

```
void FSlateAsyncTaskNotificationImpl::Initialize(const FAsyncTaskNotificationConfig & InConfig)
```

AST · строки 40–77

```
42 Записывает в NotificationConfig значение InConfig
47 Если (!NotificationConfig.bIsHeadless)
50   Вызывает FSlateNotificationManager::Get().RegisterStagedNotification(AsShared())
52   Записывает в PromptAction значение FApp::IsUnattended() ? EAsyncTaskNotificationPromptAction::Unattended : EAsyncTaskNotificationPromptAction::None
53   Записывает в bCanCancelAttr значение InConfig.bCanCancel
54   Записывает в bKeepOpenOnSuccessAttr значение InConfig.bKeepOpenOnSuccess
55   Записывает в bKeepOpenOnFailureAttr значение InConfig.bKeepOpenOnFailure
58   Записывает в CurrentNotificationState значение EAsyncTaskNotificationState::None
59   Вызывает SetPendingNotificationState(State)
62   Вызывает CreateNotification()
65   Объявляет — const bool bContinueTicking = TickNotification(0.0f);
66   Если (bContinueTicking)
69     Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSP(this, &FSlateAsyncTaskNotificationImpl::TickNotification))
75 Вызывает FCoreAsyncTaskNotificationImpl::Initialize(InConfig)
76 Записывает в bInitializedNotification значение true
```

<a id="sym-1556487"></a>

## FSlateAsyncTaskNotificationImpl::DestroyNotification

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 79 · function

```
void FSlateAsyncTaskNotificationImpl::DestroyNotification()
```

AST · строки 79–89

```
81 Если (OwningNotification)
84   Вызывает OwningNotification->ExpireAndFadeout()
87   Вызывает OwningNotification.Reset()
```

<a id="sym-1556488"></a>

## FSlateAsyncTaskNotificationImpl::CreateNotification

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 91 · function

```
void FSlateAsyncTaskNotificationImpl::CreateNotification()
```

AST · строки 91–143

```
93 Вызывает check(!NotificationConfig.bIsHeadless)
95 Если (OwningNotification)
97   Завершает вызов без значения
100 Объявляет — FNotificationInfo NotificationInfo(FText::GetEmpty());
101 Записывает в NotificationInfo.FadeOutDuration значение NotificationConfig.FadeOutDuration
102 Записывает в NotificationInfo.ExpireDuration значение NotificationConfig.ExpireDuration
103 Записывает в NotificationInfo.FadeInDuration значение NotificationConfig.FadeInDuration
104 Записывает в NotificationInfo.bFireAndForget значение false
105 Записывает в NotificationInfo.bUseThrobber значение true
106 Записывает в NotificationInfo.bUseSuccessFailIcons значение true
107 Записывает в NotificationInfo.Image значение NotificationConfig.Icon
110 Объявляет — FNotificationButtonInfo PromptButtonInfo( TAttribute<FText>::CreateSP(this, &FSlateAsyncTaskNotificationImpl::GetPromptButtonText), FText::GetEmpty(), FSimpleDelegate::CreateSP(this, &FSlateAsyncTaskNotificationImpl::OnPromptButtonClicked), FNotificationButtonInfo::FVisibilityDelegate::CreateSP(this, &FSlateAsyncTaskNotificationImpl::GetPromptButtonVisibility), FNotificationButtonInfo::FIsEnabledDelegate::CreateSP(this, &FSlateAsyncTaskNotificationImpl::IsPromptButtonEnabled) );
117 Вызывает NotificationInfo.ButtonDetails.Add(PromptButtonInfo)
121 Объявляет — FNotificationButtonInfo CancelButtonInfo( LOCTEXT("CancelButton", "Cancel"), FText::GetEmpty(), FSimpleDelegate::CreateSP(this, &FSlateAsyncTaskNotificationImpl::OnCancelButtonClicked), FNotificationButtonInfo::FVisibilityDelegate::CreateSP(this, &FSlateAsyncTaskNotificationImpl::GetCancelButtonVisibility), FNotificationButtonInfo::FIsEnabledDelegate::CreateSP(this, &FSlateAsyncTaskNotificationImpl::IsCancelButtonEnabled) );
128 Вызывает NotificationInfo.ButtonDetails.Add(CancelButtonInfo)
132 Объявляет — FNotificationButtonInfo CloseButtonInfo( LOCTEXT("CloseButton", "Close"), FText::GetEmpty(), FSimpleDelegate::CreateSP(this, &FSlateAsyncTaskNotificationImpl::OnCloseButtonClicked), FNotificationButtonInfo::FVisibilityDelegate::CreateSP(this, &FSlateAsyncTaskNotificationImpl::GetCloseButtonVisibility) );
138 Вызывает NotificationInfo.ButtonDetails.Add(CloseButtonInfo)
141 Записывает в OwningNotification значение FSlateNotificationManager::Get().AddNotification(NotificationInfo)
142 Вызывает check(OwningNotification)
```

<a id="sym-1556489"></a>

## FSlateAsyncTaskNotificationImpl::SyncAttributes

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 145 · function

```
void FSlateAsyncTaskNotificationImpl::SyncAttributes()
```

AST · строки 145–152

```
147 Объявляет — FScopeLock Lock(&AttributesCS);
149 Записывает в bCanCancel значение bCanCancelAttr.Get(false)
150 Записывает в bKeepOpenOnSuccess значение bKeepOpenOnSuccessAttr.Get(false)
151 Записывает в bKeepOpenOnFailure значение bKeepOpenOnFailureAttr.Get(false)
```

<a id="sym-1556490"></a>

## FSlateAsyncTaskNotificationImpl::SetPendingNotificationState

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 154 · function

```
void FSlateAsyncTaskNotificationImpl::SetPendingNotificationState(const EAsyncTaskNotificationState InPendingNotificationState)
```

AST · строки 154–160

```
156 Объявляет — FScopeLock Lock(&CompletionCS);
159 Записывает в PendingNotificationState значение InPendingNotificationState
```

<a id="sym-1556491"></a>

## FSlateAsyncTaskNotificationImpl::SetCanCancel

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 162 · function

```
void FSlateAsyncTaskNotificationImpl::SetCanCancel(const TAttribute<bool> & InCanCancel)
```

AST · строки 162–170

```
164 Если (!NotificationConfig.bIsHeadless)
166   Объявляет — FScopeLock Lock(&AttributesCS);
168   Записывает в bCanCancelAttr значение InCanCancel
```

<a id="sym-1556492"></a>

## FSlateAsyncTaskNotificationImpl::SetKeepOpenOnSuccess

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 172 · function

```
void FSlateAsyncTaskNotificationImpl::SetKeepOpenOnSuccess(const TAttribute<bool> & InKeepOpenOnSuccess)
```

AST · строки 172–180

```
174 Если (!NotificationConfig.bIsHeadless)
176   Объявляет — FScopeLock Lock(&AttributesCS);
178   Записывает в bKeepOpenOnSuccessAttr значение InKeepOpenOnSuccess
```

<a id="sym-1556493"></a>

## FSlateAsyncTaskNotificationImpl::SetKeepOpenOnFailure

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 182 · function

```
void FSlateAsyncTaskNotificationImpl::SetKeepOpenOnFailure(const TAttribute<bool> & InKeepOpenOnFailure)
```

AST · строки 182–190

```
184 Если (!NotificationConfig.bIsHeadless)
186   Объявляет — FScopeLock Lock(&AttributesCS);
188   Записывает в bKeepOpenOnFailureAttr значение InKeepOpenOnFailure
```

<a id="sym-1556494"></a>

## FSlateAsyncTaskNotificationImpl::IsCancelButtonEnabled

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 192 · function

```
bool FSlateAsyncTaskNotificationImpl::IsCancelButtonEnabled(SNotificationItem::ECompletionState InState) const
```

AST · строки 192–195

```
194 Возвращает bCanCancel && PromptAction == EAsyncTaskNotificationPromptAction::None
```

<a id="sym-1556495"></a>

## FSlateAsyncTaskNotificationImpl::GetCancelButtonVisibility

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 197 · function

```
EVisibility FSlateAsyncTaskNotificationImpl::GetCancelButtonVisibility(SNotificationItem::ECompletionState InState) const
```

AST · строки 197–202

```
199 Возвращает (bCanCancel && (CurrentNotificationState == EAsyncTaskNotificationState::Pending || CurrentNotificationState == EAsyncTaskNotificationState::Prompt)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1556496"></a>

## FSlateAsyncTaskNotificationImpl::OnCancelButtonClicked

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 204 · function

```
void FSlateAsyncTaskNotificationImpl::OnCancelButtonClicked()
```

Выполняет присваивание PromptAction из EAsyncTaskNotificationPromptAction::Cancel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–207

```
206 Записывает в PromptAction значение EAsyncTaskNotificationPromptAction::Cancel
```

<a id="sym-1556497"></a>

## FSlateAsyncTaskNotificationImpl::IsPromptButtonEnabled

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 209 · function

```
bool FSlateAsyncTaskNotificationImpl::IsPromptButtonEnabled(SNotificationItem::ECompletionState InState) const
```

Результат определяет оператор == для левого операнда PromptAction и правого операнда EAsyncTaskNotificationPromptAction::None.

AST · строки 209–212

```
211 Возвращает PromptAction == EAsyncTaskNotificationPromptAction::None
```

<a id="sym-1556498"></a>

## FSlateAsyncTaskNotificationImpl::GetPromptButtonVisibility

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 214 · function

```
EVisibility FSlateAsyncTaskNotificationImpl::GetPromptButtonVisibility(SNotificationItem::ECompletionState InState) const
```

AST · строки 214–219

```
216 Возвращает (!FApp::IsUnattended() && CurrentNotificationState == EAsyncTaskNotificationState::Prompt) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1556499"></a>

## FSlateAsyncTaskNotificationImpl::OnPromptButtonClicked

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 221 · function

```
void FSlateAsyncTaskNotificationImpl::OnPromptButtonClicked()
```

Выполняет присваивание PromptAction из EAsyncTaskNotificationPromptAction::Continue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–224

```
223 Записывает в PromptAction значение EAsyncTaskNotificationPromptAction::Continue
```

<a id="sym-1556500"></a>

## FSlateAsyncTaskNotificationImpl::GetPromptButtonText

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 226 · function

```
FText FSlateAsyncTaskNotificationImpl::GetPromptButtonText() const
```

AST · строки 226–229

```
228 Возвращает PromptButtonText
```

<a id="sym-1556501"></a>

## FSlateAsyncTaskNotificationImpl::GetCloseButtonVisibility

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 231 · function

```
EVisibility FSlateAsyncTaskNotificationImpl::GetCloseButtonVisibility(SNotificationItem::ECompletionState InState) const
```

AST · строки 231–236

```
233 Возвращает (!FApp::IsUnattended() && ((bKeepOpenOnSuccess && CurrentNotificationState == EAsyncTaskNotificationState::Success) || (bKeepOpenOnFailure && CurrentNotificationState == EAsyncTaskNotificationState::Failure))) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1556502"></a>

## FSlateAsyncTaskNotificationImpl::OnCloseButtonClicked

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 238 · function

```
void FSlateAsyncTaskNotificationImpl::OnCloseButtonClicked()
```

AST · строки 238–260

```
240 Если (OwningNotification)
243   Вызывает OwningNotification->SetExpireDuration(0.0f)
244   Вызывает OwningNotification->SetFadeOutDuration(0.5f)
245   Вызывает OwningNotification->ExpireAndFadeout()
248   Вызывает OwningNotification.Reset()
251   Если (TickerHandle.IsValid())
253     Вызывает FTSTicker::RemoveTicker(TickerHandle)
254     Вызывает TickerHandle.Reset()
258   Вызывает FSlateNotificationManager::Get().UnregisterStagedNotification(AsShared())
```

<a id="sym-1556503"></a>

## FSlateAsyncTaskNotificationImpl::UpdateNotification

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 262 · function

```
void FSlateAsyncTaskNotificationImpl::UpdateNotification()
```

AST · строки 262–288

```
264 Вызывает FCoreAsyncTaskNotificationImpl::UpdateNotification()
266 Если (!NotificationConfig.bIsHeadless)
269   Если (OwningNotification)
271     Если (bInitializedNotification)
275       Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateStatic(&FSlateAsyncTaskNotificationImpl::UpdateNotificationDeferred, AsWeak(), OwningNotification, TitleText, ProgressText, PromptText, Hyperlink, HyperlinkText))
277     Иначе
281       Вызывает FSlateAsyncTaskNotificationImpl::UpdateNotificationDeferred(0.0f, AsWeak(), OwningNotification, TitleText, ProgressText, PromptText, Hyperlink, HyperlinkText)
286   Вызывает SetPendingNotificationState(State)
```

<a id="sym-1556504"></a>

## FSlateAsyncTaskNotificationImpl::UpdateNotificationDeferred

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 290 · function

```
bool FSlateAsyncTaskNotificationImpl::UpdateNotificationDeferred(float InDeltaTime,TWeakPtr<FSlateAsyncTaskNotificationImpl> WeakThis,TSharedPtr<SNotificationItem> OwningNotification,FText TitleText,FText ProgressText,FText PromptText,FSimpleDelegate Hyperlink,FText HyperlinkText)
```

AST · строки 290–303

```
292 Вызывает OwningNotification->SetText(TitleText)
293 Вызывает OwningNotification->SetSubText(ProgressText)
294 Вызывает OwningNotification->SetHyperlink(Hyperlink, HyperlinkText)
296 Если (TSharedPtr<FSlateAsyncTaskNotificationImpl> This = WeakThis.Pin())
298   Записывает в This->PromptButtonText значение PromptText
302 Возвращает false
```

<a id="sym-1556505"></a>

## FSlateAsyncTaskNotificationImpl::GetPromptAction

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 305 · function

```
EAsyncTaskNotificationPromptAction FSlateAsyncTaskNotificationImpl::GetPromptAction() const
```

AST · строки 305–312

```
307 Если (NotificationConfig.bIsHeadless)
309   Возвращает EAsyncTaskNotificationPromptAction::Unattended
311 Возвращает PromptAction
```

<a id="sym-1556506"></a>

## FSlateAsyncTaskNotificationImpl::TickNotification

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.cpp, строка 314 · function

```
bool FSlateAsyncTaskNotificationImpl::TickNotification(float InDeltaTime)
```

AST · строки 314–370

```
316 Вызывает SyncAttributes()
318 Объявляет — TOptional<EAsyncTaskNotificationState> NextNotificationState;
320 Объявляет — FScopeLock Lock(&CompletionCS);
322 Записывает в NextNotificationState значение MoveTemp(PendingNotificationState)
323 Вызывает PendingNotificationState.Reset()
327 Если (NextNotificationState.IsSet() && CurrentNotificationState != NextNotificationState.GetValue())
329   Записывает в CurrentNotificationState значение NextNotificationState.GetValue()
331   Если (OwningNotification)
333     Объявляет — SNotificationItem::ECompletionState OwningNotificationState = SNotificationItem::CS_None;
334     Выбор ветви — switch (CurrentNotificationState)
336       Ветка EAsyncTaskNotificationState::Pending
337         Записывает в OwningNotificationState значение SNotificationItem::CS_Pending
338         Выходит из ближайшего цикла или switch — break;
339       Ветка EAsyncTaskNotificationState::Failure
340         Записывает в OwningNotificationState значение SNotificationItem::CS_Fail
341         Выходит из ближайшего цикла или switch — break;
342       Ветка EAsyncTaskNotificationState::Success
343         Записывает в OwningNotificationState значение SNotificationItem::CS_Success
344         Выходит из ближайшего цикла или switch — break;
345       Ветка EAsyncTaskNotificationState::Prompt
346         Вызывает OwningNotification->Pulse(FLinearColor(0.f, 0.f, 1.f))
347         Выходит из ближайшего цикла или switch — break;
349     Вызывает OwningNotification->SetCompletionState(OwningNotificationState)
353   Записывает в PromptAction значение FApp::IsUnattended() ? EAsyncTaskNotificationPromptAction::Unattended : EAsyncTaskNotificationPromptAction::None
358 Объявляет — const SNotificationItem::ECompletionState OwningNotificationState = OwningNotification ? OwningNotification->GetCompletionState() : SNotificationItem::CS_None;
359 Если ((CurrentNotificationState == EAsyncTaskNotificationState::Success || CurrentNotificationState == EAsyncTaskNotificationState::Failure) && GetCloseButtonVisibility(OwningNotificationState) == EVisibility::Collapsed)
361   Вызывает DestroyNotification()
362   Вызывает TickerHandle.Reset()
364   Вызывает FSlateNotificationManager::Get().UnregisterStagedNotification(AsShared())
365   Возвращает false
369 Возвращает true
```

<a id="sym-1556507"></a>

## FSlateAsyncTaskNotificationImpl::Initialize

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 19 · prototype

```
void FSlateAsyncTaskNotificationImpl::Initialize(const FAsyncTaskNotificationConfig & InConfig)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556486)

Комментарий исходника

```
~ IAsyncTaskNotificationImpl
```

<a id="sym-1556508"></a>

## FSlateAsyncTaskNotificationImpl::SetCanCancel

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 20 · prototype

```
void FSlateAsyncTaskNotificationImpl::SetCanCancel(const TAttribute<bool> & InCanCancel)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556491)

<a id="sym-1556509"></a>

## FSlateAsyncTaskNotificationImpl::SetKeepOpenOnSuccess

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 21 · prototype

```
void FSlateAsyncTaskNotificationImpl::SetKeepOpenOnSuccess(const TAttribute<bool> & InKeepOpenOnSuccess)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556492)

<a id="sym-1556510"></a>

## FSlateAsyncTaskNotificationImpl::SetKeepOpenOnFailure

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 22 · prototype

```
void FSlateAsyncTaskNotificationImpl::SetKeepOpenOnFailure(const TAttribute<bool> & InKeepOpenOnFailure)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556493)

<a id="sym-1556511"></a>

## FSlateAsyncTaskNotificationImpl::GetPromptAction

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 23 · prototype

```
EAsyncTaskNotificationPromptAction FSlateAsyncTaskNotificationImpl::GetPromptAction() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556505)

<a id="sym-1556512"></a>

## FSlateAsyncTaskNotificationImpl::FSlateAsyncTaskNotificationImpl

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 25 · prototype

```
FSlateAsyncTaskNotificationImpl::FSlateAsyncTaskNotificationImpl()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556484)

<a id="sym-1556513"></a>

## FSlateAsyncTaskNotificationImpl::UpdateNotification

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 30 · prototype

```
void FSlateAsyncTaskNotificationImpl::UpdateNotification()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556503)

Комментарий исходника

```
~ FCoreAsyncTaskNotificationImpl
```

<a id="sym-1556514"></a>

## FSlateAsyncTaskNotificationImpl::TickNotification

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 33 · prototype

```
bool FSlateAsyncTaskNotificationImpl::TickNotification(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556506)

Комментарий исходника

```
Run every frame on the game thread to update the notification
```

<a id="sym-1556515"></a>

## FSlateAsyncTaskNotificationImpl::SyncAttributes

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 36 · prototype

```
void FSlateAsyncTaskNotificationImpl::SyncAttributes()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556489)

Комментарий исходника

```
Sync attribute bindings with the cached values (once per-frame from the game thread)
```

<a id="sym-1556516"></a>

## FSlateAsyncTaskNotificationImpl::SetPendingNotificationState

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 39 · prototype

```
void FSlateAsyncTaskNotificationImpl::SetPendingNotificationState(const EAsyncTaskNotificationState InPendingCompletionState)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556490)

Комментарий исходника

```
Set the pending state of the notification UI (applied during the next Tick)
```

<a id="sym-1556517"></a>

## FSlateAsyncTaskNotificationImpl::IsCancelButtonEnabled

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 42 · prototype

```
bool FSlateAsyncTaskNotificationImpl::IsCancelButtonEnabled(SNotificationItem::ECompletionState InState) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556494)

Комментарий исходника

```
Cancel button
```

<a id="sym-1556518"></a>

## FSlateAsyncTaskNotificationImpl::GetCancelButtonVisibility

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 43 · prototype

```
EVisibility FSlateAsyncTaskNotificationImpl::GetCancelButtonVisibility(SNotificationItem::ECompletionState InState) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556495)

<a id="sym-1556519"></a>

## FSlateAsyncTaskNotificationImpl::OnCancelButtonClicked

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 44 · prototype

```
void FSlateAsyncTaskNotificationImpl::OnCancelButtonClicked()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556496)

<a id="sym-1556520"></a>

## FSlateAsyncTaskNotificationImpl::IsPromptButtonEnabled

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 47 · prototype

```
bool FSlateAsyncTaskNotificationImpl::IsPromptButtonEnabled(SNotificationItem::ECompletionState InState) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556497)

Комментарий исходника

```
Prompt button
```

<a id="sym-1556521"></a>

## FSlateAsyncTaskNotificationImpl::GetPromptButtonVisibility

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 48 · prototype

```
EVisibility FSlateAsyncTaskNotificationImpl::GetPromptButtonVisibility(SNotificationItem::ECompletionState InState) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556498)

<a id="sym-1556522"></a>

## FSlateAsyncTaskNotificationImpl::OnPromptButtonClicked

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 49 · prototype

```
void FSlateAsyncTaskNotificationImpl::OnPromptButtonClicked()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556499)

<a id="sym-1556523"></a>

## FSlateAsyncTaskNotificationImpl::GetPromptButtonText

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 50 · prototype

```
FText FSlateAsyncTaskNotificationImpl::GetPromptButtonText() const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556500)

<a id="sym-1556524"></a>

## FSlateAsyncTaskNotificationImpl::GetCloseButtonVisibility

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 53 · prototype

```
EVisibility FSlateAsyncTaskNotificationImpl::GetCloseButtonVisibility(SNotificationItem::ECompletionState InState) const
```

[Разбор связанной реализации](symbols-1557.md#sym-1556501)

Комментарий исходника

```
Close button
```

<a id="sym-1556525"></a>

## FSlateAsyncTaskNotificationImpl::OnCloseButtonClicked

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 54 · prototype

```
void FSlateAsyncTaskNotificationImpl::OnCloseButtonClicked()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556502)

<a id="sym-1556526"></a>

## FSlateAsyncTaskNotificationImpl::CreateNotification

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 57 · prototype

```
void FSlateAsyncTaskNotificationImpl::CreateNotification()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556488)

Комментарий исходника

```
Create the notification, if not already created
```

<a id="sym-1556527"></a>

## FSlateAsyncTaskNotificationImpl::DestroyNotification

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 60 · prototype

```
void FSlateAsyncTaskNotificationImpl::DestroyNotification()
```

[Разбор связанной реализации](symbols-1557.md#sym-1556487)

Комментарий исходника

```
Cleanly destroy the current notification, if any
```

<a id="sym-1556528"></a>

## FSlateAsyncTaskNotificationImpl::UpdateNotificationDeferred

Source/Runtime/Slate/Private/Framework/Notifications/SlateAsyncTaskNotificationImpl.h, строка 63 · prototype

```
bool FSlateAsyncTaskNotificationImpl::UpdateNotificationDeferred(float InDeltaTime,TWeakPtr<FSlateAsyncTaskNotificationImpl> WeakThis,TSharedPtr<SNotificationItem> OwningNotification,FText TitleText,FText ProgressText,FText PromptText,FSimpleDelegate Hyperlink,FText HyperlinkText)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556504)

Комментарий исходника

```
Static function to update the notification from the main thread
```

<a id="sym-1556529"></a>

## FAndroidPlatformTextField::ShowVirtualKeyboard

Source/Runtime/Slate/Private/Framework/Text/Android/AndroidPlatformTextField.cpp, строка 37 · function

```
void FAndroidPlatformTextField::ShowVirtualKeyboard(bool bShow,int32 UserIndex,TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget)
```

AST · строки 37–124

```
40 Объявляет — int32 InputType;
42 Если (bShow)
44   Выбор ветви — switch (TextEntryWidget->GetVirtualKeyboardType())
46     Ветка EKeyboardType::Keyboard_Number
47       Записывает в InputType значение TYPE_CLASS_NUMBER | TYPE_NUMBER_FLAG_SIGNED | TYPE_NUMBER_FLAG_DECIMAL
48       Выходит из ближайшего цикла или switch — break;
49     Ветка EKeyboardType::Keyboard_Web
50       Записывает в InputType значение TYPE_CLASS_TEXT | TYPE_TEXT_VARIATION_URI
51       Выходит из ближайшего цикла или switch — break;
52     Ветка EKeyboardType::Keyboard_Email
53       Записывает в InputType значение TYPE_CLASS_TEXT | TYPE_TEXT_VARIATION_EMAIL_ADDRESS
54       Выходит из ближайшего цикла или switch — break;
55     Ветка EKeyboardType::Keyboard_Password
56       Записывает в InputType значение TYPE_CLASS_TEXT | TYPE_TEXT_VARIATION_PASSWORD
57       Выходит из ближайшего цикла или switch — break;
58     Ветка EKeyboardType::Keyboard_AlphaNumeric
59     Ветка EKeyboardType::Keyboard_Default
60     Ветка default
61       Записывает в InputType значение TYPE_CLASS_TEXT | TYPE_TEXT_VARIATION_NORMAL
62       Выходит из ближайшего цикла или switch — break;
66   Обновляет InputType операцией |= с TYPE_TEXT_FLAG_NO_SUGGESTIONS
69   Если (ShouldUseAutocorrect(TextEntryWidget))
71     Обновляет InputType операцией |= с TYPE_TEXT_FLAG_AUTO_CORRECT
73   Иначе
75     Обновляет InputType операцией &= с ~TYPE_TEXT_FLAG_AUTO_CORRECT
79 Объявляет — bool bIsUsingIntegratedKeyboard = EnableNewKeyboardConfig();
80 Выбор ветви — switch (GAndroidNewKeyboard)
82   Ветка 1
83     Записывает в bIsUsingIntegratedKeyboard значение true
84     Выходит из ближайшего цикла или switch — break;
86   Ветка 2
87     Записывает в bIsUsingIntegratedKeyboard значение false
88     Выходит из ближайшего цикла или switch — break;
90   Ветка default
91     Выходит из ближайшего цикла или switch — break;
94 Если (bIsUsingIntegratedKeyboard)
96   Если (bShow)
99     Если (TextEntryWidget->IsMultilineEntry())
100       Обновляет InputType операцией |= с TYPE_TEXT_FLAG_MULTI_LINE
101     Объявляет — extern void AndroidThunkCpp_ShowVirtualKeyboardInput(TSharedPtr<IVirtualKeyboardEntry>, int32, const FString&, const FString&);
102     Вызывает AndroidThunkCpp_ShowVirtualKeyboardInput(TextEntryWidget, InputType, TextEntryWidget->GetHintText().ToString(), TextEntryWidget->GetText().ToString())
104   Иначе
106     Объявляет — extern void AndroidThunkCpp_HideVirtualKeyboardInput();
107     Вызывает AndroidThunkCpp_HideVirtualKeyboardInput()
110 Иначе
112   Если (bShow)
115     Объявляет — extern void AndroidThunkCpp_ShowVirtualKeyboardInputDialog(TSharedPtr<IVirtualKeyboardEntry>, int32, const FString&, const FString&);
116     Вызывает AndroidThunkCpp_ShowVirtualKeyboardInputDialog(TextEntryWidget, InputType, TextEntryWidget->GetHintText().ToString(), TextEntryWidget->GetText().ToString())
118   Иначе
120     Объявляет — extern void AndroidThunkCpp_HideVirtualKeyboardInputDialog();
121     Вызывает AndroidThunkCpp_HideVirtualKeyboardInputDialog()
```

<a id="sym-1556530"></a>

## FAndroidPlatformTextField::AllowMoveCursor

Source/Runtime/Slate/Private/Framework/Text/Android/AndroidPlatformTextField.cpp, строка 126 · function

```
bool FAndroidPlatformTextField::AllowMoveCursor()
```

AST · строки 126–129

```
128 Возвращает !EnableNewKeyboardConfig()
```

<a id="sym-1556531"></a>

## FAndroidPlatformTextField::ShouldUseAutocorrect

Source/Runtime/Slate/Private/Framework/Text/Android/AndroidPlatformTextField.cpp, строка 131 · function

```
bool FAndroidPlatformTextField::ShouldUseAutocorrect(TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget) const
```

AST · строки 131–153

```
133 Объявляет — bool bUseAutocorrect = IPlatformTextField::ShouldUseVirtualKeyboardAutocorrect(TextEntryWidget);
135 Если (bUseAutocorrect)
137   Объявляет — static FString DeviceModel = FAndroidMisc::GetDeviceModel();
139   Объявляет — TArray<FString> ExcludedDeviceModels;
140   Вызывает GConfig->GetArray(TEXT("/Script/Engine.InputSettings"), TEXT("ExcludedAutocorrectDeviceModels"), ExcludedDeviceModels, GInputIni)
142   Перебор — for (const FString& ExcludedModel : ExcludedDeviceModels)
144     Если (DeviceModel.StartsWith(ExcludedModel))
146       Записывает в bUseAutocorrect значение false
147       Выходит из ближайшего цикла или switch — break;
152 Возвращает bUseAutocorrect
```

<a id="sym-1556532"></a>

## FAndroidPlatformTextField::EnableNewKeyboardConfig

Source/Runtime/Slate/Private/Framework/Text/Android/AndroidPlatformTextField.cpp, строка 155 · function

```
bool FAndroidPlatformTextField::EnableNewKeyboardConfig() const
```

AST · строки 155–163

```
158 Объявляет — static bool bEnableNewKeyboardConfig = false;
159 Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bEnableNewKeyboard"), bEnableNewKeyboardConfig, GEngineIni)
162 Возвращает bEnableNewKeyboardConfig
```

<a id="sym-1556533"></a>

## FCharRange::InitializeFromString

Source/Runtime/Slate/Private/Framework/Text/CharRangeList.cpp, строка 14 · function

```
bool FCharRange::InitializeFromString(const FString & InDefinitionString,int32 InFromIndex,int32 * OutLastIndex)
```

AST · строки 14–69

```
16 Объявляет — int32 Length = InDefinitionString.Len();
17 Объявляет — int32 Index = InFromIndex;
18 Объявляет — TCHAR Char;
21 Записывает в Char значение InDefinitionString[Index++]
22 Если (Char != CharRangeConstants::EscapeCharacter)
24   Записывает в First значение Char
26 Иначе
28   Если (Index < Length)
30     Записывает в First значение InDefinitionString[Index++]
32   Иначе
35     Записывает в *OutLastIndex значение Index
36     Возвращает false
40 Записывает в Last значение First
43 Если ((Index < Length) && (InDefinitionString[Index] == CharRangeConstants::RangeSeparator))
45   Операция — Index++
47   Записывает в Char значение InDefinitionString[Index++]
48   Если (Char != CharRangeConstants::EscapeCharacter)
50     Записывает в Last значение Char
52   Иначе
54     Если (Index < Length)
56       Записывает в Last значение InDefinitionString[Index++]
58     Иначе
61       Записывает в *OutLastIndex значение Index
62       Возвращает false
67 Записывает в *OutLastIndex значение Index
68 Возвращает true
```

<a id="sym-1556534"></a>

## FCharRange::ToString

Source/Runtime/Slate/Private/Framework/Text/CharRangeList.cpp, строка 71 · function

```
FString FCharRange::ToString() const
```

AST · строки 71–100

```
73 Объявляет — FString Result;
75 Объявляет — TCHAR FirstChar = (TCHAR)First;
76 Объявляет — TCHAR LastChar = (TCHAR)Last;
77 Объявляет — int32 Unused = 0;
80 Если (CharRangeConstants::EscapedCharacters.FindChar(FirstChar, Unused))
82   Вызывает Result.AppendChar(CharRangeConstants::EscapeCharacter)
84 Вызывает Result.AppendChar(FirstChar)
87 Если (Last > First)
89   Вызывает Result.AppendChar(CharRangeConstants::RangeSeparator)
92   Если (CharRangeConstants::EscapedCharacters.FindChar(LastChar, Unused))
94     Вызывает Result.AppendChar(CharRangeConstants::EscapeCharacter)
96   Вызывает Result.AppendChar(LastChar)
99 Возвращает Result
```

<a id="sym-1556535"></a>

## FCharRangeList::InitializeFromString

Source/Runtime/Slate/Private/Framework/Text/CharRangeList.cpp, строка 102 · function

```
bool FCharRangeList::InitializeFromString(const FString & InDefinitionString)
```

AST · строки 102–122

```
104 Вызывает Ranges.Empty()
106 Объявляет — int32 Length = InDefinitionString.Len();
107 Объявляет — int32 Index = 0;
108 Объявляет — int32 NextIndex;
109 Объявляет — FCharRange NewRange;
110 Цикл с условием — while (Index < Length)
112   Если (!NewRange.InitializeFromString(InDefinitionString, Index, &NextIndex))
114     Возвращает false
117   Вызывает Ranges.Add(NewRange)
118   Записывает в Index значение NextIndex
121 Возвращает true
```

<a id="sym-1556536"></a>

## FCharRangeList::ToString

Source/Runtime/Slate/Private/Framework/Text/CharRangeList.cpp, строка 124 · function

```
FString FCharRangeList::ToString() const
```

AST · строки 124–133

```
126 Объявляет — FString Result;
127 Перебор — for (const FCharRange& Range : Ranges)
129   Вызывает Result.Append(Range.ToString())
132 Возвращает Result
```

<a id="sym-1556537"></a>

## FCharRangeList::Empty

Source/Runtime/Slate/Private/Framework/Text/CharRangeList.cpp, строка 135 · function

```
void FCharRangeList::Empty()
```

Передаёт управление Ranges.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает Ranges.Empty()
```

<a id="sym-1556538"></a>

## FCharRangeList::IsEmpty

Source/Runtime/Slate/Private/Framework/Text/CharRangeList.cpp, строка 140 · function

```
bool FCharRangeList::IsEmpty() const
```

Возвращает результат Ranges.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает Ranges.IsEmpty()
```

<a id="sym-1556539"></a>

## FCharRangeList::IsCharIncluded

Source/Runtime/Slate/Private/Framework/Text/CharRangeList.cpp, строка 145 · function

```
bool FCharRangeList::IsCharIncluded(TCHAR InChar) const
```

AST · строки 145–156

```
147 Перебор — for (const FCharRange& Range : Ranges)
149   Если ((InChar >= Range.First) && (InChar <= Range.Last))
151     Возвращает true
155 Возвращает false
```

<a id="sym-1556540"></a>

## FCharRangeList::AreAllCharsIncluded

Source/Runtime/Slate/Private/Framework/Text/CharRangeList.cpp, строка 158 · function

```
bool FCharRangeList::AreAllCharsIncluded(const FString & InString) const
```

AST · строки 158–169

```
160 Перебор — for (TCHAR Char : InString)
162   Если (!IsCharIncluded(Char))
164     Возвращает false
168 Возвращает true
```

<a id="sym-1556541"></a>

## FCharRangeList::FindCharsNotIncluded

Source/Runtime/Slate/Private/Framework/Text/CharRangeList.cpp, строка 171 · function

```
TSet<TCHAR> FCharRangeList::FindCharsNotIncluded(const FString & InString) const
```

AST · строки 171–183

```
173 Объявляет — TSet<TCHAR> InvalidChars;
174 Перебор — for (TCHAR Char : InString)
176   Если (!IsCharIncluded(Char))
178     Вызывает InvalidChars.Add(Char)
182 Возвращает InvalidChars
```

<a id="sym-1556542"></a>

## __anonb633013f0111::GetKeyboardConfig

Source/Runtime/Slate/Private/Framework/Text/IOS/IOSPlatformTextField.cpp, строка 23 · function

```
void __anonb633013f0111::GetKeyboardConfig(TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget,FKeyboardConfig & KeyboardConfig)
```

AST · строки 23–54

```
25 Объявляет — bool bUseAutocorrect = IPlatformTextField::ShouldUseVirtualKeyboardAutocorrect(TextEntryWidget);
27 Записывает в KeyboardConfig.KeyboardType значение UIKeyboardTypeDefault
28 Записывает в KeyboardConfig.bSecureTextEntry значение NO
29 Записывает в KeyboardConfig.AutocorrectionType значение bUseAutocorrect ? UITextAutocorrectionTypeYes : UITextAutocorrectionTypeNo
31 Объявляет — EKeyboardType TargetKeyboardType = TextEntryWidget.IsValid() ? TextEntryWidget->GetVirtualKeyboardType() : Keyboard_Default;
33 Выбор ветви — switch (TargetKeyboardType)
35   Ветка EKeyboardType::Keyboard_Email
36     Записывает в KeyboardConfig.KeyboardType значение UIKeyboardTypeEmailAddress
37     Выходит из ближайшего цикла или switch — break;
38   Ветка EKeyboardType::Keyboard_Number
39     Записывает в KeyboardConfig.KeyboardType значение UIKeyboardTypeDecimalPad
40     Выходит из ближайшего цикла или switch — break;
41   Ветка EKeyboardType::Keyboard_Web
42     Записывает в KeyboardConfig.KeyboardType значение UIKeyboardTypeURL
43     Выходит из ближайшего цикла или switch — break;
44   Ветка EKeyboardType::Keyboard_AlphaNumeric
45     Записывает в KeyboardConfig.KeyboardType значение UIKeyboardTypeASCIICapable
46     Выходит из ближайшего цикла или switch — break;
47   Ветка EKeyboardType::Keyboard_Password
48     Записывает в KeyboardConfig.bSecureTextEntry значение YES
49   Ветка EKeyboardType::Keyboard_Default
50   Ветка default
51     Записывает в KeyboardConfig.KeyboardType значение UIKeyboardTypeDefault
52     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1556543"></a>

## FIOSPlatformTextField::FIOSPlatformTextField

Source/Runtime/Slate/Private/Framework/Text/IOS/IOSPlatformTextField.cpp, строка 57 · function

```
FIOSPlatformTextField::FIOSPlatformTextField()
```

Границы Ctags · строки 57–63

```
62 Пустое тело функции.
```

<a id="sym-1556544"></a>

## FIOSPlatformTextField::~FIOSPlatformTextField

Source/Runtime/Slate/Private/Framework/Text/IOS/IOSPlatformTextField.cpp, строка 65 · function

```
FIOSPlatformTextField::~FIOSPlatformTextField()
```

Текст тела в диапазоне Ctags · строки 65–96

```
67 Условие в исходнике — if(TextField != nullptr)
69 Строка реализации — UE_LOGF(LogIOS, Log, "Deleting text field: %p", TextField);
70 Строка реализации — SlateTextField* LocalTextField = TextField;
71 Строка реализации — TextField = nullptr;
72 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^{
73 Строка реализации — NSLog(@"Finally releasing text field %@", LocalTextField);
74 Условие в исходнике — if (LocalTextField != nullptr && [LocalTextField respondsToSelector:@selector(hide:)])
76 Строка реализации — [LocalTextField hide];
78 Строка реализации — });
80 Директива препроцессора — #if PLATFORM_IOS && !PLATFORM_TVOS && !PLATFORM_VISIONOS
81 Условие в исходнике — if (TextField2 != nullptr)
83 Строка реализации — UE_LOGF(LogIOS, Log, "Deleting text field2: %p", TextField2);
84 Строка реализации — SlateTextField2* LocalTextField2 = TextField2;
85 Строка реализации — TextField2 = nullptr;
86 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^{
87 Строка реализации — NSLog(@"Finally releasing text field2 %@", LocalTextField2);
88 Условие в исходнике — if (LocalTextField2 != nullptr && [LocalTextField2 respondsToSelector:@selector(hide)])
90 Строка реализации — [LocalTextField2 hide];
91 Строка реализации — [LocalTextField2 release];
93 Строка реализации — });
95 Директива препроцессора — #endif
```

<a id="sym-1556545"></a>

## FIOSPlatformTextField::AllowMoveCursor

Source/Runtime/Slate/Private/Framework/Text/IOS/IOSPlatformTextField.cpp, строка 98 · function

```
bool FIOSPlatformTextField::AllowMoveCursor()
```

Результат определяет оператор != для левого операнда GIOSTextFieldImplementation и правого операнда 1.

AST · строки 98–102

```
101 Возвращает GIOSTextFieldImplementation != 1
```

<a id="sym-1556546"></a>

## FIOSPlatformTextField::ShowVirtualKeyboard

Source/Runtime/Slate/Private/Framework/Text/IOS/IOSPlatformTextField.cpp, строка 104 · function

```
void FIOSPlatformTextField::ShowVirtualKeyboard(bool bShow,int32 UserIndex,TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget)
```

Текст тела в диапазоне Ctags · строки 104–212

```
106 Строка реализации — FIOSView* View = [IOSAppDelegate GetDelegate].IOSView;
108 Строка реализации — bool bAllowWidgetEnablingIntegratedKeyboard = false;
109 Строка реализации — GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bAllowWidgetEnablingIntegratedKeyboard"), bAllowWidgetEnablingIntegratedKeyboard, GEngineIni);
111 Строка реализации — bool bShouldUseIntegratedKeyboardGlobally = [View ShouldUseIntegratedKeyboard];
115 Условие в исходнике — if (bShow && !bShouldUseIntegratedKeyboardGlobally && bAllowWidgetEnablingIntegratedKeyboard)
117 Строка реализации — View->bIsUsingIntegratedKeyboard = TextEntryWidget.IsValid() ? TextEntryWidget->IsIntegratedKeyboardEnabled() : false;
120 Условие в исходнике — if (View->bIsUsingIntegratedKeyboard || (GIOSTextFieldImplementation == 2))
122 Условие в исходнике — if (bShow)
124 Строка реализации — FKeyboardConfig KeyboardConfig;
125 Строка реализации — GetKeyboardConfig(TextEntryWidget, KeyboardConfig);
127 Строка реализации — [View ActivateKeyboard:false keyboardConfig:KeyboardConfig];
129 Альтернативная ветвь — else
131 Строка реализации — [View DeactivateKeyboard];
134 Альтернативная ветвь — else
136 Директива препроцессора — #if PLATFORM_IOS && !PLATFORM_TVOS && !PLATFORM_VISIONOS
137 Строка реализации — const bool bUseNewImpl = (GIOSTextFieldImplementation == 1);
138 Директива препроцессора — #else
139 Строка реализации — const bool bUseNewImpl = false;
140 Директива препроцессора — #endif
142 Условие в исходнике — if (bShow)
145 Строка реализации — NSString* TextContents = [NSString stringWithFString : TextEntryWidget->GetText().ToString()];
146 Строка реализации — NSString* PlaceholderContents = [NSString stringWithFString : TextEntryWidget->GetHintText().ToString()];
147 Строка реализации — FKeyboardConfig KeyboardConfig;
148 Строка реализации — GetKeyboardConfig(TextEntryWidget, KeyboardConfig);
151 Условие в исходнике — if (bUseNewImpl)
153 Директива препроцессора — #if PLATFORM_IOS && !PLATFORM_TVOS && !PLATFORM_VISIONOS
154 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^{
155 Условие в исходнике — if (TextField2 == nullptr)
157 Строка реализации — TextField2 = [[SlateTextField2 alloc] init];
159 Строка реализации — [TextField2 show:TextEntryWidget text:TextContents placeholder:PlaceholderContents keyboardConfig:KeyboardConfig];
160 Строка реализации — });
161 Директива препроцессора — #endif
163 Альтернативная ветвь — else
165 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^{
166 Условие в исходнике — if (TextField == nullptr)
168 Строка реализации — TextField = [[[SlateTextField alloc] init] retain];
170 Строка реализации — [TextField show:TextEntryWidget text:TextContents placeholder:PlaceholderContents keyboardConfig:KeyboardConfig];
171 Строка реализации — });
174 Альтернативная ветвь — else
176 Директива препроцессора — #if !PLATFORM_TVOS
177 Условие в исходнике — if (bUseNewImpl)
179 Директива препроцессора — #if PLATFORM_IOS && !PLATFORM_TVOS && !PLATFORM_VISIONOS
180 Условие в исходнике — if (TextField2 != nullptr && [TextField2 hasTextWidget])
182 Строка реализации — UE_LOGF(LogIOS, Log, "Hiding field2: %p", TextField2);
183 Строка реализации — SlateTextField2* LocalTextField2 = TextField2;
184 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^{
185 Строка реализации — NSLog(@"Finally hiding text field2 %@", LocalTextField2);
186 Условие в исходнике — if (LocalTextField2 != nullptr)
188 Строка реализации — [LocalTextField2 hide];
190 Строка реализации — });
192 Директива препроцессора — #endif
194 Альтернативная ветвь — else
196 Условие в исходнике — if (TextField != nullptr && [TextField hasTextWidget])
198 Строка реализации — UE_LOGF(LogIOS, Log, "Hiding field: %p", TextField);
199 Строка реализации — SlateTextField* LocalTextField = TextField;
200 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^{
201 Строка реализации — NSLog(@"Finally releasing text field %@", LocalTextField);
202 Условие в исходнике — if (LocalTextField != nullptr)
204 Строка реализации — [LocalTextField hide];
206 Строка реализации — });
209 Директива препроцессора — #endif
```

<a id="sym-1556547"></a>

## Pin

Source/Runtime/Slate/Private/Framework/Text/IOS/IOSPlatformTextField.cpp, строка 509 · prototype

```
LocalWidget. Pin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1556548"></a>

## Pin

Source/Runtime/Slate/Private/Framework/Text/IOS/IOSPlatformTextField.cpp, строка 538 · prototype

```
LocalWidget. Pin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1556549"></a>

## Pin

Source/Runtime/Slate/Private/Framework/Text/IOS/IOSPlatformTextField.cpp, строка 557 · prototype

```
LocalWidget. Pin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1556550"></a>

## FPlainTextLayoutMarshaller::Create

Source/Runtime/Slate/Private/Framework/Text/PlainTextLayoutMarshaller.cpp, строка 12 · function

```
TSharedRef<FPlainTextLayoutMarshaller> FPlainTextLayoutMarshaller::Create()
```

AST · строки 12–15

```
14 Возвращает MakeShareable(new FPlainTextLayoutMarshaller())
```

<a id="sym-1556551"></a>

## FPlainTextLayoutMarshaller::~FPlainTextLayoutMarshaller

Source/Runtime/Slate/Private/Framework/Text/PlainTextLayoutMarshaller.cpp, строка 17 · function

```
FPlainTextLayoutMarshaller::~FPlainTextLayoutMarshaller()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1556552"></a>

## FPlainTextLayoutMarshaller::SetIsPassword

Source/Runtime/Slate/Private/Framework/Text/PlainTextLayoutMarshaller.cpp, строка 21 · function

```
void FPlainTextLayoutMarshaller::SetIsPassword(const TAttribute<bool> & InIsPassword)
```

Выполняет присваивание bIsPassword из InIsPassword. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в bIsPassword значение InIsPassword
```

<a id="sym-1556553"></a>

## FPlainTextLayoutMarshaller::SetText

Source/Runtime/Slate/Private/Framework/Text/PlainTextLayoutMarshaller.cpp, строка 26 · function

```
void FPlainTextLayoutMarshaller::SetText(const FString & SourceString,FTextLayout & TargetTextLayout)
```

AST · строки 26–81

```
28 Объявляет — const FTextBlockStyle& DefaultTextStyle = static_cast<FSlateTextLayout&>(TargetTextLayout).GetDefaultTextStyle();
30 Объявляет — TArray<FTextRange> LineRanges;
31 Вызывает FTextRange::CalculateLineRangesFromString(SourceString, LineRanges)
33 Объявляет — TArray<FTextLayout::FNewLineData> LinesToAdd;
34 Вызывает LinesToAdd.Reserve(LineRanges.Num())
36 Объявляет — TArray<FTextLineHighlight> LineHighlightsToAdd;
38 Объявляет — TSharedPtr<FSlateTextUnderlineLineHighlighter> UnderlineLineHighlighter;
39 Если (!DefaultTextStyle.UnderlineBrush.GetResourceName().IsNone())
41   Записывает в UnderlineLineHighlighter значение FSlateTextUnderlineLineHighlighter::Create(DefaultTextStyle.UnderlineBrush, DefaultTextStyle.Font, DefaultTextStyle.ColorAndOpacity, DefaultTextStyle.ShadowOffset, DefaultTextStyle.ShadowColorAndOpacity)
44 Объявляет — TSharedPtr<FSlateTextStrikeLineHighlighter> StrikeLineHighlighter;
45 Если (!DefaultTextStyle.StrikeBrush.GetResourceName().IsNone())
47   Записывает в StrikeLineHighlighter значение FSlateTextStrikeLineHighlighter::Create(DefaultTextStyle.StrikeBrush, DefaultTextStyle.Font, DefaultTextStyle.ColorAndOpacity, DefaultTextStyle.ShadowOffset, DefaultTextStyle.ShadowColorAndOpacity)
50 Объявляет — const bool bUsePasswordRun = bIsPassword.Get(false);
51 Цикл — for (int32 LineIndex = 0; LineIndex < LineRanges.Num(); ++LineIndex)
53   Объявляет — const FTextRange& LineRange = LineRanges[LineIndex];
54   Объявляет — TSharedRef<FString> LineText = MakeShareable(new FString(SourceString.Mid(LineRange.BeginIndex, LineRange.Len())));
56   Объявляет — TArray<TSharedRef<IRun>> Runs;
57   Если (bUsePasswordRun)
59     Вызывает Runs.Add(FSlatePasswordRun::Create(FRunInfo(), LineText, DefaultTextStyle))
61   Иначе
63     Вызывает Runs.Add(FSlateTextRun::Create(FRunInfo(), LineText, DefaultTextStyle))
66   Если (UnderlineLineHighlighter.IsValid())
68     Вызывает LineHighlightsToAdd.Add(FTextLineHighlight(LineIndex, FTextRange(0, LineRange.Len()), FSlateTextUnderlineLineHighlighter::DefaultZIndex, UnderlineLineHighlighter.ToSharedRef()))
71   Если (StrikeLineHighlighter.IsValid())
73     Вызывает LineHighlightsToAdd.Add(FTextLineHighlight(LineIndex, FTextRange(0, LineRange.Len()), FSlateTextStrikeLineHighlighter::DefaultZIndex, StrikeLineHighlighter.ToSharedRef()))
76   Вызывает LinesToAdd.Emplace(MoveTemp(LineText), MoveTemp(Runs))
79 Вызывает TargetTextLayout.AddLines(LinesToAdd)
80 Вызывает TargetTextLayout.SetLineHighlights(LineHighlightsToAdd)
```

<a id="sym-1556554"></a>

## FPlainTextLayoutMarshaller::GetText

Source/Runtime/Slate/Private/Framework/Text/PlainTextLayoutMarshaller.cpp, строка 83 · function

```
void FPlainTextLayoutMarshaller::GetText(FString & TargetString,const FTextLayout & SourceTextLayout)
```

Передаёт управление SourceTextLayout.GetAsText с аргументами TargetString. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает SourceTextLayout.GetAsText(TargetString)
```

<a id="sym-1556555"></a>

## FPlainTextLayoutMarshaller::FPlainTextLayoutMarshaller

Source/Runtime/Slate/Private/Framework/Text/PlainTextLayoutMarshaller.cpp, строка 88 · function

```
FPlainTextLayoutMarshaller::FPlainTextLayoutMarshaller()
```

Выполняет присваивание bIsPassword из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в bIsPassword значение false
```

<a id="sym-1556556"></a>

## FRichTextLayoutMarshaller::Create

Source/Runtime/Slate/Private/Framework/Text/RichTextLayoutMarshaller.cpp, строка 14 · function

```
TSharedRef<FRichTextLayoutMarshaller> FRichTextLayoutMarshaller::Create(TArray<TSharedRef<ITextDecorator>> InDecorators,const ISlateStyle * const InDecoratorStyleSet)
```

AST · строки 14–17

```
16 Возвращает MakeShareable(new FRichTextLayoutMarshaller(MoveTemp(InDecorators), InDecoratorStyleSet))
```

<a id="sym-1556557"></a>

## FRichTextLayoutMarshaller::Create

Source/Runtime/Slate/Private/Framework/Text/RichTextLayoutMarshaller.cpp, строка 19 · function

```
TSharedRef<FRichTextLayoutMarshaller> FRichTextLayoutMarshaller::Create(TSharedPtr<IRichTextMarkupParser> InParser,TSharedPtr<IRichTextMarkupWriter> InWriter,TArray<TSharedRef<ITextDecorator>> InDecorators,const ISlateStyle * const InDecoratorStyleSet)
```

AST · строки 19–22

```
21 Возвращает MakeShareable(new FRichTextLayoutMarshaller(MoveTemp(InParser), MoveTemp(InWriter), MoveTemp(InDecorators), InDecoratorStyleSet))
```

<a id="sym-1556558"></a>

## FRichTextLayoutMarshaller::~FRichTextLayoutMarshaller

Source/Runtime/Slate/Private/Framework/Text/RichTextLayoutMarshaller.cpp, строка 24 · function

```
FRichTextLayoutMarshaller::~FRichTextLayoutMarshaller()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1556559"></a>

## FRichTextLayoutMarshaller::SetText

Source/Runtime/Slate/Private/Framework/Text/RichTextLayoutMarshaller.cpp, строка 28 · function

```
void FRichTextLayoutMarshaller::SetText(const FString & SourceString,FTextLayout & TargetTextLayout)
```

AST · строки 28–61

```
30 Объявляет — const FTextBlockStyle& DefaultTextStyle = static_cast<FSlateTextLayout&>(TargetTextLayout).GetDefaultTextStyle();
32 Объявляет — TArray<FTextLineParseResults> LineParseResultsArray;
33 Объявляет — FString ProcessedString;
34 Вызывает Parser->Process(LineParseResultsArray, SourceString, ProcessedString)
36 Объявляет — TArray<FTextLayout::FNewLineData> LinesToAdd;
37 Вызывает LinesToAdd.Reserve(LineParseResultsArray.Num())
39 Объявляет — TArray<FTextLineHighlight> LineHighlightsToAdd;
40 Объявляет — TMap<const FTextBlockStyle*, TSharedPtr<FSlateTextUnderlineLineHighlighter>> CachedUnderlineHighlighters;
41 Объявляет — TMap<const FTextBlockStyle*, TSharedPtr<FSlateTextStrikeLineHighlighter>> CachedStrikeLineHighlighters;
44 Цикл — for (int32 LineIndex = 0; LineIndex < LineParseResultsArray.Num(); ++LineIndex)
46   Объявляет — const FTextLineParseResults& LineParseResults = LineParseResultsArray[LineIndex];
48   Объявляет — TSharedRef<FString> ModelString = MakeShareable(new FString());
49   Объявляет — TArray< TSharedRef< IRun > > Runs;
51   Перебор — for (const FTextRunParseResults& RunParseResult : LineParseResults.Runs)
53     Вызывает AppendRunsForText(LineIndex, RunParseResult, ProcessedString, DefaultTextStyle, ModelString, TargetTextLayout, Runs, LineHighlightsToAdd, CachedUnderlineHighlighters, CachedStrikeLineHighlighters)
56   Вызывает LinesToAdd.Emplace(MoveTemp(ModelString), MoveTemp(Runs))
59 Вызывает TargetTextLayout.AddLines(LinesToAdd)
60 Вызывает TargetTextLayout.SetLineHighlights(LineHighlightsToAdd)
```

<a id="sym-1556560"></a>

## FRichTextLayoutMarshaller::GetText

Source/Runtime/Slate/Private/Framework/Text/RichTextLayoutMarshaller.cpp, строка 63 · function

```
void FRichTextLayoutMarshaller::GetText(FString & TargetString,const FTextLayout & SourceTextLayout)
```

AST · строки 63–86

```
65 Объявляет — const auto& SourceLineModels = SourceTextLayout.GetLineModels();
67 Объявляет — TArray<IRichTextMarkupWriter::FRichTextLine> WriterLines;
68 Вызывает WriterLines.Reserve(SourceLineModels.Num())
70 Перебор — for (const FTextLayout::FLineModel& LineModel : SourceLineModels)
72   Объявляет — IRichTextMarkupWriter::FRichTextLine WriterLine;
73   Вызывает WriterLine.Runs.Reserve(LineModel.Runs.Num())
75   Перебор — for (const FTextLayout::FRunModel& RunModel : LineModel.Runs)
77     Объявляет — FString RunText;
78     Вызывает RunModel.AppendTextTo(RunText)
79     Вызывает WriterLine.Runs.Emplace(IRichTextMarkupWriter::FRichTextRun(RunModel.GetRun()->GetRunInfo(), RunText))
82   Вызывает WriterLines.Add(WriterLine)
85 Вызывает Writer->Write(WriterLines, TargetString)
```

<a id="sym-1556561"></a>

## FRichTextLayoutMarshaller::SetFontSizeMultiplier

Source/Runtime/Slate/Private/Framework/Text/RichTextLayoutMarshaller.cpp, строка 88 · function

```
void FRichTextLayoutMarshaller::SetFontSizeMultiplier(const float NewFontSizeMultiplier)
```

AST · строки 88–94

```
90 Если (ensure(NewFontSizeMultiplier != 0.0f))
92   Записывает в FontSizeMultiplier значение NewFontSizeMultiplier
```

<a id="sym-1556562"></a>

## FRichTextLayoutMarshaller::FRichTextLayoutMarshaller

Source/Runtime/Slate/Private/Framework/Text/RichTextLayoutMarshaller.cpp, строка 96 · function

```
FRichTextLayoutMarshaller::FRichTextLayoutMarshaller(TArray<TSharedRef<ITextDecorator>> InDecorators,const ISlateStyle * const InDecoratorStyleSet)
```

AST · строки 96–103

```
97 Инициализирует — : Parser(FDefaultRichTextMarkupParser::GetStaticInstance()) , Writer(FDefaultRichTextMarkupWriter::Create()) , Decorators(MoveTemp(InDecorators)) , InlineDecorators() , DecoratorStyleSet(InDecoratorStyleSet)
102 Пустое тело функции.
```

<a id="sym-1556563"></a>

## FRichTextLayoutMarshaller::FRichTextLayoutMarshaller

Source/Runtime/Slate/Private/Framework/Text/RichTextLayoutMarshaller.cpp, строка 105 · function

```
FRichTextLayoutMarshaller::FRichTextLayoutMarshaller(TSharedPtr<IRichTextMarkupParser> InParser,TSharedPtr<IRichTextMarkupWriter> InWriter,TArray<TSharedRef<ITextDecorator>> InDecorators,const ISlateStyle * const InDecoratorStyleSet)
```

AST · строки 105–112

```
106 Инициализирует — : Parser(MoveTemp(InParser)) , Writer(MoveTemp(InWriter)) , Decorators(MoveTemp(InDecorators)) , InlineDecorators() , DecoratorStyleSet(InDecoratorStyleSet)
111 Пустое тело функции.
```

<a id="sym-1556564"></a>

## FRichTextLayoutMarshaller::TryGetDecorator

Source/Runtime/Slate/Private/Framework/Text/RichTextLayoutMarshaller.cpp, строка 114 · function

```
TSharedPtr<ITextDecorator> FRichTextLayoutMarshaller::TryGetDecorator(const FString & Line,const FTextRunParseResults & TextRun) const
```

AST · строки 114–133

```
116 Цикл — for (auto DecoratorIter = InlineDecorators.CreateConstIterator(); DecoratorIter; ++DecoratorIter)
118   Если ((*DecoratorIter)->Supports(TextRun, Line))
120     Возвращает *DecoratorIter
124 Цикл — for (auto DecoratorIter = Decorators.CreateConstIterator(); DecoratorIter; ++DecoratorIter)
126   Если ((*DecoratorIter)->Supports(TextRun, Line))
128     Возвращает *DecoratorIter
132 Возвращает nullptr
```

<a id="sym-1556565"></a>

## FRichTextLayoutMarshaller::AppendRunsForText

Source/Runtime/Slate/Private/Framework/Text/RichTextLayoutMarshaller.cpp, строка 135 · function

```
void FRichTextLayoutMarshaller::AppendRunsForText(const int32 LineIndex,const FTextRunParseResults & TextRun,const FString & ProcessedString,const FTextBlockStyle & DefaultTextStyle,const TSharedRef<FString> & InOutModelText,FTextLayout & TargetTextLayout,TArray<TSharedRef<IRun>> & Runs,TArray<FTextLineHighlight> & LineHighlights,TMap<const FTextBlockStyle *,TSharedPtr<FSlateTextUnderlineLineHighlighter>> & CachedUnderlineHighlighters,TMap<const FTextBlockStyle *,TSharedPtr<FSlateTextStrikeLineHighlighter>> & CachedStrikeLineHighlighters)
```

AST · строки 135–216

```
148 Объявляет — TSharedPtr< ISlateRun > Run;
149 Объявляет — TSharedPtr< ITextDecorator > Decorator = TryGetDecorator(ProcessedString, TextRun);
151 Если (Decorator.IsValid())
154   Записывает в Run значение Decorator->Create(TargetTextLayout.AsShared(), TextRun, ProcessedString, InOutModelText, DecoratorStyleSet)
156 Иначе
158   Объявляет — FRunInfo RunInfo(TextRun.Name);
159   Перебор — for (const TPair<FString, FTextRange>& Pair : TextRun.MetaData)
161     Объявляет — int32 Length = FMath::Max(0, Pair.Value.EndIndex - Pair.Value.BeginIndex);
162     Вызывает RunInfo.MetaData.Add(Pair.Key, ProcessedString.Mid(Pair.Value.BeginIndex, Length))
165   Объявляет — const FTextBlockStyle* TextBlockStyle;
166   Объявляет — FTextRange ModelRange;
167   Записывает в ModelRange.BeginIndex значение InOutModelText->Len()
168   Если (!(TextRun.Name.IsEmpty()) && DecoratorStyleSet->HasWidgetStyle< FTextBlockStyle >(FName(*TextRun.Name)))
170     Обновляет *InOutModelText операцией += с ProcessedString.Mid(TextRun.ContentRange.BeginIndex, TextRun.ContentRange.EndIndex - TextRun.ContentRange.BeginIndex)
171     Записывает в TextBlockStyle значение &(DecoratorStyleSet->GetWidgetStyle< FTextBlockStyle >(FName(*TextRun.Name)))
173   Иначе
175     Обновляет *InOutModelText операцией += с ProcessedString.Mid(TextRun.OriginalRange.BeginIndex, TextRun.OriginalRange.EndIndex - TextRun.OriginalRange.BeginIndex)
176     Записывает в TextBlockStyle значение &DefaultTextStyle
178   Записывает в ModelRange.EndIndex значение InOutModelText->Len()
181   Объявляет — TSharedPtr< FSlateTextRun > SlateTextRun = FSlateTextRun::Create(RunInfo, InOutModelText, *TextBlockStyle, ModelRange);
183   Если (SlateTextRun)
186     Вызывает SlateTextRun->ApplyFontSizeMultiplierOnTextStyle(FontSizeMultiplier)
188   Записывает в Run значение SlateTextRun
190   Если (!TextBlockStyle->UnderlineBrush.GetResourceName().IsNone())
192     Объявляет — TSharedPtr<FSlateTextUnderlineLineHighlighter> UnderlineLineHighlighter = CachedUnderlineHighlighters.FindRef(TextBlockStyle);
193     Если (!UnderlineLineHighlighter.IsValid())
195       Записывает в UnderlineLineHighlighter значение FSlateTextUnderlineLineHighlighter::Create(TextBlockStyle->UnderlineBrush, TextBlockStyle->Font, TextBlockStyle->ColorAndOpacity, TextBlockStyle->ShadowOffset, TextBlockStyle->ShadowColorAndOpacity)
196       Вызывает CachedUnderlineHighlighters.Add(TextBlockStyle, UnderlineLineHighlighter)
199     Вызывает LineHighlights.Add(FTextLineHighlight(LineIndex, ModelRange, FSlateTextUnderlineLineHighlighter::DefaultZIndex, UnderlineLineHighlighter.ToSharedRef()))
202   Если (!TextBlockStyle->StrikeBrush.GetResourceName().IsNone())
204     Объявляет — TSharedPtr<FSlateTextStrikeLineHighlighter> StrikeLineHighlighter = CachedStrikeLineHighlighters.FindRef(TextBlockStyle);
205     Если (!StrikeLineHighlighter.IsValid())
207       Записывает в StrikeLineHighlighter значение FSlateTextStrikeLineHighlighter::Create(TextBlockStyle->StrikeBrush, TextBlockStyle->Font, TextBlockStyle->ColorAndOpacity, TextBlockStyle->ShadowOffset, TextBlockStyle->ShadowColorAndOpacity)
208       Вызывает CachedStrikeLineHighlighters.Add(TextBlockStyle, StrikeLineHighlighter)
211     Вызывает LineHighlights.Add(FTextLineHighlight(LineIndex, ModelRange, FSlateTextStrikeLineHighlighter::DefaultZIndex, StrikeLineHighlighter.ToSharedRef()))
215 Вызывает Runs.Add(Run.ToSharedRef())
```

<a id="sym-1556566"></a>

## FUnescapeHelper::FUnescapeHelper

Source/Runtime/Slate/Private/Framework/Text/RichTextMarkupProcessing.cpp, строка 13 · function

```
FUnescapeHelper::FUnescapeHelper()
```

AST · строки 13–19

```
15 Вызывает EscapeSequences.Add(TEXT("quot"))
15 Вызывает UnescapedCharacters.Add(TEXT("\""))
16 Вызывает EscapeSequences.Add(TEXT("lt"))
16 Вызывает UnescapedCharacters.Add(TEXT("<"))
17 Вызывает EscapeSequences.Add(TEXT("gt"))
17 Вызывает UnescapedCharacters.Add(TEXT(">"))
18 Вызывает EscapeSequences.Add(TEXT("amp"))
18 Вызывает UnescapedCharacters.Add(TEXT("&"))
```

<a id="sym-1556567"></a>

## FEscapeSequenceRegexPatternString::Get

Source/Runtime/Slate/Private/Framework/Text/RichTextMarkupProcessing.cpp, строка 26 · function

```
FString FEscapeSequenceRegexPatternString::Get(const TArray<FString> & EscapeSequences)
```

AST · строки 26–47

```
28 Объявляет — FString EscapeSequenceRegexPatternString;
30 Перебор — for (const FString& EscapeSequence : EscapeSequences)
33   Если (!(EscapeSequenceRegexPatternString.IsEmpty()))
35     Обновляет EscapeSequenceRegexPatternString операцией += с TEXT("|")
39   Обновляет EscapeSequenceRegexPatternString операцией += с TEXT("(")
40   Обновляет EscapeSequenceRegexPatternString операцией += с TEXT("&")
41   Обновляет EscapeSequenceRegexPatternString операцией += с EscapeSequence
42   Обновляет EscapeSequenceRegexPatternString операцией += с TEXT(";")
43   Обновляет EscapeSequenceRegexPatternString операцией += с TEXT(")")
46 Возвращает EscapeSequenceRegexPatternString
```

<a id="sym-1556568"></a>

## FDefaultRichTextMarkupParser::Create

Source/Runtime/Slate/Private/Framework/Text/RichTextMarkupProcessing.cpp, строка 50 · function

```
TSharedRef<FDefaultRichTextMarkupParser> FDefaultRichTextMarkupParser::Create()
```

AST · строки 50–53

```
52 Возвращает MakeShareable(new FDefaultRichTextMarkupParser())
```

<a id="sym-1556569"></a>

## FDefaultRichTextMarkupParser::GetStaticInstance

Source/Runtime/Slate/Private/Framework/Text/RichTextMarkupProcessing.cpp, строка 55 · function

```
TSharedRef<FDefaultRichTextMarkupParser> FDefaultRichTextMarkupParser::GetStaticInstance()
```

AST · строки 55–59

```
57 Объявляет — static TSharedRef< FDefaultRichTextMarkupParser > Parser = MakeShareable( new FDefaultRichTextMarkupParser() );
58 Возвращает Parser
```

<a id="sym-1556570"></a>

## FDefaultRichTextMarkupParser::FDefaultRichTextMarkupParser

Source/Runtime/Slate/Private/Framework/Text/RichTextMarkupProcessing.cpp, строка 61 · function

```
FDefaultRichTextMarkupParser::FDefaultRichTextMarkupParser()
```

AST · строки 61–67

```
62 Инициализирует — : EscapeSequenceRegexPattern(FRegexPattern(FEscapeSequenceRegexPatternString::Get(UnescapeHelper.EscapeSequences))) , ElementRegexPattern( FRegexPattern(TEXT("<([\\w\\d\\.-]+)((?: (?:[\\w\\d\\.-]+=(?>\".*?\")))+)?(?:(?:/>)|(?:>(.*?)</>))") )) , AttributeRegexPattern( FRegexPattern(TEXT("([\\w\\d\\.]+)=(?>\"(.*?)\")")) )
65 Пустое тело функции.
```

<a id="sym-1556571"></a>

## FDefaultRichTextMarkupParser::Process

Source/Runtime/Slate/Private/Framework/Text/RichTextMarkupProcessing.cpp, строка 69 · function

```
void FDefaultRichTextMarkupParser::Process(TArray<FTextLineParseResults> & Results,const FString & Input,FString & Output)
```

AST · строки 69–83

```
71 Ветка препроцессора — #if UE_ENABLE_ICU
72   Объявляет — TArray<FTextRange> LineRanges;
73   Вызывает FTextRange::CalculateLineRangesFromString(Input, LineRanges)
74   Вызывает ParseLineRanges(Input, LineRanges, Results)
75   Вызывает HandleEscapeSequences(Input, Results, Output)
76   Ветка препроцессора — #else
77     Записывает в Output значение TEXT("WARNING: Rich text formatting is disabled.")
78     Объявляет — FTextLineParseResults FakeLineParseResults(FTextRange(0, Output.Len()));
79     Объявляет — FTextRunParseResults FakeRunParseResults(TEXT(""), FTextRange(0, Output.Len()));
80     Вызывает FakeLineParseResults.Runs.Add(FakeRunParseResults)
81     Вызывает Results.Add(FakeLineParseResults)
```

<a id="sym-1556572"></a>

## FDefaultRichTextMarkupParser::ParseLineRanges

Source/Runtime/Slate/Private/Framework/Text/RichTextMarkupProcessing.cpp, строка 85 · function

```
void FDefaultRichTextMarkupParser::ParseLineRanges(const FString & Input,const TArray<FTextRange> & LineRanges,TArray<FTextLineParseResults> & LineParseResultsArray) const
```

AST · строки 85–195

```
87 Если (LineRanges.IsEmpty())
89   Завершает вызов без значения
93 Объявляет — FRegexMatcher ElementRegexMatcher(ElementRegexPattern, Input);
96 Объявляет — TOptional<FRegexMatcher> LazyAttributeRegexMatcher;
99 Цикл — for(int32 i = 0; i < LineRanges.Num(); ++i)
101   Объявляет — FTextLineParseResults LineParseResults;
102   Записывает в LineParseResults.Range значение LineRanges[i]
105   Вызывает ElementRegexMatcher.SetLimits(LineParseResults.Range.BeginIndex, LineParseResults.Range.EndIndex)
108   Объявляет — int32 LastRunEnd = LineParseResults.Range.BeginIndex;
109   Цикл с условием — while(ElementRegexMatcher.FindNext())
111     Объявляет — int32 ElementBegin = ElementRegexMatcher.GetMatchBeginning();
112     Объявляет — int32 ElementEnd = ElementRegexMatcher.GetMatchEnding();
114     Объявляет — FTextRange OriginalRange(ElementBegin, ElementEnd);
117     Объявляет — int32 ElementNameBegin = ElementRegexMatcher.GetCaptureGroupBeginning(1);
118     Объявляет — int32 ElementNameEnd = ElementRegexMatcher.GetCaptureGroupEnding(1);
121     Объявляет — FString ElementName = Input.Mid(ElementNameBegin, ElementNameEnd - ElementNameBegin);
124     Объявляет — int32 AttributeListBegin = ElementRegexMatcher.GetCaptureGroupBeginning(2);
125     Объявляет — int32 AttributeListEnd = ElementRegexMatcher.GetCaptureGroupEnding(2);
128     Объявляет — int32 ElementContentBegin = ElementRegexMatcher.GetCaptureGroupBeginning(3);
129     Объявляет — int32 ElementContentEnd = ElementRegexMatcher.GetCaptureGroupEnding(3);
131     Объявляет — FTextRange ContentRange(ElementContentBegin, ElementContentEnd);
133     Объявляет — TMap<FString, FTextRange> Attributes;
135     Если (AttributeListBegin != INDEX_NONE && AttributeListEnd != INDEX_NONE)
137       Если (!LazyAttributeRegexMatcher.IsSet())
139         Вызывает LazyAttributeRegexMatcher.Emplace(AttributeRegexPattern, Input)
141       Объявляет — FRegexMatcher& AttributeRegexMatcher = *LazyAttributeRegexMatcher;
142       Вызывает AttributeRegexMatcher.SetLimits(AttributeListBegin, AttributeListEnd)
145       Цикл с условием — while(AttributeRegexMatcher.FindNext())
148         Объявляет — int32 AttributeKeyBegin = AttributeRegexMatcher.GetCaptureGroupBeginning(1);
149         Объявляет — int32 AttributeKeyEnd = AttributeRegexMatcher.GetCaptureGroupEnding(1);
152         Объявляет — int32 AttributeValueBegin = AttributeRegexMatcher.GetCaptureGroupBeginning(2);
153         Объявляет — int32 AttributeValueEnd = AttributeRegexMatcher.GetCaptureGroupEnding(2);
156         Вызывает Attributes.Add(Input.Mid(AttributeKeyBegin, AttributeKeyEnd - AttributeKeyBegin), FTextRange(AttributeValueBegin, AttributeValueEnd))
161     Объявляет — FTextRange InterveningRunRange(LastRunEnd, ElementBegin);
162     Если (!InterveningRunRange.IsEmpty())
164       Объявляет — FTextRunParseResults InterveningRunParseResults(FString(), InterveningRunRange);
165       Записывает в LastRunEnd значение ElementBegin
166       Вызывает LineParseResults.Runs.Add(InterveningRunParseResults)
170     Объявляет — FTextRunParseResults RunParseResults(ElementName, OriginalRange, ContentRange);
171     Записывает в RunParseResults.MetaData значение Attributes
172     Вызывает LineParseResults.Runs.Add(RunParseResults)
173     Записывает в LastRunEnd значение ElementEnd
177   Объявляет — FTextRange InterveningRunRange(LastRunEnd, LineParseResults.Range.EndIndex);
178   Если (!InterveningRunRange.IsEmpty())
180     Объявляет — FTextRunParseResults InterveningRunParseResults(FString(), InterveningRunRange);
181     Записывает в LastRunEnd значение LineParseResults.Range.EndIndex
182     Вызывает LineParseResults.Runs.Add(InterveningRunParseResults)
186   Если (LineParseResults.Runs.Num() == 0)
188     Объявляет — FTextRunParseResults EmptyRunParseResults(FString(), LineParseResults.Range);
189     Записывает в LastRunEnd значение EmptyRunParseResults.OriginalRange.EndIndex
190     Вызывает LineParseResults.Runs.Add(EmptyRunParseResults)
193   Вызывает LineParseResultsArray.Add(LineParseResults)
```

<a id="sym-1556573"></a>

## FDefaultRichTextMarkupParser::HandleEscapeSequences

Source/Runtime/Slate/Private/Framework/Text/RichTextMarkupProcessing.cpp, строка 197 · function

```
void FDefaultRichTextMarkupParser::HandleEscapeSequences(const FString & Input,TArray<FTextLineParseResults> & LineParseResultsArray,FString & ConcatenatedUnescapedLines) const
```

AST · строки 197–278

```
199 Если (LineParseResultsArray.IsEmpty())
201   Завершает вызов без значения
204 Объявляет — FRegexMatcher EscapeSequenceRegexMatcher(EscapeSequenceRegexPattern, Input);
207 Цикл — for(int32 i = 0; i < LineParseResultsArray.Num(); ++i)
209   Объявляет — FTextLineParseResults& LineParseResults = LineParseResultsArray[i];
212   Записывает в LineParseResults.Range.BeginIndex значение ConcatenatedUnescapedLines.Len()
214   Цикл — for(int32 j = 0; j < LineParseResults.Runs.Num(); ++j)
216     Объявляет — FTextRunParseResults& RunParseResults = LineParseResults.Runs[j];
218     Объявляет — TArray<int32*> IndicesToUpdate;
219     Вызывает IndicesToUpdate.Add(&RunParseResults.OriginalRange.BeginIndex)
220     Перебор — for(TPair<FString, FTextRange>& Pair : RunParseResults.MetaData)
222       Вызывает IndicesToUpdate.Add(&Pair.Value.BeginIndex)
223       Вызывает IndicesToUpdate.Add(&Pair.Value.EndIndex)
225     Если (RunParseResults.ContentRange.BeginIndex != INDEX_NONE && RunParseResults.ContentRange.EndIndex != INDEX_NONE)
227       Вызывает IndicesToUpdate.Add(&RunParseResults.ContentRange.BeginIndex)
228       Вызывает IndicesToUpdate.Add(&RunParseResults.ContentRange.EndIndex)
230     Вызывает IndicesToUpdate.Add(&RunParseResults.OriginalRange.EndIndex)
233     Объявляет — const auto GetUnescapedString = [&]() { int32 LastCopiedIndex = EscapeSequenceRegexMatcher.GetBeginLimit(); while(EscapeSequenceRegexMatcher.FindNext()) { // Copy intervening characters between the end of the last copy and the beginning of this match. ConcatenatedUnescapedLines += Input.Mid(LastCopiedIndex, EscapeSequenceRegexMatcher.GetMatchBeginning() - LastCopiedIndex); LastCopiedIndex = EscapeSequenceRegexMatcher.GetMatchBeginning(); // Identify which escape sequence was captured based on which capture group has a valid range. for(int32 k = 0; k < UnescapeHelper.EscapeSequences.Num(); ++k) { const int32 GroupOrdinal = 1 + k; // Groups are accessed by ordinal, not index. const int32 EscapeSequenceBeginIndex = EscapeSequenceRegexMatcher.GetCaptureGroupBeginning(GroupOrdinal); const int32 EscapeSequenceEndIndex = EscapeSequenceRegexMatcher.GetCaptureGroupEnding(GroupOrdinal); // Lookup and copy unescaped character in place of the escape sequence. if(EscapeSequenceBeginIndex != INDEX_NONE && EscapeSequenceEndIndex != INDEX_NONE) { ConcatenatedUnescapedLines += UnescapeHelper.UnescapedCharacters[k]; break; } } LastCopiedIndex = EscapeSequenceRegexMatcher.GetMatchEnding(); } // Copy intervening characters between the end of the last copy and the end of the run. ConcatenatedUnescapedLines += Input.Mid(LastCopiedIndex, EscapeSequenceRegexMatcher.GetEndLimit() - LastCopiedIndex); };
264     Объявляет — int32 k;
265     Цикл — for(k = 0; k + 1 < IndicesToUpdate.Num(); ++k)
267       Вызывает EscapeSequenceRegexMatcher.SetLimits(*(IndicesToUpdate[k]), *(IndicesToUpdate[k + 1]))
268       Записывает в *(IndicesToUpdate[k]) значение ConcatenatedUnescapedLines.Len()
269       Вызывает GetUnescapedString()
271     Записывает в *(IndicesToUpdate[k]) значение ConcatenatedUnescapedLines.Len()
276   Записывает в LineParseResults.Range.EndIndex значение ConcatenatedUnescapedLines.Len()
```

<a id="sym-1556574"></a>

## FDefaultRichTextMarkupParser::HandleEscapeSequences::__anon2955f1240102

Source/Runtime/Slate/Private/Framework/Text/RichTextMarkupProcessing.cpp, строка 234 · function

```
FDefaultRichTextMarkupParser::HandleEscapeSequences::__anon2955f1240102()
```

Лямбда AST · строки 234–262

```
233 Захват лямбды — [&]
235 Объявляет — int32 LastCopiedIndex = EscapeSequenceRegexMatcher.GetBeginLimit();
236 Цикл с условием — while(EscapeSequenceRegexMatcher.FindNext())
239   Обновляет ConcatenatedUnescapedLines операцией += с Input.Mid(LastCopiedIndex, EscapeSequenceRegexMatcher.GetMatchBeginning() - LastCopiedIndex)
240   Записывает в LastCopiedIndex значение EscapeSequenceRegexMatcher.GetMatchBeginning()
243   Цикл — for(int32 k = 0; k < UnescapeHelper.EscapeSequences.Num(); ++k)
245     Объявляет — const int32 GroupOrdinal = 1 + k;
246     Объявляет — const int32 EscapeSequenceBeginIndex = EscapeSequenceRegexMatcher.GetCaptureGroupBeginning(GroupOrdinal);
247     Объявляет — const int32 EscapeSequenceEndIndex = EscapeSequenceRegexMatcher.GetCaptureGroupEnding(GroupOrdinal);
250     Если (EscapeSequenceBeginIndex != INDEX_NONE && EscapeSequenceEndIndex != INDEX_NONE)
252       Обновляет ConcatenatedUnescapedLines операцией += с UnescapeHelper.UnescapedCharacters[k]
253       Выходит из ближайшего цикла или switch — break;
257   Записывает в LastCopiedIndex значение EscapeSequenceRegexMatcher.GetMatchEnding()
261 Обновляет ConcatenatedUnescapedLines операцией += с Input.Mid(LastCopiedIndex, EscapeSequenceRegexMatcher.GetEndLimit() - LastCopiedIndex)
```

<a id="sym-1556575"></a>

## FDefaultRichTextMarkupWriter::Create

Source/Runtime/Slate/Private/Framework/Text/RichTextMarkupProcessing.cpp, строка 281 · function

```
TSharedRef<FDefaultRichTextMarkupWriter> FDefaultRichTextMarkupWriter::Create()
```

AST · строки 281–284

```
283 Возвращает MakeShareable( new FDefaultRichTextMarkupWriter() )
```

<a id="sym-1556576"></a>

## FDefaultRichTextMarkupWriter::GetStaticInstance

Source/Runtime/Slate/Private/Framework/Text/RichTextMarkupProcessing.cpp, строка 286 · function

```
TSharedRef<FDefaultRichTextMarkupWriter> FDefaultRichTextMarkupWriter::GetStaticInstance()
```

AST · строки 286–290

```
288 Объявляет — static TSharedRef< FDefaultRichTextMarkupWriter > Writer = MakeShareable(new FDefaultRichTextMarkupWriter());
289 Возвращает Writer
```

<a id="sym-1556577"></a>

## FDefaultRichTextMarkupWriter::Write

Source/Runtime/Slate/Private/Framework/Text/RichTextMarkupProcessing.cpp, строка 292 · function

```
void FDefaultRichTextMarkupWriter::Write(const TArray<FRichTextLine> & InLines,FString & Output)
```

AST · строки 292–337

```
294 Цикл — for (int32 LineIndex = 0; LineIndex < InLines.Num(); ++LineIndex)
296   Объявляет — const FRichTextLine& Line = InLines[LineIndex];
299   Если (LineIndex > 0)
301     Обновляет Output операцией += с LINE_TERMINATOR
304   Перебор — for (const FRichTextRun& Run : Line.Runs)
307     Объявляет — const bool bHasTag = !Run.Info.Name.IsEmpty();
308     Если (bHasTag)
310       Вызывает Output.AppendChar('<')
312       Вызывает Output.Append(Run.Info.Name)
314       Перебор — for(const TPair<FString, FString>& MetaDataEntry : Run.Info.MetaData)
316         Вызывает Output.AppendChar(' ')
317         Вызывает Output.Append(MetaDataEntry.Key)
318         Вызывает Output.AppendChar('=')
319         Вызывает Output.AppendChar('"')
320         Вызывает Output.Append(MetaDataEntry.Value)
321         Вызывает Output.AppendChar('"')
324       Вызывает Output.AppendChar('>')
327     Объявляет — FString RunText = Run.Text;
328     Вызывает EscapeText(RunText)
329     Вызывает Output.Append(RunText)
331     Если (bHasTag)
333       Вызывает Output.Append(TEXT("</>"))
```

<a id="sym-1556578"></a>

## FDefaultRichTextMarkupWriter::EscapeText

Source/Runtime/Slate/Private/Framework/Text/RichTextMarkupProcessing.cpp, строка 339 · function

```
void FDefaultRichTextMarkupWriter::EscapeText(FString & TextToEscape)
```

AST · строки 339–385

```
342 Объявляет — static const TPair<TCHAR, FString> EscapeCharacters[] = { TPair<TCHAR, FString>('&', "&amp;"), TPair<TCHAR, FString>('"', "&quot;"), TPair<TCHAR, FString>('<', "&lt;"), TPair<TCHAR, FString>('>', "&gt;"), };
350 Объявляет — int32 EscapedStringLen = TextToEscape.Len();
351 Цикл — for (int32 TextIndex = 0; TextIndex < TextToEscape.Len(); ++TextIndex)
353   Объявляет — const TCHAR CharToEscape = TextToEscape[TextIndex];
354   Перебор — for (const auto& EscapeCharacter : EscapeCharacters)
356     Если (CharToEscape == EscapeCharacter.Key)
358       Обновляет EscapedStringLen операцией += с (EscapeCharacter.Value.Len() - 1)
359       Выходит из ближайшего цикла или switch — break;
364 Если (EscapedStringLen == TextToEscape.Len())
366   Завершает вызов без значения
369 Вызывает TextToEscape.Reserve(EscapedStringLen)
372 Цикл — for (int32 TextIndex = TextToEscape.Len() - 1; TextIndex >= 0; --TextIndex)
374   Объявляет — const TCHAR CharToEscape = TextToEscape[TextIndex];
375   Перебор — for (const auto& EscapeCharacter : EscapeCharacters)
377     Если (CharToEscape == EscapeCharacter.Key)
379       Вызывает TextToEscape.RemoveAt(TextIndex, EAllowShrinking::No)
380       Вызывает TextToEscape.InsertAt(TextIndex, EscapeCharacter.Value)
381       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1556579"></a>

## RunUtils::CalculateTextHitPoint

Source/Runtime/Slate/Private/Framework/Text/RunUtils.cpp, строка 6 · function

```
ETextHitPoint RunUtils::CalculateTextHitPoint(const int32 InIndex,const FTextRange & InTextRange,const TextBiDi::ETextDirection InTextDirection)
```

AST · строки 6–18

```
10 Возвращает (InIndex == InTextRange.EndIndex) ? ETextHitPoint::RightGutter : ETextHitPoint::WithinText
```

<a id="sym-1556580"></a>

## RunUtils::CalculateOffsetMeasureRange

Source/Runtime/Slate/Private/Framework/Text/RunUtils.cpp, строка 20 · function

```
FTextRange RunUtils::CalculateOffsetMeasureRange(const int32 InOffset,const FTextRange & InTextRange,const TextBiDi::ETextDirection InTextDirection)
```

AST · строки 20–30

```
22 Если (InTextDirection == TextBiDi::ETextDirection::LeftToRight)
24   Возвращает FTextRange(InTextRange.BeginIndex, InTextRange.BeginIndex + InOffset)
26 Иначе
28   Возвращает FTextRange(InTextRange.BeginIndex + InOffset, InTextRange.EndIndex)
```

<a id="sym-1556581"></a>

## FShapedTextCache::FindShapedText

Source/Runtime/Slate/Private/Framework/Text/ShapedTextCache.cpp, строка 9 · function

```
FShapedGlyphSequencePtr FShapedTextCache::FindShapedText(const FCachedShapedTextKey & InKey) const
```

AST · строки 9–19

```
11 Объявляет — FShapedGlyphSequencePtr ShapedText = CachedShapedText.FindRef(InKey);
13 Если (ShapedText.IsValid() && !ShapedText->IsDirty())
15   Возвращает ShapedText
18 Возвращает nullptr
```

<a id="sym-1556582"></a>

## FShapedTextCache::AddShapedText

Source/Runtime/Slate/Private/Framework/Text/ShapedTextCache.cpp, строка 21 · function

```
FShapedGlyphSequenceRef FShapedTextCache::AddShapedText(const FCachedShapedTextKey & InKey,const TCHAR * InText,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

AST · строки 21–42

```
23 Объявляет — const TSharedPtr<FSlateFontCache> FontCache = FontCachePtr.Pin();
25 Если (!FontCache.IsValid())
27   Возвращает MakeShareable(new FShapedGlyphSequence())
30 Объявляет — FShapedGlyphSequenceRef ShapedText = FontCache->ShapeBidirectionalText( InText, InKey.TextRange.BeginIndex, InKey.TextRange.Len(), InKey.FontInfo, InKey.Scale, InKey.TextContext.BaseDirection, InKey.TextContext.TextShapingMethod, OutLoadingFontFaces );
41 Возвращает AddShapedText(InKey, ShapedText)
```

<a id="sym-1556583"></a>

## FShapedTextCache::AddShapedText

Source/Runtime/Slate/Private/Framework/Text/ShapedTextCache.cpp, строка 44 · function

```
FShapedGlyphSequenceRef FShapedTextCache::AddShapedText(const FCachedShapedTextKey & InKey,const TCHAR * InText,const TextBiDi::ETextDirection InTextDirection,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

AST · строки 44–65

```
46 Объявляет — const TSharedPtr<FSlateFontCache> FontCache = FontCachePtr.Pin();
48 Если (!FontCache.IsValid())
50   Возвращает MakeShareable(new FShapedGlyphSequence())
53 Объявляет — FShapedGlyphSequenceRef ShapedText = FontCache->ShapeUnidirectionalText( InText, InKey.TextRange.BeginIndex, InKey.TextRange.Len(), InKey.FontInfo, InKey.Scale, InTextDirection, InKey.TextContext.TextShapingMethod, OutLoadingFontFaces );
64 Возвращает AddShapedText(InKey, ShapedText)
```

<a id="sym-1556584"></a>

## FShapedTextCache::AddShapedText

Source/Runtime/Slate/Private/Framework/Text/ShapedTextCache.cpp, строка 67 · function

```
FShapedGlyphSequenceRef FShapedTextCache::AddShapedText(const FCachedShapedTextKey & InKey,FShapedGlyphSequenceRef InShapedText)
```

AST · строки 67–71

```
69 Вызывает CachedShapedText.Add(InKey, InShapedText)
70 Возвращает InShapedText
```

<a id="sym-1556585"></a>

## FShapedTextCache::FindOrAddShapedText

Source/Runtime/Slate/Private/Framework/Text/ShapedTextCache.cpp, строка 73 · function

```
FShapedGlyphSequenceRef FShapedTextCache::FindOrAddShapedText(const FCachedShapedTextKey & InKey,const TCHAR * InText,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

AST · строки 73–83

```
75 Объявляет — FShapedGlyphSequencePtr ShapedText = FindShapedText(InKey);
77 Если (!ShapedText.IsValid())
79   Записывает в ShapedText значение AddShapedText(InKey, InText, OutLoadingFontFaces)
82 Возвращает ShapedText.ToSharedRef()
```

<a id="sym-1556586"></a>

## FShapedTextCache::FindOrAddShapedText

Source/Runtime/Slate/Private/Framework/Text/ShapedTextCache.cpp, строка 85 · function

```
FShapedGlyphSequenceRef FShapedTextCache::FindOrAddShapedText(const FCachedShapedTextKey & InKey,const TCHAR * InText,const TextBiDi::ETextDirection InTextDirection,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

AST · строки 85–95

```
87 Объявляет — FShapedGlyphSequencePtr ShapedText = FindShapedText(InKey);
89 Если (!ShapedText.IsValid())
91   Записывает в ShapedText значение AddShapedText(InKey, InText, InTextDirection, OutLoadingFontFaces)
94 Возвращает ShapedText.ToSharedRef()
```

<a id="sym-1556587"></a>

## FShapedTextCache::FindOrAddOverflowEllipsisText

Source/Runtime/Slate/Private/Framework/Text/ShapedTextCache.cpp, строка 97 · function

```
FShapedGlyphSequenceRef FShapedTextCache::FindOrAddOverflowEllipsisText(const float InScale,const FShapedTextContext & InTextContext,const FSlateFontInfo & InFontInfo)
```

AST · строки 97–112

```
99 Объявляет — FCachedShapedTextKey Key = FCachedShapedTextKey(FTextRange(), InScale, InTextContext, InFontInfo);
100 Объявляет — FShapedGlyphSequencePtr ShapedText = FindShapedText(Key);
101 Если (ShapedText)
103   Возвращает ShapedText.ToSharedRef()
106 Объявляет — const TSharedPtr<FSlateFontCache> FontCache = FontCachePtr.Pin();
107 Если (FontCache.IsValid())
109   Возвращает FontCache->ShapeOverflowEllipsisText(InFontInfo, InScale)
111 Возвращает MakeShareable(new FShapedGlyphSequence())
```

<a id="sym-1556588"></a>

## FShapedTextCache::Clear

Source/Runtime/Slate/Private/Framework/Text/ShapedTextCache.cpp, строка 114 · function

```
void FShapedTextCache::Clear()
```

Передаёт управление CachedShapedText.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает CachedShapedText.Reset()
```

<a id="sym-1556589"></a>

## ShapedTextCacheUtil::MeasureShapedText

Source/Runtime/Slate/Private/Framework/Text/ShapedTextCache.cpp, строка 119 · function

```
FVector2D ShapedTextCacheUtil::MeasureShapedText(const FShapedTextCacheRef & InShapedTextCache,const FCachedShapedTextKey & InRunKey,const FTextRange & InMeasureRange,const TCHAR * InText,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

AST · строки 119–137

```
122 Объявляет — FShapedGlyphSequenceRef ShapedText = InShapedTextCache->FindOrAddShapedText(InRunKey, InText, OutLoadingFontFaces);
124 Объявляет — TOptional<int32> MeasuredWidth = ShapedText->GetMeasuredWidth(InMeasureRange.BeginIndex, InMeasureRange.EndIndex);
125 Если (!MeasuredWidth.IsSet())
127   Объявляет — FCachedShapedTextKey MeasureKey = InRunKey;
128   Записывает в MeasureKey.TextRange значение InMeasureRange
131   Записывает в ShapedText значение InShapedTextCache->FindOrAddShapedText(MeasureKey, InText, OutLoadingFontFaces)
132   Записывает в MeasuredWidth значение ShapedText->GetMeasuredWidth()
135 Вызывает check(MeasuredWidth.IsSet())
136 Возвращает FVector2D(MeasuredWidth.GetValue(), ShapedText->GetMaxTextHeight())
```

<a id="sym-1556590"></a>

## ShapedTextCacheUtil::FindCharacterIndexAtOffset

Source/Runtime/Slate/Private/Framework/Text/ShapedTextCache.cpp, строка 139 · function

```
int32 ShapedTextCacheUtil::FindCharacterIndexAtOffset(const FShapedTextCacheRef & InShapedTextCache,const FCachedShapedTextKey & InRunKey,const FTextRange & InTextRange,const TCHAR * InText,const int32 InHorizontalOffset)
```

AST · строки 139–218

```
141 Объявляет — TSharedPtr<FSlateFontCache> FontCache = InShapedTextCache->GetFontCache();
143 Если (!FontCache.IsValid())
145   Возвращает INDEX_NONE
149 Объявляет — FShapedGlyphSequenceRef ShapedText = InShapedTextCache->FindOrAddShapedText(InRunKey, InText);
151 Объявляет — TOptional<FShapedGlyphSequence::FGlyphOffsetResult> GlyphOffsetResult = ShapedText->GetGlyphAtOffset(*FontCache, InTextRange.BeginIndex, InTextRange.EndIndex, InHorizontalOffset);
152 Если (!GlyphOffsetResult.IsSet())
154   Объявляет — FCachedShapedTextKey IndexAtOffsetKey = InRunKey;
155   Записывает в IndexAtOffsetKey.TextRange значение InTextRange
158   Записывает в ShapedText значение InShapedTextCache->FindOrAddShapedText(IndexAtOffsetKey, InText)
159   Записывает в GlyphOffsetResult значение ShapedText->GetGlyphAtOffset(*FontCache, InHorizontalOffset)
162 Вызывает check(GlyphOffsetResult.IsSet())
165 Объявляет — const FShapedGlyphSequence::FGlyphOffsetResult& GlyphOffsetResultValue = GlyphOffsetResult.GetValue();
166 Если (GlyphOffsetResultValue.Glyph && GlyphOffsetResultValue.Glyph->NumGraphemeClustersInGlyph > 1)
169   Объявляет — const FString LigatureString = FString::ConstructFromPtrSize(InText + GlyphOffsetResultValue.Glyph->SourceIndex, GlyphOffsetResultValue.Glyph->NumCharactersInGlyph);
170   Объявляет — TSharedRef<IBreakIterator> GraphemeBreakIterator = FBreakIterator::CreateCharacterBoundaryIterator();
171   Вызывает GraphemeBreakIterator->SetString(LigatureString)
173   Объявляет — FCachedShapedTextKey LigatureKey = InRunKey;
174   Записывает в LigatureKey.TextRange значение FTextRange(0, LigatureString.Len())
176   Объявляет — int32 CurrentOffset = GlyphOffsetResultValue.GlyphOffset;
177   Если (GlyphOffsetResultValue.Glyph->TextDirection == TextBiDi::ETextDirection::LeftToRight)
179     Объявляет — int32 PrevCharIndex = GraphemeBreakIterator->ResetToBeginning();
180     Цикл — for (int32 CurrentCharIndex = GraphemeBreakIterator->MoveToNext(); CurrentCharIndex != INDEX_NONE; CurrentCharIndex = GraphemeBreakIterator->MoveToNext())
182       Объявляет — FShapedGlyphSequenceRef GraphemeShapedText = GetShapedTextSubSequence(InShapedTextCache, LigatureKey, FTextRange(PrevCharIndex, CurrentCharIndex), *LigatureString, GlyphOffsetResultValue.Glyph->TextDirection);
184       Объявляет — const FShapedGlyphSequence::FGlyphOffsetResult GraphemeOffsetResult = GraphemeShapedText->GetGlyphAtOffset(*FontCache, InHorizontalOffset, CurrentOffset);
185       Если (GraphemeOffsetResult.Glyph)
187         Возвращает GlyphOffsetResultValue.Glyph->SourceIndex + GraphemeOffsetResult.CharacterIndex
190       Записывает в PrevCharIndex значение CurrentCharIndex
191       Обновляет CurrentOffset операцией += с GraphemeShapedText->GetMeasuredWidth()
194     Возвращает GlyphOffsetResultValue.Glyph->SourceIndex + GlyphOffsetResultValue.Glyph->NumCharactersInGlyph
196   Иначе
198     Объявляет — int32 PrevCharIndex = GraphemeBreakIterator->ResetToEnd();
199     Цикл — for (int32 CurrentCharIndex = GraphemeBreakIterator->MoveToPrevious(); CurrentCharIndex != INDEX_NONE; CurrentCharIndex = GraphemeBreakIterator->MoveToPrevious())
201       Объявляет — FShapedGlyphSequenceRef GraphemeShapedText = GetShapedTextSubSequence(InShapedTextCache, LigatureKey, FTextRange(CurrentCharIndex, PrevCharIndex), *LigatureString, GlyphOffsetResultValue.Glyph->TextDirection);
203       Объявляет — const FShapedGlyphSequence::FGlyphOffsetResult GraphemeOffsetResult = GraphemeShapedText->GetGlyphAtOffset(*FontCache, InHorizontalOffset, CurrentOffset);
204       Если (GraphemeOffsetResult.Glyph)
206         Возвращает GlyphOffsetResultValue.Glyph->SourceIndex + ((PrevCharIndex != INDEX_NONE) ? PrevCharIndex : GraphemeOffsetResult.CharacterIndex)
209       Записывает в PrevCharIndex значение CurrentCharIndex
210       Обновляет CurrentOffset операцией += с GraphemeShapedText->GetMeasuredWidth()
213     Возвращает GlyphOffsetResultValue.Glyph->SourceIndex
217 Возвращает GlyphOffsetResultValue.CharacterIndex
```

<a id="sym-1556591"></a>

## ShapedTextCacheUtil::GetShapedGlyphKerning

Source/Runtime/Slate/Private/Framework/Text/ShapedTextCache.cpp, строка 220 · function

```
int8 ShapedTextCacheUtil::GetShapedGlyphKerning(const FShapedTextCacheRef & InShapedTextCache,const FCachedShapedTextKey & InRunKey,const int32 InGlyphIndex,const TCHAR * InText,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

AST · строки 220–237

```
223 Объявляет — FShapedGlyphSequenceRef ShapedText = InShapedTextCache->FindOrAddShapedText(InRunKey, InText, OutLoadingFontFaces);
225 Объявляет — TOptional<int8> Kerning = ShapedText->GetKerning(InGlyphIndex);
226 Если (!Kerning.IsSet())
228   Объявляет — FCachedShapedTextKey KerningKey = InRunKey;
229   Записывает в KerningKey.TextRange значение FTextRange(InGlyphIndex, InGlyphIndex + 2)
232   Записывает в ShapedText значение InShapedTextCache->FindOrAddShapedText(KerningKey, InText, OutLoadingFontFaces)
233   Записывает в Kerning значение ShapedText->GetKerning(InGlyphIndex)
236 Возвращает Kerning.Get(0)
```

<a id="sym-1556592"></a>

## ShapedTextCacheUtil::GetShapedTextSubSequence

Source/Runtime/Slate/Private/Framework/Text/ShapedTextCache.cpp, строка 239 · function

```
FShapedGlyphSequenceRef ShapedTextCacheUtil::GetShapedTextSubSequence(const FShapedTextCacheRef & InShapedTextCache,const FCachedShapedTextKey & InRunKey,const FTextRange & InTextRange,const TCHAR * InText,const TextBiDi::ETextDirection InTextDirection,TArray<TWeakPtr<FFreeTypeFace>> * OutLoadingFontFaces)
```

AST · строки 239–278

```
241 Вызывает LLM_SCOPE_BYTAG(UI_Text)
244 Объявляет — FShapedGlyphSequencePtr ShapedText = InShapedTextCache->FindOrAddShapedText(InRunKey, InText, OutLoadingFontFaces);
246 Если (InRunKey.TextRange != InTextRange)
248   Объявляет — FCachedShapedTextKey SubSequenceKey = InRunKey;
249   Записывает в SubSequenceKey.TextRange значение InTextRange
252   Объявляет — FShapedGlyphSequencePtr FoundShapedText = InShapedTextCache->FindShapedText(SubSequenceKey);
254   Если (FoundShapedText.IsValid())
256     Записывает в ShapedText значение FoundShapedText
258   Иначе
261     Записывает в ShapedText значение ShapedText->GetSubSequence(InTextRange.BeginIndex, InTextRange.EndIndex)
263     Если (ShapedText.IsValid())
266       Вызывает InShapedTextCache->AddShapedText(SubSequenceKey, ShapedText.ToSharedRef())
268     Иначе
271       Записывает в ShapedText значение InShapedTextCache->FindOrAddShapedText(SubSequenceKey, InText, InTextDirection, OutLoadingFontFaces)
276 Вызывает check(ShapedText.IsValid())
277 Возвращает ShapedText.ToSharedRef()
```

<a id="sym-1556593"></a>

## FSlateHyperlinkRun::Create

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 15 · function

```
TSharedRef<FSlateHyperlinkRun> FSlateHyperlinkRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick NavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate)
```

AST · строки 15–18

```
17 Возвращает MakeShareable( new FSlateHyperlinkRun( InRunInfo, InText, InStyle, NavigateDelegate, InTooltipDelegate, InTooltipTextDelegate ) )
```

<a id="sym-1556594"></a>

## FSlateHyperlinkRun::Create

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 20 · function

```
TSharedRef<FSlateHyperlinkRun> FSlateHyperlinkRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick NavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate,const FTextRange & InRange)
```

AST · строки 20–23

```
22 Возвращает MakeShareable( new FSlateHyperlinkRun( InRunInfo, InText, InStyle, NavigateDelegate, InTooltipDelegate, InTooltipTextDelegate, InRange ) )
```

<a id="sym-1556595"></a>

## FSlateHyperlinkRun::GetTextRange

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 25 · function

```
FTextRange FSlateHyperlinkRun::GetTextRange() const
```

AST · строки 25–28

```
27 Возвращает Range
```

<a id="sym-1556596"></a>

## FSlateHyperlinkRun::SetTextRange

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 30 · function

```
void FSlateHyperlinkRun::SetTextRange(const FTextRange & Value)
```

Выполняет присваивание Range из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в Range значение Value
```

<a id="sym-1556597"></a>

## FSlateHyperlinkRun::GetBaseLine

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 35 · function

```
int16 FSlateHyperlinkRun::GetBaseLine(float Scale) const
```

AST · строки 35–39

```
37 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
38 Возвращает FontMeasure->GetBaseline( Style.TextStyle.Font, Scale ) - FMath::Min(0.0f, Style.TextStyle.ShadowOffset.Y * Scale)
```

<a id="sym-1556598"></a>

## FSlateHyperlinkRun::GetMaxHeight

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 41 · function

```
int16 FSlateHyperlinkRun::GetMaxHeight(float Scale) const
```

AST · строки 41–45

```
43 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
44 Возвращает FontMeasure->GetMaxCharacterHeight( Style.TextStyle.Font, Scale ) + FMath::Abs(Style.TextStyle.ShadowOffset.Y * Scale)
```

<a id="sym-1556599"></a>

## FSlateHyperlinkRun::Measure

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 47 · function

```
FVector2D FSlateHyperlinkRun::Measure(int32 StartIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

AST · строки 47–59

```
49 Объявляет — const FVector2d OutlineSize = GetOutlineSize(StartIndex, EndIndex, Scale);
50 Объявляет — const FVector2d ShadowSize = GetShadowSize(StartIndex, EndIndex, Scale);
52 Если (EndIndex - StartIndex == 0)
54   Возвращает FVector2D(0, GetMaxHeight(Scale)) + OutlineSize + ShadowSize
58 Возвращает ShapedTextCacheUtil::MeasureShapedText(TextContext.ShapedTextCache, FCachedShapedTextKey(FTextRange(0, Text->Len()), Scale, TextContext, Style.TextStyle.Font), FTextRange(StartIndex, EndIndex), **Text) + OutlineSize + ShadowSize
```

<a id="sym-1556600"></a>

## FSlateHyperlinkRun::GetKerning

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 61 · function

```
int8 FSlateHyperlinkRun::GetKerning(int32 CurrentIndex,float Scale,const FRunTextContext & TextContext) const
```

AST · строки 61–64

```
63 Возвращает 0
```

<a id="sym-1556601"></a>

## FSlateHyperlinkRun::GetOutlineSize

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 66 · function

```
FVector2d FSlateHyperlinkRun::GetOutlineSize(int32 StartIndex,int32 EndIndex,float Scale) const
```

AST · строки 66–73

```
70 Объявляет — const float ScaledOutlineSize = Style.TextStyle.Font.OutlineSettings.OutlineSize * Scale;
72 Возвращает FVector2D((StartIndex == Range.BeginIndex ? ScaledOutlineSize : 0) + (EndIndex == Range.EndIndex ? ScaledOutlineSize : 0), ScaledOutlineSize)
```

<a id="sym-1556602"></a>

## FSlateHyperlinkRun::GetShadowSize

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 75 · function

```
FVector2d FSlateHyperlinkRun::GetShadowSize(int32 StartIndex,int32 EndIndex,float Scale) const
```

AST · строки 75–78

```
77 Возвращает FVector2d((EndIndex == Range.EndIndex) ? FMath::Abs(Style.TextStyle.ShadowOffset.X * Scale) : 0.0f, FMath::Abs(Style.TextStyle.ShadowOffset.Y * Scale))
```

<a id="sym-1556603"></a>

## FSlateHyperlinkRun::CreateBlock

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 80 · function

```
TSharedRef<ILayoutBlock> FSlateHyperlinkRun::CreateBlock(int32 StartIndex,int32 EndIndex,FVector2D Size,const FLayoutBlockTextContext & TextContext,const TSharedPtr<IRunRenderer> & Renderer)
```

AST · строки 80–117

```
82 Объявляет — FText ToolTipText;
83 Объявляет — TSharedPtr<IToolTip> ToolTip;
85 Если (TooltipDelegate.IsBound())
87   Записывает в ToolTip значение TooltipDelegate.Execute(RunInfo.MetaData)
89 Иначе
91   Объявляет — const FString* Url = RunInfo.MetaData.Find(TEXT("href"));
92   Если (TooltipTextDelegate.IsBound())
94     Записывает в ToolTipText значение TooltipTextDelegate.Execute(RunInfo.MetaData)
96   Иначе
96     Если (Url != nullptr)
98       Записывает в ToolTipText значение FText::FromString(*Url)
102 Объявляет — TSharedRef< SWidget > Widget = SNew( SRichTextHyperlink, ViewModel ) .Style( &Style ) .Text( FText::FromString( FString::ConstructFromPtrSize( **Text + StartIndex, EndIndex - StartIndex ) ) ) .ToolTip( ToolTip ) .ToolTipText( ToolTipText ) .OnNavigate( this, &FSlateHyperlinkRun::OnNavigate ) .TextShapingMethod( TextContext.TextShapingMethod );
112 Вызывает Widget->SlatePrepass()
114 Вызывает Children.Add( Widget )
116 Возвращает FWidgetLayoutBlock::Create( SharedThis( this ), Widget, FTextRange( StartIndex, EndIndex ), Size, TextContext, Renderer )
```

<a id="sym-1556604"></a>

## FSlateHyperlinkRun::OnNavigate

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 119 · function

```
void FSlateHyperlinkRun::OnNavigate()
```

Передаёт управление NavigateDelegate.Execute с аргументами  RunInfo.MetaData . Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает NavigateDelegate.Execute( RunInfo.MetaData )
```

<a id="sym-1556605"></a>

## FSlateHyperlinkRun::OnPaint

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 124 · function

```
int32 FSlateHyperlinkRun::OnPaint(const FPaintArgs & PaintArgs,const FTextArgs & TextArgs,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 124–133

```
126 Объявляет — const TSharedRef< FWidgetLayoutBlock > WidgetBlock = StaticCastSharedRef< FWidgetLayoutBlock >(TextArgs.Block);
129 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
131 Объявляет — const FGeometry WidgetGeometry = AllottedGeometry.MakeChild(TransformVector(InverseScale, TextArgs.Block->GetSize()), FSlateLayoutTransform(TransformPoint(InverseScale, TextArgs.Block->GetLocationOffset())));
132 Возвращает WidgetBlock->GetWidget()->Paint(PaintArgs, WidgetGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1556606"></a>

## FSlateHyperlinkRun::GetChildren

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 135 · function

```
const TArray<TSharedRef<SWidget>> & FSlateHyperlinkRun::GetChildren()
```

Границы Ctags · строки 135–138

```
137 Возвращает Children
```

<a id="sym-1556607"></a>

## FSlateHyperlinkRun::ArrangeChildren

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 140 · function

```
void FSlateHyperlinkRun::ArrangeChildren(const TSharedRef<ILayoutBlock> & Block,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 140–150

```
142 Объявляет — const TSharedRef< FWidgetLayoutBlock > WidgetBlock = StaticCastSharedRef< FWidgetLayoutBlock >( Block );
145 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
147 Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild(WidgetBlock->GetWidget(), TransformVector(InverseScale, Block->GetSize()), FSlateLayoutTransform(TransformPoint(InverseScale, Block->GetLocationOffset()))) )
```

<a id="sym-1556608"></a>

## FSlateHyperlinkRun::GetTextIndexAt

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 152 · function

```
int32 FSlateHyperlinkRun::GetTextIndexAt(const TSharedRef<ILayoutBlock> & Block,const FVector2D & Location,float Scale,ETextHitPoint * const OutHitPoint) const
```

AST · строки 152–180

```
154 Объявляет — const FVector2D& BlockOffset = Block->GetLocationOffset();
155 Объявляет — const FVector2D& BlockSize = Block->GetSize();
157 Объявляет — const float Left = BlockOffset.X;
158 Объявляет — const float Top = BlockOffset.Y;
159 Объявляет — const float Right = BlockOffset.X + BlockSize.X;
160 Объявляет — const float Bottom = BlockOffset.Y + BlockSize.Y;
162 Объявляет — const bool ContainsPoint = Location.X >= Left && Location.X < Right && Location.Y >= Top && Location.Y < Bottom;
164 Если ( !ContainsPoint )
166   Возвращает INDEX_NONE
169 Объявляет — const FTextRange BlockRange = Block->GetTextRange();
170 Объявляет — const FLayoutBlockTextContext BlockTextContext = Block->GetTextContext();
173 Объявляет — const int32 Index = ShapedTextCacheUtil::FindCharacterIndexAtOffset(BlockTextContext.ShapedTextCache, FCachedShapedTextKey(FTextRange(0, Text->Len()), Scale, BlockTextContext, Style.TextStyle.Font), BlockRange, **Text, Location.X - BlockOffset.X);
174 Если (OutHitPoint)
176   Записывает в *OutHitPoint значение RunUtils::CalculateTextHitPoint(Index, BlockRange, BlockTextContext.TextDirection)
179 Возвращает Index
```

<a id="sym-1556609"></a>

## FSlateHyperlinkRun::GetLocationAt

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 182 · function

```
FVector2D FSlateHyperlinkRun::GetLocationAt(const TSharedRef<ILayoutBlock> & Block,int32 Offset,float Scale) const
```

AST · строки 182–193

```
184 Объявляет — const FVector2D& BlockOffset = Block->GetLocationOffset();
185 Объявляет — const FTextRange& BlockRange = Block->GetTextRange();
186 Объявляет — const FLayoutBlockTextContext BlockTextContext = Block->GetTextContext();
189 Объявляет — const FTextRange RangeToMeasure = RunUtils::CalculateOffsetMeasureRange(Offset, BlockRange, BlockTextContext.TextDirection);
190 Объявляет — const FVector2D OffsetLocation = ShapedTextCacheUtil::MeasureShapedText(BlockTextContext.ShapedTextCache, FCachedShapedTextKey(FTextRange(0, Text->Len()), Scale, BlockTextContext, Style.TextStyle.Font), RangeToMeasure, **Text);
192 Возвращает BlockOffset + OffsetLocation
```

<a id="sym-1556610"></a>

## FSlateHyperlinkRun::Move

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 195 · function

```
void FSlateHyperlinkRun::Move(const TSharedRef<FString> & NewText,const FTextRange & NewRange)
```

AST · строки 195–199

```
197 Записывает в Text значение NewText
198 Записывает в Range значение NewRange
```

<a id="sym-1556611"></a>

## FSlateHyperlinkRun::Clone

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 201 · function

```
TSharedRef<IRun> FSlateHyperlinkRun::Clone() const
```

Возвращает результат FSlateHyperlinkRun::Create с аргументами RunInfo, Text, Style, NavigateDelegate, TooltipDelegate, TooltipTextDelegate, Range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает FSlateHyperlinkRun::Create(RunInfo, Text, Style, NavigateDelegate, TooltipDelegate, TooltipTextDelegate, Range)
```

<a id="sym-1556612"></a>

## FSlateHyperlinkRun::AppendTextTo

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 206 · function

```
void FSlateHyperlinkRun::AppendTextTo(FString & AppendToText) const
```

AST · строки 206–209

```
208 Вызывает AppendToText.Append(**Text + Range.BeginIndex, Range.Len())
```

<a id="sym-1556613"></a>

## FSlateHyperlinkRun::AppendTextTo

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 211 · function

```
void FSlateHyperlinkRun::AppendTextTo(FString & AppendToText,const FTextRange & PartialRange) const
```

AST · строки 211–217

```
213 Вызывает check(Range.BeginIndex <= PartialRange.BeginIndex)
214 Вызывает check(Range.EndIndex >= PartialRange.EndIndex)
216 Вызывает AppendToText.Append(**Text + PartialRange.BeginIndex, PartialRange.Len())
```

<a id="sym-1556614"></a>

## FSlateHyperlinkRun::GetRunInfo

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 219 · function

```
const FRunInfo & FSlateHyperlinkRun::GetRunInfo() const
```

Границы Ctags · строки 219–222

```
221 Возвращает RunInfo
```

<a id="sym-1556615"></a>

## FSlateHyperlinkRun::GetRunAttributes

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 224 · function

```
ERunAttributes FSlateHyperlinkRun::GetRunAttributes() const
```

AST · строки 224–227

```
226 Возвращает ERunAttributes::SupportsText
```

<a id="sym-1556616"></a>

## FSlateHyperlinkRun::FSlateHyperlinkRun

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 229 · function

```
FSlateHyperlinkRun::FSlateHyperlinkRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick InNavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate)
```

AST · строки 229–241

```
230 Инициализирует — : RunInfo( InRunInfo ) , Text( InText ) , Range( 0, Text->Len() ) , Style( InStyle ) , NavigateDelegate( InNavigateDelegate ) , TooltipDelegate( InTooltipDelegate ) , TooltipTextDelegate( InTooltipTextDelegate ) , ViewModel( MakeShareable( new FSlateHyperlinkRun::FWidgetViewModel() ) ) , Children()
239 Пустое тело функции.
```

<a id="sym-1556617"></a>

## FSlateHyperlinkRun::FSlateHyperlinkRun

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 243 · function

```
FSlateHyperlinkRun::FSlateHyperlinkRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FHyperlinkStyle & InStyle,FOnClick InNavigateDelegate,FOnGenerateTooltip InTooltipDelegate,FOnGetTooltipText InTooltipTextDelegate,const FTextRange & InRange)
```

AST · строки 243–255

```
244 Инициализирует — : RunInfo( InRunInfo ) , Text( InText ) , Range( InRange ) , Style( InStyle ) , NavigateDelegate( InNavigateDelegate ) , TooltipDelegate( InTooltipDelegate ) , TooltipTextDelegate( InTooltipTextDelegate ) , ViewModel( MakeShareable( new FSlateHyperlinkRun::FWidgetViewModel() ) ) , Children()
253 Пустое тело функции.
```

<a id="sym-1556618"></a>

## FSlateHyperlinkRun::FSlateHyperlinkRun

Source/Runtime/Slate/Private/Framework/Text/SlateHyperlinkRun.cpp, строка 257 · function

```
FSlateHyperlinkRun::FSlateHyperlinkRun(const FSlateHyperlinkRun & Run)
```

AST · строки 257–269

```
258 Инициализирует — : RunInfo( Run.RunInfo ) , Text( Run.Text ) , Range( Run.Range ) , Style( Run.Style ) , NavigateDelegate( Run.NavigateDelegate ) , TooltipDelegate( Run.TooltipDelegate ) , TooltipTextDelegate( Run.TooltipTextDelegate ) , ViewModel( MakeShareable( new FSlateHyperlinkRun::FWidgetViewModel() ) ) , Children()
267 Пустое тело функции.
```

<a id="sym-1556619"></a>

## FSlateImageRun::Create

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 13 · function

```
TSharedRef<FSlateImageRun> FSlateImageRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FSlateBrush * InImage,const TAttribute<int16> & InBaseline)
```

AST · строки 13–21

```
15 Если ( InImage == nullptr)
17   Записывает в InImage значение FStyleDefaults::GetNoBrush()
20 Возвращает MakeShareable( new FSlateImageRun( InRunInfo, InText, InImage, InBaseline ) )
```

<a id="sym-1556620"></a>

## FSlateImageRun::Create

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 23 · function

```
TSharedRef<FSlateImageRun> FSlateImageRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FSlateBrush * InImage,const TAttribute<int16> & InBaseline,const FTextRange & InRange)
```

AST · строки 23–31

```
25 Если ( InImage == nullptr)
27   Записывает в InImage значение FStyleDefaults::GetNoBrush()
30 Возвращает MakeShareable( new FSlateImageRun( InRunInfo, InText, InImage, InBaseline, InRange ) )
```

<a id="sym-1556621"></a>

## FSlateImageRun::Create

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 33 · function

```
TSharedRef<FSlateImageRun> FSlateImageRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,FName InDynamicBrushName,const TAttribute<int16> & InBaseline)
```

AST · строки 33–36

```
35 Возвращает MakeShareable( new FSlateImageRun( InRunInfo, InText, InDynamicBrushName, InBaseline ) )
```

<a id="sym-1556622"></a>

## FSlateImageRun::Create

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 38 · function

```
TSharedRef<FSlateImageRun> FSlateImageRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,FName InDynamicBrushName,const TAttribute<int16> & InBaseline,const FTextRange & InRange)
```

AST · строки 38–41

```
40 Возвращает MakeShareable( new FSlateImageRun( InRunInfo, InText, InDynamicBrushName, InBaseline, InRange ) )
```

<a id="sym-1556623"></a>

## FSlateImageRun::FSlateImageRun

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 43 · function

```
FSlateImageRun::FSlateImageRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FSlateBrush * InImage,const TAttribute<int16> & InBaseline,const FTextRange & InRange)
```

AST · строки 43–51

```
44 Инициализирует — : RunInfo( InRunInfo ) , Text( InText ) , Range( InRange ) , Image( InImage ) , Baseline( InBaseline )
50 Вызывает check( Image != nullptr)
```

<a id="sym-1556624"></a>

## FSlateImageRun::FSlateImageRun

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 53 · function

```
FSlateImageRun::FSlateImageRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FSlateBrush * InImage,const TAttribute<int16> & InBaseline)
```

AST · строки 53–61

```
54 Инициализирует — : RunInfo( InRunInfo ) , Text( InText ) , Range( 0, Text->Len() ) , Image( InImage ) , Baseline( InBaseline )
60 Вызывает check( Image != nullptr)
```

<a id="sym-1556625"></a>

## FSlateImageRun::FSlateImageRun

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 63 · function

```
FSlateImageRun::FSlateImageRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,FName InDynamicBrushName,const TAttribute<int16> & InBaseline)
```

AST · строки 63–73

```
64 Инициализирует — : RunInfo( InRunInfo ) , Text( InText ) , Range( 0, Text->Len() ) , Image( nullptr ) , Baseline( InBaseline )
70 Объявляет — FIntPoint Size = FSlateApplication::Get().GetRenderer()->GenerateDynamicImageResource(InDynamicBrushName);
71 Записывает в DynamicBrush значение MakeShareable(new FSlateDynamicImageBrush( InDynamicBrushName, FVector2f(Size.X, Size.Y) ) )
72 Записывает в Image значение DynamicBrush.Get()
```

<a id="sym-1556626"></a>

## FSlateImageRun::FSlateImageRun

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 75 · function

```
FSlateImageRun::FSlateImageRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,FName InDynamicBrushName,const TAttribute<int16> & InBaseline,const FTextRange & InRange)
```

AST · строки 75–85

```
76 Инициализирует — : RunInfo( InRunInfo ) , Text( InText ) , Range( InRange ) , Image( nullptr ) , Baseline( InBaseline )
82 Объявляет — FIntPoint Size = FSlateApplication::Get().GetRenderer()->GenerateDynamicImageResource(InDynamicBrushName);
83 Записывает в DynamicBrush значение MakeShareable(new FSlateDynamicImageBrush( InDynamicBrushName, FVector2f(Size.X, Size.Y) ) )
84 Записывает в Image значение DynamicBrush.Get()
```

<a id="sym-1556627"></a>

## FSlateImageRun::~FSlateImageRun

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 87 · function

```
FSlateImageRun::~FSlateImageRun()
```

AST · строки 87–93

```
89 Если (DynamicBrush.IsValid())
91   Вызывает DynamicBrush->ReleaseResource()
```

<a id="sym-1556628"></a>

## FSlateImageRun::GetChildren

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 95 · function

```
const TArray<TSharedRef<SWidget>> & FSlateImageRun::GetChildren()
```

Границы Ctags · строки 95–99

```
97 Объявляет — static TArray< TSharedRef<SWidget> > NoChildren;
98 Возвращает NoChildren
```

<a id="sym-1556629"></a>

## FSlateImageRun::ArrangeChildren

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 101 · function

```
void FSlateImageRun::ArrangeChildren(const TSharedRef<ILayoutBlock> & Block,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 101–104

```
102 Пустое тело функции.
```

<a id="sym-1556630"></a>

## FSlateImageRun::GetTextIndexAt

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 106 · function

```
int32 FSlateImageRun::GetTextIndexAt(const TSharedRef<ILayoutBlock> & Block,const FVector2D & Location,float Scale,ETextHitPoint * const OutHitPoint) const
```

AST · строки 106–139

```
109 Вызывает check(Range.Len() == 1)
111 Объявляет — const FVector2D& BlockOffset = Block->GetLocationOffset();
112 Объявляет — const FVector2D& BlockSize = Block->GetSize();
114 Объявляет — const float Left = BlockOffset.X;
115 Объявляет — const float Top = BlockOffset.Y;
116 Объявляет — const float Right = BlockOffset.X + BlockSize.X;
117 Объявляет — const float Bottom = BlockOffset.Y + BlockSize.Y;
119 Объявляет — const bool ContainsPoint = Location.X >= Left && Location.X < Right && Location.Y >= Top && Location.Y < Bottom;
121 Если ( !ContainsPoint )
123   Возвращает INDEX_NONE
126 Объявляет — const FVector2f ScaledImageSize = Image->ImageSize * Scale;
127 Объявляет — const int32 Index = (Location.X <= (Left + (ScaledImageSize.X * 0.5f))) ? Range.BeginIndex : Range.EndIndex;
129 Если (OutHitPoint)
131   Объявляет — const FTextRange BlockRange = Block->GetTextRange();
132   Объявляет — const FLayoutBlockTextContext BlockTextContext = Block->GetTextContext();
135   Записывает в *OutHitPoint значение RunUtils::CalculateTextHitPoint(Index, BlockRange, BlockTextContext.BaseDirection)
138 Возвращает Index
```

<a id="sym-1556631"></a>

## FSlateImageRun::GetLocationAt

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 141 · function

```
FVector2D FSlateImageRun::GetLocationAt(const TSharedRef<ILayoutBlock> & Block,int32 Offset,float Scale) const
```

Возвращает результат Block->GetLocationOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает Block->GetLocationOffset()
```

<a id="sym-1556632"></a>

## FSlateImageRun::OnPaint

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 146 · function

```
int32 FSlateImageRun::OnPaint(const FPaintArgs & PaintArgs,const FTextArgs & TextArgs,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 146–166

```
149 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
151 Если (Image->DrawAs != ESlateBrushDrawType::NoDrawType)
153   Объявляет — const FLinearColor FinalColorAndOpacity(InWidgetStyle.GetColorAndOpacityTint() * Image->GetTint(InWidgetStyle));
154   Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
155   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, TextArgs.Block->GetSize()), FSlateLayoutTransform(TransformPoint(InverseScale, TextArgs.Block->GetLocationOffset()))), Image, DrawEffects, FinalColorAndOpacity )
165 Возвращает LayerId
```

<a id="sym-1556633"></a>

## FSlateImageRun::CreateBlock

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 168 · function

```
TSharedRef<ILayoutBlock> FSlateImageRun::CreateBlock(int32 BeginIndex,int32 EndIndex,FVector2D Size,const FLayoutBlockTextContext & TextContext,const TSharedPtr<IRunRenderer> & Renderer)
```

AST · строки 168–171

```
170 Возвращает FDefaultLayoutBlock::Create( SharedThis( this ), FTextRange( BeginIndex, EndIndex ), Size, TextContext, Renderer )
```

<a id="sym-1556634"></a>

## FSlateImageRun::GetKerning

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 173 · function

```
int8 FSlateImageRun::GetKerning(int32 CurrentIndex,float Scale,const FRunTextContext & TextContext) const
```

AST · строки 173–176

```
175 Возвращает 0
```

<a id="sym-1556635"></a>

## FSlateImageRun::Measure

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 178 · function

```
FVector2D FSlateImageRun::Measure(int32 BeginIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

AST · строки 178–186

```
180 Если ( EndIndex - BeginIndex == 0 )
182   Возвращает FVector2D( 0, GetMaxHeight( Scale ) )
185 Возвращает FVector2D(Image->ImageSize * Scale)
```

<a id="sym-1556636"></a>

## FSlateImageRun::GetMaxHeight

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 188 · function

```
int16 FSlateImageRun::GetMaxHeight(float Scale) const
```

AST · строки 188–191

```
190 Возвращает Image->ImageSize.Y * Scale
```

<a id="sym-1556637"></a>

## FSlateImageRun::GetBaseLine

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 193 · function

```
int16 FSlateImageRun::GetBaseLine(float Scale) const
```

AST · строки 193–196

```
195 Возвращает Baseline.Get(0) * Scale
```

<a id="sym-1556638"></a>

## FSlateImageRun::GetTextRange

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 198 · function

```
FTextRange FSlateImageRun::GetTextRange() const
```

AST · строки 198–201

```
200 Возвращает Range
```

<a id="sym-1556639"></a>

## FSlateImageRun::SetTextRange

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 203 · function

```
void FSlateImageRun::SetTextRange(const FTextRange & Value)
```

Выполняет присваивание Range из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–206

```
205 Записывает в Range значение Value
```

<a id="sym-1556640"></a>

## FSlateImageRun::Move

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 208 · function

```
void FSlateImageRun::Move(const TSharedRef<FString> & NewText,const FTextRange & NewRange)
```

AST · строки 208–212

```
210 Записывает в Text значение NewText
211 Записывает в Range значение NewRange
```

<a id="sym-1556641"></a>

## FSlateImageRun::Clone

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 214 · function

```
TSharedRef<IRun> FSlateImageRun::Clone() const
```

AST · строки 214–222

```
216 Объявляет — TSharedRef<FSlateImageRun> NewRun = FSlateImageRun::Create(RunInfo, Text, Image, Baseline, Range);
219 Записывает в NewRun->DynamicBrush значение DynamicBrush
221 Возвращает NewRun
```

<a id="sym-1556642"></a>

## FSlateImageRun::AppendTextTo

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 224 · function

```
void FSlateImageRun::AppendTextTo(FString & AppendToText) const
```

AST · строки 224–227

```
226 Вызывает AppendToText.Append(**Text + Range.BeginIndex, Range.Len())
```

<a id="sym-1556643"></a>

## FSlateImageRun::AppendTextTo

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 229 · function

```
void FSlateImageRun::AppendTextTo(FString & AppendToText,const FTextRange & PartialRange) const
```

AST · строки 229–235

```
231 Вызывает check(Range.BeginIndex <= PartialRange.BeginIndex)
232 Вызывает check(Range.EndIndex >= PartialRange.EndIndex)
234 Вызывает AppendToText.Append(**Text + PartialRange.BeginIndex, PartialRange.Len())
```

<a id="sym-1556644"></a>

## FSlateImageRun::GetRunInfo

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 237 · function

```
const FRunInfo & FSlateImageRun::GetRunInfo() const
```

Границы Ctags · строки 237–240

```
239 Возвращает RunInfo
```

<a id="sym-1556645"></a>

## FSlateImageRun::GetRunAttributes

Source/Runtime/Slate/Private/Framework/Text/SlateImageRun.cpp, строка 242 · function

```
ERunAttributes FSlateImageRun::GetRunAttributes() const
```

AST · строки 242–245

```
244 Возвращает ERunAttributes::None
```

<a id="sym-1556646"></a>

## FSlatePasswordRun::Create

Source/Runtime/Slate/Private/Framework/Text/SlatePasswordRun.cpp, строка 9 · function

```
TSharedRef<FSlatePasswordRun> FSlatePasswordRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & Style)
```

AST · строки 9–12

```
11 Возвращает MakeShareable(new FSlatePasswordRun(InRunInfo, InText, Style))
```

<a id="sym-1556647"></a>

## FSlatePasswordRun::Create

Source/Runtime/Slate/Private/Framework/Text/SlatePasswordRun.cpp, строка 14 · function

```
TSharedRef<FSlatePasswordRun> FSlatePasswordRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & Style,const FTextRange & InRange)
```

AST · строки 14–17

```
16 Возвращает MakeShareable(new FSlatePasswordRun(InRunInfo, InText, Style, InRange))
```

<a id="sym-1556648"></a>

## FSlatePasswordRun::Measure

Source/Runtime/Slate/Private/Framework/Text/SlatePasswordRun.cpp, строка 19 · function

```
FVector2D FSlatePasswordRun::Measure(int32 BeginIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

AST · строки 19–31

```
21 Объявляет — const FVector2D ShadowOffsetToApply((EndIndex == Range.EndIndex) ? FMath::Abs(Style.ShadowOffset.X * Scale) : 0.0f, FMath::Abs(Style.ShadowOffset.Y * Scale));
23 Если ( EndIndex - BeginIndex == 0 )
25   Возвращает FVector2D( ShadowOffsetToApply.X * Scale, GetMaxHeight( Scale ) )
29 Объявляет — const FString PasswordString = BuildPasswordString(EndIndex - BeginIndex);
30 Возвращает FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(PasswordString, Style.Font, Scale) + ShadowOffsetToApply
```

<a id="sym-1556649"></a>

## FSlatePasswordRun::GetKerning

Source/Runtime/Slate/Private/Framework/Text/SlatePasswordRun.cpp, строка 33 · function

```
int8 FSlatePasswordRun::GetKerning(int32 CurrentIndex,float Scale,const FRunTextContext & TextContext) const
```

AST · строки 33–42

```
35 Объявляет — const int32 PreviousIndex = CurrentIndex - 1;
36 Если ( PreviousIndex < 0 || CurrentIndex == Text->Len() )
38   Возвращает 0
41 Возвращает FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->GetKerning(Style.Font, Scale, GetPasswordChar(), GetPasswordChar())
```

<a id="sym-1556650"></a>

## FSlatePasswordRun::OnPaint

Source/Runtime/Slate/Private/Framework/Text/SlatePasswordRun.cpp, строка 44 · function

```
int32 FSlatePasswordRun::OnPaint(const FPaintArgs & PaintArgs,const FTextArgs & TextArgs,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 44–97

```
46 Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
48 Объявляет — const bool ShouldDropShadow = Style.ShadowColorAndOpacity.A > 0.f && Style.ShadowOffset.SizeSquared() > 0.f;
49 Объявляет — const FVector2D BlockLocationOffset = TextArgs.Block->GetLocationOffset();
50 Объявляет — const FTextRange BlockRange = TextArgs.Block->GetTextRange();
53 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
56 Объявляет — const FVector2D DrawShadowOffset( (Style.ShadowOffset.X > 0.0f) ? Style.ShadowOffset.X * AllottedGeometry.Scale : 0.0f, (Style.ShadowOffset.Y > 0.0f) ? Style.ShadowOffset.Y * AllottedGeometry.Scale : 0.0f );
60 Объявляет — const FVector2D DrawTextOffset( (Style.ShadowOffset.X < 0.0f) ? -Style.ShadowOffset.X * AllottedGeometry.Scale : 0.0f, (Style.ShadowOffset.Y < 0.0f) ? -Style.ShadowOffset.Y * AllottedGeometry.Scale : 0.0f );
65 Объявляет — const FString PasswordString = BuildPasswordString(BlockRange.Len());
68 Если (ShouldDropShadow)
70   Вызывает FSlateDrawElement::MakeText( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, TextArgs.Block->GetSize()), FSlateLayoutTransform(TransformPoint(InverseScale, TextArgs.Block->GetLocationOffset() + DrawShadowOffset))), PasswordString, 0, PasswordString.Len(), TextArgs.DefaultStyle.Font, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * Style.ShadowColorAndOpacity )
84 Вызывает FSlateDrawElement::MakeText( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, TextArgs.Block->GetSize()), FSlateLayoutTransform(TransformPoint(InverseScale, TextArgs.Block->GetLocationOffset() + DrawTextOffset))), PasswordString, 0, PasswordString.Len(), TextArgs.DefaultStyle.Font, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * Style.ColorAndOpacity.GetColor(InWidgetStyle) )
96 Возвращает LayerId
```

<a id="sym-1556651"></a>

## FSlatePasswordRun::GetTextIndexAt

Source/Runtime/Slate/Private/Framework/Text/SlatePasswordRun.cpp, строка 99 · function

```
int32 FSlatePasswordRun::GetTextIndexAt(const TSharedRef<ILayoutBlock> & Block,const FVector2D & Location,float Scale,ETextHitPoint * const OutHitPoint) const
```

AST · строки 99–134

```
101 Объявляет — const FVector2D& BlockOffset = Block->GetLocationOffset();
102 Объявляет — const FVector2D& BlockSize = Block->GetSize();
104 Объявляет — const float Left = BlockOffset.X;
105 Объявляет — const float Top = BlockOffset.Y;
106 Объявляет — const float Right = BlockOffset.X + BlockSize.X;
107 Объявляет — const float Bottom = BlockOffset.Y + BlockSize.Y;
109 Объявляет — const bool ContainsPoint = Location.X >= Left && Location.X < Right && Location.Y >= Top && Location.Y < Bottom;
111 Если ( !ContainsPoint )
113   Возвращает INDEX_NONE
116 Объявляет — const FTextRange BlockRange = Block->GetTextRange();
117 Объявляет — const FLayoutBlockTextContext BlockTextContext = Block->GetTextContext();
119 Объявляет — const FString PasswordString = BuildPasswordString(BlockRange.Len());
121 Объявляет — int32 Index = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->FindCharacterIndexAtOffset(PasswordString, Style.Font, Location.X - BlockOffset.X, Scale);
122 Если (BlockTextContext.TextDirection == TextBiDi::ETextDirection::RightToLeft)
124   Записывает в Index значение PasswordString.Len() - Index
126 Обновляет Index операцией += с BlockRange.BeginIndex
128 Если (OutHitPoint)
130   Записывает в *OutHitPoint значение RunUtils::CalculateTextHitPoint(Index, BlockRange, BlockTextContext.TextDirection)
133 Возвращает Index
```

<a id="sym-1556652"></a>

## FSlatePasswordRun::GetLocationAt

Source/Runtime/Slate/Private/Framework/Text/SlatePasswordRun.cpp, строка 136 · function

```
FVector2D FSlatePasswordRun::GetLocationAt(const TSharedRef<ILayoutBlock> & Block,int32 Offset,float Scale) const
```

AST · строки 136–149

```
138 Объявляет — const FVector2D& BlockOffset = Block->GetLocationOffset();
139 Объявляет — const FTextRange& BlockRange = Block->GetTextRange();
140 Объявляет — const FLayoutBlockTextContext BlockTextContext = Block->GetTextContext();
142 Объявляет — const FTextRange RangeToMeasure = RunUtils::CalculateOffsetMeasureRange(Offset, BlockRange, BlockTextContext.TextDirection);
145 Объявляет — const FString PasswordString = BuildPasswordString(RangeToMeasure.Len());
146 Объявляет — const FVector2D OffsetLocation = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(PasswordString, Style.Font, Scale);
148 Возвращает BlockOffset + OffsetLocation
```

<a id="sym-1556653"></a>

## FSlatePasswordRun::Clone

Source/Runtime/Slate/Private/Framework/Text/SlatePasswordRun.cpp, строка 151 · function

```
TSharedRef<IRun> FSlatePasswordRun::Clone() const
```

Возвращает результат FSlatePasswordRun::Create с аргументами RunInfo, Text, Style, Range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает FSlatePasswordRun::Create(RunInfo, Text, Style, Range)
```

<a id="sym-1556654"></a>

## FSlatePasswordRun::FSlatePasswordRun

Source/Runtime/Slate/Private/Framework/Text/SlatePasswordRun.cpp, строка 156 · function

```
FSlatePasswordRun::FSlatePasswordRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle)
```

AST · строки 156–160

```
157 Инициализирует — : FSlateTextRun(InRunInfo, InText, InStyle)
158 Пустое тело функции.
```

<a id="sym-1556655"></a>

## FSlatePasswordRun::FSlatePasswordRun

Source/Runtime/Slate/Private/Framework/Text/SlatePasswordRun.cpp, строка 162 · function

```
FSlatePasswordRun::FSlatePasswordRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle,const FTextRange & InRange)
```

AST · строки 162–166

```
163 Инициализирует — : FSlateTextRun(InRunInfo, InText, InStyle, InRange)
164 Пустое тело функции.
```

<a id="sym-1556656"></a>

## FSlatePasswordRun::FSlatePasswordRun

Source/Runtime/Slate/Private/Framework/Text/SlatePasswordRun.cpp, строка 168 · function

```
FSlatePasswordRun::FSlatePasswordRun(const FSlatePasswordRun & Run)
```

AST · строки 168–172

```
169 Инициализирует — : FSlateTextRun(Run)
170 Пустое тело функции.
```

<a id="sym-1556657"></a>

## FSlatePasswordRun::GetPasswordChar

Source/Runtime/Slate/Private/Framework/Text/SlatePasswordRun.cpp, строка 174 · function

```
TCHAR FSlatePasswordRun::GetPasswordChar()
```

Возвращает результат TEXT с аргументами '\u2022'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает TEXT('\u2022')
```

<a id="sym-1556658"></a>

## FSlatePasswordRun::BuildPasswordString

Source/Runtime/Slate/Private/Framework/Text/SlatePasswordRun.cpp, строка 179 · function

```
FString FSlatePasswordRun::BuildPasswordString(const int32 InLength)
```

AST · строки 179–195

```
181 Объявляет — const TCHAR PasswordChar = GetPasswordChar();
182 Объявляет — FString PasswordString;
184 Если (InLength > 0)
186   Вызывает PasswordString.Reserve(InLength)
188   Цикл — for (int32 Index = 0; Index < InLength; ++Index)
190     Обновляет PasswordString операцией += с PasswordChar
194 Возвращает PasswordString
```

<a id="sym-1556659"></a>

## FSlateTextHighlightRunRenderer::FSlateTextHighlightRunRenderer

Source/Runtime/Slate/Private/Framework/Text/SlateTextHighlightRunRenderer.cpp, строка 7 · function

```
FSlateTextHighlightRunRenderer::FSlateTextHighlightRunRenderer()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-1556660"></a>

## FSlateTextHighlightRunRenderer::OnPaint

Source/Runtime/Slate/Private/Framework/Text/SlateTextHighlightRunRenderer.cpp, строка 12 · function

```
int32 FSlateTextHighlightRunRenderer::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const TSharedRef<ISlateRun> & Run,const TSharedRef<ILayoutBlock> & Block,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 12–40

```
14 Объявляет — FVector2D Location( Block->GetLocationOffset() );
15 Записывает в Location.Y значение Line.Offset.Y
18 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
21 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, FVector2D(Block->GetSize().X, Line.Size.Y)), FSlateLayoutTransform(TransformPoint(InverseScale, Location))), &DefaultStyle.HighlightShape, bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, InWidgetStyle.GetColorAndOpacityTint() * DefaultStyle.HighlightShape.TintColor.GetColor(InWidgetStyle) )
30 Объявляет — FLinearColor InvertedHighlightColor = DefaultStyle.HighlightColor.GetColor(InWidgetStyle);
31 Записывает в InvertedHighlightColor.A значение InWidgetStyle.GetForegroundColor().A
33 Объявляет — FWidgetStyle WidgetStyle( InWidgetStyle );
34 Вызывает WidgetStyle.SetForegroundColor( InvertedHighlightColor )
37 Объявляет — const ETextOverflowPolicy OverflowPolicy = ETextOverflowPolicy::Clip;
39 Возвращает Run->OnPaint( Args, FTextArgs(Line, Block, DefaultStyle, OverflowPolicy, ETextOverflowDirection::NoOverflow), AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, WidgetStyle, bParentEnabled )
```

<a id="sym-1556661"></a>

## FSlateTextHighlightRunRenderer::Create

Source/Runtime/Slate/Private/Framework/Text/SlateTextHighlightRunRenderer.cpp, строка 42 · function

```
TSharedRef<FSlateTextHighlightRunRenderer> FSlateTextHighlightRunRenderer::Create()
```

AST · строки 42–45

```
44 Возвращает MakeShareable( new FSlateTextHighlightRunRenderer() )
```

<a id="sym-1556662"></a>

## FSlateTextLayout::Create

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 17 · function

```
TSharedRef<FSlateTextLayout> FSlateTextLayout::Create(SWidget * InOwner,FTextBlockStyle InDefaultTextStyle)
```

AST · строки 17–24

```
19 Вызывает LLM_SCOPE_BYTAG(UI_Text)
20 Объявляет — TSharedRef< FSlateTextLayout > Layout = MakeShareable( new FSlateTextLayout(InOwner, MoveTemp(InDefaultTextStyle)) );
21 Вызывает Layout->AggregateChildren()
23 Возвращает Layout
```

<a id="sym-1556663"></a>

## FSlateTextLayout::FSlateTextLayout

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 26 · function

```
FSlateTextLayout::FSlateTextLayout(SWidget * InOwner,FTextBlockStyle InDefaultTextStyle)
```

AST · строки 26–33

```
27 Инициализирует — : DefaultTextStyle(MoveTemp(InDefaultTextStyle)) , Children(InOwner, false) , bIsPassword(false) , FontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy::DoNotPaint)
31 Пустое тело функции.
```

<a id="sym-1556664"></a>

## FSlateTextLayout::GetChildren

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 35 · function

```
FChildren * FSlateTextLayout::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 35–38

```
37 Возвращает &Children
```

<a id="sym-1556665"></a>

## FSlateTextLayout::ArrangeChildren

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 40 · function

```
void FSlateTextLayout::ArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 40–53

```
42 Цикл — for (int32 LineIndex = 0; LineIndex < LineViews.Num(); LineIndex++)
44   Объявляет — const FTextLayout::FLineView& LineView = LineViews[ LineIndex ];
46   Цикл — for (int32 BlockIndex = 0; BlockIndex < LineView.Blocks.Num(); BlockIndex++)
48     Объявляет — const TSharedRef< ILayoutBlock > Block = LineView.Blocks[ BlockIndex ];
49     Объявляет — const TSharedRef< ISlateRun > Run = StaticCastSharedRef< ISlateRun >( Block->GetRun() );
50     Вызывает Run->ArrangeChildren( Block, AllottedGeometry, ArrangedChildren )
```

<a id="sym-1556666"></a>

## FSlateTextLayout::OnPaint

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 62 · function

```
int32 FSlateTextLayout::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 62–269

```
66 Если (AreAnyFontFacesLoading())
68   Если (GetFontFacesLoadingPaintPolicy() == EFontFacesLoadingPaintPolicy::DoNotPaint)
70     Возвращает LayerId
74 Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
76 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
77   Объявляет — FLinearColor BlockDebugHue( 0, 1.0f, 1.0f, 0.5 );
81 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
83 Объявляет — int32 HighestLayerId = LayerId;
85 Объявляет — auto IsAtLeastPartiallyVisible = [&AllottedGeometry, &InverseScale, &MyCullingRect](FVector2D Offset, FVector2D Size) { // Is this line visible? This checks if the culling rect, which represents the AABB around the last clipping rect, intersects the // line of text, this requires that we get the text line into render space. // TODO perhaps save off this line view rect during text layout? const FVector2D LocalLineOffset = Offset * InverseScale; FSlateRect Rect(AllottedGeometry.GetRenderBoundingRect(FSlateRect(LocalLineOffset, LocalLineOffset + (Size * InverseScale)))); return FSlateRect::DoRectanglesIntersect(Rect, MyCullingRect); };
96 Объявляет — auto IsFullyVisibleOnVerticalAxis = [&AllottedGeometry, &InverseScale, &MyCullingRect](FVector2D Offset, FVector2D Size) { const FVector2D LocalLineOffset = Offset * InverseScale; FSlateRect Rect(AllottedGeometry.GetRenderBoundingRect(FSlateRect(LocalLineOffset, LocalLineOffset + (Size * InverseScale)))); //Clamp on the horizontal axis because we care only about vertical one. Rect.Left = MyCullingRect.Left; Rect.Right = MyCullingRect.Right; return FSlateRect::IsRectangleContained(MyCullingRect, Rect); };
108 Объявляет — const ETextOverflowPolicy OverflowPolicy = TextOverflowPolicyOverride.Get(DefaultTextStyle.OverflowPolicy);
109 Объявляет — const bool bIsMultiline = LineViews.Num() > 1;
111 Объявляет — int32 LineToDisplayNum = LineViews.Num();
112 Объявляет — int32 LastLineIndexToDisplay = 0;
113 Если (bIsMultiline)
115   Если (OverflowPolicy == ETextOverflowPolicy::MultilineEllipsis)
117     Цикл — for (int32 LineIndex = 0; LineIndex < LineViews.Num(); ++LineIndex)
119       Если (IsFullyVisibleOnVerticalAxis(LineViews[LineIndex].Offset, LineViews[LineIndex].Size))
121         Записывает в LastLineIndexToDisplay значение LineIndex
124     Записывает в LineToDisplayNum значение LastLineIndexToDisplay + 1
126   Иначе
126     Если (OverflowPolicy == ETextOverflowPolicy::Ellipsis)
128       Цикл — for (int32 LineIndex = 0; LineIndex < LineViews.Num(); ++LineIndex)
130         Если (IsAtLeastPartiallyVisible(LineViews[LineIndex].Offset, LineViews[LineIndex].Size))
132           Записывает в LastLineIndexToDisplay значение LineIndex
135       Записывает в LineToDisplayNum значение LastLineIndexToDisplay + 1
137     Иначе
139       Записывает в LastLineIndexToDisplay значение LineToDisplayNum - 1
143 Цикл — for (int32 LineIndex = 0; LineIndex < LineToDisplayNum; ++LineIndex)
145   Объявляет — const FTextLayout::FLineView& LineView = LineViews[LineIndex];
146   Объявляет — ETextOverflowPolicy LineOverflowPolicy = OverflowPolicy;
147   Объявляет — ETextOverflowDirection LineOverflowDirection = ETextOverflowDirection::NoOverflow;
149   Если (!IsAtLeastPartiallyVisible(LineView.Offset, LineView.Size))
151     Переходит к следующей итерации — continue;
155   Объявляет — const int32 HighestUnderlayLayerId = OnPaintHighlights( Args, LineView, LineView.UnderlayHighlights, DefaultTextStyle, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled );
157   Объявляет — const int32 BlockDebugLayer = HighestUnderlayLayerId;
158   Объявляет — const int32 TextLayer = BlockDebugLayer + 1;
159   Объявляет — int32 HighestBlockLayerId = TextLayer;
161   Объявляет — bool bIsLastVisibleLine = false;
162   Объявляет — bool bIsNextLineClipped = false;
163   Если (SlateTextUtils::IsEllipsisPolicy(LineOverflowPolicy))
166     Если (bIsMultiline)
168       Если (LineOverflowPolicy != ETextOverflowPolicy::MiddleEllipsis)
170         Записывает в bIsLastVisibleLine значение LineIndex == LastLineIndexToDisplay
171         Записывает в bIsNextLineClipped значение LineViews.IsValidIndex(LineIndex + 1) ? bIsLastVisibleLine : false
174         Записывает в LineOverflowDirection значение LineView.TextBaseDirection == TextBiDi::ETextDirection::LeftToRight ? ETextOverflowDirection::LeftToRight : ETextOverflowDirection::RightToLeft
177     Иначе
179       Записывает в bIsLastVisibleLine значение true
180       Объявляет — const ETextJustify::Type VisualJustification = CalculateLineViewVisualJustification(LineView);
181       Записывает в LineOverflowDirection значение VisualJustification == ETextJustify::Left ? ETextOverflowDirection::LeftToRight : (VisualJustification == ETextJustify::Right ? ETextOverflowDirection::RightToLeft : ETextOverflowDirection::NoOverflow)
185   Объявляет — int32 LastVisibleBlockIndex = -1;
186   Объявляет — int32 NextBlockOffset = 0;
187   Если (bIsLastVisibleLine)
189     Объявляет — int32 StartValue = 0;
190     Объявляет — int32 EndValue = 0;
191     Если (LineOverflowDirection == ETextOverflowDirection::LeftToRight)
193       Записывает в EndValue значение LineView.Blocks.Num()
194       Записывает в NextBlockOffset значение 1
196     Иначе
196       Если (LineOverflowDirection == ETextOverflowDirection::RightToLeft)
198         Записывает в StartValue значение LineView.Blocks.Num() - 1
199         Записывает в EndValue значение -1
200         Записывает в NextBlockOffset значение -1
203     Цикл — for (int32 BlockIndex = StartValue; BlockIndex != EndValue; BlockIndex += NextBlockOffset)
205       Объявляет — const TSharedRef< ILayoutBlock >& Block = LineView.Blocks[BlockIndex];
206       Если (IsAtLeastPartiallyVisible(Block->GetLocationOffset(), Block->GetSize()))
208         Записывает в LastVisibleBlockIndex значение BlockIndex
212   Иначе
214     Записывает в LineOverflowDirection значение ETextOverflowDirection::NoOverflow
215     Записывает в LineOverflowPolicy значение ETextOverflowPolicy::Clip
219   Цикл — for (int32 BlockIndex = 0; BlockIndex < LineView.Blocks.Num(); ++BlockIndex)
221     Объявляет — const TSharedRef< ILayoutBlock >& Block = LineView.Blocks[BlockIndex];
222     Если (!IsAtLeastPartiallyVisible(Block->GetLocationOffset(), Block->GetSize()))
224       Переходит к следующей итерации — continue;
227     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
228       Если ( GShowTextDebugging)
230         Обновляет BlockDebugHue.R операцией += с 50.0f
232         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, BlockDebugLayer, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, Block->GetSize()), FSlateLayoutTransform(TransformPoint(InverseScale, Block->GetLocationOffset()))), &DefaultTextStyle.HighlightShape, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * BlockDebugHue.HSVToLinearRGB() )
243     Объявляет — FTextArgs TextArgs(LineView, Block, DefaultTextStyle, LineOverflowPolicy, LineOverflowDirection);
244     Записывает в TextArgs.bIsLastVisibleBlock значение bIsLastVisibleLine && BlockIndex == LastVisibleBlockIndex
245     Записывает в TextArgs.bIsNextBlockClipped значение bIsNextLineClipped && (LineView.Blocks.IsValidIndex(BlockIndex + NextBlockOffset) ? TextArgs.bIsLastVisibleBlock : true)
247     Объявляет — const TSharedRef< ISlateRun > Run = StaticCastSharedRef< ISlateRun >( Block->GetRun() );
249     Объявляет — int32 HighestRunLayerId = TextLayer;
250     Объявляет — const TSharedPtr< ISlateRunRenderer > RunRenderer = StaticCastSharedPtr< ISlateRunRenderer >( Block->GetRenderer() );
251     Если ( RunRenderer.IsValid() )
253       Записывает в HighestRunLayerId значение RunRenderer->OnPaint( Args, LineView, Run, Block, DefaultTextStyle, AllottedGeometry, MyCullingRect, OutDrawElements, TextLayer, InWidgetStyle, bParentEnabled )
255     Иначе
257       Записывает в HighestRunLayerId значение Run->OnPaint( Args, TextArgs, AllottedGeometry, MyCullingRect, OutDrawElements, TextLayer, InWidgetStyle, bParentEnabled )
260     Записывает в HighestBlockLayerId значение FMath::Max( HighestBlockLayerId, HighestRunLayerId )
264   Объявляет — const int32 HighestOverlayLayerId = OnPaintHighlights(Args, LineView, LineView.OverlayHighlights, DefaultTextStyle, AllottedGeometry, MyCullingRect, OutDrawElements, HighestBlockLayerId, InWidgetStyle, bParentEnabled);
265   Записывает в HighestLayerId значение FMath::Max(HighestLayerId, HighestOverlayLayerId)
268 Возвращает HighestLayerId
```

<a id="sym-1556667"></a>

## FSlateTextLayout::OnPaint::__anoned75d6680102

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 86 · function

```
FSlateTextLayout::OnPaint::__anoned75d6680102(FVector2D Offset, FVector2D Size)
```

Лямбда AST · строки 86–94

```
85 Захват лямбды — [&AllottedGeometry, &InverseScale, &MyCullingRect]
90 Объявляет — const FVector2D LocalLineOffset = Offset * InverseScale;
91 Объявляет — FSlateRect Rect(AllottedGeometry.GetRenderBoundingRect(FSlateRect(LocalLineOffset, LocalLineOffset + (Size * InverseScale))));
93 Возвращает FSlateRect::DoRectanglesIntersect(Rect, MyCullingRect)
```

<a id="sym-1556668"></a>

## FSlateTextLayout::OnPaint::__anoned75d6680202

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 97 · function

```
FSlateTextLayout::OnPaint::__anoned75d6680202(FVector2D Offset, FVector2D Size)
```

Лямбда AST · строки 97–105

```
96 Захват лямбды — [&AllottedGeometry, &InverseScale, &MyCullingRect]
98 Объявляет — const FVector2D LocalLineOffset = Offset * InverseScale;
99 Объявляет — FSlateRect Rect(AllottedGeometry.GetRenderBoundingRect(FSlateRect(LocalLineOffset, LocalLineOffset + (Size * InverseScale))));
102 Записывает в Rect.Left значение MyCullingRect.Left
103 Записывает в Rect.Right значение MyCullingRect.Right
104 Возвращает FSlateRect::IsRectangleContained(MyCullingRect, Rect)
```

<a id="sym-1556669"></a>

## FSlateTextLayout::OnPaintHighlights

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 271 · function

```
int32 FSlateTextLayout::OnPaintHighlights(const FPaintArgs & Args,const FTextLayout::FLineView & LineView,const TArray<FLineViewHighlight> & Highlights,const FTextBlockStyle & InDefaultTextStyle,const FGeometry & AllottedGeometry,const FSlateRect & CullingRect,FSlateWindowElementList & OutDrawElements,const int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 271–285

```
273 Объявляет — int32 CurrentLayerId = LayerId;
275 Перебор — for (const FLineViewHighlight& Highlight : Highlights)
277   Объявляет — const TSharedPtr< ISlateLineHighlighter > LineHighlighter = StaticCastSharedPtr< ISlateLineHighlighter >( Highlight.Highlighter );
278   Если (LineHighlighter.IsValid())
280     Записывает в CurrentLayerId значение LineHighlighter->OnPaint( Args, LineView, Highlight.Offset, Highlight.Width, InDefaultTextStyle, AllottedGeometry, CullingRect, OutDrawElements, CurrentLayerId, InWidgetStyle, bParentEnabled )
284 Возвращает CurrentLayerId
```

<a id="sym-1556670"></a>

## FSlateTextLayout::EndLayout

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 287 · function

```
void FSlateTextLayout::EndLayout()
```

AST · строки 287–291

```
289 Вызывает FTextLayout::EndLayout()
290 Вызывает AggregateChildren()
```

<a id="sym-1556671"></a>

## FSlateTextLayout::SetDefaultTextStyle

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 293 · function

```
void FSlateTextLayout::SetDefaultTextStyle(FTextBlockStyle InDefaultTextStyle)
```

AST · строки 293–296

```
295 Записывает в DefaultTextStyle значение MoveTemp(InDefaultTextStyle)
```

<a id="sym-1556672"></a>

## FSlateTextLayout::GetDefaultTextStyle

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 298 · function

```
const FTextBlockStyle & FSlateTextLayout::GetDefaultTextStyle() const
```

Границы Ctags · строки 298–301

```
300 Возвращает DefaultTextStyle
```

<a id="sym-1556673"></a>

## FSlateTextLayout::SetIsPassword

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 303 · function

```
void FSlateTextLayout::SetIsPassword(const TAttribute<bool> & InIsPassword)
```

Выполняет присваивание bIsPassword из InIsPassword. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 303–306

```
305 Записывает в bIsPassword значение InIsPassword
```

<a id="sym-1556674"></a>

## FSlateTextLayout::AggregateChildren

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 308 · function

```
void FSlateTextLayout::AggregateChildren()
```

AST · строки 308–328

```
310 Вызывает Children.Empty()
311 Объявляет — const TArray< FLineModel >& LayoutLineModels = GetLineModels();
312 Цикл — for (int32 LineModelIndex = 0; LineModelIndex < LayoutLineModels.Num(); LineModelIndex++)
314   Объявляет — const FLineModel& LineModel = LayoutLineModels[ LineModelIndex ];
315   Цикл — for (int32 RunIndex = 0; RunIndex < LineModel.Runs.Num(); RunIndex++)
317     Объявляет — const FRunModel& LineRun = LineModel.Runs[ RunIndex ];
318     Объявляет — const TSharedRef< ISlateRun > SlateRun = StaticCastSharedRef< ISlateRun >( LineRun.GetRun() );
320     Объявляет — const TArray< TSharedRef<SWidget> >& RunChildren = SlateRun->GetChildren();
321     Цикл — for (int32 ChildIndex = 0; ChildIndex < RunChildren.Num(); ChildIndex++)
323       Объявляет — const TSharedRef< SWidget >& Child = RunChildren[ ChildIndex ];
324       Вызывает Children.Add( Child )
```

<a id="sym-1556675"></a>

## FSlateTextLayout::CreateDefaultTextRun

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 330 · function

```
TSharedRef<IRun> FSlateTextLayout::CreateDefaultTextRun(const TSharedRef<FString> & NewText,const FTextRange & NewRange) const
```

AST · строки 330–337

```
332 Если (bIsPassword.Get(false))
334   Возвращает FSlatePasswordRun::Create(FRunInfo(), NewText, DefaultTextStyle, NewRange)
336 Возвращает FSlateTextRun::Create(FRunInfo(), NewText, DefaultTextStyle, NewRange)
```

<a id="sym-1556676"></a>

## FSlateTextLayout::SetOnAllFontFacesFinishLoading

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 339 · function

```
void FSlateTextLayout::SetOnAllFontFacesFinishLoading(const FSimpleDelegate & InAllFontFacesFinishLoading)
```

AST · строки 339–354

```
341 Объявляет — SWidget& OwnerWidget = Children.GetOwner();
342 Объявляет — TSharedPtr< FSlateTextLayoutPendingFontFacesLoadingMetaData> MetaData = OwnerWidget.GetMetaData<FSlateTextLayoutPendingFontFacesLoadingMetaData>();
343 Если (MetaData)
345   Записывает в MetaData->OnAllFontFacesFinishLoading значение InAllFontFacesFinishLoading
348 Иначе
348   Если (InAllFontFacesFinishLoading.IsBound())
350     Объявляет — TSharedRef<FSlateTextLayoutPendingFontFacesLoadingMetaData> NewMetaData = MakeShared<FSlateTextLayoutPendingFontFacesLoadingMetaData>();
351     Записывает в NewMetaData->OnAllFontFacesFinishLoading значение InAllFontFacesFinishLoading
352     Вызывает OwnerWidget.AddMetadata(NewMetaData)
```

<a id="sym-1556677"></a>

## FSlateTextLayout::HandleAllFontFacesFinishLoading

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 356 · function

```
void FSlateTextLayout::HandleAllFontFacesFinishLoading()
```

AST · строки 356–363

```
358 Объявляет — TSharedPtr<FSlateTextLayoutPendingFontFacesLoadingMetaData> MetaData = Children.GetOwner().GetMetaData<FSlateTextLayoutPendingFontFacesLoadingMetaData>();
359 Если (MetaData)
361   Вызывает MetaData->OnAllFontFacesFinishLoading.ExecuteIfBound()
```

<a id="sym-1556678"></a>

## FSlateTextLayout::GetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 365 · function

```
EFontFacesLoadingPaintPolicy FSlateTextLayout::GetFontFacesLoadingPaintPolicy() const
```

AST · строки 365–368

```
367 Возвращает FontFacesLoadingPaintPolicy
```

<a id="sym-1556679"></a>

## FSlateTextLayout::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Private/Framework/Text/SlateTextLayout.cpp, строка 370 · function

```
void FSlateTextLayout::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

Выполняет присваивание FontFacesLoadingPaintPolicy из InFontFacesLoadingPaintPolicy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–373

```
372 Записывает в FontFacesLoadingPaintPolicy значение InFontFacesLoadingPaintPolicy
```

<a id="sym-1556680"></a>

## FSlateTextRun::Create

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 13 · function

```
TSharedRef<FSlateTextRun> FSlateTextRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & Style)
```

AST · строки 13–16

```
15 Возвращает MakeShareable( new FSlateTextRun( InRunInfo, InText, Style ) )
```

<a id="sym-1556681"></a>

## FSlateTextRun::Create

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 18 · function

```
TSharedRef<FSlateTextRun> FSlateTextRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & Style,const FTextRange & InRange)
```

AST · строки 18–21

```
20 Возвращает MakeShareable( new FSlateTextRun( InRunInfo, InText, Style, InRange ) )
```

<a id="sym-1556682"></a>

## FSlateTextRun::GetTextRange

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 23 · function

```
FTextRange FSlateTextRun::GetTextRange() const
```

AST · строки 23–26

```
25 Возвращает Range
```

<a id="sym-1556683"></a>

## FSlateTextRun::SetTextRange

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 28 · function

```
void FSlateTextRun::SetTextRange(const FTextRange & Value)
```

Выполняет присваивание Range из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в Range значение Value
```

<a id="sym-1556684"></a>

## FSlateTextRun::GetBaseLine

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 33 · function

```
int16 FSlateTextRun::GetBaseLine(float Scale) const
```

AST · строки 33–37

```
35 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
36 Возвращает FontMeasure->GetBaseline( Style.Font, Scale ) - ( FMath::Min(0.0f, Style.ShadowOffset.Y) + Style.Font.OutlineSettings.OutlineSize ) * Scale
```

<a id="sym-1556685"></a>

## FSlateTextRun::GetMaxHeight

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 39 · function

```
int16 FSlateTextRun::GetMaxHeight(float Scale) const
```

AST · строки 39–43

```
41 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
42 Возвращает FontMeasure->GetMaxCharacterHeight( Style.Font, Scale ) + ( FMath::Abs(Style.ShadowOffset.Y) + Style.Font.OutlineSettings.OutlineSize ) * Scale
```

<a id="sym-1556686"></a>

## FSlateTextRun::Measure

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 45 · function

```
FVector2D FSlateTextRun::Measure(int32 BeginIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

AST · строки 45–57

```
47 Объявляет — const FVector2d OutlineSize = GetOutlineSize(BeginIndex, EndIndex, Scale);
48 Объявляет — const FVector2d ShadowSize = GetShadowSize(BeginIndex, EndIndex, Scale);
50 Если (EndIndex - BeginIndex == 0)
52   Возвращает FVector2D(0, GetMaxHeight(Scale) + OutlineSize.Y + ShadowSize.Y) + OutlineSize + ShadowSize
56 Возвращает ShapedTextCacheUtil::MeasureShapedText(TextContext.ShapedTextCache, FCachedShapedTextKey(FTextRange(0, Text->Len()), Scale, TextContext, Style.Font), FTextRange(BeginIndex, EndIndex), **Text, TextContext.LoadingFontFaces) + OutlineSize + ShadowSize
```

<a id="sym-1556687"></a>

## FSlateTextRun::GetKerning

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 59 · function

```
int8 FSlateTextRun::GetKerning(int32 CurrentIndex,float Scale,const FRunTextContext & TextContext) const
```

AST · строки 59–69

```
61 Объявляет — const int32 PreviousIndex = CurrentIndex - 1;
62 Если ( PreviousIndex < 0 || CurrentIndex == Text->Len() )
64   Возвращает 0
68 Возвращает ShapedTextCacheUtil::GetShapedGlyphKerning(TextContext.ShapedTextCache, FCachedShapedTextKey(FTextRange(0, Text->Len()), Scale, TextContext, Style.Font), PreviousIndex, **Text, TextContext.LoadingFontFaces)
```

<a id="sym-1556688"></a>

## FSlateTextRun::GetOutlineSize

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 71 · function

```
FVector2d FSlateTextRun::GetOutlineSize(int32 StartIndex,int32 EndIndex,float Scale) const
```

AST · строки 71–78

```
75 Объявляет — const float ScaledOutlineSize = Style.Font.OutlineSettings.OutlineSize * Scale;
77 Возвращает FVector2D((StartIndex == Range.BeginIndex ? ScaledOutlineSize : 0) + (EndIndex == Range.EndIndex ? ScaledOutlineSize : 0), ScaledOutlineSize)
```

<a id="sym-1556689"></a>

## FSlateTextRun::GetShadowSize

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 80 · function

```
FVector2d FSlateTextRun::GetShadowSize(int32 StartIndex,int32 EndIndex,float Scale) const
```

AST · строки 80–90

```
84 Если ((Style.ShadowOffset.X > 0 && (EndIndex == Range.EndIndex)) || (Style.ShadowOffset.X < 0 && (StartIndex == Range.BeginIndex)))
86   Возвращает FVector2d(FMath::Abs(Style.ShadowOffset.X * Scale), FMath::Abs(Style.ShadowOffset.Y * Scale))
89 Возвращает FVector2d(0.0f, FMath::Abs(Style.ShadowOffset.Y * Scale))
```

<a id="sym-1556690"></a>

## FSlateTextRun::CreateBlock

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 92 · function

```
TSharedRef<ILayoutBlock> FSlateTextRun::CreateBlock(int32 BeginIndex,int32 EndIndex,FVector2D Size,const FLayoutBlockTextContext & TextContext,const TSharedPtr<IRunRenderer> & Renderer)
```

AST · строки 92–95

```
94 Возвращает FDefaultLayoutBlock::Create( SharedThis( this ), FTextRange( BeginIndex, EndIndex ), Size, TextContext, Renderer )
```

<a id="sym-1556691"></a>

## FSlateTextRun::OnPaint

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 96 · function

```
int32 FSlateTextRun::OnPaint(const FPaintArgs & PaintArgs,const FTextArgs & TextArgs,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 96–203

```
98 Если (Text->IsEmpty())
100   Возвращает LayerId
102 Ветка препроцессора — #if !UE_BUILD_SHIPPING
103   Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.LogPaintedText"));
104   Если (CVar->GetBool())
106     Вызывает UE_LOGF(LogSlate, Log, "FSlateTextRun: '%ls'.", **Text)
109 Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
111 Объявляет — const TSharedRef<ILayoutBlock>& Block = TextArgs.Block;
112 Объявляет — const FTextBlockStyle& DefaultStyle = TextArgs.DefaultStyle;
113 Объявляет — const FTextLayout::FLineView& Line = TextArgs.Line;
115 Объявляет — const bool ShouldDropShadow = Style.ShadowColorAndOpacity.A > 0.f && Style.ShadowOffset.SizeSquared() > 0.f;
116 Объявляет — const FVector2D BlockLocationOffset = Block->GetLocationOffset();
117 Объявляет — const FTextRange BlockRange = Block->GetTextRange();
118 Объявляет — const FLayoutBlockTextContext BlockTextContext = Block->GetTextContext();
121 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
124 Объявляет — const FVector2D DrawShadowOffset( (Style.ShadowOffset.X > 0.0f) ? Style.ShadowOffset.X * AllottedGeometry.Scale : 0.0f, (Style.ShadowOffset.Y > 0.0f) ? Style.ShadowOffset.Y * AllottedGeometry.Scale : 0.0f );
128 Объявляет — const FVector2D DrawTextOffset( (Style.ShadowOffset.X < 0.0f) ? -Style.ShadowOffset.X * AllottedGeometry.Scale : 0.0f, (Style.ShadowOffset.Y < 0.0f) ? -Style.ShadowOffset.Y * AllottedGeometry.Scale : 0.0f );
135 Объявляет — FShapedGlyphSequenceRef ShapedText = ShapedTextCacheUtil::GetShapedTextSubSequence( BlockTextContext.ShapedTextCache, FCachedShapedTextKey(Line.Range, AllottedGeometry.GetAccumulatedLayoutTransform().GetScale(), BlockTextContext, Style.Font), BlockRange, **Text, BlockTextContext.TextDirection );
143 Объявляет — FTextOverflowArgs OverflowArgs;
144 Если (SlateTextUtils::IsEllipsisPolicy(TextArgs.OverflowPolicy) && TextArgs.OverflowDirection != ETextOverflowDirection::NoOverflow)
146   Записывает в OverflowArgs.OverflowTextPtr значение BlockTextContext.ShapedTextCache->FindOrAddOverflowEllipsisText(AllottedGeometry.GetAccumulatedLayoutTransform().GetScale(), BlockTextContext, Style.Font)
147   Записывает в OverflowArgs.OverflowDirection значение TextArgs.OverflowDirection
148   Записывает в OverflowArgs.OverflowPolicy значение TextArgs.OverflowPolicy
149   Записывает в OverflowArgs.bIsLastVisibleBlock значение TextArgs.bIsLastVisibleBlock
150   Записывает в OverflowArgs.bIsNextBlockClipped значение TextArgs.bIsNextBlockClipped
154 Если (ShouldDropShadow)
156   Объявляет — FShapedGlyphSequenceRef ShadowShapedText = ShapedText;
157   Если (Style.ShadowColorAndOpacity != Style.Font.OutlineSettings.OutlineColor)
160     Объявляет — FSlateFontInfo ShadowFontInfo = Style.Font;
161     Записывает в ShadowFontInfo.OutlineSettings.OutlineColor значение Style.ShadowColorAndOpacity
162     Записывает в ShadowFontInfo.OutlineSettings.OutlineMaterial значение nullptr
163     Если (!ShadowFontInfo.OutlineSettings.bApplyOutlineToDropShadows)
165       Записывает в ShadowFontInfo.OutlineSettings.OutlineSize значение 0
169     Записывает в ShadowShapedText значение ShapedTextCacheUtil::GetShapedTextSubSequence( BlockTextContext.ShapedTextCache, FCachedShapedTextKey(Line.Range, AllottedGeometry.GetAccumulatedLayoutTransform().GetScale(), BlockTextContext, ShadowFontInfo), BlockRange, **Text, BlockTextContext.TextDirection )
178   Вызывает FSlateDrawElement::MakeShapedText( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, Block->GetSize()), FSlateLayoutTransform(TransformPoint(InverseScale, Block->GetLocationOffset() + DrawShadowOffset))), ShadowShapedText, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * Style.ShadowColorAndOpacity, InWidgetStyle.GetColorAndOpacityTint() * Style.Font.OutlineSettings.OutlineColor, OverflowArgs )
191 Вызывает FSlateDrawElement::MakeShapedText( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, Block->GetSize()), FSlateLayoutTransform(TransformPoint(InverseScale, Block->GetLocationOffset() + DrawTextOffset))), ShapedText, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * Style.ColorAndOpacity.GetColor(InWidgetStyle), InWidgetStyle.GetColorAndOpacityTint() * Style.Font.OutlineSettings.OutlineColor, OverflowArgs )
202 Возвращает LayerId
```

<a id="sym-1556692"></a>

## FSlateTextRun::GetChildren

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 205 · function

```
const TArray<TSharedRef<SWidget>> & FSlateTextRun::GetChildren()
```

Границы Ctags · строки 205–209

```
207 Объявляет — static TArray< TSharedRef<SWidget> > NoChildren;
208 Возвращает NoChildren
```

<a id="sym-1556693"></a>

## FSlateTextRun::ArrangeChildren

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 211 · function

```
void FSlateTextRun::ArrangeChildren(const TSharedRef<ILayoutBlock> & Block,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 211–214

```
212 Пустое тело функции.
```

<a id="sym-1556694"></a>

## FSlateTextRun::GetTextIndexAt

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 216 · function

```
int32 FSlateTextRun::GetTextIndexAt(const TSharedRef<ILayoutBlock> & Block,const FVector2D & Location,float Scale,ETextHitPoint * const OutHitPoint) const
```

AST · строки 216–244

```
218 Объявляет — const FVector2D& BlockOffset = Block->GetLocationOffset();
219 Объявляет — const FVector2D& BlockSize = Block->GetSize();
221 Объявляет — const double Left = BlockOffset.X;
222 Объявляет — const double Top = BlockOffset.Y;
223 Объявляет — const double Right = BlockOffset.X + BlockSize.X;
224 Объявляет — const double Bottom = BlockOffset.Y + BlockSize.Y;
226 Объявляет — const bool ContainsPoint = Location.X >= Left && Location.X < Right && Location.Y >= Top && Location.Y < Bottom;
228 Если ( !ContainsPoint )
230   Возвращает INDEX_NONE
233 Объявляет — const FTextRange BlockRange = Block->GetTextRange();
234 Объявляет — const FLayoutBlockTextContext BlockTextContext = Block->GetTextContext();
237 Объявляет — const int32 Index = ShapedTextCacheUtil::FindCharacterIndexAtOffset(BlockTextContext.ShapedTextCache, FCachedShapedTextKey(FTextRange(0, Text->Len()), Scale, BlockTextContext, Style.Font), BlockRange, **Text, Location.X - BlockOffset.X);
238 Если (OutHitPoint)
240   Записывает в *OutHitPoint значение RunUtils::CalculateTextHitPoint(Index, BlockRange, BlockTextContext.TextDirection)
243 Возвращает Index
```

<a id="sym-1556695"></a>

## FSlateTextRun::GetLocationAt

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 246 · function

```
FVector2D FSlateTextRun::GetLocationAt(const TSharedRef<ILayoutBlock> & Block,int32 Offset,float Scale) const
```

AST · строки 246–257

```
248 Объявляет — const FVector2D& BlockOffset = Block->GetLocationOffset();
249 Объявляет — const FTextRange& BlockRange = Block->GetTextRange();
250 Объявляет — const FLayoutBlockTextContext BlockTextContext = Block->GetTextContext();
253 Объявляет — const FTextRange RangeToMeasure = RunUtils::CalculateOffsetMeasureRange(Offset, BlockRange, BlockTextContext.TextDirection);
254 Объявляет — const FVector2D OffsetLocation = ShapedTextCacheUtil::MeasureShapedText(BlockTextContext.ShapedTextCache, FCachedShapedTextKey(FTextRange(0, Text->Len()), Scale, BlockTextContext, Style.Font), RangeToMeasure, **Text);
256 Возвращает BlockOffset + OffsetLocation
```

<a id="sym-1556696"></a>

## FSlateTextRun::Move

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 259 · function

```
void FSlateTextRun::Move(const TSharedRef<FString> & NewText,const FTextRange & NewRange)
```

AST · строки 259–267

```
261 Записывает в Text значение NewText
262 Записывает в Range значение NewRange
264 Ветка препроцессора — #if TEXT_LAYOUT_DEBUG
265   Записывает в DebugSlice значение FString( InRange.EndIndex - InRange.BeginIndex, (**Text) + InRange.BeginIndex )
```

<a id="sym-1556697"></a>

## FSlateTextRun::Clone

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 269 · function

```
TSharedRef<IRun> FSlateTextRun::Clone() const
```

Возвращает результат FSlateTextRun::Create с аргументами RunInfo, Text, Style, Range. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает FSlateTextRun::Create(RunInfo, Text, Style, Range)
```

<a id="sym-1556698"></a>

## FSlateTextRun::AppendTextTo

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 274 · function

```
void FSlateTextRun::AppendTextTo(FString & AppendToText) const
```

AST · строки 274–277

```
276 Вызывает AppendToText.Append(**Text + Range.BeginIndex, Range.Len())
```

<a id="sym-1556699"></a>

## FSlateTextRun::AppendTextTo

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 279 · function

```
void FSlateTextRun::AppendTextTo(FString & AppendToText,const FTextRange & PartialRange) const
```

AST · строки 279–285

```
281 Вызывает check(Range.BeginIndex <= PartialRange.BeginIndex)
282 Вызывает check(Range.EndIndex >= PartialRange.EndIndex)
284 Вызывает AppendToText.Append(**Text + PartialRange.BeginIndex, PartialRange.Len())
```

<a id="sym-1556700"></a>

## FSlateTextRun::GetRunInfo

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 287 · function

```
const FRunInfo & FSlateTextRun::GetRunInfo() const
```

Границы Ctags · строки 287–290

```
289 Возвращает RunInfo
```

<a id="sym-1556701"></a>

## FSlateTextRun::GetRunAttributes

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 292 · function

```
ERunAttributes FSlateTextRun::GetRunAttributes() const
```

AST · строки 292–295

```
294 Возвращает ERunAttributes::SupportsText
```

<a id="sym-1556702"></a>

## FSlateTextRun::FSlateTextRun

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 297 · function

```
FSlateTextRun::FSlateTextRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle)
```

AST · строки 297–307

```
298 Инициализирует — : RunInfo( InRunInfo ) , Text( InText ) , Style( InStyle ) , Range( 0, Text->Len() ) #if TEXT_LAYOUT_DEBUG , DebugSlice( FString( Text->Len(), **Text ) )
305 Пустое тело функции.
```

<a id="sym-1556703"></a>

## FSlateTextRun::FSlateTextRun

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 309 · function

```
FSlateTextRun::FSlateTextRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle,const FTextRange & InRange)
```

AST · строки 309–319

```
310 Инициализирует — : RunInfo( InRunInfo ) , Text( InText ) , Style( InStyle ) , Range( InRange ) #if TEXT_LAYOUT_DEBUG , DebugSlice( FString( InRange.EndIndex - InRange.BeginIndex, (**Text) + InRange.BeginIndex ) )
317 Пустое тело функции.
```

<a id="sym-1556704"></a>

## FSlateTextRun::FSlateTextRun

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 321 · function

```
FSlateTextRun::FSlateTextRun(const FSlateTextRun & Run)
```

AST · строки 321–331

```
322 Инициализирует — : RunInfo( Run.RunInfo ) , Text( Run.Text ) , Style( Run.Style ) , Range( Run.Range ) #if TEXT_LAYOUT_DEBUG , DebugSlice( Run.DebugSlice )
329 Пустое тело функции.
```

<a id="sym-1556705"></a>

## FSlateTextRun::ApplyFontSizeMultiplierOnTextStyle

Source/Runtime/Slate/Private/Framework/Text/SlateTextRun.cpp, строка 333 · function

```
void FSlateTextRun::ApplyFontSizeMultiplierOnTextStyle(float FontSizeMultiplier)
```

AST · строки 333–339

```
335 Если (FontSizeMultiplier != 0.0f)
337   Вызывает Style.SetFontSize(Style.Font.Size * FontSizeMultiplier)
```

<a id="sym-1556706"></a>

## ISlateTextLineHighlighter::ISlateTextLineHighlighter

Source/Runtime/Slate/Private/Framework/Text/SlateTextUnderlineLineHighlighter.cpp, строка 9 · function

```
ISlateTextLineHighlighter::ISlateTextLineHighlighter(const FSlateBrush & InLineBrush,const FSlateFontInfo & InFontInfo,const FSlateColor InColorAndOpacity,const UE::Slate::FDeprecateVector2DParameter InShadowOffset,const FLinearColor InShadowColorAndOpacity)
```

AST · строки 9–16

```
10 Инициализирует — : LineBrush(InLineBrush) , FontInfo(InFontInfo) , ColorAndOpacity(InColorAndOpacity) , ShadowOffset(InShadowOffset) , ShadowColorAndOpacity(InShadowColorAndOpacity)
15 Пустое тело функции.
```

<a id="sym-1556707"></a>

## ISlateTextLineHighlighter::OnPaint

Source/Runtime/Slate/Private/Framework/Text/SlateTextUnderlineLineHighlighter.cpp, строка 18 · function

```
int32 ISlateTextLineHighlighter::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const FVector2D Offset,const float Width,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 18–75

```
20 Объявляет — TSharedRef<FSlateFontCache> FontCache = FSlateApplication::Get().GetRenderer()->GetFontCache();
22 Объявляет — const uint16 MaxHeight = FontCache->GetMaxCharacterHeight(FontInfo, AllottedGeometry.Scale);
23 Объявляет — const int16 Baseline = FontCache->GetBaseline(FontInfo, AllottedGeometry.Scale);
25 Объявляет — int16 LinePos, LineThickness;
26 Вызывает GetLineMetrics(AllottedGeometry.Scale, LinePos, LineThickness)
28 Объявляет — const FVector2f Location(Line.Offset.X + Offset.X, Line.Offset.Y + Offset.Y + MaxHeight + Baseline - (LinePos * 0.5f));
29 Объявляет — const FVector2f Size(Width, FMath::Max<int16>(1, LineThickness));
32 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
34 Если (Size.X)
36   Объявляет — const FLinearColor LineColorAndOpacity = ColorAndOpacity.GetColor(InWidgetStyle);
38   Объявляет — const bool ShouldDropShadow = ShadowColorAndOpacity.A > 0.f && ShadowOffset.SizeSquared() > 0.f;
41   Объявляет — const FVector2f DrawShadowOffset( (ShadowOffset.X > 0.0f) ? ShadowOffset.X * AllottedGeometry.Scale : 0.0f, (ShadowOffset.Y > 0.0f) ? ShadowOffset.Y * AllottedGeometry.Scale : 0.0f );
45   Объявляет — const FVector2f DrawUnderlineOffset( (ShadowOffset.X < 0.0f) ? -ShadowOffset.X * AllottedGeometry.Scale : 0.0f, (ShadowOffset.Y < 0.0f) ? -ShadowOffset.Y * AllottedGeometry.Scale : 0.0f );
51   Если (ShouldDropShadow)
53     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, Size), FSlateLayoutTransform(TransformPoint(InverseScale, Location + DrawShadowOffset))), &LineBrush, bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, ShadowColorAndOpacity * InWidgetStyle.GetColorAndOpacityTint() )
64   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, Size), FSlateLayoutTransform(TransformPoint(InverseScale, Location + DrawUnderlineOffset))), &LineBrush, bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, LineColorAndOpacity * InWidgetStyle.GetColorAndOpacityTint() )
74 Возвращает LayerId
```

<a id="sym-1556708"></a>

## FSlateTextUnderlineLineHighlighter::FSlateTextUnderlineLineHighlighter

Source/Runtime/Slate/Private/Framework/Text/SlateTextUnderlineLineHighlighter.cpp, строка 77 · function

```
FSlateTextUnderlineLineHighlighter::FSlateTextUnderlineLineHighlighter(const FSlateBrush & InUnderlineBrush,const FSlateFontInfo & InFontInfo,const FSlateColor InColorAndOpacity,const UE::Slate::FDeprecateVector2DParameter InShadowOffset,const FLinearColor InShadowColorAndOpacity)
```

AST · строки 77–80

```
78 Инициализирует — : ISlateTextLineHighlighter(InUnderlineBrush, InFontInfo, InColorAndOpacity, InShadowOffset, InShadowColorAndOpacity)
79 Пустое тело функции.
```

<a id="sym-1556709"></a>

## FSlateTextUnderlineLineHighlighter::Create

Source/Runtime/Slate/Private/Framework/Text/SlateTextUnderlineLineHighlighter.cpp, строка 82 · function

```
TSharedRef<FSlateTextUnderlineLineHighlighter> FSlateTextUnderlineLineHighlighter::Create(const FSlateBrush & InUnderlineBrush,const FSlateFontInfo & InFontInfo,const FSlateColor InColorAndOpacity,const UE::Slate::FDeprecateVector2DParameter InShadowOffset,const FLinearColor InShadowColorAndOpacity)
```

AST · строки 82–85

```
84 Возвращает MakeShareable(new FSlateTextUnderlineLineHighlighter(InUnderlineBrush, InFontInfo, InColorAndOpacity, InShadowOffset, InShadowColorAndOpacity))
```

<a id="sym-1556710"></a>

## FSlateTextUnderlineLineHighlighter::GetLineMetrics

Source/Runtime/Slate/Private/Framework/Text/SlateTextUnderlineLineHighlighter.cpp, строка 87 · function

```
void FSlateTextUnderlineLineHighlighter::GetLineMetrics(const float InFontScale,int16 & OutLinePos,int16 & OutLineThickness) const
```

AST · строки 87–91

```
89 Объявляет — TSharedRef<FSlateFontCache> FontCache = FSlateApplication::Get().GetRenderer()->GetFontCache();
90 Вызывает FontCache->GetUnderlineMetrics(FontInfo, InFontScale, OutLinePos, OutLineThickness)
```

<a id="sym-1556711"></a>

## FSlateTextStrikeLineHighlighter::FSlateTextStrikeLineHighlighter

Source/Runtime/Slate/Private/Framework/Text/SlateTextUnderlineLineHighlighter.cpp, строка 93 · function

```
FSlateTextStrikeLineHighlighter::FSlateTextStrikeLineHighlighter(const FSlateBrush & InUnderlineBrush,const FSlateFontInfo & InFontInfo,const FSlateColor InColorAndOpacity,const UE::Slate::FDeprecateVector2DParameter InShadowOffset,const FLinearColor InShadowColorAndOpacity)
```

AST · строки 93–96

```
94 Инициализирует — : ISlateTextLineHighlighter(InUnderlineBrush, InFontInfo, InColorAndOpacity, InShadowOffset, InShadowColorAndOpacity)
95 Пустое тело функции.
```

<a id="sym-1556712"></a>

## FSlateTextStrikeLineHighlighter::Create

Source/Runtime/Slate/Private/Framework/Text/SlateTextUnderlineLineHighlighter.cpp, строка 98 · function

```
TSharedRef<FSlateTextStrikeLineHighlighter> FSlateTextStrikeLineHighlighter::Create(const FSlateBrush & InUnderlineBrush,const FSlateFontInfo & InFontInfo,const FSlateColor InColorAndOpacity,const UE::Slate::FDeprecateVector2DParameter InShadowOffset,const FLinearColor InShadowColorAndOpacity)
```

AST · строки 98–101

```
100 Возвращает MakeShareable(new FSlateTextStrikeLineHighlighter(InUnderlineBrush, InFontInfo, InColorAndOpacity, InShadowOffset, InShadowColorAndOpacity))
```

<a id="sym-1556713"></a>

## FSlateTextStrikeLineHighlighter::GetLineMetrics

Source/Runtime/Slate/Private/Framework/Text/SlateTextUnderlineLineHighlighter.cpp, строка 103 · function

```
void FSlateTextStrikeLineHighlighter::GetLineMetrics(const float InFontScale,int16 & OutLinePos,int16 & OutLineThickness) const
```

AST · строки 103–107

```
105 Объявляет — TSharedRef<FSlateFontCache> FontCache = FSlateApplication::Get().GetRenderer()->GetFontCache();
106 Вызывает FontCache->GetStrikeMetrics(FontInfo, InFontScale, OutLinePos, OutLineThickness)
```

<a id="sym-1556714"></a>

## SlateTextUtils::IsEllipsisPolicy

Source/Runtime/Slate/Private/Framework/Text/SlateTextUtils.cpp, строка 6 · function

```
bool SlateTextUtils::IsEllipsisPolicy(const ETextOverflowPolicy & InOverflowPolicy)
```

AST · строки 6–11

```
8 Возвращает InOverflowPolicy == ETextOverflowPolicy::Ellipsis || InOverflowPolicy == ETextOverflowPolicy::MultilineEllipsis || InOverflowPolicy == ETextOverflowPolicy::MiddleEllipsis
```

<a id="sym-1556715"></a>

## FSlateWidgetRun::Create

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 11 · function

```
TSharedRef<FSlateWidgetRun> FSlateWidgetRun::Create(const TSharedRef<class FTextLayout> & TextLayout,const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FWidgetRunInfo & InWidgetInfo)
```

AST · строки 11–14

```
13 Возвращает MakeShareable(new FSlateWidgetRun(TextLayout, InRunInfo, InText, InWidgetInfo))
```

<a id="sym-1556716"></a>

## FSlateWidgetRun::Create

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 16 · function

```
TSharedRef<FSlateWidgetRun> FSlateWidgetRun::Create(const TSharedRef<class FTextLayout> & TextLayout,const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FWidgetRunInfo & InWidgetInfo,const FTextRange & InRange)
```

AST · строки 16–19

```
18 Возвращает MakeShareable(new FSlateWidgetRun(TextLayout, InRunInfo, InText, InWidgetInfo, InRange))
```

<a id="sym-1556717"></a>

## FSlateWidgetRun::GetTextRange

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 21 · function

```
FTextRange FSlateWidgetRun::GetTextRange() const
```

AST · строки 21–24

```
23 Возвращает Range
```

<a id="sym-1556718"></a>

## FSlateWidgetRun::SetTextRange

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 26 · function

```
void FSlateWidgetRun::SetTextRange(const FTextRange & Value)
```

Выполняет присваивание Range из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в Range значение Value
```

<a id="sym-1556719"></a>

## FSlateWidgetRun::GetBaseLine

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 31 · function

```
int16 FSlateWidgetRun::GetBaseLine(float Scale) const
```

AST · строки 31–34

```
33 Возвращает Info.Baseline.Get(0) * Scale
```

<a id="sym-1556720"></a>

## FSlateWidgetRun::GetMaxHeight

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 36 · function

```
int16 FSlateWidgetRun::GetMaxHeight(float Scale) const
```

AST · строки 36–39

```
38 Возвращает Info.Size.Get( Info.Widget->GetDesiredSize() ).Y * Scale
```

<a id="sym-1556721"></a>

## FSlateWidgetRun::Measure

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 41 · function

```
FVector2D FSlateWidgetRun::Measure(int32 StartIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

AST · строки 41–49

```
43 Если ( EndIndex - StartIndex == 0 )
45   Возвращает FVector2D( 0, GetMaxHeight( Scale ) )
48 Возвращает Info.Size.Get( Info.Widget->GetDesiredSize() ) * Scale
```

<a id="sym-1556722"></a>

## FSlateWidgetRun::GetKerning

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 51 · function

```
int8 FSlateWidgetRun::GetKerning(int32 CurrentIndex,float Scale,const FRunTextContext & TextContext) const
```

AST · строки 51–54

```
53 Возвращает 0
```

<a id="sym-1556723"></a>

## FSlateWidgetRun::CreateBlock

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 56 · function

```
TSharedRef<ILayoutBlock> FSlateWidgetRun::CreateBlock(int32 StartIndex,int32 EndIndex,FVector2D Size,const FLayoutBlockTextContext & TextContext,const TSharedPtr<IRunRenderer> & Renderer)
```

AST · строки 56–59

```
58 Возвращает FDefaultLayoutBlock::Create( SharedThis( this ), FTextRange( StartIndex, EndIndex ), Size, TextContext, Renderer )
```

<a id="sym-1556724"></a>

## FSlateWidgetRun::OnPaint

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 61 · function

```
int32 FSlateWidgetRun::OnPaint(const FPaintArgs & PaintArgs,const FTextArgs & TextArgs,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 61–80

```
64 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
66 Объявляет — const FVector2D DesiredWidgetSize = Info.Widget->GetDesiredSize();
67 Если (DesiredWidgetSize != WidgetSize)
69   Записывает в WidgetSize значение DesiredWidgetSize
71   Объявляет — const TSharedPtr<FTextLayout> TextLayoutPtr = TextLayout.Pin();
72   Если (TextLayoutPtr.IsValid())
74     Вызывает TextLayoutPtr->DirtyRunLayout(SharedThis(this))
78 Объявляет — const FGeometry WidgetGeometry = AllottedGeometry.MakeChild(TransformVector(InverseScale, TextArgs.Block->GetSize()), FSlateLayoutTransform(TransformPoint(InverseScale, TextArgs.Block->GetLocationOffset())));
79 Возвращает Info.Widget->Paint(PaintArgs, WidgetGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1556725"></a>

## FSlateWidgetRun::GetChildren

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 82 · function

```
const TArray<TSharedRef<SWidget>> & FSlateWidgetRun::GetChildren()
```

Границы Ctags · строки 82–85

```
84 Возвращает Children
```

<a id="sym-1556726"></a>

## FSlateWidgetRun::ArrangeChildren

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 87 · function

```
void FSlateWidgetRun::ArrangeChildren(const TSharedRef<ILayoutBlock> & Block,const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 87–95

```
90 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
92 Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild(Info.Widget, TransformVector(InverseScale, Block->GetSize()), FSlateLayoutTransform(TransformPoint(InverseScale, Block->GetLocationOffset()))) )
```

<a id="sym-1556727"></a>

## FSlateWidgetRun::GetTextIndexAt

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 97 · function

```
int32 FSlateWidgetRun::GetTextIndexAt(const TSharedRef<ILayoutBlock> & Block,const FVector2D & Location,float Scale,ETextHitPoint * const OutHitPoint) const
```

AST · строки 97–130

```
100 Вызывает check(Range.Len() == 1)
102 Объявляет — const FVector2D& BlockOffset = Block->GetLocationOffset();
103 Объявляет — const FVector2D& BlockSize = Block->GetSize();
105 Объявляет — const float Left = BlockOffset.X;
106 Объявляет — const float Top = BlockOffset.Y;
107 Объявляет — const float Right = BlockOffset.X + BlockSize.X;
108 Объявляет — const float Bottom = BlockOffset.Y + BlockSize.Y;
110 Объявляет — const bool ContainsPoint = Location.X >= Left && Location.X < Right && Location.Y >= Top && Location.Y < Bottom;
112 Если ( !ContainsPoint )
114   Возвращает INDEX_NONE
117 Объявляет — const FVector2D ScaledWidgetSize = Info.Widget->GetDesiredSize() * Scale;
118 Объявляет — const int32 Index = (Location.X <= (Left + (ScaledWidgetSize.X * 0.5f))) ? Range.BeginIndex : Range.EndIndex;
120 Если (OutHitPoint)
122   Объявляет — const FTextRange BlockRange = Block->GetTextRange();
123   Объявляет — const FLayoutBlockTextContext BlockTextContext = Block->GetTextContext();
126   Записывает в *OutHitPoint значение RunUtils::CalculateTextHitPoint(Index, BlockRange, BlockTextContext.BaseDirection)
129 Возвращает Index
```

<a id="sym-1556728"></a>

## FSlateWidgetRun::GetLocationAt

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 132 · function

```
FVector2D FSlateWidgetRun::GetLocationAt(const TSharedRef<ILayoutBlock> & Block,int32 Offset,float Scale) const
```

Возвращает результат Block->GetLocationOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает Block->GetLocationOffset()
```

<a id="sym-1556729"></a>

## FSlateWidgetRun::Move

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 137 · function

```
void FSlateWidgetRun::Move(const TSharedRef<FString> & NewText,const FTextRange & NewRange)
```

AST · строки 137–141

```
139 Записывает в Text значение NewText
140 Записывает в Range значение NewRange
```

<a id="sym-1556730"></a>

## FSlateWidgetRun::Clone

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 143 · function

```
TSharedRef<IRun> FSlateWidgetRun::Clone() const
```

AST · строки 143–146

```
145 Возвращает FSlateWidgetRun::Create(TextLayout.Pin().ToSharedRef(), RunInfo, Text, Info, Range)
```

<a id="sym-1556731"></a>

## FSlateWidgetRun::AppendTextTo

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 148 · function

```
void FSlateWidgetRun::AppendTextTo(FString & AppendToText) const
```

AST · строки 148–151

```
150 Вызывает AppendToText.Append(**Text + Range.BeginIndex, Range.Len())
```

<a id="sym-1556732"></a>

## FSlateWidgetRun::AppendTextTo

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 153 · function

```
void FSlateWidgetRun::AppendTextTo(FString & AppendToText,const FTextRange & PartialRange) const
```

AST · строки 153–159

```
155 Вызывает check(Range.BeginIndex <= PartialRange.BeginIndex)
156 Вызывает check(Range.EndIndex >= PartialRange.EndIndex)
158 Вызывает AppendToText.Append(**Text + PartialRange.BeginIndex, PartialRange.Len())
```

<a id="sym-1556733"></a>

## FSlateWidgetRun::GetRunInfo

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 161 · function

```
const FRunInfo & FSlateWidgetRun::GetRunInfo() const
```

Границы Ctags · строки 161–164

```
163 Возвращает RunInfo
```

<a id="sym-1556734"></a>

## FSlateWidgetRun::GetRunAttributes

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 166 · function

```
ERunAttributes FSlateWidgetRun::GetRunAttributes() const
```

AST · строки 166–169

```
168 Возвращает ERunAttributes::None
```

<a id="sym-1556735"></a>

## FSlateWidgetRun::FSlateWidgetRun

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 171 · function

```
FSlateWidgetRun::FSlateWidgetRun(const TSharedRef<class FTextLayout> & InTextLayout,const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FWidgetRunInfo & InWidgetInfo)
```

AST · строки 171–174

```
172 Инициализирует — : FSlateWidgetRun(InTextLayout, InRunInfo, InText, InWidgetInfo, FTextRange(0, InText->Len()))
173 Пустое тело функции.
```

<a id="sym-1556736"></a>

## FSlateWidgetRun::FSlateWidgetRun

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 176 · function

```
FSlateWidgetRun::FSlateWidgetRun(const TSharedRef<class FTextLayout> & InTextLayout,const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FWidgetRunInfo & InWidgetInfo,const FTextRange & InRange)
```

AST · строки 176–188

```
177 Инициализирует — : TextLayout(InTextLayout) , RunInfo(InRunInfo) , Text( InText ) , Range( InRange ) , Info( InWidgetInfo ) , Children() , WidgetSize()
185 Вызывает Info.Widget->SlatePrepass(InTextLayout.Get().GetScale())
186 Записывает в WidgetSize значение Info.Widget->GetDesiredSize()
187 Вызывает Children.Add( Info.Widget )
```

<a id="sym-1556737"></a>

## FSlateWidgetRun::FSlateWidgetRun

Source/Runtime/Slate/Private/Framework/Text/SlateWidgetRun.cpp, строка 190 · function

```
FSlateWidgetRun::FSlateWidgetRun(const FSlateWidgetRun & Run)
```

AST · строки 190–200

```
191 Инициализирует — : TextLayout(Run.TextLayout) , RunInfo(Run.RunInfo) , Text( Run.Text ) , Range( Run.Range ) , Info( Run.Info ) , Children() , WidgetSize(Run.WidgetSize)
198 Пустое тело функции.
```

<a id="sym-1556738"></a>

## FSyntaxHighlighterTextLayoutMarshaller::~FSyntaxHighlighterTextLayoutMarshaller

Source/Runtime/Slate/Private/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.cpp, строка 14 · function

```
FSyntaxHighlighterTextLayoutMarshaller::~FSyntaxHighlighterTextLayoutMarshaller()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1556739"></a>

## FSyntaxHighlighterTextLayoutMarshaller::SetText

Source/Runtime/Slate/Private/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.cpp, строка 18 · function

```
void FSyntaxHighlighterTextLayoutMarshaller::SetText(const FString & SourceString,FTextLayout & TargetTextLayout)
```

AST · строки 18–30

```
20 Если (bSyntaxHighlightingEnabled)
22   Объявляет — TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines;
23   Вызывает Tokenizer->Process(TokenizedLines, SourceString)
24   Вызывает ParseTokens(SourceString, TargetTextLayout, TokenizedLines)
26 Иначе
28   Вызывает FPlainTextLayoutMarshaller::SetText(SourceString, TargetTextLayout)
```

<a id="sym-1556740"></a>

## FSyntaxHighlighterTextLayoutMarshaller::RequiresLiveUpdate

Source/Runtime/Slate/Private/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.cpp, строка 32 · function

```
bool FSyntaxHighlighterTextLayoutMarshaller::RequiresLiveUpdate() const
```

AST · строки 32–35

```
34 Возвращает bSyntaxHighlightingEnabled
```

<a id="sym-1556741"></a>

## FSyntaxHighlighterTextLayoutMarshaller::EnableSyntaxHighlighting

Source/Runtime/Slate/Private/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.cpp, строка 37 · function

```
void FSyntaxHighlighterTextLayoutMarshaller::EnableSyntaxHighlighting(const bool bEnable)
```

AST · строки 37–41

```
39 Записывает в bSyntaxHighlightingEnabled значение bEnable
40 Вызывает MakeDirty()
```

<a id="sym-1556742"></a>

## FSyntaxHighlighterTextLayoutMarshaller::IsSyntaxHighlightingEnabled

Source/Runtime/Slate/Private/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.cpp, строка 43 · function

```
bool FSyntaxHighlighterTextLayoutMarshaller::IsSyntaxHighlightingEnabled() const
```

AST · строки 43–46

```
45 Возвращает bSyntaxHighlightingEnabled
```

<a id="sym-1556743"></a>

## FSyntaxHighlighterTextLayoutMarshaller::FSyntaxHighlighterTextLayoutMarshaller

Source/Runtime/Slate/Private/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.cpp, строка 48 · function

```
FSyntaxHighlighterTextLayoutMarshaller::FSyntaxHighlighterTextLayoutMarshaller(TSharedPtr<ISyntaxTokenizer> InTokenizer)
```

AST · строки 48–52

```
49 Инициализирует — : Tokenizer(MoveTemp(InTokenizer)) , bSyntaxHighlightingEnabled(true)
51 Пустое тело функции.
```

<a id="sym-1556744"></a>

## FRichTextSyntaxHighlighterTextLayoutMarshaller::Create

Source/Runtime/Slate/Private/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.cpp, строка 55 · function

```
TSharedRef<FRichTextSyntaxHighlighterTextLayoutMarshaller> FRichTextSyntaxHighlighterTextLayoutMarshaller::Create(const FSyntaxTextStyle & InSyntaxTextStyle)
```

AST · строки 55–65

```
57 Объявляет — TArray<FSyntaxTokenizer::FRule> TokenizerRules;
58 Вызывает TokenizerRules.Emplace(FSyntaxTokenizer::FRule(TEXT("</>")))
59 Вызывает TokenizerRules.Emplace(FSyntaxTokenizer::FRule(TEXT("<")))
60 Вызывает TokenizerRules.Emplace(FSyntaxTokenizer::FRule(TEXT(">")))
61 Вызывает TokenizerRules.Emplace(FSyntaxTokenizer::FRule(TEXT("=")))
62 Вызывает TokenizerRules.Emplace(FSyntaxTokenizer::FRule(TEXT("\"")))
64 Возвращает MakeShareable(new FRichTextSyntaxHighlighterTextLayoutMarshaller(FSyntaxTokenizer::Create(TokenizerRules), InSyntaxTextStyle))
```

<a id="sym-1556745"></a>

## FRichTextSyntaxHighlighterTextLayoutMarshaller::~FRichTextSyntaxHighlighterTextLayoutMarshaller

Source/Runtime/Slate/Private/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.cpp, строка 67 · function

```
FRichTextSyntaxHighlighterTextLayoutMarshaller::~FRichTextSyntaxHighlighterTextLayoutMarshaller()
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-1556746"></a>

## FRichTextSyntaxHighlighterTextLayoutMarshaller::ParseTokens

Source/Runtime/Slate/Private/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.cpp, строка 71 · function

```
void FRichTextSyntaxHighlighterTextLayoutMarshaller::ParseTokens(const FString & SourceString,FTextLayout & TargetTextLayout,TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines)
```

AST · строки 71–215

```
73 Операция — enum class EParseState : uint8 { LookingForNode, LookingForNodeName, LookingForNodeAttributeKey, LookingForNodeAttribueValueBegin, LookingForNodeAttribueValueBody, }
82 Объявляет — TArray<FTextLayout::FNewLineData> LinesToAdd;
83 Вызывает LinesToAdd.Reserve(TokenizedLines.Num())
85 Объявляет — TArray<FTextLineHighlight> LineHighlightsToAdd;
86 Объявляет — TMap<const FTextBlockStyle*, TSharedPtr<FSlateTextUnderlineLineHighlighter>> CachedUnderlineHighlighters;
87 Объявляет — TMap<const FTextBlockStyle*, TSharedPtr<FSlateTextStrikeLineHighlighter>> CachedStrikeLineHighlighters;
90 Объявляет — EParseState ParseState = EParseState::LookingForNode;
91 Цикл — for (int32 LineIndex = 0; LineIndex < TokenizedLines.Num(); ++LineIndex)
93   Объявляет — const ISyntaxTokenizer::FTokenizedLine& TokenizedLine = TokenizedLines[LineIndex];
95   Объявляет — TSharedRef<FString> ModelString = MakeShareable(new FString());
96   Объявляет — TArray< TSharedRef< IRun > > Runs;
98   Перебор — for(const ISyntaxTokenizer::FToken& Token : TokenizedLine.Tokens)
100     Объявляет — const FString TokenText = SourceString.Mid(Token.Range.BeginIndex, Token.Range.Len());
102     Объявляет — const FTextRange ModelRange(ModelString->Len(), ModelString->Len() + TokenText.Len());
103     Вызывает ModelString->Append(TokenText)
105     Объявляет — FRunInfo RunInfo(TEXT("SyntaxHighlight.Normal"));
106     Объявляет — const FTextBlockStyle* TextBlockStyle = &SyntaxTextStyle.NormalTextStyle;
108     Объявляет — const bool bIsWhitespace = FString(TokenText).TrimEnd().IsEmpty();
109     Если (!bIsWhitespace)
111       Объявляет — bool bHasMatchedSyntax = false;
112       Если (Token.Type == ISyntaxTokenizer::ETokenType::Syntax)
114         Если (ParseState == EParseState::LookingForNode && TokenText == TEXT("<"))
116           Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.Node")
117           Записывает в TextBlockStyle значение &SyntaxTextStyle.NodeTextStyle
118           Записывает в ParseState значение EParseState::LookingForNodeName
119           Записывает в bHasMatchedSyntax значение true
121         Иначе
121           Если (ParseState == EParseState::LookingForNodeAttributeKey && TokenText == TEXT(">"))
123             Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.Node")
124             Записывает в TextBlockStyle значение &SyntaxTextStyle.NodeTextStyle
125             Записывает в ParseState значение EParseState::LookingForNode
127           Иначе
127             Если (ParseState == EParseState::LookingForNode && TokenText == TEXT("</>"))
129               Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.Node")
130               Записывает в TextBlockStyle значение &SyntaxTextStyle.NodeTextStyle
132               Записывает в bHasMatchedSyntax значение true
134             Иначе
134               Если (ParseState == EParseState::LookingForNodeAttributeKey && TokenText == TEXT("="))
136                 Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.NodeAttribueAssignment")
137                 Записывает в TextBlockStyle значение &SyntaxTextStyle.NodeAttribueAssignmentTextStyle
138                 Записывает в ParseState значение EParseState::LookingForNodeAttribueValueBegin
139                 Записывает в bHasMatchedSyntax значение true
141               Иначе
141                 Если (ParseState == EParseState::LookingForNodeAttribueValueBegin && TokenText == TEXT("\""))
143                   Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.NodeAttributeValue")
144                   Записывает в TextBlockStyle значение &SyntaxTextStyle.NodeAttributeValueTextStyle
145                   Записывает в ParseState значение EParseState::LookingForNodeAttribueValueBody
146                   Записывает в bHasMatchedSyntax значение true
148                 Иначе
148                   Если (ParseState == EParseState::LookingForNodeAttribueValueBody && TokenText == TEXT("\""))
150                     Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.NodeAttributeValue")
151                     Записывает в TextBlockStyle значение &SyntaxTextStyle.NodeAttributeValueTextStyle
152                     Записывает в ParseState значение EParseState::LookingForNodeAttributeKey
153                     Записывает в bHasMatchedSyntax значение true
159       Если (Token.Type == ISyntaxTokenizer::ETokenType::Literal || !bHasMatchedSyntax)
161         Если (ParseState == EParseState::LookingForNodeName)
163           Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.Node")
164           Записывает в TextBlockStyle значение &SyntaxTextStyle.NodeTextStyle
165           Записывает в ParseState значение EParseState::LookingForNodeAttributeKey
167         Иначе
167           Если (ParseState == EParseState::LookingForNodeAttributeKey)
169             Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.NodeAttributeKey")
170             Записывает в TextBlockStyle значение &SyntaxTextStyle.NodeAttributeKeyTextStyle
173           Иначе
173             Если (ParseState == EParseState::LookingForNodeAttribueValueBody)
175               Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.NodeAttributeValue")
176               Записывает в TextBlockStyle значение &SyntaxTextStyle.NodeAttributeValueTextStyle
182     Объявляет — TSharedRef< ISlateRun > Run = FSlateTextRun::Create(RunInfo, ModelString, *TextBlockStyle, ModelRange);
183     Вызывает Runs.Add(Run)
185     Если (!TextBlockStyle->UnderlineBrush.GetResourceName().IsNone())
187       Объявляет — TSharedPtr<FSlateTextUnderlineLineHighlighter> UnderlineLineHighlighter = CachedUnderlineHighlighters.FindRef(TextBlockStyle);
188       Если (!UnderlineLineHighlighter.IsValid())
190         Записывает в UnderlineLineHighlighter значение FSlateTextUnderlineLineHighlighter::Create(TextBlockStyle->UnderlineBrush, TextBlockStyle->Font, TextBlockStyle->ColorAndOpacity, TextBlockStyle->ShadowOffset, TextBlockStyle->ShadowColorAndOpacity)
191         Вызывает CachedUnderlineHighlighters.Add(TextBlockStyle, UnderlineLineHighlighter)
194       Вызывает LineHighlightsToAdd.Add(FTextLineHighlight(LineIndex, ModelRange, FSlateTextUnderlineLineHighlighter::DefaultZIndex, UnderlineLineHighlighter.ToSharedRef()))
197     Если (!TextBlockStyle->StrikeBrush.GetResourceName().IsNone())
199       Объявляет — TSharedPtr<FSlateTextStrikeLineHighlighter> StrikeLineHighlighter = CachedStrikeLineHighlighters.FindRef(TextBlockStyle);
200       Если (!StrikeLineHighlighter.IsValid())
202         Записывает в StrikeLineHighlighter значение FSlateTextStrikeLineHighlighter::Create(TextBlockStyle->StrikeBrush, TextBlockStyle->Font, TextBlockStyle->ColorAndOpacity, TextBlockStyle->ShadowOffset, TextBlockStyle->ShadowColorAndOpacity)
203         Вызывает CachedStrikeLineHighlighters.Add(TextBlockStyle, StrikeLineHighlighter)
206       Вызывает LineHighlightsToAdd.Add(FTextLineHighlight(LineIndex, ModelRange, FSlateTextStrikeLineHighlighter::DefaultZIndex, StrikeLineHighlighter.ToSharedRef()))
210   Вызывает LinesToAdd.Emplace(MoveTemp(ModelString), MoveTemp(Runs))
213 Вызывает TargetTextLayout.AddLines(LinesToAdd)
214 Вызывает TargetTextLayout.SetLineHighlights(LineHighlightsToAdd)
```

<a id="sym-1556747"></a>

## FRichTextSyntaxHighlighterTextLayoutMarshaller::FRichTextSyntaxHighlighterTextLayoutMarshaller

Source/Runtime/Slate/Private/Framework/Text/SyntaxHighlighterTextLayoutMarshaller.cpp, строка 217 · function

```
FRichTextSyntaxHighlighterTextLayoutMarshaller::FRichTextSyntaxHighlighterTextLayoutMarshaller(TSharedPtr<ISyntaxTokenizer> InTokenizer,const FSyntaxTextStyle & InSyntaxTextStyle)
```

AST · строки 217–221

```
218 Инициализирует — : FSyntaxHighlighterTextLayoutMarshaller(MoveTemp(InTokenizer)) , SyntaxTextStyle(InSyntaxTextStyle)
220 Пустое тело функции.
```

<a id="sym-1556748"></a>

## FSyntaxTokenizer::Create

Source/Runtime/Slate/Private/Framework/Text/SyntaxTokenizer.cpp, строка 7 · function

```
TSharedRef<FSyntaxTokenizer> FSyntaxTokenizer::Create(TArray<FRule> InRules)
```

AST · строки 7–10

```
9 Возвращает MakeShareable(new FSyntaxTokenizer(MoveTemp(InRules)))
```

<a id="sym-1556749"></a>

## FSyntaxTokenizer::~FSyntaxTokenizer

Source/Runtime/Slate/Private/Framework/Text/SyntaxTokenizer.cpp, строка 12 · function

```
FSyntaxTokenizer::~FSyntaxTokenizer()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1556750"></a>

## FSyntaxTokenizer::Process

Source/Runtime/Slate/Private/Framework/Text/SyntaxTokenizer.cpp, строка 16 · function

```
void FSyntaxTokenizer::Process(TArray<FTokenizedLine> & OutTokenizedLines,const FString & Input)
```

AST · строки 16–28

```
18 Ветка препроцессора — #if UE_ENABLE_ICU
19   Объявляет — TArray<FTextRange> LineRanges;
20   Вызывает FTextRange::CalculateLineRangesFromString(Input, LineRanges)
21   Вызывает TokenizeLineRanges(Input, LineRanges, OutTokenizedLines)
22   Ветка препроцессора — #else
23     Объявляет — FTokenizedLine FakeTokenizedLine;
24     Записывает в FakeTokenizedLine.Range значение FTextRange(0, Input.Len())
25     Вызывает FakeTokenizedLine.Tokens.Emplace(FToken(ETokenType::Literal, FakeTokenizedLine.Range))
26     Вызывает OutTokenizedLines.Add(FakeTokenizedLine)
```

<a id="sym-1556751"></a>

## FSyntaxTokenizer::FSyntaxTokenizer

Source/Runtime/Slate/Private/Framework/Text/SyntaxTokenizer.cpp, строка 30 · function

```
FSyntaxTokenizer::FSyntaxTokenizer(TArray<FRule> InRules)
```

AST · строки 30–33

```
31 Инициализирует — : Rules(MoveTemp(InRules))
32 Пустое тело функции.
```

<a id="sym-1556752"></a>

## FSyntaxTokenizer::TokenizeLineRanges

Source/Runtime/Slate/Private/Framework/Text/SyntaxTokenizer.cpp, строка 35 · function

```
void FSyntaxTokenizer::TokenizeLineRanges(const FString & Input,const TArray<FTextRange> & LineRanges,TArray<FTokenizedLine> & OutTokenizedLines)
```

AST · строки 35–87

```
37 Объявляет — TSharedRef<IBreakIterator> WBI = FBreakIterator::CreateWordBreakIterator();
38 Вызывает WBI->SetString(Input)
41 Перебор — for(const FTextRange& LineRange : LineRanges)
43   Объявляет — FTokenizedLine TokenizedLine;
44   Записывает в TokenizedLine.Range значение LineRange
46   Если (TokenizedLine.Range.IsEmpty())
48     Вызывает TokenizedLine.Tokens.Emplace(FToken(ETokenType::Literal, TokenizedLine.Range))
50   Иначе
52     Объявляет — int32 CurrentOffset = LineRange.BeginIndex;
53     Цикл с условием — while(CurrentOffset < LineRange.EndIndex)
56       Объявляет — bool bHasMatchedSyntax = false;
57       Перебор — for(const FRule& Rule : Rules)
59         Если (FCString::Strncmp(&Input[CurrentOffset], *Rule.MatchText, Rule.MatchText.Len()) == 0)
61           Объявляет — const int32 SyntaxTokenEnd = CurrentOffset + Rule.MatchText.Len();
62           Вызывает TokenizedLine.Tokens.Emplace(FToken(ETokenType::Syntax, FTextRange(CurrentOffset, SyntaxTokenEnd)))
64           Вызывает check(SyntaxTokenEnd <= LineRange.EndIndex)
66           Записывает в bHasMatchedSyntax значение true
67           Записывает в CurrentOffset значение SyntaxTokenEnd
68           Выходит из ближайшего цикла или switch — break;
72       Если (bHasMatchedSyntax)
74         Переходит к следующей итерации — continue;
78       Объявляет — const int32 NextWordBoundary = WBI->MoveToCandidateAfter(CurrentOffset);
79       Объявляет — const int32 TextTokenEnd = (NextWordBoundary == INDEX_NONE) ? LineRange.EndIndex : FMath::Min(NextWordBoundary, LineRange.EndIndex);
80       Вызывает TokenizedLine.Tokens.Emplace(FToken(ETokenType::Literal, FTextRange(CurrentOffset, TextTokenEnd)))
81       Записывает в CurrentOffset значение TextTokenEnd
85   Вызывает OutTokenizedLines.Add(TokenizedLine)
```

<a id="sym-1556753"></a>

## FWidgetDecorator::Create

Source/Runtime/Slate/Private/Framework/Text/TextDecorators.cpp, строка 10 · function

```
TSharedRef<FWidgetDecorator> FWidgetDecorator::Create(FString InRunName,const FCreateWidget & InCreateWidgetDelegate)
```

AST · строки 10–13

```
12 Возвращает MakeShareable( new FWidgetDecorator( InRunName, InCreateWidgetDelegate ) )
```

<a id="sym-1556754"></a>

## FWidgetDecorator::FWidgetDecorator

Source/Runtime/Slate/Private/Framework/Text/TextDecorators.cpp, строка 15 · function

```
FWidgetDecorator::FWidgetDecorator(FString InRunName,const FCreateWidget & InCreateWidgetDelegate)
```

AST · строки 15–20

```
16 Инициализирует — : RunName( InRunName ) , CreateWidgetDelegate( InCreateWidgetDelegate )
18 Пустое тело функции.
```

<a id="sym-1556755"></a>

## FWidgetDecorator::Supports

Source/Runtime/Slate/Private/Framework/Text/TextDecorators.cpp, строка 22 · function

```
bool FWidgetDecorator::Supports(const FTextRunParseResults & RunParseResult,const FString & Text) const
```

AST · строки 22–25

```
24 Возвращает ( RunParseResult.Name == RunName )
```

<a id="sym-1556756"></a>

## FWidgetDecorator::Create

Source/Runtime/Slate/Private/Framework/Text/TextDecorators.cpp, строка 27 · function

```
TSharedRef<ISlateRun> FWidgetDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

AST · строки 27–41

```
29 Объявляет — FTextRange ModelRange;
30 Записывает в ModelRange.BeginIndex значение InOutModelText->Len()
31 Обновляет *InOutModelText операцией += с TEXT('\u00A0')
32 Записывает в ModelRange.EndIndex значение InOutModelText->Len()
34 Объявляет — FTextRunInfo RunInfo( RunParseResult.Name, FText::FromString( OriginalText.Mid( RunParseResult.ContentRange.BeginIndex, RunParseResult.ContentRange.EndIndex - RunParseResult.ContentRange.BeginIndex ) ) );
35 Перебор — for(const TPair<FString, FTextRange>& Pair : RunParseResult.MetaData)
37   Вызывает RunInfo.MetaData.Add(Pair.Key, OriginalText.Mid( Pair.Value.BeginIndex, Pair.Value.EndIndex - Pair.Value.BeginIndex))
40 Возвращает FSlateWidgetRun::Create(TextLayout, RunInfo, InOutModelText, CreateWidgetDelegate.Execute(RunInfo, Style), ModelRange)
```

<a id="sym-1556757"></a>

## FImageDecorator::Create

Source/Runtime/Slate/Private/Framework/Text/TextDecorators.cpp, строка 43 · function

```
TSharedRef<FImageDecorator> FImageDecorator::Create(FString InRunName,const ISlateStyle * const InStyle)
```

AST · строки 43–46

```
45 Возвращает MakeShareable( new FImageDecorator( InRunName, InStyle ) )
```

<a id="sym-1556758"></a>

## FImageDecorator::FImageDecorator

Source/Runtime/Slate/Private/Framework/Text/TextDecorators.cpp, строка 48 · function

```
FImageDecorator::FImageDecorator(FString InRunName,const ISlateStyle * const InOverrideStyle)
```

AST · строки 48–53

```
49 Инициализирует — : RunName( InRunName ) , OverrideStyle( InOverrideStyle )
51 Пустое тело функции.
```

<a id="sym-1556759"></a>

## FImageDecorator::Supports

Source/Runtime/Slate/Private/Framework/Text/TextDecorators.cpp, строка 55 · function

```
bool FImageDecorator::Supports(const FTextRunParseResults & RunParseResult,const FString & Text) const
```

AST · строки 55–58

```
57 Возвращает ( RunParseResult.Name == RunName )
```

<a id="sym-1556760"></a>

## FImageDecorator::Create

Source/Runtime/Slate/Private/Framework/Text/TextDecorators.cpp, строка 60 · function

```
TSharedRef<ISlateRun> FImageDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

AST · строки 60–95

```
62 Объявляет — const FTextRange* const BrushNameRange = RunParseResult.MetaData.Find( TEXT("src") );
64 Объявляет — FTextRange ModelRange;
65 Записывает в ModelRange.BeginIndex значение InOutModelText->Len()
66 Обновляет *InOutModelText операцией += с TEXT('\x200B')
67 Записывает в ModelRange.EndIndex значение InOutModelText->Len()
69 Объявляет — FRunInfo RunInfo( RunParseResult.Name );
70 Перебор — for(const TPair<FString, FTextRange>& Pair : RunParseResult.MetaData)
72   Вызывает RunInfo.MetaData.Add(Pair.Key, OriginalText.Mid( Pair.Value.BeginIndex, Pair.Value.EndIndex - Pair.Value.BeginIndex))
75 Если ( BrushNameRange != NULL )
77   Объявляет — const FString BrushNameString = OriginalText.Mid(BrushNameRange->BeginIndex, BrushNameRange->EndIndex - BrushNameRange->BeginIndex);
78   Если ( OverrideStyle != NULL )
80     Записывает в Style значение OverrideStyle
83   Объявляет — FName BrushName( *BrushNameString );
84   Если ( Style->HasWidgetStyle< FInlineTextImageStyle >( BrushName ) )
86     Объявляет — const FInlineTextImageStyle& ImageStyle = Style->GetWidgetStyle< FInlineTextImageStyle >( BrushName );
87     Возвращает FSlateImageRun::Create( RunInfo, InOutModelText, &ImageStyle.Image, ImageStyle.Baseline, ModelRange )
90   Возвращает FSlateImageRun::Create( RunInfo, InOutModelText, Style->GetBrush( BrushName ), 0, ModelRange )
93 Объявляет — const FInlineTextImageStyle& ImageStyle = FInlineTextImageStyle::GetDefault();
94 Возвращает FSlateImageRun::Create( RunInfo, InOutModelText, &ImageStyle.Image, ImageStyle.Baseline, ModelRange )
```

<a id="sym-1556761"></a>

## FHyperlinkDecorator::Create

Source/Runtime/Slate/Private/Framework/Text/TextDecorators.cpp, строка 97 · function

```
TSharedRef<FHyperlinkDecorator> FHyperlinkDecorator::Create(FString Id,const FSlateHyperlinkRun::FOnClick & NavigateDelegate,const FSlateHyperlinkRun::FOnGetTooltipText & InToolTipTextDelegate,const FSlateHyperlinkRun::FOnGenerateTooltip & InToolTipDelegate)
```

AST · строки 97–100

```
99 Возвращает MakeShareable( new FHyperlinkDecorator( Id, NavigateDelegate, InToolTipTextDelegate, InToolTipDelegate ) )
```

<a id="sym-1556762"></a>

## FHyperlinkDecorator::FHyperlinkDecorator

Source/Runtime/Slate/Private/Framework/Text/TextDecorators.cpp, строка 102 · function

```
FHyperlinkDecorator::FHyperlinkDecorator(FString InId,const FSlateHyperlinkRun::FOnClick & InNavigateDelegate,const FSlateHyperlinkRun::FOnGetTooltipText & InToolTipTextDelegate,const FSlateHyperlinkRun::FOnGenerateTooltip & InToolTipDelegate)
```

AST · строки 102–109

```
103 Инициализирует — : NavigateDelegate( InNavigateDelegate ) , Id(InId) , ToolTipTextDelegate( InToolTipTextDelegate ) , ToolTipDelegate( InToolTipDelegate )
107 Пустое тело функции.
```

<a id="sym-1556763"></a>

## FHyperlinkDecorator::Supports

Source/Runtime/Slate/Private/Framework/Text/TextDecorators.cpp, строка 111 · function

```
bool FHyperlinkDecorator::Supports(const FTextRunParseResults & RunParseResult,const FString & Text) const
```

AST · строки 111–121

```
113 Объявляет — const FTextRange* const MetaDataIdRange = RunParseResult.MetaData.Find( TEXT("id") );
114 Объявляет — FString MetaDataId;
115 Если (MetaDataIdRange)
117   Записывает в MetaDataId значение Text.Mid(MetaDataIdRange->BeginIndex, MetaDataIdRange->EndIndex - MetaDataIdRange->BeginIndex)
120 Возвращает (RunParseResult.Name == TEXT("a") && MetaDataId == Id)
```

<a id="sym-1556764"></a>

## FHyperlinkDecorator::Create

Source/Runtime/Slate/Private/Framework/Text/TextDecorators.cpp, строка 123 · function

```
TSharedRef<ISlateRun> FHyperlinkDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

AST · строки 123–166

```
125 Объявляет — FString StyleName = "Hyperlink";
126 Объявляет — FString TextStyleName;
128 Объявляет — const FTextRange* const MetaDataStyleNameRange = RunParseResult.MetaData.Find( TEXT("style") );
129 Если ( MetaDataStyleNameRange != NULL )
131   Объявляет — const FString MetaDataStyleName = OriginalText.Mid(MetaDataStyleNameRange->BeginIndex, MetaDataStyleNameRange->EndIndex - MetaDataStyleNameRange->BeginIndex);
132   Записывает в StyleName значение *MetaDataStyleName
135 Объявляет — const FTextRange* const MetaDataTextStyleNameRange = RunParseResult.MetaData.Find(TEXT("textstyle"));
136 Если (MetaDataTextStyleNameRange != NULL)
138   Объявляет — const FString MetaDataTextStyleName = OriginalText.Mid(MetaDataTextStyleNameRange->BeginIndex, MetaDataTextStyleNameRange->EndIndex - MetaDataTextStyleNameRange->BeginIndex);
139   Записывает в TextStyleName значение *MetaDataTextStyleName
142 Объявляет — FTextRange ModelRange;
143 Записывает в ModelRange.BeginIndex значение InOutModelText->Len()
144 Обновляет *InOutModelText операцией += с OriginalText.Mid(RunParseResult.ContentRange.BeginIndex, RunParseResult.ContentRange.EndIndex - RunParseResult.ContentRange.BeginIndex)
145 Записывает в ModelRange.EndIndex значение InOutModelText->Len()
147 Если ( !Style->HasWidgetStyle<FHyperlinkStyle>( FName( *StyleName ) ) )
149   Записывает в Style значение &FCoreStyle::Get()
152 Объявляет — FRunInfo RunInfo( RunParseResult.Name );
153 Перебор — for(const TPair<FString, FTextRange>& Pair : RunParseResult.MetaData)
155   Вызывает RunInfo.MetaData.Add(Pair.Key, OriginalText.Mid( Pair.Value.BeginIndex, Pair.Value.EndIndex - Pair.Value.BeginIndex))
158 Объявляет — FHyperlinkStyle HyperlinkStyle = Style->GetWidgetStyle<FHyperlinkStyle>(FName(*StyleName));
160 Если (!TextStyleName.IsEmpty() && Style->HasWidgetStyle<FTextBlockStyle>(FName(*TextStyleName)))
162   Вызывает HyperlinkStyle.SetTextStyle(Style->GetWidgetStyle<FTextBlockStyle>(FName(*TextStyleName)))
165 Возвращает FSlateHyperlinkRun::Create(RunInfo, InOutModelText, HyperlinkStyle, NavigateDelegate, ToolTipDelegate, ToolTipTextDelegate, ModelRange)
```

<a id="sym-1556765"></a>

## FTextEditHelper::GetFontHeight

Source/Runtime/Slate/Private/Framework/Text/TextEditHelper.cpp, строка 9 · function

```
float FTextEditHelper::GetFontHeight(const FSlateFontInfo & FontInfo)
```

AST · строки 9–13

```
11 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
12 Возвращает FontMeasure->GetMaxCharacterHeight(FontInfo)
```

<a id="sym-1556766"></a>

## FTextEditHelper::CalculateCaretWidth

Source/Runtime/Slate/Private/Framework/Text/TextEditHelper.cpp, строка 15 · function

```
float FTextEditHelper::CalculateCaretWidth(const float FontMaxCharHeight)
```

Возвращает результат FMath::Clamp с аргументами EditableTextDefs::CaretWidthPercent * FontMaxCharHeight, 1.0f, 2.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–20

```
19 Возвращает FMath::Clamp(EditableTextDefs::CaretWidthPercent * FontMaxCharHeight, 1.0f, 2.0f)
```

<a id="sym-1556767"></a>

## FTextEditHelper::VerifyTextLength

Source/Runtime/Slate/Private/Framework/Text/TextEditHelper.cpp, строка 22 · function

```
bool FTextEditHelper::VerifyTextLength(const FText & InText,FText & OutErrorMessage,int32 InMaximumLength)
```

AST · строки 22–32

```
24 Объявляет — const int TextLength = InText.ToString().Len();
25 Если (InMaximumLength > 0 && TextLength > InMaximumLength)
27   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("TextTooLong", "This text is too long. It uses {0} characters of {1} allowed."), TextLength, InMaximumLength)
28   Возвращает false
31 Возвращает true
```

<a id="sym-1556768"></a>

## FTextEditHelper::GetFontHeight

Source/Runtime/Slate/Private/Framework/Text/TextEditHelper.h, строка 38 · prototype

```
float FTextEditHelper::GetFontHeight(const FSlateFontInfo & FontInfo)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556765)

Комментарий исходника

```
Gets the height of the largest character in the font

@return  The fonts height
```

<a id="sym-1556769"></a>

## FTextEditHelper::CalculateCaretWidth

Source/Runtime/Slate/Private/Framework/Text/TextEditHelper.h, строка 45 · prototype

```
float FTextEditHelper::CalculateCaretWidth(const float FontMaxCharHeight)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556766)

Комментарий исходника

```
Calculate the width of the caret 
@param FontMaxCharHeight The height of the font to calculate the caret width for
@return The width of the caret (might be clamped for very small fonts)
```

<a id="sym-1556770"></a>

## FTextEditHelper::VerifyTextLength

Source/Runtime/Slate/Private/Framework/Text/TextEditHelper.h, строка 47 · prototype

```
bool FTextEditHelper::VerifyTextLength(const FText & InText,FText & OutErrorMessage,int32 LengthToCheck)
```

[Разбор связанной реализации](symbols-1557.md#sym-1556767)

<a id="sym-1556771"></a>

## GetDefaultTextFlowDirection

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 27 · function

```
ETextFlowDirection GetDefaultTextFlowDirection()
```

AST · строки 27–35

```
29 Объявляет — const int32 DefaultTextFlowDirectionAsInt = CVarDefaultTextFlowDirection.AsVariable()->GetInt();
30 Если (DefaultTextFlowDirectionAsInt >= static_cast<int32>(ETextFlowDirection::Auto) && DefaultTextFlowDirectionAsInt <= static_cast<int32>(ETextFlowDirection::RightToLeft))
32   Возвращает static_cast<ETextFlowDirection>(DefaultTextFlowDirectionAsInt)
34 Возвращает ETextFlowDirection::Auto
```

<a id="sym-1556772"></a>

## FTextLayout::CreateBreakCandidate

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 38 · function

```
FTextLayout::FBreakCandidate FTextLayout::CreateBreakCandidate(int32 & OutRunIndex,FLineModel & Line,int32 PreviousBreak,int32 CurrentBreak)
```

AST · строки 38–199

```
40 Объявляет — const FRunTextContext RunTextContext(TextShapingMethod, Line.TextBaseDirection, Line.ShapedTextCache, &LoadingFontFaces);
42 Объявляет — bool SuccessfullyMeasuredSlice = false;
43 Объявляет — int16 MaxAboveBaseline = 0;
44 Объявляет — int16 MaxBelowBaseline = 0;
45 Объявляет — FVector2D BreakSize( ForceInitToZero );
46 Объявляет — FVector2D BreakSizeWithoutTrailingWhitespace( ForceInitToZero );
47 Объявляет — float FirstTrailingWhitespaceCharWidth = 0.0f;
48 Объявляет — int32 WhitespaceStopIndex = CurrentBreak;
49 Объявляет — int8 Kerning = 0;
51 Если ( Line.Runs.IsValidIndex( OutRunIndex ) )
53   Объявляет — FRunModel& Run = Line.Runs[ OutRunIndex ];
54   Объявляет — const FTextRange Range = Run.GetTextRange();
55   Объявляет — int32 BeginIndex = FMath::Max( PreviousBreak, Range.BeginIndex );
57   Если ( BeginIndex > 0 )
59     Записывает в Kerning значение Run.GetKerning( BeginIndex, Scale, RunTextContext )
65 Объявляет — const int32 FirstRunIndexChecked = OutRunIndex;
66 Цикл — for (; OutRunIndex < Line.Runs.Num(); OutRunIndex++)
68   Объявляет — FRunModel& Run = Line.Runs[ OutRunIndex ];
69   Объявляет — const FTextRange Range = Run.GetTextRange();
71   Объявляет — FVector2D SliceSize;
72   Объявляет — FVector2D SliceSizeWithoutTrailingWhitespace;
73   Объявляет — int32 StopIndex = PreviousBreak;
75   Записывает в WhitespaceStopIndex значение StopIndex = FMath::Min( Range.EndIndex, CurrentBreak )
76   Объявляет — int32 BeginIndex = FMath::Max( PreviousBreak, Range.BeginIndex );
78   Цикл с условием — while( WhitespaceStopIndex > BeginIndex && FTextChar::IsWhitespace( (*Line.Text)[ WhitespaceStopIndex - 1 ] ) )
80     Операция — --WhitespaceStopIndex
83   Если ( BeginIndex == StopIndex )
86     Записывает в SliceSize значение SliceSizeWithoutTrailingWhitespace = FVector2D::ZeroVector
88   Иначе
88     Если ( BeginIndex == WhitespaceStopIndex )
91       Записывает в SliceSize значение Run.Measure( BeginIndex, StopIndex, Scale, RunTextContext )
92       Записывает в SliceSizeWithoutTrailingWhitespace значение FVector2D::ZeroVector
94     Иначе
94       Если ( WhitespaceStopIndex != StopIndex )
97         Записывает в SliceSize значение SliceSizeWithoutTrailingWhitespace = Run.Measure( BeginIndex, WhitespaceStopIndex, Scale, RunTextContext )
98         Объявляет — const float WhitespaceWidth = Run.Measure( WhitespaceStopIndex, StopIndex, Scale, RunTextContext ).X;
99         Обновляет SliceSize.X операцией += с WhitespaceWidth
102         Если ( WhitespaceStopIndex + 1 == StopIndex )
105           Записывает в FirstTrailingWhitespaceCharWidth значение WhitespaceWidth
107         Иначе
110           Записывает в FirstTrailingWhitespaceCharWidth значение Run.GetRun()->Measure( WhitespaceStopIndex, WhitespaceStopIndex + 1, Scale, RunTextContext ).X
113       Иначе
116         Записывает в SliceSize значение SliceSizeWithoutTrailingWhitespace = Run.Measure( BeginIndex, StopIndex, Scale, RunTextContext )
119   Обновляет BreakSize.X операцией += с SliceSize.X
120   Обновляет BreakSizeWithoutTrailingWhitespace.X операцией += с SliceSizeWithoutTrailingWhitespace.X
123   Объявляет — const int16 Baseline = -(Run.GetBaseLine( Scale ));
126   Записывает в MaxAboveBaseline значение FMath::Max( MaxAboveBaseline, (int16)( Run.GetMaxHeight( Scale ) - Baseline ) )
127   Записывает в MaxBelowBaseline значение FMath::Max( MaxBelowBaseline, Baseline )
129   Если ( StopIndex == CurrentBreak )
131     Записывает в SuccessfullyMeasuredSlice значение true
133     Если ( OutRunIndex < Line.Runs.Num() && StopIndex == Line.Runs[ OutRunIndex ].GetTextRange().EndIndex )
135       Операция — ++OutRunIndex
137     Выходит из ближайшего цикла или switch — break;
141 Ветка препроцессора — #if DO_CHECK
142   Если (!SuccessfullyMeasuredSlice)
144     Объявляет — FString AnonymizedText;
145     Вызывает AnonymizedText.Reserve(Line.Text->Len())
146     Перебор — for (const TCHAR Char : *Line.Text)
148       Если (Char == TCHAR('\\'))
150         Обновляет AnonymizedText операцией += с TEXT("\\\\")
152       Иначе
152         Если (FChar::IsWhitespace(Char) || FChar::IsPunct(Char))
154           Обновляет AnonymizedText операцией += с Char
156         Иначе
156           Если (FChar::IsDigit(Char))
158             Обновляет AnonymizedText операцией += с TEXT("0")
160           Иначе
160             Если (FChar::IsLower(Char))
162               Обновляет AnonymizedText операцией += с TEXT("a")
164             Иначе
166               Обновляет AnonymizedText операцией += с TEXT("A")
170     Объявляет — FString RunDebugData;
171     Цикл — for (int32 RunIndex = 0; RunIndex < Line.Runs.Num(); ++RunIndex)
173       Объявляет — const FRunModel& Run = Line.Runs[RunIndex];
174       Объявляет — const FTextRange RunRange = Run.GetTextRange();
175       Вызывает RunDebugData.Append(FString::Printf(TEXT("\t\t[%d] - Range: {%d, %d}\n"), RunIndex, RunRange.BeginIndex, RunRange.EndIndex))
178     Вызывает checkf(SuccessfullyMeasuredSlice, TEXT("Failed to measure a slice of text!\n\tDebug Source: %s\n\tAnonymized Text: %s\n\tStart Index: %d\n\tEnd Index: %d\n\tStart Run Index: %d\n\tLine Runs:\n%s"), *DebugSourceInfo.Get(FString()), *AnonymizedText, PreviousBreak, CurrentBreak, FirstRunIndexChecked, *RunDebugData)
182 Записывает в BreakSize.Y значение BreakSizeWithoutTrailingWhitespace.Y = MaxAboveBaseline + MaxBelowBaseline
184 Объявляет — FBreakCandidate BreakCandidate;
185 Записывает в BreakCandidate.ActualSize значение BreakSize
186 Записывает в BreakCandidate.TrimmedWidth значение BreakSizeWithoutTrailingWhitespace.X
187 Записывает в BreakCandidate.ActualRange значение FTextRange( PreviousBreak, CurrentBreak )
188 Записывает в BreakCandidate.TrimmedRange значение FTextRange( PreviousBreak, WhitespaceStopIndex )
189 Записывает в BreakCandidate.FirstTrailingWhitespaceCharWidth значение FirstTrailingWhitespaceCharWidth
190 Записывает в BreakCandidate.MaxAboveBaseline значение MaxAboveBaseline
191 Записывает в BreakCandidate.MaxBelowBaseline значение MaxBelowBaseline
192 Записывает в BreakCandidate.Kerning значение Kerning
194 Ветка препроцессора — #if TEXT_LAYOUT_DEBUG
195   Записывает в BreakCandidate.DebugSlice значение FString( BreakCandidate.Range.EndIndex - BreakCandidate.Range.BeginIndex, (**Line.Text) + BreakCandidate.Range.BeginIndex )
198 Возвращает BreakCandidate
```

<a id="sym-1556773"></a>

## FTextLayout::CreateLineViewBlocks

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 201 · function

```
void FTextLayout::CreateLineViewBlocks(int32 LineModelIndex,const int32 StopIndex,const float WrappedLineWidth,const TOptional<float> & JustificationWidth,int32 & OutRunIndex,int32 & OutRendererIndex,int32 & OutPreviousBlockEnd,TArray<TSharedRef<ILayoutBlock>> & OutSoftLine)
```

AST · строки 201–478

```
203 Объявляет — const FLineModel& LineModel = LineModels[ LineModelIndex ];
205 Объявляет — const FRunTextContext RunTextContext(TextShapingMethod, LineModel.TextBaseDirection, LineModel.ShapedTextCache, &LoadingFontFaces);
207 Объявляет — int16 MaxAboveBaseline = 0;
208 Объявляет — int16 MaxBelowBaseline = 0;
210 Объявляет — int32 CurrentLineBegin = OutPreviousBlockEnd;
211 Если (OutRunIndex < LineModel.Runs.Num())
213   Записывает в CurrentLineBegin значение FMath::Max(CurrentLineBegin, LineModel.Runs[OutRunIndex].GetTextRange().BeginIndex)
216 Объявляет — int32 CurrentLineEnd = StopIndex;
217 Если (CurrentLineEnd == INDEX_NONE)
219   Записывает в CurrentLineEnd значение (LineModel.Runs.Num() > 0) ? LineModel.Runs.Last().GetTextRange().EndIndex : 0
223 Объявляет — TextBiDi::ETextDirection LineTextDirection = TextBiDi::ETextDirection::LeftToRight;
224 Объявляет — TArray<TextBiDi::FTextDirectionInfo> TextDirectionInfos;
225 Если (TextShapingMethod != ETextShapingMethod::KerningOnly)
228   Записывает в LineTextDirection значение TextBiDiDetection->ComputeTextDirection(**LineModel.Text, CurrentLineBegin, CurrentLineEnd - CurrentLineBegin, LineModel.TextBaseDirection, TextDirectionInfos)
232 Если (TextDirectionInfos.Num() == 0)
234   Объявляет — TextBiDi::FTextDirectionInfo TextDirectionInfo;
235   Записывает в TextDirectionInfo.StartIndex значение CurrentLineBegin
236   Записывает в TextDirectionInfo.Length значение CurrentLineEnd - CurrentLineBegin
237   Записывает в TextDirectionInfo.TextDirection значение TextBiDi::ETextDirection::LeftToRight
238   Вызывает TextDirectionInfos.Add(MoveTemp(TextDirectionInfo))
243 Объявляет — int32 CurrentSortedTextDirectionInfoIndex = 0;
244 Объявляет — TArray<TextBiDi::FTextDirectionInfo> SortedTextDirectionInfos = TextDirectionInfos;
245 Вызывает SortedTextDirectionInfos.Sort([](const TextBiDi::FTextDirectionInfo& InFirst, const TextBiDi::FTextDirectionInfo& InSecond) -> bool { return InFirst.StartIndex < InSecond.StartIndex; })
250 Объявляет — FTextRange SoftLineRange = FTextRange(MAX_int32, MIN_int32);
251 Цикл — for (; OutRunIndex < LineModel.Runs.Num(); )
253   Объявляет — const FRunModel& Run = LineModel.Runs[ OutRunIndex ];
254   Объявляет — const FTextRange RunRange = Run.GetTextRange();
256   Объявляет — int32 BlockBeginIndex = FMath::Max( OutPreviousBlockEnd, RunRange.BeginIndex );
257   Объявляет — int32 BlockStopIndex = RunRange.EndIndex;
260   Объявляет — TextBiDi::ETextDirection BlockTextDirection = TextBiDi::ETextDirection::LeftToRight;
261   Объявляет — int32 CurrentTextDirectionStopIndex = 0;
262   Если (CurrentSortedTextDirectionInfoIndex < SortedTextDirectionInfos.Num())
264     Объявляет — const TextBiDi::FTextDirectionInfo& CurrentTextDirectionInfo = SortedTextDirectionInfos[CurrentSortedTextDirectionInfoIndex];
265     Записывает в CurrentTextDirectionStopIndex значение CurrentTextDirectionInfo.StartIndex + CurrentTextDirectionInfo.Length
267     Вызывает checkf(BlockBeginIndex >= CurrentTextDirectionInfo.StartIndex, TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
269     Записывает в BlockStopIndex значение FMath::Min(BlockStopIndex, CurrentTextDirectionStopIndex)
270     Записывает в BlockTextDirection значение CurrentTextDirectionInfo.TextDirection
273   Объявляет — TSharedPtr< IRunRenderer > BlockRenderer = nullptr;
275   Если ( OutRendererIndex != INDEX_NONE )
278     Объявляет — const FTextRunRenderer& Renderer = LineModel.RunRenderers[OutRendererIndex];
281     Если ( OutPreviousBlockEnd >= Renderer.Range.BeginIndex )
284       Если ( Renderer.Range.EndIndex <= BlockStopIndex )
288         Записывает в BlockStopIndex значение Renderer.Range.EndIndex
289         Записывает в BlockRenderer значение Renderer.Renderer
291       Иначе
294         Записывает в BlockRenderer значение Renderer.Renderer
297     Иначе
300       Если ( Renderer.Range.BeginIndex <= BlockStopIndex )
304         Записывает в BlockStopIndex значение Renderer.Range.BeginIndex
305         Записывает в BlockRenderer значение nullptr
310   Если (StopIndex != INDEX_NONE)
312     Записывает в BlockStopIndex значение FMath::Min(StopIndex, BlockStopIndex)
316   Если (BlockStopIndex == CurrentTextDirectionStopIndex)
318     Операция — ++CurrentSortedTextDirectionInfoIndex
321   Объявляет — const bool IsLastBlock = BlockStopIndex == StopIndex;
323   Вызывает checkf(BlockBeginIndex <= BlockStopIndex, TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
327   Объявляет — FBlockDefinition BlockDefine;
328   Записывает в BlockDefine.ActualRange значение FTextRange(BlockBeginIndex, BlockStopIndex)
329   Записывает в BlockDefine.Renderer значение BlockRenderer
331   Вызывает OutSoftLine.Add( Run.CreateBlock( BlockDefine, Scale, FLayoutBlockTextContext(RunTextContext, BlockTextDirection) ) )
332   Записывает в OutPreviousBlockEnd значение BlockStopIndex
335   Объявляет — const FTextRange& BlockRange = OutSoftLine.Last()->GetTextRange();
336   Записывает в SoftLineRange.BeginIndex значение FMath::Min(SoftLineRange.BeginIndex, BlockRange.BeginIndex)
337   Записывает в SoftLineRange.EndIndex значение FMath::Max(SoftLineRange.EndIndex, BlockRange.EndIndex)
341   Объявляет — const int16 Baseline = -(Run.GetBaseLine( Scale ));
344   Записывает в MaxAboveBaseline значение FMath::Max( MaxAboveBaseline, (int16)( Run.GetMaxHeight( Scale ) - Baseline ) )
345   Записывает в MaxBelowBaseline значение FMath::Max( MaxBelowBaseline, Baseline )
347   Если ( BlockStopIndex == RunRange.EndIndex )
349     Операция — ++OutRunIndex
352   Если ( OutRendererIndex != INDEX_NONE && BlockStopIndex == LineModel.RunRenderers[ OutRendererIndex ].Range.EndIndex )
354     Операция — ++OutRendererIndex
356     Если ( OutRendererIndex >= LineModel.RunRenderers.Num() )
358       Записывает в OutRendererIndex значение INDEX_NONE
362   Если ( IsLastBlock )
364     Выходит из ближайшего цикла или switch — break;
368 Объявляет — FVector2D LineSize( ForceInitToZero );
369 Объявляет — float UnscaleLineHeight = 0.f;
372 Объявляет — FVector2D CurrentOffset(-ScrollOffset.X, TextLayoutSize.Height - ScrollOffset.Y);
374 Если ( OutSoftLine.Num() > 0 )
377   Если (OutSoftLine.Num() > 1 && LineTextDirection != TextBiDi::ETextDirection::LeftToRight)
379     Объявляет — TArray<TSharedRef<ILayoutBlock>> VisualSoftLine;
380     Вызывает VisualSoftLine.Reserve(OutSoftLine.Num())
382     Объявляет — TArray<TSharedRef<ILayoutBlock>> CurrentVisualSoftLine;
383     Перебор — for (const TextBiDi::FTextDirectionInfo& VisualTextDirectionInfo : TextDirectionInfos)
385       Объявляет — const int32 VisualTextEndIndex = VisualTextDirectionInfo.StartIndex + VisualTextDirectionInfo.Length;
387       Цикл — for (int32 CurrentBlockStartIndex = VisualTextDirectionInfo.StartIndex; CurrentBlockStartIndex < VisualTextEndIndex; )
389         Объявляет — const TSharedRef<ILayoutBlock>* FoundLineBlock = OutSoftLine.FindByPredicate([&](const TSharedRef<ILayoutBlock>& InLineBlock) -> bool { return !InLineBlock->GetTextRange().IsEmpty() && InLineBlock->GetTextRange().BeginIndex == CurrentBlockStartIndex; });
394         Вызывает checkf(FoundLineBlock, TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
396         Объявляет — const TSharedRef<ILayoutBlock>& FoundLineBlockRef = *FoundLineBlock;
397         Если (VisualTextDirectionInfo.TextDirection == TextBiDi::ETextDirection::LeftToRight)
399           Вызывает CurrentVisualSoftLine.Add(FoundLineBlockRef)
401         Иначе
403           Вызывает CurrentVisualSoftLine.Insert(FoundLineBlockRef, 0)
405         Записывает в CurrentBlockStartIndex значение FoundLineBlockRef->GetTextRange().EndIndex
408       Вызывает VisualSoftLine.Append(MoveTemp(CurrentVisualSoftLine))
409       Вызывает CurrentVisualSoftLine.Reset()
412     Записывает в OutSoftLine значение MoveTemp(VisualSoftLine)
415   Объявляет — float MaxLineWidth = 0.f;
416   Объявляет — float PrevBlockOutlineWidth = 0.f;
417   Объявляет — float CurrentHorizontalPos = 0.0f;
418   Цикл — for (int32 Index = 0; Index < OutSoftLine.Num(); Index++)
420     Объявляет — const TSharedRef< ILayoutBlock > Block = OutSoftLine[ Index ];
421     Объявляет — const TSharedRef< IRun > Run = Block->GetRun();
423     Объявляет — const FTextRange BlockTextRange = Block->GetTextRange();
425     Объявляет — const int16 BlockBaseline = Run->GetBaseLine(Scale);
426     Объявляет — const int16 VerticalOffset = MaxAboveBaseline - Block->GetSize().Y - BlockBaseline;
427     Объявляет — const int8 BlockKerning = Run->GetKerning(BlockTextRange.BeginIndex, Scale, RunTextContext);
429     Объявляет — const FVector2d BlockShadowSize = Run->GetShadowSize(BlockTextRange.BeginIndex, BlockTextRange.EndIndex, Scale);
430     Объявляет — const FVector2d BlockOutlineSize = Run->GetOutlineSize(BlockTextRange.BeginIndex, BlockTextRange.EndIndex, Scale);
432     Если (Index > 0)
435       Объявляет — const float PrevBlockOutlineAdjustment = (PrevBlockOutlineWidth - BlockOutlineSize.X) * 0.5f;
436       Обновляет CurrentHorizontalPos операцией += с PrevBlockOutlineAdjustment
438     Вызывает Block->SetLocationOffset(FVector2D(CurrentOffset.X + CurrentHorizontalPos + BlockKerning, CurrentOffset.Y + VerticalOffset))
442     Записывает в MaxLineWidth значение FMath::Max(MaxLineWidth, CurrentHorizontalPos + Block->GetSize().X)
443     Обновляет CurrentHorizontalPos операцией += с Block->GetSize().X - BlockShadowSize.X - BlockOutlineSize.X
445     Записывает в PrevBlockOutlineWidth значение BlockOutlineSize.X
448   Записывает в UnscaleLineHeight значение MaxAboveBaseline + MaxBelowBaseline
450   Записывает в LineSize.X значение MaxLineWidth
451   Записывает в LineSize.Y значение UnscaleLineHeight * LineHeightPercentage
453   Объявляет — FTextLayout::FLineView LineView;
454   Записывает в LineView.Offset значение CurrentOffset
455   Записывает в LineView.Size значение LineSize
456   Записывает в LineView.TextHeight значение UnscaleLineHeight
457   Записывает в LineView.JustificationWidth значение JustificationWidth.Get(LineView.Size.X)
458   Записывает в LineView.Range значение SoftLineRange
459   Записывает в LineView.TextBaseDirection значение LineModel.TextBaseDirection
460   Записывает в LineView.ModelIndex значение LineModelIndex
461   Вызывает LineView.Blocks.Append( OutSoftLine )
463   Вызывает LineViews.Add( LineView )
468   Если (CalculateLineViewVisualJustification(LineView) != ETextJustify::Left || LineView.Blocks[0]->GetTextContext().TextDirection == TextBiDi::ETextDirection::RightToLeft)
470     Вызывает LineViewsToJustify.Add(LineViews.Num() - 1)
474 Записывает в TextLayoutSize.DrawWidth значение FMath::Max( TextLayoutSize.DrawWidth, LineSize.X )
475 Записывает в TextLayoutSize.WrappedWidth значение FMath::Max( TextLayoutSize.WrappedWidth, (StopIndex == INDEX_NONE) ? LineSize.X : WrappedLineWidth )
476 Обновляет TextLayoutSize.Height операцией += с LineSize.Y
477 Записывает в OverHeight значение LineSize.Y - UnscaleLineHeight
```

<a id="sym-1556774"></a>

## FTextLayout::CreateLineViewBlocks::__anon2c0c030f0102

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 246 · function

```
bool FTextLayout::CreateLineViewBlocks::__anon2c0c030f0102(const TextBiDi::FTextDirectionInfo& InFirst, const TextBiDi::FTextDirectionInfo& InSecond)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — []
247 Возвращает InFirst.StartIndex < InSecond.StartIndex
```

<a id="sym-1556775"></a>

## FTextLayout::CreateLineViewBlocks::__anon2c0c030f0202

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 390 · function

```
bool FTextLayout::CreateLineViewBlocks::__anon2c0c030f0202(const TSharedRef<ILayoutBlock>& InLineBlock)
```

Лямбда AST · строки 390–392

```
389 Захват лямбды — [&]
391 Возвращает !InLineBlock->GetTextRange().IsEmpty() && InLineBlock->GetTextRange().BeginIndex == CurrentBlockStartIndex
```

<a id="sym-1556776"></a>

## FTextLayout::JustifyLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 480 · function

```
void FTextLayout::JustifyLayout()
```

AST · строки 480–544

```
482 Если (LineViewsToJustify.Num() == 0)
484   Завершает вызов без значения
487 Объявляет — const float LayoutWidthNoMargin = FMath::Max(TextLayoutSize.DrawWidth, ViewSize.X * Scale) - (Margin.GetTotalSpaceAlong<Orient_Horizontal>() * Scale);
489 Перебор — for (const int32 LineViewIndex : LineViewsToJustify)
491   Объявляет — FLineView& LineView = LineViews[LineViewIndex];
493   Объявляет — const ETextJustify::Type VisualJustification = CalculateLineViewVisualJustification(LineView);
499   Объявляет — float LineJustificationWidth = LineView.JustificationWidth;
500   Если ((VisualJustification == ETextJustify::Right && LineView.Blocks.Last()->GetTextContext().TextDirection == TextBiDi::ETextDirection::RightToLeft) || (VisualJustification == ETextJustify::Left && LineView.Blocks[0]->GetTextContext().TextDirection == TextBiDi::ETextDirection::LeftToRight))
503     Записывает в LineJustificationWidth значение LineView.Size.X
506   Объявляет — FVector2D OffsetAdjustment = FVector2D::ZeroVector;
507   Выбор ветви — switch (VisualJustification)
509     Ветка ETextJustify::Left
510     Ветка ETextJustify::InvariantLeft
512       Объявляет — const float ExtraSpace = LineView.Size.X - LineJustificationWidth;
513       Записывает в OffsetAdjustment.X значение -ExtraSpace
515       Выходит из ближайшего цикла или switch — break;
517     Ветка ETextJustify::Center
519       Объявляет — const float ExtraSpace = LayoutWidthNoMargin - LineJustificationWidth;
520       Записывает в OffsetAdjustment.X значение ExtraSpace * 0.5f
522       Выходит из ближайшего цикла или switch — break;
524     Ветка ETextJustify::Right
525     Ветка ETextJustify::InvariantRight
527       Объявляет — const float ExtraSpace = LayoutWidthNoMargin - LineJustificationWidth;
528       Записывает в OffsetAdjustment.X значение ExtraSpace
530       Выходит из ближайшего цикла или switch — break;
532     Ветка default
533       Вызывает checkf(false, TEXT("Unknown ETextJustify"))
534       Выходит из ближайшего цикла или switch — break;
537   Обновляет LineView.Offset операцией += с OffsetAdjustment
539   Перебор — for (const TSharedRef< ILayoutBlock >& Block : LineView.Blocks)
541     Вызывает Block->SetLocationOffset( Block->GetLocationOffset() + OffsetAdjustment )
```

<a id="sym-1556777"></a>

## FTextLayout::GetWrappingDrawWidth

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 546 · function

```
float FTextLayout::GetWrappingDrawWidth() const
```

AST · строки 546–550

```
548 Вызывает checkf(WrappingWidth >= 0, TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
549 Возвращает FMath::Max( 0.01f, ( WrappingWidth - Margin.GetTotalSpaceAlong<Orient_Horizontal>() ) * Scale )
```

<a id="sym-1556778"></a>

## FTextLayout::FlowLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 552 · function

```
void FTextLayout::FlowLayout()
```

AST · строки 552–565

```
554 Объявляет — const float WrappingDrawWidth = GetWrappingDrawWidth();
555 Объявляет — TArray< TSharedRef< ILayoutBlock > > SoftLine;
556 Цикл — for (int32 LineModelIndex = 0; LineModelIndex < LineModels.Num(); LineModelIndex++)
558   Объявляет — FLineModel& LineModel = LineModels[ LineModelIndex ];
559   Вызывает CalculateLineTextDirection(LineModel)
560   Вызывает FlushLineTextShapingCache(LineModel)
561   Вызывает CreateLineWrappingCache(LineModel)
563   Вызывает FlowLineLayout(LineModelIndex, WrappingDrawWidth, SoftLine)
```

<a id="sym-1556779"></a>

## FTextLayout::MarginLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 567 · function

```
void FTextLayout::MarginLayout()
```

AST · строки 567–587

```
570 Объявляет — const float MarginWidth = Margin.GetTotalSpaceAlong<Orient_Horizontal>() * Scale;
571 Объявляет — const float MarginHeight = Margin.GetTotalSpaceAlong<Orient_Vertical>() * Scale;
572 Обновляет TextLayoutSize.DrawWidth операцией += с MarginWidth
573 Обновляет TextLayoutSize.WrappedWidth операцией += с MarginWidth
574 Обновляет TextLayoutSize.Height операцией += с MarginHeight
577 Объявляет — FVector2D OffsetAdjustment = FVector2D(Margin.Left, Margin.Top) * Scale;
578 Перебор — for (FLineView& LineView : LineViews)
580   Обновляет LineView.Offset операцией += с OffsetAdjustment
582   Перебор — for (const TSharedRef< ILayoutBlock >& Block : LineView.Blocks)
584     Вызывает Block->SetLocationOffset( Block->GetLocationOffset() + OffsetAdjustment )
```

<a id="sym-1556780"></a>

## FTextLayout::FlowLineLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 589 · function

```
void FTextLayout::FlowLineLayout(const int32 LineModelIndex,const float WrappingDrawWidth,TArray<TSharedRef<ILayoutBlock>> & SoftLine)
```

AST · строки 589–798

```
591 Объявляет — const FLineModel& LineModel = LineModels[ LineModelIndex ];
593 Объявляет — int32 CurrentRunIndex = 0;
594 Объявляет — int32 PreviousBlockEnd = 0;
596 Объявляет — int32 CurrentRendererIndex = 0;
597 Если ( CurrentRendererIndex >= LineModel.RunRenderers.Num() )
599   Записывает в CurrentRendererIndex значение INDEX_NONE
602 Объявляет — const bool IsWrapping = WrappingWidth > 0.0f;
605 Если (!IsWrapping || LineModel.BreakCandidates.Num() == 0 )
608   Вызывает CreateLineViewBlocks( LineModelIndex, INDEX_NONE, 0.0f, TOptional<float>(), /*OUT*/CurrentRunIndex, /*OUT*/CurrentRendererIndex, /*OUT*/PreviousBlockEnd, SoftLine )
609   Вызывает checkf(CurrentRunIndex == LineModel.Runs.Num(), TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
610   Вызывает SoftLine.Reset()
612 Иначе
614   Объявляет — float CurrentWidth = 0.0f;
615   Цикл — for (int32 BreakIndex = 0; BreakIndex < LineModel.BreakCandidates.Num(); BreakIndex++)
617     Объявляет — const FBreakCandidate& Break = LineModel.BreakCandidates[ BreakIndex ];
619     Объявляет — const bool IsLastBreak = BreakIndex + 1 == LineModel.BreakCandidates.Num();
620     Объявляет — const bool IsFirstBreakOnSoftLine = CurrentWidth == 0.0f;
621     Объявляет — const int8 Kerning = ( IsFirstBreakOnSoftLine ) ? Break.Kerning : 0;
622     Объявляет — const bool BreakDoesFit = CurrentWidth + Break.ActualSize.X + Kerning <= WrappingDrawWidth;
623     Объявляет — const bool BreakWithoutTrailingWhitespaceDoesFit = CurrentWidth + Break.TrimmedWidth + Kerning <= WrappingDrawWidth;
625     Если ( WrappingPolicy == ETextWrappingPolicy::AllowPerCharacterWrapping && !BreakWithoutTrailingWhitespaceDoesFit && IsFirstBreakOnSoftLine )
627       Объявляет — const FRunTextContext RunTextContext(TextShapingMethod, LineModel.TextBaseDirection, LineModel.ShapedTextCache, &LoadingFontFaces);
630       Объявляет — const int32 NonBreakingStringIndexOffset = PreviousBlockEnd;
631       Объявляет — const FString NonBreakingString = FString::ConstructFromPtrSize(**LineModel.Text + NonBreakingStringIndexOffset, Break.TrimmedRange.EndIndex - NonBreakingStringIndexOffset);
632       Вызывает GraphemeBreakIterator->SetStringRef(&NonBreakingString)
634       Записывает в CurrentWidth значение 0.0f
635       Цикл — for (int32 PreviousBreak = 0, CurrentBreak = GraphemeBreakIterator->MoveToNext(); CurrentBreak != INDEX_NONE;)
638         Объявляет — float BreakWidth = 0.0f;
639         Цикл — for (int32 BreakRunIndex = CurrentRunIndex; BreakRunIndex < LineModel.Runs.Num(); ++BreakRunIndex)
641           Объявляет — const FRunModel& RunModel = LineModel.Runs[BreakRunIndex];
642           Объявляет — const FTextRange RunRange = RunModel.GetTextRange();
644           Объявляет — const int32 StartIndex = FMath::Max(RunRange.BeginIndex - NonBreakingStringIndexOffset, PreviousBreak);
645           Объявляет — const int32 StopIndex = FMath::Max(StartIndex, FMath::Min(RunRange.EndIndex - NonBreakingStringIndexOffset, CurrentBreak));
647           Обновляет BreakWidth операцией += с RunModel.GetRun()->Measure(StartIndex + NonBreakingStringIndexOffset, StopIndex + NonBreakingStringIndexOffset, Scale, RunTextContext).X
649           Если (StopIndex == CurrentBreak)
651             Выходит из ближайшего цикла или switch — break;
655         Объявляет — bool bAdvanceIterator = true;
657         Объявляет — const bool IsLastGraphemeBreak = CurrentBreak == NonBreakingString.Len();
658         Объявляет — const bool IsFirstGraphemeBreakOnSoftLine = CurrentWidth == 0.0f;
659         Объявляет — const bool GraphemeBreakDoesFit = CurrentWidth + BreakWidth <= WrappingDrawWidth;
667         Если (GraphemeBreakDoesFit && IsLastGraphemeBreak && BreakIndex + 1 < LineModel.BreakCandidates.Num())
669           Объявляет — const bool NextBreakWithoutTrailingWhitespaceDoesFit = CurrentWidth + BreakWidth + LineModel.BreakCandidates[BreakIndex + 1].TrimmedWidth + Kerning <= WrappingDrawWidth;
670           Если (NextBreakWithoutTrailingWhitespaceDoesFit)
672             Выходит из ближайшего цикла или switch — break;
676         Если (!GraphemeBreakDoesFit || IsLastGraphemeBreak)
678           Объявляет — bool bHasTrailingText = IsLastGraphemeBreak;
680           Объявляет — int32 CurrentBlockEnd = INDEX_NONE;
681           Если (IsLastGraphemeBreak && (GraphemeBreakDoesFit || IsFirstGraphemeBreakOnSoftLine))
683             Записывает в bHasTrailingText значение false
686             Записывает в CurrentBlockEnd значение Break.ActualRange.EndIndex
688           Иначе
688             Если (IsFirstGraphemeBreakOnSoftLine)
691               Записывает в CurrentBlockEnd значение CurrentBreak + NonBreakingStringIndexOffset
693             Иначе
695               Записывает в bAdvanceIterator значение false
696               Записывает в CurrentBlockEnd значение PreviousBreak + NonBreakingStringIndexOffset
699           Вызывает CreateLineViewBlocks(LineModelIndex, CurrentBlockEnd, CurrentWidth, TOptional<float>(), /*OUT*/CurrentRunIndex, /*OUT*/CurrentRendererIndex, /*OUT*/PreviousBlockEnd, SoftLine)
701           Если (CurrentRunIndex < LineModel.Runs.Num() && CurrentBlockEnd == LineModel.Runs[CurrentRunIndex].GetTextRange().EndIndex)
703             Операция — ++CurrentRunIndex
706           Записывает в PreviousBlockEnd значение CurrentBlockEnd
708           Записывает в CurrentWidth значение 0.0f
709           Вызывает SoftLine.Reset()
712           Если (bHasTrailingText)
714             Записывает в CurrentBlockEnd значение Break.ActualRange.EndIndex
715             Вызывает CreateLineViewBlocks(LineModelIndex, CurrentBlockEnd, CurrentWidth, TOptional<float>(), /*OUT*/CurrentRunIndex, /*OUT*/CurrentRendererIndex, /*OUT*/PreviousBlockEnd, SoftLine)
717             Если (CurrentRunIndex < LineModel.Runs.Num() && CurrentBlockEnd == LineModel.Runs[CurrentRunIndex].GetTextRange().EndIndex)
719               Операция — ++CurrentRunIndex
722             Записывает в PreviousBlockEnd значение CurrentBlockEnd
724             Записывает в CurrentWidth значение 0.0f
725             Вызывает SoftLine.Reset()
728             Записывает в bAdvanceIterator значение true
731         Иначе
733           Обновляет CurrentWidth операцией += с BreakWidth
736         Если (bAdvanceIterator)
738           Записывает в PreviousBreak значение CurrentBreak
739           Записывает в CurrentBreak значение GraphemeBreakIterator->MoveToNext()
743       Вызывает GraphemeBreakIterator->ClearString()
745     Иначе
745       Если ( !BreakDoesFit || IsLastBreak )
747         Объявляет — const bool IsFirstBreak = BreakIndex == 0;
749         Объявляет — const FBreakCandidate& FinalBreakOnSoftLine = ( !IsFirstBreak && !IsFirstBreakOnSoftLine && !BreakWithoutTrailingWhitespaceDoesFit ) ? LineModel.BreakCandidates[ --BreakIndex ] : Break;
753         Объявляет — float WrappedLineWidth = CurrentWidth;
754         Если ( BreakWithoutTrailingWhitespaceDoesFit )
757           Обновляет WrappedLineWidth операцией += с ( FinalBreakOnSoftLine.TrimmedWidth + FinalBreakOnSoftLine.FirstTrailingWhitespaceCharWidth )
759         Иначе
762           Обновляет WrappedLineWidth операцией += с FinalBreakOnSoftLine.ActualSize.X
763           Записывает в WrappedLineWidth значение FMath::Min(WrappedLineWidth, WrappingDrawWidth)
770         Объявляет — TOptional<float> JustifiedLineWidth;
771         Если ( &FinalBreakOnSoftLine != &LineModel.BreakCandidates.Last() )
773           Записывает в JustifiedLineWidth значение CurrentWidth - (&FinalBreakOnSoftLine == &Break ? 0.0f : FinalBreakOnSoftLine.ActualSize.X) + FinalBreakOnSoftLine.TrimmedWidth
776         Вызывает CreateLineViewBlocks( LineModelIndex, FinalBreakOnSoftLine.ActualRange.EndIndex, WrappedLineWidth, JustifiedLineWidth, /*OUT*/CurrentRunIndex, /*OUT*/CurrentRendererIndex, /*OUT*/PreviousBlockEnd, SoftLine )
778         Если ( CurrentRunIndex < LineModel.Runs.Num() && FinalBreakOnSoftLine.ActualRange.EndIndex == LineModel.Runs[ CurrentRunIndex ].GetTextRange().EndIndex )
780           Операция — ++CurrentRunIndex
783         Записывает в PreviousBlockEnd значение FinalBreakOnSoftLine.ActualRange.EndIndex
785         Записывает в CurrentWidth значение 0.0f
786         Вызывает SoftLine.Reset()
788       Иначе
790         Обновляет CurrentWidth операцией += с Break.ActualSize.X
794 Если (!ApplyLineHeightToBottomLine && LineModelIndex == LineModels.Num() - 1)
796   Обновляет TextLayoutSize.Height операцией -= с OverHeight
```

<a id="sym-1556781"></a>

## FTextLayout::FlowHighlights

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 800 · function

```
void FTextLayout::FlowHighlights()
```

AST · строки 800–1006

```
803 Вызывает checkf(!(DirtyFlags & ETextLayoutDirtyState::Layout), TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
805 Перебор — for (FLineView& LineView : LineViews)
807   Вызывает LineView.UnderlayHighlights.Empty()
808   Вызывает LineView.OverlayHighlights.Empty()
810   Объявляет — FLineModel& LineModel = LineModels[LineView.ModelIndex];
812   Объявляет — const FRunTextContext RunTextContext(TextShapingMethod, LineModel.TextBaseDirection, LineModel.ShapedTextCache, &LoadingFontFaces);
815   Перебор — for (FTextLineHighlight& LineHighlight : LineModel.LineHighlights)
817     Если (LineHighlight.LineIndex != LineView.ModelIndex)
819       Переходит к следующей итерации — continue;
822     Объявляет — const FTextRange LineViewHighlightRange = LineView.Range.Intersect(LineHighlight.Range);
823     Если (LineViewHighlightRange.IsEmpty() && LineViewHighlightRange != LineView.Range)
825       Переходит к следующей итерации — continue;
828     Объявляет — FLineViewHighlight LineViewHighlight;
829     Записывает в LineViewHighlight.Offset значение FVector2D(0.0f, 0.0f)
830     Записывает в LineViewHighlight.Width значение 0.0f
831     Записывает в LineViewHighlight.Highlighter значение LineHighlight.Highlighter
833     Объявляет — bool bHasStartedHighlighting = false;
834     Объявляет — float RunningBlockOffset = LineViewHighlight.Offset.X;
836     Объявляет — auto AppendLineViewHighlight = [&LineHighlight, &LineView, &LineViewHighlight, &LineViewHighlightRange]() { if (LineViewHighlightRange.IsEmpty() || LineViewHighlight.Width > 0.0f) { if (LineHighlight.ZOrder < 0) { LineView.UnderlayHighlights.Add(LineViewHighlight); } else { LineView.OverlayHighlights.Add(LineViewHighlight); } } };
851     Объявляет — auto AppendLineViewHighlightAndReset = [&AppendLineViewHighlight, &LineViewHighlight, &RunningBlockOffset]() { AppendLineViewHighlight(); LineViewHighlight.Offset.X = RunningBlockOffset; LineViewHighlight.Width = 0.0f; };
859     Объявляет — float PrevBlockOutlineWidth = 0.f;
860     Цикл — for (int32 CurrentBlockIndex = 0; CurrentBlockIndex < LineView.Blocks.Num(); ++CurrentBlockIndex)
862       Объявляет — const TSharedRef<ILayoutBlock>& Block = LineView.Blocks[CurrentBlockIndex];
863       Объявляет — const FTextRange& BlockTextRange = Block->GetTextRange();
864       Объявляет — const TSharedRef<IRun> Run = Block->GetRun();
866       Объявляет — const FVector2d BlockShadowSize = Run->GetShadowSize(BlockTextRange.BeginIndex, BlockTextRange.EndIndex, Scale);
867       Объявляет — const FVector2d BlockOutlineSize = Run->GetOutlineSize(BlockTextRange.BeginIndex, BlockTextRange.EndIndex, Scale);
869       Если (CurrentBlockIndex > 0)
872         Объявляет — const float PrevBlockOutlineAdjustment = (PrevBlockOutlineWidth - BlockOutlineSize.X) * 0.5f;
873         Обновляет RunningBlockOffset операцией += с PrevBlockOutlineAdjustment
875       Записывает в PrevBlockOutlineWidth значение BlockOutlineSize.X
877       Объявляет — const float CurrentBlockRunningOffset = RunningBlockOffset;
879       Обновляет RunningBlockOffset операцией += с Block->GetSize().X - BlockShadowSize.X - BlockOutlineSize.X
881       Объявляет — const FTextRange IntersectedRange = BlockTextRange.Intersect(LineViewHighlightRange);
882       Объявляет — const bool bBlockIsHighlighted = !IntersectedRange.IsEmpty() || IntersectedRange == LineViewHighlightRange;
883       Объявляет — const bool bBlockIsFullyHighlighted = IntersectedRange == BlockTextRange;
885       Если (bBlockIsHighlighted)
888         Если (!bHasStartedHighlighting)
891           Записывает в bHasStartedHighlighting значение true
893           Записывает в LineViewHighlight.Offset.X значение CurrentBlockRunningOffset
894           Записывает в LineViewHighlight.Offset.Y значение Block->GetLocationOffset().Y - LineView.Offset.Y
897           Если (!IntersectedRange.IsEmpty())
899             Обновляет LineViewHighlight.Width операцией += с Run->Measure(IntersectedRange.BeginIndex, IntersectedRange.EndIndex, Scale, RunTextContext).X
903             Если (Block->GetTextContext().TextDirection == TextBiDi::ETextDirection::LeftToRight)
905               Объявляет — const FVector2d ShadowSize = Run->GetShadowSize(BlockTextRange.BeginIndex, IntersectedRange.BeginIndex, Scale);
906               Объявляет — const FVector2d OutlineSize = Run->GetOutlineSize(BlockTextRange.BeginIndex, IntersectedRange.BeginIndex, Scale);
908               Обновляет LineViewHighlight.Offset.X операцией += с Run->Measure(BlockTextRange.BeginIndex, IntersectedRange.BeginIndex, Scale, RunTextContext).X - ShadowSize.X - OutlineSize.X
910             Иначе
912               Объявляет — const FVector2d ShadowSize = Run->GetShadowSize(IntersectedRange.EndIndex, BlockTextRange.EndIndex, Scale);
913               Объявляет — const FVector2d OutlineSize = Run->GetOutlineSize(IntersectedRange.EndIndex, BlockTextRange.EndIndex, Scale);
915               Обновляет LineViewHighlight.Offset.X операцией += с Run->Measure(IntersectedRange.EndIndex, BlockTextRange.EndIndex, Scale, RunTextContext).X - ShadowSize.X - OutlineSize.X
919         Иначе
923           Если (Block->GetLocationOffset().Y < LineViewHighlight.Offset.Y + LineView.Offset.Y)
925             Записывает в LineViewHighlight.Offset.Y значение Block->GetLocationOffset().Y - LineView.Offset.Y
929           Объявляет — const bool bPrevBlockHighlightedRHS = (LineViewHighlight.Offset.X + LineViewHighlight.Width) >= CurrentBlockRunningOffset;
932           Если (bBlockIsFullyHighlighted)
934             Если (bPrevBlockHighlightedRHS)
937               Обновляет LineViewHighlight.Width операцией += с Block->GetSize().X
939             Иначе
942               Вызывает AppendLineViewHighlightAndReset()
944               Записывает в LineViewHighlight.Offset.X значение CurrentBlockRunningOffset
945               Обновляет LineViewHighlight.Width операцией += с Block->GetSize().X
948           Иначе
951             Объявляет — float BlockHighlightOffsetAdjustment = 0.0f;
952             Если (Block->GetTextContext().TextDirection != Block->GetTextContext().BaseDirection)
956               Если (Block->GetTextContext().TextDirection == TextBiDi::ETextDirection::LeftToRight)
958                 Обновляет BlockHighlightOffsetAdjustment операцией += с Run->Measure(BlockTextRange.BeginIndex, IntersectedRange.BeginIndex, Scale, RunTextContext).X
960               Иначе
962                 Обновляет BlockHighlightOffsetAdjustment операцией += с Run->Measure(IntersectedRange.EndIndex, BlockTextRange.EndIndex, Scale, RunTextContext).X
967             Объявляет — float BlockHighlightWidth = 0.0f;
968             Если (!IntersectedRange.IsEmpty())
970               Обновляет BlockHighlightWidth операцией += с Run->Measure(IntersectedRange.BeginIndex, IntersectedRange.EndIndex, Scale, RunTextContext).X
974             Объявляет — const bool bBlockHighlighsLHS = BlockHighlightOffsetAdjustment == 0.0f;
977             Объявляет — const bool bIsVisuallyContiguous = bPrevBlockHighlightedRHS && bBlockHighlighsLHS;
979             Если (bIsVisuallyContiguous)
982               Обновляет LineViewHighlight.Width операцией += с BlockHighlightWidth
983               Вызывает AppendLineViewHighlightAndReset()
985             Иначе
988               Вызывает AppendLineViewHighlightAndReset()
989               Записывает в LineViewHighlight.Offset.X значение CurrentBlockRunningOffset + BlockHighlightOffsetAdjustment
990               Обновляет LineViewHighlight.Width операцией += с BlockHighlightWidth
995       Иначе
998         Вызывает AppendLineViewHighlightAndReset()
1003     Вызывает AppendLineViewHighlight()
```

<a id="sym-1556782"></a>

## FTextLayout::FlowHighlights::__anon2c0c030f0302

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 837 · function

```
FTextLayout::FlowHighlights::__anon2c0c030f0302()
```

Лямбда AST · строки 837–849

```
836 Захват лямбды — [&LineHighlight, &LineView, &LineViewHighlight, &LineViewHighlightRange]
838 Если (LineViewHighlightRange.IsEmpty() || LineViewHighlight.Width > 0.0f)
840   Если (LineHighlight.ZOrder < 0)
842     Вызывает LineView.UnderlayHighlights.Add(LineViewHighlight)
844   Иначе
846     Вызывает LineView.OverlayHighlights.Add(LineViewHighlight)
```

<a id="sym-1556783"></a>

## FTextLayout::FlowHighlights::__anon2c0c030f0402

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 852 · function

```
FTextLayout::FlowHighlights::__anon2c0c030f0402()
```

Лямбда AST · строки 852–857

```
851 Захват лямбды — [&AppendLineViewHighlight, &LineViewHighlight, &RunningBlockOffset]
853 Вызывает AppendLineViewHighlight()
855 Записывает в LineViewHighlight.Offset.X значение RunningBlockOffset
856 Записывает в LineViewHighlight.Width значение 0.0f
```

<a id="sym-1556784"></a>

## FTextLayout::EndLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1008 · function

```
void FTextLayout::EndLayout()
```

AST · строки 1008–1032

```
1010 Перебор — for (FLineModel& LineModel : LineModels)
1012   Вызывает EndLineLayout(LineModel)
1015 Если (LoadingFontFaces.IsEmpty())
1018   Если (bLoadingFontFacesOnPreviousLayout)
1020     Вызывает HandleAllFontFacesFinishLoading()
1021     Записывает в bLoadingFontFacesOnPreviousLayout значение !LoadingFontFaces.IsEmpty()
1024 Иначе
1027   Если (!bLoadingFontFacesOnPreviousLayout)
1029     Записывает в bLoadingFontFacesOnPreviousLayout значение !LoadingFontFaces.IsEmpty()
```

<a id="sym-1556785"></a>

## FTextLayout::EndLineLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1034 · function

```
void FTextLayout::EndLineLayout(FLineModel & LineModel)
```

AST · строки 1034–1040

```
1036 Перебор — for (FRunModel& RunModel : LineModel.Runs)
1038   Вызывает RunModel.EndLayout()
```

<a id="sym-1556786"></a>

## FTextLayout::BeginLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1042 · function

```
void FTextLayout::BeginLayout()
```

AST · строки 1042–1048

```
1044 Перебор — for (FLineModel& LineModel : LineModels)
1046   Вызывает BeginLineLayout(LineModel)
```

<a id="sym-1556787"></a>

## FTextLayout::BeginLineLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1050 · function

```
void FTextLayout::BeginLineLayout(FLineModel & LineModel)
```

AST · строки 1050–1056

```
1052 Перебор — for (FRunModel& RunModel : LineModel.Runs)
1054   Вызывает RunModel.BeginLayout()
```

<a id="sym-1556788"></a>

## FTextLayout::ClearView

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1058 · function

```
void FTextLayout::ClearView()
```

AST · строки 1058–1064

```
1060 Записывает в TextLayoutSize значение FTextLayoutSize()
1061 Записывает в OverHeight значение 0.f
1062 Вызывает LineViews.Empty()
1063 Вызывает LineViewsToJustify.Empty()
```

<a id="sym-1556789"></a>

## FTextLayout::TransformLineText

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1066 · function

```
void FTextLayout::TransformLineText(FLineModel & LineModel) const
```

AST · строки 1066–1087

```
1068 Объявляет — auto ApplyTransformedText = [&LineModel](FString&& InNewText) { if (ensure(LineModel.Text->Len() == InNewText.Len())) { *LineModel.Text = MoveTemp(InNewText); } };
1076 Выбор ветви — switch (TransformPolicy)
1078   Ветка ETextTransformPolicy::ToLower
1079     Вызывает ApplyTransformedText(FTextTransformer::ToLower(*LineModel.Text))
1080     Выходит из ближайшего цикла или switch — break;
1081   Ветка ETextTransformPolicy::ToUpper
1082     Вызывает ApplyTransformedText(FTextTransformer::ToUpper(*LineModel.Text))
1083     Выходит из ближайшего цикла или switch — break;
1084   Ветка default
1085     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1556790"></a>

## FTextLayout::TransformLineText::__anon2c0c030f0502

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1069 · function

```
FTextLayout::TransformLineText::__anon2c0c030f0502(FString&& InNewText)
```

Лямбда AST · строки 1069–1074

```
1068 Захват лямбды — [&LineModel]
1070 Если (ensure(LineModel.Text->Len() == InNewText.Len()))
1072   Записывает в *LineModel.Text значение MoveTemp(InNewText)
```

<a id="sym-1556791"></a>

## FTextLayout::CalculateTextDirection

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1089 · function

```
void FTextLayout::CalculateTextDirection()
```

AST · строки 1089–1095

```
1091 Перебор — for (FLineModel& LineModel : LineModels)
1093   Вызывает CalculateLineTextDirection(LineModel)
```

<a id="sym-1556792"></a>

## FTextLayout::CalculateLineTextDirection

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1097 · function

```
void FTextLayout::CalculateLineTextDirection(FLineModel & LineModel) const
```

AST · строки 1097–1124

```
1099 Если (!(LineModel.DirtyFlags & ELineModelDirtyState::TextBaseDirection))
1101   Завершает вызов без значения
1104 Выбор ветви — switch(TextFlowDirection)
1106   Ветка ETextFlowDirection::Auto
1108     Записывает в LineModel.TextBaseDirection значение (TextShapingMethod == ETextShapingMethod::KerningOnly) ? TextBiDi::ETextDirection::LeftToRight : TextBiDi::ComputeBaseDirection(*LineModel.Text)
1109     Выходит из ближайшего цикла или switch — break;
1110   Ветка ETextFlowDirection::LeftToRight
1111     Записывает в LineModel.TextBaseDirection значение TextBiDi::ETextDirection::LeftToRight
1112     Выходит из ближайшего цикла или switch — break;
1113   Ветка ETextFlowDirection::RightToLeft
1114     Записывает в LineModel.TextBaseDirection значение TextBiDi::ETextDirection::RightToLeft
1115     Выходит из ближайшего цикла или switch — break;
1116   Ветка ETextFlowDirection::Culture
1117     Записывает в LineModel.TextBaseDirection значение FInternationalization::Get().GetCurrentLanguage()->IsRightToLeft() ? TextBiDi::ETextDirection::RightToLeft : TextBiDi::ETextDirection::LeftToRight
1118     Выходит из ближайшего цикла или switch — break;
1119   Ветка default
1120     Выходит из ближайшего цикла или switch — break;
1123 Обновляет LineModel.DirtyFlags операцией &= с ~ELineModelDirtyState::TextBaseDirection
```

<a id="sym-1556793"></a>

## FTextLayout::CalculateLineViewVisualJustification

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1126 · function

```
ETextJustify::Type FTextLayout::CalculateLineViewVisualJustification(const FLineView & LineView) const
```

AST · строки 1126–1142

```
1129 Объявляет — ETextJustify::Type VisualJustification = Justification;
1130 Если (LineView.TextBaseDirection == TextBiDi::ETextDirection::RightToLeft)
1132   Если (VisualJustification == ETextJustify::Left)
1134     Записывает в VisualJustification значение ETextJustify::Right
1136   Иначе
1136     Если (VisualJustification == ETextJustify::Right)
1138       Записывает в VisualJustification значение ETextJustify::Left
1141 Возвращает VisualJustification
```

<a id="sym-1556794"></a>

## FTextLayout::CreateWrappingCache

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1144 · function

```
void FTextLayout::CreateWrappingCache()
```

AST · строки 1144–1150

```
1146 Перебор — for (FLineModel& LineModel : LineModels)
1148   Вызывает CreateLineWrappingCache(LineModel)
```

<a id="sym-1556795"></a>

## FTextLayout::CreateLineWrappingCache

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1152 · function

```
void FTextLayout::CreateLineWrappingCache(FLineModel & LineModel)
```

AST · строки 1152–1192

```
1154 Если (!(LineModel.DirtyFlags & ELineModelDirtyState::WrappingInformation))
1156   Завершает вызов без значения
1159 Вызывает LineModel.BreakCandidates.Empty()
1160 Обновляет LineModel.DirtyFlags операцией &= с ~ELineModelDirtyState::WrappingInformation
1162 Цикл — for (int32 RunIndex = 0; RunIndex < LineModel.Runs.Num(); RunIndex++)
1164   Вызывает LineModel.Runs[RunIndex].ClearCache()
1167 Объявляет — const bool IsWrapping = WrappingWidth > 0.0f;
1168 Если (!IsWrapping)
1170   Завершает вызов без значения
1174 Если (!LineBreakIterator.IsValid())
1176   Записывает в LineBreakIterator значение GSlateUseSharedBreakIterator ? FBreakIterator::GetLineBreakIterator() : FBreakIterator::CreateLineBreakIterator()
1179 Вызывает LineBreakIterator->SetStringRef(&LineModel.Text.Get())
1181 Объявляет — int32 PreviousBreak = 0;
1182 Объявляет — int32 CurrentBreak = 0;
1183 Объявляет — int32 CurrentRunIndex = 0;
1185 Цикл с условием — while( ( CurrentBreak = LineBreakIterator->MoveToNext() ) != INDEX_NONE )
1187   Вызывает LineModel.BreakCandidates.Add( CreateBreakCandidate(/*OUT*/CurrentRunIndex, LineModel, PreviousBreak, CurrentBreak) )
1188   Записывает в PreviousBreak значение CurrentBreak
1191 Вызывает LineBreakIterator->ClearString()
```

<a id="sym-1556796"></a>

## FTextLayout::FlushTextShapingCache

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1194 · function

```
void FTextLayout::FlushTextShapingCache()
```

AST · строки 1194–1200

```
1196 Перебор — for (FLineModel& LineModel : LineModels)
1198   Вызывает FlushLineTextShapingCache(LineModel)
```

<a id="sym-1556797"></a>

## FTextLayout::FlushLineTextShapingCache

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1202 · function

```
void FTextLayout::FlushLineTextShapingCache(FLineModel & LineModel)
```

AST · строки 1202–1211

```
1204 Если (!(LineModel.DirtyFlags & ELineModelDirtyState::ShapingCache))
1206   Завершает вызов без значения
1209 Вызывает LineModel.ShapedTextCache->Clear()
1210 Обновляет LineModel.DirtyFlags операцией &= с ~ELineModelDirtyState::ShapingCache
```

<a id="sym-1556798"></a>

## FTextLayout::DirtyAllLineModels

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1213 · function

```
void FTextLayout::DirtyAllLineModels(const ELineModelDirtyState::Flags InDirtyFlags)
```

AST · строки 1213–1219

```
1215 Перебор — for (FLineModel& LineModel : LineModels)
1217   Обновляет LineModel.DirtyFlags операцией |= с InDirtyFlags
```

<a id="sym-1556799"></a>

## FTextLayout::FTextLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1221 · function

```
FTextLayout::FTextLayout()
```

AST · строки 1221–1241

```
1222 Инициализирует — : ViewSize(ForceInitToZero) , ScrollOffset(ForceInitToZero) , LineBreakIterator() // Initialized in FTextLayout::CreateWrappingCache if no custom iterator is provided , GraphemeBreakIterator(GSlateUseSharedBreakIterator ? FBreakIterator::GetCharacterBoundaryIterator() : FBreakIterator::CreateCharacterBoundaryIterator()) , WordBreakIterator(GSlateUseSharedBreakIterator ? FBreakIterator::GetWordBreakIterator() : FBreakIterator::CreateWordBreakIterator()) , Justification(ETextJustify::Left) , TextBiDiDetection(TextBiDi::CreateTextBiDi()) , Scale(1.0f) , WrappingWidth(0.0f) , LineHeightPercentage(1.0f) , OverHeight(0.0f) , DirtyFlags( ETextLayoutDirtyState::None ) , TextShapingMethod( GetDefaultTextShapingMethod() ) , TextFlowDirection( GetDefaultTextFlowDirection() ) , WrappingPolicy( ETextWrappingPolicy::DefaultWrapping ) , TransformPolicy( ETextTransformPolicy::None ) , ApplyLineHeightToBottomLine( true ) , bLoadingFontFacesOnPreviousLayout(false)
1240 Пустое тело функции.
```

<a id="sym-1556800"></a>

## FTextLayout::UpdateIfNeeded

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1243 · function

```
void FTextLayout::UpdateIfNeeded()
```

AST · строки 1243–1268

```
1247 Если (CachedLayoutGeneration != GSlateLayoutGeneration)
1249   Записывает в CachedLayoutGeneration значение GSlateLayoutGeneration
1250   Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
1251   Вызывает DirtyAllLineModels(ELineModelDirtyState::All)
1254 Объявляет — const bool bHasChangedLayout = !!(DirtyFlags & ETextLayoutDirtyState::Layout);
1255 Объявляет — const bool bHasChangedHighlights = !!(DirtyFlags & ETextLayoutDirtyState::Highlights);
1257 Если ( bHasChangedLayout )
1260   Вызывает UpdateLayout()
1264 Если ( bHasChangedLayout || bHasChangedHighlights)
1266   Вызывает UpdateHighlights()
```

<a id="sym-1556801"></a>

## FTextLayout::UpdateLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1270 · function

```
void FTextLayout::UpdateLayout()
```

AST · строки 1270–1286

```
1272 Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateTextLayout)
1275 Вызывает LoadingFontFaces.Empty()
1276 Вызывает ClearView()
1277 Вызывает BeginLayout()
1279 Вызывает FlowLayout()
1280 Вызывает JustifyLayout()
1281 Вызывает MarginLayout()
1283 Вызывает EndLayout()
1285 Обновляет DirtyFlags операцией &= с ~ETextLayoutDirtyState::Layout
```

<a id="sym-1556802"></a>

## FTextLayout::UpdateHighlights

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1288 · function

```
void FTextLayout::UpdateHighlights()
```

AST · строки 1288–1293

```
1290 Вызывает FlowHighlights()
1292 Обновляет DirtyFlags операцией &= с ~ETextLayoutDirtyState::Highlights
```

<a id="sym-1556803"></a>

## FTextLayout::DirtyRunLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1295 · function

```
void FTextLayout::DirtyRunLayout(const TSharedRef<const IRun> & Run)
```

AST · строки 1295–1315

```
1297 Цикл — for (int32 LineModelIndex = 0; LineModelIndex < LineModels.Num(); LineModelIndex++)
1299   Объявляет — FLineModel& LineModel = LineModels[LineModelIndex];
1301   Если (!(LineModel.DirtyFlags & ELineModelDirtyState::WrappingInformation))
1303     Цикл — for (int32 RunIndex = 0; RunIndex < LineModel.Runs.Num(); RunIndex++)
1305       Если (LineModel.Runs[RunIndex].GetRun() == Run)
1307         Вызывает LineModel.Runs[RunIndex].ClearCache()
1308         Выходит из ближайшего цикла или switch — break;
1314 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
```

<a id="sym-1556804"></a>

## FTextLayout::DirtyLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1317 · function

```
void FTextLayout::DirtyLayout()
```

AST · строки 1317–1323

```
1319 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
1322 Вызывает DirtyAllLineModels(ELineModelDirtyState::All)
```

<a id="sym-1556805"></a>

## FTextLayout::IsLayoutDirty

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1325 · function

```
bool FTextLayout::IsLayoutDirty() const
```

AST · строки 1325–1328

```
1327 Возвращает !!(DirtyFlags & ETextLayoutDirtyState::Layout)
```

<a id="sym-1556806"></a>

## FTextLayout::ClearRunRenderers

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1330 · function

```
void FTextLayout::ClearRunRenderers()
```

AST · строки 1330–1340

```
1332 Цикл — for (int32 Index = 0; Index < LineModels.Num(); Index++)
1334   Если (LineModels[ Index ].RunRenderers.Num() )
1336     Вызывает LineModels[ Index ].RunRenderers.Empty()
1337     Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
```

<a id="sym-1556807"></a>

## FTextLayout::SetRunRenderers

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1342 · function

```
void FTextLayout::SetRunRenderers(const TArray<FTextRunRenderer> & Renderers)
```

AST · строки 1342–1350

```
1344 Вызывает ClearRunRenderers()
1346 Цикл — for (int32 Index = 0; Index < Renderers.Num(); Index++)
1348   Вызывает AddRunRenderer( Renderers[ Index ] )
```

<a id="sym-1556808"></a>

## FTextLayout::AddRunRenderer

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1352 · function

```
void FTextLayout::AddRunRenderer(const FTextRunRenderer & Renderer)
```

AST · строки 1352–1382

```
1354 Вызывает checkf(LineModels.IsValidIndex(Renderer.LineIndex), TEXT("Renderers must be for a valid Line Index!\n\tDebug Source: %s"), *DebugSourceInfo.Get(FString()))
1356 Объявляет — FLineModel& LineModel = LineModels[ Renderer.LineIndex ];
1359 Объявляет — bool bWasInserted = false;
1360 Цикл — for (int32 Index = 0; Index < LineModel.RunRenderers.Num() && !bWasInserted; Index++)
1362   Если ( LineModel.RunRenderers[ Index ].Range.BeginIndex > Renderer.Range.BeginIndex )
1364     Вызывает checkf(Index == 0 || LineModel.RunRenderers[Index - 1].Range.EndIndex <= Renderer.Range.BeginIndex, TEXT("Renderers cannot overlap!\n\tDebug Source: %s"), *DebugSourceInfo.Get(FString()))
1365     Вызывает LineModel.RunRenderers.Insert( Renderer, FMath::Max(0, Index - 1) )
1366     Записывает в bWasInserted значение true
1368   Иначе
1368     Если ( LineModel.RunRenderers[ Index ].Range.EndIndex > Renderer.Range.EndIndex )
1370       Вызывает checkf(LineModel.RunRenderers[Index].Range.BeginIndex >= Renderer.Range.EndIndex, TEXT("Renderers cannot overlap!\n\tDebug Source: %s"), *DebugSourceInfo.Get(FString()))
1371       Вызывает LineModel.RunRenderers.Insert( Renderer, FMath::Max(0, Index - 1) )
1372       Записывает в bWasInserted значение true
1376 Если ( !bWasInserted )
1378   Вызывает LineModel.RunRenderers.Add( Renderer )
1381 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
```

<a id="sym-1556809"></a>

## FTextLayout::RemoveRunRenderer

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1384 · function

```
void FTextLayout::RemoveRunRenderer(const FTextRunRenderer & Renderer)
```

AST · строки 1384–1405

```
1386 Вызывает checkf(LineModels.IsValidIndex(Renderer.LineIndex), TEXT("Renderers must be for a valid Line Index!\n\tDebug Source: %s"), *DebugSourceInfo.Get(FString()))
1388 Объявляет — FLineModel& LineModel = LineModels[Renderer.LineIndex];
1390 Объявляет — bool bWasRemoved = false;
1391 Цикл — for (int32 Index = 0; Index < LineModel.RunRenderers.Num(); ++Index)
1393   Если (LineModel.RunRenderers[Index] == Renderer)
1395     Вызывает LineModel.RunRenderers.RemoveAt(Index, EAllowShrinking::No)
1396     Записывает в bWasRemoved значение true
1397     Выходит из ближайшего цикла или switch — break;
1401 Если (bWasRemoved)
1403   Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
```

<a id="sym-1556810"></a>

## FTextLayout::ClearLineHighlights

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1407 · function

```
void FTextLayout::ClearLineHighlights()
```

AST · строки 1407–1417

```
1409 Цикл — for (int32 Index = 0; Index < LineModels.Num(); Index++)
1411   Если (LineModels[ Index ].LineHighlights.Num())
1413     Вызывает LineModels[ Index ].LineHighlights.Empty()
1414     Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Highlights
```

<a id="sym-1556811"></a>

## FTextLayout::SetLineHighlights

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1419 · function

```
void FTextLayout::SetLineHighlights(const TArray<FTextLineHighlight> & Highlights)
```

AST · строки 1419–1427

```
1421 Вызывает ClearLineHighlights()
1423 Цикл — for (int32 Index = 0; Index < Highlights.Num(); Index++)
1425   Вызывает AddLineHighlight( Highlights[ Index ] )
```

<a id="sym-1556812"></a>

## FTextLayout::AddLineHighlight

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1429 · function

```
void FTextLayout::AddLineHighlight(const FTextLineHighlight & Highlight)
```

AST · строки 1429–1453

```
1431 Вызывает checkf(LineModels.IsValidIndex(Highlight.LineIndex), TEXT("Highlights must be for a valid Line Index!\n\tDebug Source: %s"), *DebugSourceInfo.Get(FString()))
1432 Вызывает checkf(Highlight.ZOrder, TEXT("The highlight Z-order must be <0 to create an underlay, or >0 to create an overlay!\n\tDebug Source: %s"), *DebugSourceInfo.Get(FString()))
1434 Объявляет — FLineModel& LineModel = LineModels[ Highlight.LineIndex ];
1437 Объявляет — bool bWasInserted = false;
1438 Цикл — for (int32 Index = 0; Index < LineModel.LineHighlights.Num() && !bWasInserted; Index++)
1440   Если ( LineModel.LineHighlights[ Index ].ZOrder > Highlight.ZOrder )
1442     Вызывает LineModel.LineHighlights.Insert( Highlight, FMath::Max(0, Index - 1) )
1443     Записывает в bWasInserted значение true
1447 Если ( !bWasInserted )
1449   Вызывает LineModel.LineHighlights.Add( Highlight )
1452 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Highlights
```

<a id="sym-1556813"></a>

## FTextLayout::RemoveLineHighlight

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1455 · function

```
void FTextLayout::RemoveLineHighlight(const FTextLineHighlight & Highlight)
```

AST · строки 1455–1477

```
1457 Вызывает checkf(LineModels.IsValidIndex(Highlight.LineIndex), TEXT("Highlights must be for a valid Line Index!\n\tDebug Source: %s"), *DebugSourceInfo.Get(FString()))
1458 Вызывает checkf(Highlight.ZOrder, TEXT("The highlight Z-order must be <0 to create an underlay, or >0 to create an overlay!\n\tDebug Source: %s"), *DebugSourceInfo.Get(FString()))
1460 Объявляет — FLineModel& LineModel = LineModels[Highlight.LineIndex];
1462 Объявляет — bool bWasRemoved = false;
1463 Цикл — for (int32 Index = 0; Index < LineModel.LineHighlights.Num(); ++Index)
1465   Если (LineModel.LineHighlights[Index] == Highlight)
1467     Вызывает LineModel.LineHighlights.RemoveAt(Index, EAllowShrinking::No)
1468     Записывает в bWasRemoved значение true
1469     Выходит из ближайшего цикла или switch — break;
1473 Если (bWasRemoved)
1475   Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Highlights
```

<a id="sym-1556814"></a>

## FTextLayout::GetTextLocationAt

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1479 · function

```
FTextLocation FTextLayout::GetTextLocationAt(const FLineView & LineView,const FVector2D & Relative,ETextHitPoint * const OutHitPoint) const
```

AST · строки 1479–1548

```
1481 Цикл — for (int32 BlockIndex = 0; BlockIndex < LineView.Blocks.Num(); BlockIndex++)
1483   Объявляет — const TSharedRef< ILayoutBlock >& Block = LineView.Blocks[ BlockIndex ];
1484   Объявляет — const int32 TextIndex = Block->GetRun()->GetTextIndexAt(Block, FVector2D(Relative.X, Block->GetLocationOffset().Y), Scale, OutHitPoint);
1486   Если ( TextIndex == INDEX_NONE )
1488     Переходит к следующей итерации — continue;
1491   Возвращает FTextLocation( LineView.ModelIndex, TextIndex )
1494 Объявляет — const FLineModel& LineModel = LineModels[ LineView.ModelIndex ];
1495 Объявляет — const int32 LineTextLength = LineModel.Text->Len();
1496 Если ( LineTextLength == 0 || !LineView.Blocks.Num() )
1498   Если (OutHitPoint)
1500     Записывает в *OutHitPoint значение ETextHitPoint::WithinText
1502   Возвращает FTextLocation( LineView.ModelIndex, 0 )
1504 Иначе
1504   Если (Relative.X < LineView.Blocks[0]->GetLocationOffset().X)
1506     Объявляет — const auto& Block = LineView.Blocks[0];
1507     Объявляет — const FTextRange BlockRange = Block->GetTextRange();
1508     Объявляет — const FLayoutBlockTextContext BlockContext = Block->GetTextContext();
1509     Если (BlockContext.TextDirection == TextBiDi::ETextDirection::LeftToRight)
1511       Если (OutHitPoint)
1513         Записывает в *OutHitPoint значение ETextHitPoint::LeftGutter
1515       Возвращает FTextLocation(LineView.ModelIndex, BlockRange.BeginIndex)
1517     Иначе
1519       Если (OutHitPoint)
1521         Записывает в *OutHitPoint значение ETextHitPoint::RightGutter
1523       Возвращает FTextLocation(LineView.ModelIndex, BlockRange.EndIndex)
1526   Иначе
1528     Объявляет — const auto& Block = LineView.Blocks.Last();
1529     Объявляет — const FTextRange BlockRange = Block->GetTextRange();
1530     Объявляет — const FLayoutBlockTextContext BlockContext = Block->GetTextContext();
1531     Если (BlockContext.TextDirection == TextBiDi::ETextDirection::LeftToRight)
1533       Если (OutHitPoint)
1535         Записывает в *OutHitPoint значение ETextHitPoint::RightGutter
1537       Возвращает FTextLocation(LineView.ModelIndex, BlockRange.EndIndex)
1539     Иначе
1541       Если (OutHitPoint)
1543         Записывает в *OutHitPoint значение ETextHitPoint::LeftGutter
1545       Возвращает FTextLocation(LineView.ModelIndex, BlockRange.BeginIndex)
```

<a id="sym-1556815"></a>

## FTextLayout::GetLineViewIndexForTextLocation

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1550 · function

```
int32 FTextLayout::GetLineViewIndexForTextLocation(const TArray<FTextLayout::FLineView> & InLineViews,const FTextLocation & Location,const bool bPerformInclusiveBoundsCheck) const
```

AST · строки 1550–1583

```
1552 Объявляет — const int32 LineModelIndex = Location.GetLineIndex();
1553 Объявляет — const int32 Offset = Location.GetOffset();
1555 Если (!LineModels.IsValidIndex(LineModelIndex))
1557   Возвращает INDEX_NONE
1560 Объявляет — const FLineModel& LineModel = LineModels[LineModelIndex];
1561 Цикл — for(int32 Index = 0; Index < InLineViews.Num(); Index++)
1563   Объявляет — const FTextLayout::FLineView& LineView = InLineViews[Index];
1565   Если (LineView.ModelIndex == LineModelIndex)
1568     Если (Offset == 0 || LineModel.Text->IsEmpty() || LineView.Range.Contains(Offset))
1570       Возвращает Index
1574     Объявляет — const bool bIsLastLineForModel = Index == (InLineViews.Num() - 1) || InLineViews[Index + 1].ModelIndex != LineModelIndex;
1575     Если ((bIsLastLineForModel || bPerformInclusiveBoundsCheck) && LineView.Range.EndIndex == Offset)
1577       Возвращает Index
1582 Возвращает INDEX_NONE
```

<a id="sym-1556816"></a>

## FTextLayout::GetTextLocationAt

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1585 · function

```
FTextLocation FTextLayout::GetTextLocationAt(const FVector2D & Relative,ETextHitPoint * const OutHitPoint) const
```

AST · строки 1585–1628

```
1588 Если (LineViews.Num() == 0)
1590   Возвращает FTextLocation(0,0)
1594 Объявляет — int32 ViewIndex;
1595 Цикл — for (ViewIndex = 0; ViewIndex < LineViews.Num(); ViewIndex++)
1597   Объявляет — const FLineView& LineView = LineViews[ ViewIndex ];
1599   Если (LineView.Offset.Y > Relative.Y)
1602     Записывает в ViewIndex значение FMath::Max( 0, ViewIndex - 1 )
1603     Выходит из ближайшего цикла или switch — break;
1608 Если (ViewIndex >= LineViews.Num())
1611   Записывает в ViewIndex значение LineViews.Num() - 1
1612   Объявляет — const FLineView& LineView = LineViews[ ViewIndex ];
1613   Возвращает GetTextLocationAt( LineView, Relative, OutHitPoint )
1615 Иначе
1619   Объявляет — const FLineView& LineView = LineViews[ ViewIndex ];
1620   Если ((LineView.Offset.Y + LineView.Size.Y) < Relative.Y && ViewIndex < LineViews.Num() - 1)
1622     Операция — ++ViewIndex
1626 Объявляет — const FLineView& LineView = LineViews[ ViewIndex ];
1627 Возвращает GetTextLocationAt( LineView, FVector2D(Relative.X, LineView.Offset.Y), OutHitPoint )
```

<a id="sym-1556817"></a>

## FTextLayout::GetLocationAt

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1630 · function

```
FVector2D FTextLayout::GetLocationAt(const FTextLocation & Location,const bool bPerformInclusiveBoundsCheck) const
```

AST · строки 1630–1670

```
1632 Объявляет — const int32 LineModelIndex = Location.GetLineIndex();
1633 Объявляет — const int32 Offset = Location.GetOffset();
1636 Объявляет — const int32 LineViewIndex = GetLineViewIndexForTextLocation( LineViews, Location, bPerformInclusiveBoundsCheck );
1639 Если ( !LineViews.IsValidIndex( LineViewIndex ) )
1641   Возвращает FVector2D( ForceInitToZero )
1644 Объявляет — const FTextLayout::FLineView& LineView = LineViews[ LineViewIndex ];
1647 Цикл — for (int32 BlockIndex = 0; BlockIndex < LineView.Blocks.Num(); BlockIndex++)
1649   Объявляет — const TSharedRef< ILayoutBlock >& Block = LineView.Blocks[ BlockIndex ];
1650   Объявляет — const FTextRange& BlockRange = Block->GetTextRange();
1653   Если (BlockRange.InclusiveContains(Offset))
1656     Объявляет — const FVector2D ScreenLocation = Block->GetRun()->GetLocationAt( Block, Offset - BlockRange.BeginIndex, Scale );
1659     Если ( ScreenLocation.IsZero() )
1661       Переходит к следующей итерации — continue;
1664     Возвращает ScreenLocation
1669 Возвращает FVector2D( ForceInitToZero )
```

<a id="sym-1556818"></a>

## FTextLayout::InsertAt

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1672 · function

```
bool FTextLayout::InsertAt(const FTextLocation & Location,TCHAR Character)
```

AST · строки 1672–1735

```
1674 Объявляет — const int32 InsertLocation = Location.GetOffset();
1675 Объявляет — const int32 LineIndex = Location.GetLineIndex();
1677 Если (!LineModels.IsValidIndex(LineIndex))
1679   Возвращает false
1682 Объявляет — FLineModel& LineModel = LineModels[LineIndex];
1684 Вызывает LineModel.Text->InsertAt(InsertLocation, Character)
1685 Обновляет LineModel.DirtyFlags операцией |= с ELineModelDirtyState::All
1687 Объявляет — bool RunIsAfterInsertLocation = false;
1688 Цикл — for (int32 RunIndex = 0; RunIndex < LineModel.Runs.Num(); RunIndex++)
1690   Объявляет — FRunModel& RunModel = LineModel.Runs[ RunIndex ];
1691   Объявляет — const FTextRange& RunRange = RunModel.GetTextRange();
1693   Объявляет — const bool bIsLastRun = RunIndex == LineModel.Runs.Num() - 1;
1694   Если (RunRange.Contains(InsertLocation) || (bIsLastRun && !RunIsAfterInsertLocation))
1696     Вызывает checkf(RunIsAfterInsertLocation == false, TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
1697     Записывает в RunIsAfterInsertLocation значение true
1699     Если ((RunModel.GetRun()->GetRunAttributes() & ERunAttributes::SupportsText) != ERunAttributes::None)
1701       Вызывает RunModel.SetTextRange( FTextRange( RunRange.BeginIndex, RunRange.EndIndex + 1 ) )
1703     Иначе
1706       Вызывает checkf(RunRange.Len() == 1, TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
1709       Объявляет — const bool bIsInsertingToTheLeft = InsertLocation == RunRange.BeginIndex;
1710       Если (bIsInsertingToTheLeft)
1713         Объявляет — TSharedRef<IRun> NewTextRun = CreateDefaultTextRun( LineModel.Text, FTextRange( RunRange.BeginIndex, RunRange.BeginIndex + 1 ) );
1714         Вызывает RunModel.SetTextRange( FTextRange( RunRange.BeginIndex + 1, RunRange.EndIndex + 1 ) )
1715         Вызывает LineModel.Runs.Insert( NewTextRun, RunIndex++ )
1717       Иначе
1720         Объявляет — TSharedRef<IRun> NewTextRun = CreateDefaultTextRun( LineModel.Text, FTextRange( RunRange.EndIndex, RunRange.EndIndex + 1 ) );
1721         Вызывает LineModel.Runs.Insert( NewTextRun, ++RunIndex )
1725   Иначе
1725     Если (RunIsAfterInsertLocation)
1727       Объявляет — FTextRange NewRange = RunRange;
1728       Вызывает NewRange.Offset(1)
1729       Вызывает RunModel.SetTextRange(NewRange)
1733 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
1734 Возвращает true
```

<a id="sym-1556819"></a>

## FTextLayout::InsertAt

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1737 · function

```
bool FTextLayout::InsertAt(const FTextLocation & Location,const FString & Text)
```

AST · строки 1737–1801

```
1739 Объявляет — const int32 InsertLocation = Location.GetOffset();
1740 Объявляет — const int32 LineIndex = Location.GetLineIndex();
1742 Если (!LineModels.IsValidIndex(LineIndex))
1744   Возвращает false
1747 Объявляет — FLineModel& LineModel = LineModels[LineIndex];
1749 Вызывает LineModel.Text->InsertAt(InsertLocation, Text)
1750 Обновляет LineModel.DirtyFlags операцией |= с ELineModelDirtyState::All
1752 Объявляет — bool RunIsAfterInsertLocation = false;
1753 Цикл — for (int32 RunIndex = 0; RunIndex < LineModel.Runs.Num(); RunIndex++)
1755   Объявляет — FRunModel& RunModel = LineModel.Runs[ RunIndex ];
1756   Объявляет — const FTextRange& RunRange = RunModel.GetTextRange();
1758   Объявляет — const bool bIsLastRun = RunIndex == LineModel.Runs.Num() - 1;
1759   Если (RunRange.Contains(InsertLocation) || (bIsLastRun && !RunIsAfterInsertLocation))
1761     Вызывает checkf(RunIsAfterInsertLocation == false, TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
1762     Записывает в RunIsAfterInsertLocation значение true
1764     Если ((RunModel.GetRun()->GetRunAttributes() & ERunAttributes::SupportsText) != ERunAttributes::None)
1766       Вызывает RunModel.SetTextRange( FTextRange( RunRange.BeginIndex, RunRange.EndIndex + Text.Len() ) )
1768     Иначе
1771       Вызывает checkf(RunRange.Len() == 1, TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
1774       Объявляет — const bool bIsInsertingToTheLeft = InsertLocation == RunRange.BeginIndex;
1775       Если (bIsInsertingToTheLeft)
1778         Объявляет — TSharedRef<IRun> NewTextRun = CreateDefaultTextRun( LineModel.Text, FTextRange( RunRange.BeginIndex, RunRange.BeginIndex + Text.Len() ) );
1780         Вызывает RunModel.SetTextRange( FTextRange( RunRange.BeginIndex + Text.Len(), RunRange.EndIndex + Text.Len() ) )
1781         Вызывает LineModel.Runs.Insert( NewTextRun, RunIndex++ )
1783       Иначе
1786         Объявляет — TSharedRef<IRun> NewTextRun = CreateDefaultTextRun( LineModel.Text, FTextRange( RunRange.EndIndex, RunRange.EndIndex + Text.Len() ) );
1787         Вызывает LineModel.Runs.Insert( NewTextRun, ++RunIndex )
1791   Иначе
1791     Если (RunIsAfterInsertLocation)
1793       Объявляет — FTextRange NewRange = RunRange;
1794       Вызывает NewRange.Offset(Text.Len())
1795       Вызывает RunModel.SetTextRange(NewRange)
1799 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
1800 Возвращает true
```

<a id="sym-1556820"></a>

## FTextLayout::InsertAt

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1803 · function

```
bool FTextLayout::InsertAt(const FTextLocation & Location,TSharedRef<IRun> InRun,const bool bAlwaysKeepRightRun)
```

AST · строки 1803–1898

```
1805 Объявляет — const int32 InsertLocation = Location.GetOffset();
1806 Объявляет — const int32 LineIndex = Location.GetLineIndex();
1808 Если (!LineModels.IsValidIndex(LineIndex))
1810   Возвращает false
1813 Объявляет — FLineModel& LineModel = LineModels[LineIndex];
1815 Объявляет — FString NewRunText;
1816 Вызывает InRun->AppendTextTo(NewRunText)
1818 Вызывает LineModel.Text->InsertAt(InsertLocation, NewRunText)
1819 Обновляет LineModel.DirtyFlags операцией |= с ELineModelDirtyState::All
1821 Объявляет — bool RunIsAfterInsertLocation = false;
1822 Цикл — for (int32 RunIndex = 0; RunIndex < LineModel.Runs.Num(); RunIndex++)
1824   Объявляет — const TSharedRef<IRun> Run = LineModel.Runs[RunIndex].GetRun();
1825   Объявляет — const FTextRange& RunRange = Run->GetTextRange();
1827   Объявляет — const bool bIsLastRun = RunIndex == LineModel.Runs.Num() - 1;
1828   Если (RunRange.Contains(InsertLocation) || (bIsLastRun && !RunIsAfterInsertLocation))
1830     Вызывает checkf(RunIsAfterInsertLocation == false, TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
1831     Записывает в RunIsAfterInsertLocation значение true
1833     Объявляет — const int32 InsertLocationEnd = InsertLocation + NewRunText.Len();
1836     Объявляет — TSharedPtr<IRun> LeftRun;
1837     Объявляет — TSharedPtr<IRun> RightRun;
1838     Если ((Run->GetRunAttributes() & ERunAttributes::SupportsText) != ERunAttributes::None)
1840       Записывает в LeftRun значение Run->Clone()
1841       Вызывает LeftRun->SetTextRange(FTextRange(RunRange.BeginIndex, InsertLocation))
1843       Записывает в RightRun значение Run
1844       Вызывает RightRun->SetTextRange(FTextRange(InsertLocationEnd, RunRange.EndIndex + NewRunText.Len()))
1846     Иначе
1849       Вызывает checkf(RunRange.Len() == 1, TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
1852       Объявляет — const bool bIsInsertingToTheLeft = InsertLocation == RunRange.BeginIndex;
1853       Если (bIsInsertingToTheLeft)
1856         Записывает в LeftRun значение CreateDefaultTextRun(LineModel.Text, FTextRange(RunRange.BeginIndex, InsertLocation))
1858         Записывает в RightRun значение Run
1859         Вызывает RightRun->SetTextRange(FTextRange(InsertLocationEnd, RunRange.EndIndex + NewRunText.Len()))
1861       Иначе
1864         Записывает в LeftRun значение Run
1866         Записывает в RightRun значение CreateDefaultTextRun(LineModel.Text, FTextRange(InsertLocationEnd, RunRange.EndIndex + NewRunText.Len()))
1870     Вызывает InRun->Move(LineModel.Text, FTextRange(InsertLocation, InsertLocationEnd))
1873     Вызывает LineModel.Runs.RemoveAt(RunIndex--, EAllowShrinking::No)
1876     Объявляет — const bool LeftRunHasText = !LeftRun->GetTextRange().IsEmpty();
1877     Объявляет — const bool RightRunHasText = !RightRun->GetTextRange().IsEmpty();
1878     Если (LeftRunHasText)
1880       Вызывает LineModel.Runs.Insert(LeftRun.ToSharedRef(), ++RunIndex)
1882     Вызывает LineModel.Runs.Insert(InRun, ++RunIndex)
1883     Если (RightRunHasText || bAlwaysKeepRightRun)
1885       Вызывает LineModel.Runs.Insert(RightRun.ToSharedRef(), ++RunIndex)
1888   Иначе
1888     Если (RunIsAfterInsertLocation)
1890       Объявляет — FTextRange NewRange = RunRange;
1891       Вызывает NewRange.Offset(NewRunText.Len())
1892       Вызывает Run->SetTextRange(NewRange)
1896 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
1897 Возвращает true
```

<a id="sym-1556821"></a>

## FTextLayout::JoinLineWithNextLine

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1900 · function

```
bool FTextLayout::JoinLineWithNextLine(int32 LineIndex)
```

AST · строки 1900–1945

```
1902 Если (!LineModels.IsValidIndex(LineIndex) || !LineModels.IsValidIndex(LineIndex + 1))
1904   Возвращает false
1908 Объявляет — FLineModel& LineModel = LineModels[LineIndex];
1909 Объявляет — FLineModel& NextLineModel = LineModels[LineIndex + 1];
1912 Если (NextLineModel.Text->Len() == 0)
1914   Возвращает RemoveLine(LineIndex + 1)
1917 Объявляет — const int32 LineLength = LineModel.Text->Len();
1920 Вызывает LineModel.Text->InsertAt(LineLength, NextLineModel.Text.Get())
1923 Обновляет LineModel.DirtyFlags операцией |= с ELineModelDirtyState::All
1926 Цикл — for (int32 RunIndex = 0; RunIndex < NextLineModel.Runs.Num(); RunIndex++)
1928   Объявляет — const TSharedRef<IRun> Run = NextLineModel.Runs[RunIndex].GetRun();
1929   Объявляет — FTextRange NewRange = Run->GetTextRange();
1931   Если (!NewRange.IsEmpty())
1933     Вызывает NewRange.Offset(LineLength)
1935     Вызывает Run->Move(LineModel.Text, NewRange)
1936     Вызывает LineModel.Runs.Add(FRunModel(Run))
1941 Вызывает LineModels.RemoveAt(LineIndex + 1, EAllowShrinking::No)
1943 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
1944 Возвращает true
```

<a id="sym-1556822"></a>

## FTextLayout::SplitLineAt

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 1947 · function

```
bool FTextLayout::SplitLineAt(const FTextLocation & Location)
```

AST · строки 1947–2036

```
1949 Объявляет — int32 BreakLocation = Location.GetOffset();
1950 Объявляет — int32 LineIndex = Location.GetLineIndex();
1952 Если (!LineModels.IsValidIndex(LineIndex))
1954   Возвращает false
1957 Объявляет — FLineModel& LineModel = LineModels[LineIndex];
1959 Объявляет — FLineModel LeftLineModel(MakeShareable(new FString(FString::ConstructFromPtrSize(**LineModel.Text, BreakLocation))));
1960 Объявляет — FLineModel RightLineModel(MakeShareable(new FString(FString::ConstructFromPtrSize(**LineModel.Text + BreakLocation, LineModel.Text->Len() - BreakLocation))));
1962 Вызывает checkf(LeftLineModel.Text->Len() == BreakLocation, TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
1964 Объявляет — bool RunIsToTheLeftOfTheBreakLocation = true;
1965 Цикл — for (int32 RunIndex = 0; RunIndex < LineModel.Runs.Num(); RunIndex++)
1967   Объявляет — const TSharedRef<IRun> Run = LineModel.Runs[RunIndex].GetRun();
1968   Объявляет — const FTextRange& RunRange = Run->GetTextRange();
1970   Объявляет — const bool bIsLastRun = RunIndex == LineModel.Runs.Num() - 1;
1971   Если (RunRange.Contains(BreakLocation) || (bIsLastRun && RunIsToTheLeftOfTheBreakLocation))
1973     Вызывает checkf(RunIsToTheLeftOfTheBreakLocation == true, TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
1974     Записывает в RunIsToTheLeftOfTheBreakLocation значение false
1976     Объявляет — TSharedPtr<IRun> LeftRun;
1977     Объявляет — TSharedPtr<IRun> RightRun;
1978     Если ((Run->GetRunAttributes() & ERunAttributes::SupportsText) != ERunAttributes::None)
1980       Записывает в LeftRun значение Run->Clone()
1981       Вызывает LeftRun->Move(LeftLineModel.Text, FTextRange(RunRange.BeginIndex, LeftLineModel.Text->Len()))
1983       Записывает в RightRun значение Run
1984       Вызывает RightRun->Move(RightLineModel.Text, FTextRange(0, RunRange.EndIndex - LeftLineModel.Text->Len()))
1986     Иначе
1989       Вызывает checkf(RunRange.Len() == 1, TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
1992       Объявляет — const bool bIsInsertingToTheLeft = BreakLocation == RunRange.BeginIndex;
1993       Если (bIsInsertingToTheLeft)
1996         Записывает в LeftRun значение CreateDefaultTextRun(LeftLineModel.Text, FTextRange(RunRange.BeginIndex, LeftLineModel.Text->Len()))
1998         Записывает в RightRun значение Run
1999         Вызывает RightRun->Move(RightLineModel.Text, FTextRange(0, RunRange.EndIndex - LeftLineModel.Text->Len()))
2001       Иначе
2004         Записывает в LeftRun значение Run
2005         Вызывает LeftRun->Move(LeftLineModel.Text, FTextRange(RunRange.BeginIndex, LeftLineModel.Text->Len()))
2007         Записывает в RightRun значение CreateDefaultTextRun(RightLineModel.Text, FTextRange(0, RunRange.EndIndex - LeftLineModel.Text->Len()))
2011     Вызывает LeftLineModel.Runs.Add(FRunModel(LeftRun.ToSharedRef()))
2012     Вызывает RightLineModel.Runs.Add(FRunModel(RightRun.ToSharedRef()))
2014   Иначе
2014     Если (RunIsToTheLeftOfTheBreakLocation)
2016       Вызывает Run->Move(LeftLineModel.Text, RunRange)
2017       Вызывает LeftLineModel.Runs.Add(FRunModel(Run))
2019     Иначе
2023       Объявляет — FTextRange NewRange = RunRange;
2024       Вызывает NewRange.Offset(-LeftLineModel.Text->Len())
2026       Вызывает Run->Move(RightLineModel.Text, NewRange)
2027       Вызывает RightLineModel.Runs.Add(FRunModel(Run))
2031 Записывает в LineModels[LineIndex] значение LeftLineModel
2032 Вызывает LineModels.Insert(RightLineModel, LineIndex + 1)
2034 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
2035 Возвращает true
```

<a id="sym-1556823"></a>

## FTextLayout::RemoveAt

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2038 · function

```
bool FTextLayout::RemoveAt(const FTextLocation & Location,int32 Count)
```

AST · строки 2038–2123

```
2040 Объявляет — int32 RemoveLocation = Location.GetOffset();
2041 Объявляет — int32 LineIndex = Location.GetLineIndex();
2043 Если (!LineModels.IsValidIndex(LineIndex))
2045   Возвращает false
2048 Объявляет — FLineModel& LineModel = LineModels[LineIndex];
2051 Записывает в Count значение FMath::Min(Count, LineModel.Text->Len() - RemoveLocation)
2053 Если (Count == 0)
2055   Возвращает false
2058 Вызывает LineModel.Text->RemoveAt(RemoveLocation, Count)
2059 Обновляет LineModel.DirtyFlags операцией |= с ELineModelDirtyState::All
2061 Объявляет — const FTextRange RemoveTextRange(RemoveLocation, RemoveLocation + Count);
2062 Цикл — for (int32 RunIndex = LineModel.Runs.Num() - 1; RunIndex >= 0; --RunIndex)
2064   Объявляет — FRunModel& RunModel = LineModel.Runs[RunIndex];
2065   Объявляет — const FTextRange RunRange = RunModel.GetTextRange();
2067   Объявляет — const FTextRange IntersectedRangeToRemove = RunRange.Intersect(RemoveTextRange);
2068   Если (IntersectedRangeToRemove.IsEmpty() && RunRange.BeginIndex >= RemoveTextRange.EndIndex)
2071     Объявляет — FTextRange NewRange = RunRange;
2072     Вызывает NewRange.Offset(-Count)
2073     Вызывает RunModel.SetTextRange(NewRange)
2075   Иначе
2075     Если (!IntersectedRangeToRemove.IsEmpty())
2077       Объявляет — const int32 RunLength = RunRange.Len();
2078       Объявляет — const int32 IntersectedLength = IntersectedRangeToRemove.Len();
2079       Если (RunLength == IntersectedLength)
2082         Вызывает LineModel.Runs.RemoveAt(RunIndex)
2085         Если (LineModel.Runs.Num() == 0)
2087           Объявляет — TSharedRef<IRun> NewTextRun = CreateDefaultTextRun(LineModel.Text, FTextRange(0, 0));
2088           Вызывает LineModel.Runs.Add(NewTextRun)
2091       Иначе
2091         Если (RunRange.BeginIndex > RemoveTextRange.BeginIndex)
2095           Объявляет — const FTextRange NewRange(RemoveTextRange.BeginIndex, RunRange.EndIndex - Count);
2096           Вызывает checkf(!NewRange.IsEmpty(), TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
2097           Вызывает RunModel.SetTextRange(NewRange)
2099         Иначе
2103           Объявляет — const FTextRange NewRange(RunRange.BeginIndex, RunRange.EndIndex - IntersectedLength);
2104           Вызывает checkf(!NewRange.IsEmpty(), TEXT("Debug Source: %s"), *DebugSourceInfo.Get(FString()))
2105           Вызывает RunModel.SetTextRange(NewRange)
2108       Если (RunRange.BeginIndex <= RemoveTextRange.BeginIndex)
2111         Выходит из ближайшего цикла или switch — break;
2114     Иначе
2114       Если (IntersectedRangeToRemove.IsEmpty() && RunRange.IsEmpty() && RemoveTextRange.Contains(RunRange.BeginIndex) && RemoveTextRange.Contains(RunRange.EndIndex))
2117         Вызывает LineModel.Runs.RemoveAt(RunIndex)
2121 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
2122 Возвращает true
```

<a id="sym-1556824"></a>

## FTextLayout::RemoveLine

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2125 · function

```
bool FTextLayout::RemoveLine(int32 LineIndex)
```

AST · строки 2125–2192

```
2127 Если (!LineModels.IsValidIndex(LineIndex))
2129   Возвращает false
2132 Вызывает LineModels.RemoveAt(LineIndex)
2136 Если (!(DirtyFlags & ETextLayoutDirtyState::Layout))
2139   Объявляет — float OffsetAdjustment = 0.0f;
2140   Объявляет — float HeightAdjustment = 0.0f;
2142   Цикл — for (int32 ViewIndex = 0; ViewIndex < LineViews.Num(); ViewIndex++)
2144     Объявляет — FLineView& LineView = LineViews[ViewIndex];
2146     Если (LineView.ModelIndex == LineIndex)
2148       Обновляет HeightAdjustment операцией += с LineView.Size.Y
2150       Если (LineViews.IsValidIndex(ViewIndex + 1))
2152         Обновляет OffsetAdjustment операцией += с (LineViews[ViewIndex + 1].Offset.Y - LineView.Offset.Y)
2154       Иначе
2156         Объявляет — float NewOverHeight = 0.f;
2157         Если (ViewIndex > 0)
2159           Объявляет — FLineView& PrevLineView = LineViews[ViewIndex - 1];
2160           Записывает в NewOverHeight значение PrevLineView.Size.Y - PrevLineView.TextHeight
2162         Если (!ApplyLineHeightToBottomLine)
2164           Обновляет HeightAdjustment операцией += с NewOverHeight - OverHeight
2166         Записывает в OverHeight значение NewOverHeight
2169       Вызывает LineViews.RemoveAt(ViewIndex)
2170       Вызывает LineViewsToJustify.Remove(ViewIndex)
2171       Операция — --ViewIndex
2173     Иначе
2173       Если (LineView.ModelIndex > LineIndex)
2176         Операция — --LineView.ModelIndex
2177         Обновляет LineView.Offset.Y операцией -= с OffsetAdjustment
2179         Перебор — for (const TSharedRef< ILayoutBlock >& Block : LineView.Blocks)
2181           Объявляет — FVector2D BlockOffset = Block->GetLocationOffset();
2182           Обновляет BlockOffset.Y операцией -= с OffsetAdjustment
2183           Вызывает Block->SetLocationOffset(BlockOffset)
2188   Обновляет TextLayoutSize.Height операцией -= с HeightAdjustment
2191 Возвращает true
```

<a id="sym-1556825"></a>

## FTextLayout::AddLine

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2194 · function

```
void FTextLayout::AddLine(const FNewLineData & NewLine)
```

AST · строки 2194–2256

```
2197 Если (!LineModels.IsEmpty() && !ApplyLineHeightToBottomLine)
2199   Обновляет TextLayoutSize.Height операцией += с OverHeight
2203 Объявляет — FLineModel LineModel( NewLine.Text );
2204 Вызывает TransformLineText(LineModel)
2206 Перебор — for (const auto& Run : NewLine.Runs)
2208   Вызывает LineModel.Runs.Add( FRunModel( Run ) )
2211 Вызывает LineModels.Add( LineModel )
2216 Если (!(DirtyFlags & ETextLayoutDirtyState::Layout))
2218   Объявляет — const int32 LineModelIndex = LineModels.Num() - 1;
2219   Объявляет — FLineModel& LineModel = LineModels[LineModelIndex];
2221   Вызывает CalculateLineTextDirection(LineModel)
2222   Вызывает FlushLineTextShapingCache(LineModel)
2223   Вызывает CreateLineWrappingCache(LineModel)
2225   Вызывает BeginLineLayout(LineModel)
2227   Объявляет — const int32 FirstNewLineViewIndex = LineViews.Num() + 1;
2229   Объявляет — TArray<TSharedRef<ILayoutBlock>> SoftLine;
2230   Вызывает FlowLineLayout(LineModelIndex, GetWrappingDrawWidth(), SoftLine)
2234   Объявляет — const FVector2D MarginOffsetAdjustment = FVector2D(Margin.Left, Margin.Top) * Scale;
2236   Цикл — for (int32 LineViewIndex = FirstNewLineViewIndex; LineViewIndex < LineViews.Num(); ++LineViewIndex)
2238     Объявляет — FLineView& LineView = LineViews[LineViewIndex];
2239     Если (LineView.ModelIndex == LineModelIndex)
2241       Обновляет LineView.Offset операцией += с MarginOffsetAdjustment
2245   Перебор — for (const TSharedRef< ILayoutBlock >& Block : SoftLine)
2247     Вызывает Block->SetLocationOffset( Block->GetLocationOffset() + MarginOffsetAdjustment )
2252   Вызывает JustifyLayout()
2254   Вызывает EndLineLayout(LineModel)
```

<a id="sym-1556826"></a>

## FTextLayout::AddLines

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2258 · function

```
void FTextLayout::AddLines(const TArray<FNewLineData> & NewLines)
```

AST · строки 2258–2335

```
2261 Если (!LineModels.IsEmpty() && !ApplyLineHeightToBottomLine)
2263   Обновляет TextLayoutSize.Height операцией += с OverHeight
2266 Вызывает LineModels.Reserve(NewLines.Num())
2267 Перебор — for (const auto& NewLine : NewLines)
2269   Объявляет — FLineModel LineModel( NewLine.Text );
2270   Вызывает TransformLineText(LineModel)
2272   Вызывает LineModel.Runs.Reserve(NewLine.Runs.Num())
2273   Перебор — for (const auto& Run : NewLine.Runs)
2275     Вызывает LineModel.Runs.Add( FRunModel( Run ) )
2278   Вызывает LineModels.Add( LineModel )
2283 Если (!(DirtyFlags & ETextLayoutDirtyState::Layout))
2285   Объявляет — const int32 FirstNewLineModelIndex = LineModels.Num() - NewLines.Num();
2287   Цикл — for (int32 LineModelIndex = FirstNewLineModelIndex; LineModelIndex < LineModels.Num(); ++LineModelIndex)
2289     Объявляет — FLineModel& LineModel = LineModels[LineModelIndex];
2290     Вызывает BeginLineLayout(LineModel)
2293   Цикл — for (int32 LineModelIndex = FirstNewLineModelIndex; LineModelIndex < LineModels.Num(); ++LineModelIndex)
2295     Объявляет — FLineModel& LineModel = LineModels[LineModelIndex];
2297     Вызывает CalculateLineTextDirection(LineModel)
2298     Вызывает FlushLineTextShapingCache(LineModel)
2299     Вызывает CreateLineWrappingCache(LineModel)
2301     Объявляет — const int32 FirstNewLineViewIndex = LineViews.Num() + 1;
2303     Объявляет — TArray<TSharedRef<ILayoutBlock>> SoftLine;
2304     Вызывает FlowLineLayout(LineModelIndex, GetWrappingDrawWidth(), SoftLine)
2308     Объявляет — const FVector2D MarginOffsetAdjustment = FVector2D(Margin.Left, Margin.Top) * Scale;
2310     Цикл — for (int32 LineViewIndex = FirstNewLineViewIndex; LineViewIndex < LineViews.Num(); ++LineViewIndex)
2312       Объявляет — FLineView& LineView = LineViews[LineViewIndex];
2313       Если (LineView.ModelIndex == LineModelIndex)
2315         Обновляет LineView.Offset операцией += с MarginOffsetAdjustment
2319     Перебор — for (const TSharedRef< ILayoutBlock >& Block : SoftLine)
2321       Вызывает Block->SetLocationOffset( Block->GetLocationOffset() + MarginOffsetAdjustment )
2327   Вызывает JustifyLayout()
2329   Цикл — for (int32 LineModelIndex = FirstNewLineModelIndex; LineModelIndex < LineModels.Num(); ++LineModelIndex)
2331     Объявляет — FLineModel& LineModel = LineModels[LineModelIndex];
2332     Вызывает EndLineLayout(LineModel)
```

<a id="sym-1556827"></a>

## FTextLayout::ClearLines

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2337 · function

```
void FTextLayout::ClearLines()
```

AST · строки 2337–2342

```
2339 Вызывает LineModels.Empty()
2340 Вызывает ClearView()
2341 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
```

<a id="sym-1556828"></a>

## FTextLayout::IsEmpty

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2344 · function

```
bool FTextLayout::IsEmpty() const
```

AST · строки 2344–2347

```
2346 Возвращает (LineModels.Num() == 0 || (LineModels.Num() == 1 && LineModels[0].Text->Len() == 0))
```

<a id="sym-1556829"></a>

## FTextLayout::GetLineCount

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2349 · function

```
int32 FTextLayout::GetLineCount() const
```

Возвращает результат LineModels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2349–2352

```
2351 Возвращает LineModels.Num()
```

<a id="sym-1556830"></a>

## FTextLayout::GetAsText

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2354 · function

```
void FTextLayout::GetAsText(FString & DisplayText,FTextOffsetLocations * const OutTextOffsetLocations) const
```

Передаёт управление GetAsTextAndOffsets с аргументами &DisplayText, OutTextOffsetLocations, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 2354–2357

```
2356 Вызывает GetAsTextAndOffsets(&DisplayText, OutTextOffsetLocations, nullptr)
```

<a id="sym-1556831"></a>

## FTextLayout::GetAsText

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2359 · function

```
void FTextLayout::GetAsText(FText & DisplayText,FTextOffsetLocations * const OutTextOffsetLocations) const
```

AST · строки 2359–2364

```
2361 Объявляет — FString DisplayString;
2362 Вызывает GetAsText(DisplayString, OutTextOffsetLocations)
2363 Записывает в DisplayText значение FText::FromString(DisplayString)
```

<a id="sym-1556832"></a>

## FTextLayout::GetTextOffsetLocations

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2366 · function

```
void FTextLayout::GetTextOffsetLocations(FTextOffsetLocations & OutTextOffsetLocations) const
```

Передаёт управление GetAsTextAndOffsets с аргументами nullptr, &OutTextOffsetLocations, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 2366–2369

```
2368 Вызывает GetAsTextAndOffsets(nullptr, &OutTextOffsetLocations, nullptr)
```

<a id="sym-1556833"></a>

## FTextLayout::GetAsTextAndOffsets

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2371 · function

```
void FTextLayout::GetAsTextAndOffsets(FString * const OutDisplayText,FTextOffsetLocations * const OutTextOffsetLocations) const
```

Передаёт управление GetAsTextAndOffsets с аргументами OutDisplayText, OutTextOffsetLocations, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 2371–2374

```
2373 Вызывает GetAsTextAndOffsets(OutDisplayText, OutTextOffsetLocations, nullptr)
```

<a id="sym-1556834"></a>

## FTextLayout::GetAsTextAndOffsets

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2376 · function

```
void FTextLayout::GetAsTextAndOffsets(FString * const OutDisplayText,FTextOffsetLocations * const OutTextOffsetLocations,const TCHAR * LineTerminatorOverride) const
```

AST · строки 2376–2422

```
2378 Объявляет — int32 DisplayTextLength = 0;
2380 Если (OutTextOffsetLocations)
2382   Вызывает OutTextOffsetLocations->OffsetData.Reserve(LineModels.Num())
2387 Объявляет — const TCHAR* const ActualLineTerminator = LineTerminatorOverride ? LineTerminatorOverride : LINE_TERMINATOR;
2388 Объявляет — const int32 LineTerminatorLength = FCString::Strlen(ActualLineTerminator);
2390 Цикл — for (int32 LineModelIndex = 0; LineModelIndex < LineModels.Num(); LineModelIndex++)
2392   Объявляет — const FLineModel& LineModel = LineModels[LineModelIndex];
2395   Если (LineModelIndex > 0)
2397     Если (OutDisplayText)
2399       Обновляет *OutDisplayText операцией += с ActualLineTerminator
2401     Обновляет DisplayTextLength операцией += с LineTerminatorLength
2404   Объявляет — int32 LineLength = 0;
2405   Цикл — for (int32 RunIndex = 0; RunIndex < LineModel.Runs.Num(); RunIndex++)
2407     Объявляет — const FRunModel& Run = LineModel.Runs[RunIndex];
2408     Если (OutDisplayText)
2410       Вызывает Run.AppendTextTo(*OutDisplayText)
2412     Обновляет LineLength операцией += с Run.GetTextRange().Len()
2415   Если (OutTextOffsetLocations)
2417     Вызывает OutTextOffsetLocations->OffsetData.Add(FTextOffsetLocations::FOffsetEntry(DisplayTextLength, LineLength))
2420   Обновляет DisplayTextLength операцией += с LineLength
```

<a id="sym-1556835"></a>

## GetRangeAsTextFromLine

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2424 · function

```
void GetRangeAsTextFromLine(FString & DisplayText,const FTextLayout::FLineModel & LineModel,const FTextRange & Range)
```

AST · строки 2424–2443

```
2426 Цикл — for (int32 RunIndex = 0; RunIndex < LineModel.Runs.Num(); RunIndex++)
2428   Объявляет — const FTextLayout::FRunModel& Run = LineModel.Runs[RunIndex];
2429   Объявляет — const FTextRange& RunRange = Run.GetTextRange();
2431   Объявляет — const FTextRange IntersectRange = RunRange.Intersect(Range);
2433   Если (!IntersectRange.IsEmpty())
2435     Вызывает Run.AppendTextTo(DisplayText, IntersectRange)
2437   Иначе
2437     Если (RunRange.BeginIndex > Range.EndIndex)
2440       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1556836"></a>

## FTextLayout::GetSelectionAsText

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2445 · function

```
void FTextLayout::GetSelectionAsText(FString & DisplayText,const FTextSelection & Selection) const
```

AST · строки 2445–2495

```
2447 Объявляет — int32 SelectionBeginningLineIndex = Selection.GetBeginning().GetLineIndex();
2448 Объявляет — int32 SelectionBeginningLineOffset = Selection.GetBeginning().GetOffset();
2450 Объявляет — int32 SelectionEndLineIndex = Selection.GetEnd().GetLineIndex();
2451 Объявляет — int32 SelectionEndLineOffset = Selection.GetEnd().GetOffset();
2453 Если (LineModels.IsValidIndex(SelectionBeginningLineIndex) && LineModels.IsValidIndex(SelectionEndLineIndex))
2455   Если (SelectionBeginningLineIndex == SelectionEndLineIndex)
2457     Объявляет — const FTextRange SelectionRange(SelectionBeginningLineOffset, SelectionEndLineOffset);
2458     Объявляет — const FLineModel& LineModel = LineModels[SelectionBeginningLineIndex];
2460     Вызывает GetRangeAsTextFromLine(DisplayText, LineModel, SelectionRange)
2462   Иначе
2464     Цикл — for (int32 LineIndex = SelectionBeginningLineIndex; LineIndex <= SelectionEndLineIndex; LineIndex++)
2466       Если (LineIndex == SelectionBeginningLineIndex)
2468         Объявляет — const FLineModel& LineModel = LineModels[SelectionBeginningLineIndex];
2469         Объявляет — const FTextRange SelectionRange(SelectionBeginningLineOffset, LineModel.Text->Len());
2471         Вызывает GetRangeAsTextFromLine(DisplayText, LineModel, SelectionRange)
2473       Иначе
2473         Если (LineIndex == SelectionEndLineIndex)
2475           Объявляет — const FLineModel& LineModel = LineModels[SelectionEndLineIndex];
2476           Объявляет — const FTextRange SelectionRange(0, SelectionEndLineOffset);
2478           Вызывает GetRangeAsTextFromLine(DisplayText, LineModel, SelectionRange)
2480         Иначе
2482           Объявляет — const FLineModel& LineModel = LineModels[LineIndex];
2483           Объявляет — const FTextRange SelectionRange(0, LineModel.Text->Len());
2485           Вызывает GetRangeAsTextFromLine(DisplayText, LineModel, SelectionRange)
2488       Если (LineIndex != SelectionEndLineIndex)
2490         Обновляет DisplayText операцией += с LINE_TERMINATOR
```

<a id="sym-1556837"></a>

## FTextLayout::GetGraphemeAt

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2497 · function

```
FTextSelection FTextLayout::GetGraphemeAt(const FTextLocation & Location) const
```

AST · строки 2497–2522

```
2499 Объявляет — const int32 LineIndex = Location.GetLineIndex();
2500 Объявляет — const int32 Offset = Location.GetOffset();
2502 Если (!LineModels.IsValidIndex(LineIndex))
2504   Возвращает FTextSelection()
2507 Объявляет — const FLineModel& LineModel = LineModels[LineIndex];
2509 Вызывает GraphemeBreakIterator->SetStringRef(&LineModel.Text.Get())
2511 Объявляет — const int32 PreviousBreak = (Offset < LineModel.Text->Len()) ? GraphemeBreakIterator->MoveToCandidateAfter(Offset) : GraphemeBreakIterator->ResetToEnd();
2512 Объявляет — const int32 CurrentBreak = GraphemeBreakIterator->MoveToPrevious();
2514 Вызывает GraphemeBreakIterator->ClearString()
2516 Если (PreviousBreak == CurrentBreak || CurrentBreak == INDEX_NONE)
2518   Возвращает FTextSelection()
2521 Возвращает FTextSelection(FTextLocation(LineIndex, CurrentBreak), FTextLocation(LineIndex, PreviousBreak))
```

<a id="sym-1556838"></a>

## FTextLayout::GetWordAt

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2524 · function

```
FTextSelection FTextLayout::GetWordAt(const FTextLocation & Location) const
```

AST · строки 2524–2569

```
2526 Объявляет — const int32 LineIndex = Location.GetLineIndex();
2527 Объявляет — const int32 Offset = Location.GetOffset();
2529 Если (!LineModels.IsValidIndex(LineIndex))
2531   Возвращает FTextSelection()
2534 Объявляет — const FLineModel& LineModel = LineModels[LineIndex];
2536 Вызывает WordBreakIterator->SetStringRef(&LineModel.Text.Get())
2538 Объявляет — int32 PreviousBreak = (Offset < LineModel.Text->Len()) ? WordBreakIterator->MoveToCandidateAfter(Offset) : WordBreakIterator->ResetToEnd();
2539 Объявляет — int32 CurrentBreak = 0;
2541 Цикл с условием — while ((CurrentBreak = WordBreakIterator->MoveToPrevious()) != INDEX_NONE)
2543   Объявляет — bool HasLetter = false;
2544   Цикл — for (int32 Index = CurrentBreak; Index < PreviousBreak; Index++)
2546     Если (!FTextChar::IsWhitespace((*LineModel.Text)[Index]))
2548       Записывает в HasLetter значение true
2549       Выходит из ближайшего цикла или switch — break;
2553   Если (HasLetter)
2555     Выходит из ближайшего цикла или switch — break;
2558   Записывает в PreviousBreak значение CurrentBreak
2561 Вызывает WordBreakIterator->ClearString()
2563 Если (PreviousBreak == CurrentBreak || CurrentBreak == INDEX_NONE)
2565   Возвращает FTextSelection()
2568 Возвращает FTextSelection(FTextLocation(LineIndex, CurrentBreak), FTextLocation(LineIndex, PreviousBreak))
```

<a id="sym-1556839"></a>

## FTextLayout::AreAnyFontFacesLoading

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2571 · function

```
bool FTextLayout::AreAnyFontFacesLoading() const
```

AST · строки 2571–2574

```
2573 Возвращает !LoadingFontFaces.IsEmpty()
```

<a id="sym-1556840"></a>

## FTextLayout::SetVisibleRegion

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2577 · function

```
void FTextLayout::SetVisibleRegion(const FVector2D & InViewSize,const FVector2D & InScrollOffset)
```

AST · строки 2577–2608

```
2579 Если (ViewSize != InViewSize)
2581   Записывает в ViewSize значение InViewSize
2583   Если (LineViewsToJustify.Num() > 0)
2586     Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
2590 Если (ScrollOffset != InScrollOffset)
2592   Объявляет — const FVector2D PreviousScrollOffset = ScrollOffset;
2593   Записывает в ScrollOffset значение InScrollOffset
2596   Объявляет — const FVector2D OffsetAdjustment = -(ScrollOffset - PreviousScrollOffset);
2598   Перебор — for (FLineView& LineView : LineViews)
2600     Обновляет LineView.Offset операцией += с OffsetAdjustment
2602     Перебор — for (const TSharedRef< ILayoutBlock >& Block : LineView.Blocks)
2604       Вызывает Block->SetLocationOffset( Block->GetLocationOffset() + OffsetAdjustment )
```

<a id="sym-1556841"></a>

## FTextLayout::SetLineBreakIterator

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2610 · function

```
void FTextLayout::SetLineBreakIterator(TSharedPtr<IBreakIterator> InLineBreakIterator)
```

AST · строки 2610–2618

```
2612 Записывает в LineBreakIterator значение InLineBreakIterator
2613 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
2617 Вызывает DirtyAllLineModels(ELineModelDirtyState::WrappingInformation)
```

<a id="sym-1556842"></a>

## FTextLayout::SetMargin

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2620 · function

```
void FTextLayout::SetMargin(const FMargin & InMargin)
```

AST · строки 2620–2629

```
2622 Если ( Margin == InMargin )
2624   Завершает вызов без значения
2627 Записывает в Margin значение InMargin
2628 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
```

<a id="sym-1556843"></a>

## FTextLayout::SetScale

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2631 · function

```
void FTextLayout::SetScale(float Value)
```

AST · строки 2631–2647

```
2633 Если (FMath::IsNaN(Value))
2635   Записывает в Value значение 0.0f
2638 Если (Scale != Value)
2640   Записывает в Scale значение Value
2641   Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
2645   Вызывает DirtyAllLineModels(ELineModelDirtyState::WrappingInformation | ELineModelDirtyState::ShapingCache)
```

<a id="sym-1556844"></a>

## FTextLayout::SetTextShapingMethod

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2649 · function

```
void FTextLayout::SetTextShapingMethod(const ETextShapingMethod InTextShapingMethod)
```

AST · строки 2649–2663

```
2651 Если ( TextShapingMethod == InTextShapingMethod )
2653   Завершает вызов без значения
2656 Записывает в TextShapingMethod значение InTextShapingMethod
2657 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
2662 Вызывает DirtyAllLineModels(ELineModelDirtyState::WrappingInformation | ELineModelDirtyState::TextBaseDirection | ELineModelDirtyState::ShapingCache)
```

<a id="sym-1556845"></a>

## FTextLayout::SetTextFlowDirection

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2665 · function

```
void FTextLayout::SetTextFlowDirection(const ETextFlowDirection InTextFlowDirection)
```

AST · строки 2665–2679

```
2667 Если ( TextFlowDirection == InTextFlowDirection )
2669   Завершает вызов без значения
2672 Записывает в TextFlowDirection значение InTextFlowDirection
2673 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
2678 Вызывает DirtyAllLineModels(ELineModelDirtyState::WrappingInformation | ELineModelDirtyState::TextBaseDirection | ELineModelDirtyState::ShapingCache)
```

<a id="sym-1556846"></a>

## FTextLayout::SetTextOverflowPolicy

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2681 · function

```
void FTextLayout::SetTextOverflowPolicy(const TOptional<ETextOverflowPolicy> InTextOverflowPolicy)
```

AST · строки 2681–2690

```
2683 Если (TextOverflowPolicyOverride == InTextOverflowPolicy)
2685   Завершает вызов без значения
2688 Записывает в TextOverflowPolicyOverride значение InTextOverflowPolicy
2689 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
```

<a id="sym-1556847"></a>

## FTextLayout::SetJustification

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2692 · function

```
void FTextLayout::SetJustification(ETextJustify::Type Value)
```

AST · строки 2692–2701

```
2694 Если ( Justification == Value )
2696   Завершает вызов без значения
2699 Записывает в Justification значение Value
2700 Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
```

<a id="sym-1556848"></a>

## FTextLayout::GetVisualJustification

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2703 · function

```
ETextJustify::Type FTextLayout::GetVisualJustification() const
```

AST · строки 2703–2706

```
2705 Возвращает LineViews.Num() > 0 ? CalculateLineViewVisualJustification(LineViews[0]) : GetJustification()
```

<a id="sym-1556849"></a>

## FTextLayout::SetLineHeightPercentage

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2708 · function

```
void FTextLayout::SetLineHeightPercentage(float Value)
```

AST · строки 2708–2715

```
2710 Если ( LineHeightPercentage != Value )
2712   Записывает в LineHeightPercentage значение Value
2713   Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
```

<a id="sym-1556850"></a>

## FTextLayout::SetApplyLineHeightToBottomLine

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2717 · function

```
void FTextLayout::SetApplyLineHeightToBottomLine(bool Value)
```

AST · строки 2717–2724

```
2719 Если ( ApplyLineHeightToBottomLine != Value )
2721   Записывает в ApplyLineHeightToBottomLine значение Value
2722   Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
```

<a id="sym-1556851"></a>

## FTextLayout::SetWrappingWidth

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2726 · function

```
void FTextLayout::SetWrappingWidth(float Value)
```

AST · строки 2726–2743

```
2728 Объявляет — const bool WasWrapping = WrappingWidth > 0.0f;
2729 Объявляет — const bool IsWrapping = Value > 0.0f;
2731 Если ( WrappingWidth != Value )
2733   Записывает в WrappingWidth значение Value
2734   Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
2736   Если ( WasWrapping != IsWrapping )
2740     Вызывает DirtyAllLineModels(ELineModelDirtyState::WrappingInformation)
```

<a id="sym-1556852"></a>

## FTextLayout::SetWrappingPolicy

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2745 · function

```
void FTextLayout::SetWrappingPolicy(ETextWrappingPolicy Value)
```

AST · строки 2745–2752

```
2747 Если (WrappingPolicy != Value)
2749   Записывает в WrappingPolicy значение Value
2750   Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
```

<a id="sym-1556853"></a>

## FTextLayout::SetTransformPolicy

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2754 · function

```
void FTextLayout::SetTransformPolicy(ETextTransformPolicy Value)
```

AST · строки 2754–2761

```
2756 Если (TransformPolicy != Value)
2758   Записывает в TransformPolicy значение Value
2759   Обновляет DirtyFlags операцией |= с ETextLayoutDirtyState::Layout
```

<a id="sym-1556854"></a>

## FTextLayout::SetDebugSourceInfo

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2763 · function

```
void FTextLayout::SetDebugSourceInfo(const TAttribute<FString> & InDebugSourceInfo)
```

AST · строки 2763–2769

```
2765 Записывает в DebugSourceInfo значение InDebugSourceInfo
2766 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2767   Вызывает DebugSourceInfo.Get(FString())
```

<a id="sym-1556855"></a>

## FTextLayout::GetSize

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2771 · function

```
FVector2D FTextLayout::GetSize() const
```

AST · строки 2771–2774

```
2773 Возвращает TextLayoutSize.GetDrawSize() * Inverse(Scale)
```

<a id="sym-1556856"></a>

## FTextLayout::GetViewSize

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2776 · function

```
FVector2D FTextLayout::GetViewSize() const
```

AST · строки 2776–2779

```
2778 Возвращает ViewSize
```

<a id="sym-1556857"></a>

## FTextLayout::GetDrawSize

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2781 · function

```
FVector2D FTextLayout::GetDrawSize() const
```

Возвращает результат TextLayoutSize.GetDrawSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2781–2784

```
2783 Возвращает TextLayoutSize.GetDrawSize()
```

<a id="sym-1556858"></a>

## FTextLayout::GetWrappedSize

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2786 · function

```
FVector2D FTextLayout::GetWrappedSize() const
```

AST · строки 2786–2789

```
2788 Возвращает TextLayoutSize.GetWrappedSize() * Inverse(Scale)
```

<a id="sym-1556859"></a>

## FTextLayout::GetWrappedDrawSize

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2791 · function

```
FVector2D FTextLayout::GetWrappedDrawSize() const
```

Возвращает результат TextLayoutSize.GetWrappedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2791–2794

```
2793 Возвращает TextLayoutSize.GetWrappedSize()
```

<a id="sym-1556860"></a>

## FTextLayout::~FTextLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2796 · function

```
FTextLayout::~FTextLayout()
```

AST · строки 2796–2799

```
2797 Пустое тело функции.
```

<a id="sym-1556861"></a>

## FTextLayout::FLineModel::FLineModel

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2801 · function

```
FTextLayout::FLineModel::FLineModel(const TSharedRef<FString> & InText)
```

Границы Ctags · строки 2801–2810

```
2809 Пустое тело функции.
```

<a id="sym-1556862"></a>

## FTextLayout::FRunModel::ClearCache

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2812 · function

```
void FTextLayout::FRunModel::ClearCache()
```

Границы Ctags · строки 2812–2816

```
2814 Вызывает MeasuredRanges.Empty()
2815 Вызывает MeasuredRangeSizes.Empty()
```

<a id="sym-1556863"></a>

## FTextLayout::FRunModel::AppendTextTo

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2818 · function

```
void FTextLayout::FRunModel::AppendTextTo(FString & Text) const
```

Передаёт управление Run->AppendTextTo с аргументами Text. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2818–2821

```
2820 Вызывает Run->AppendTextTo(Text)
```

<a id="sym-1556864"></a>

## FTextLayout::FRunModel::AppendTextTo

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2823 · function

```
void FTextLayout::FRunModel::AppendTextTo(FString & Text,const FTextRange & Range) const
```

Передаёт управление Run->AppendTextTo с аргументами Text, Range. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2823–2826

```
2825 Вызывает Run->AppendTextTo(Text, Range)
```

<a id="sym-1556865"></a>

## FTextLayout::FRunModel::CreateBlock

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2828 · function

```
TSharedRef<ILayoutBlock> FTextLayout::FRunModel::CreateBlock(const FBlockDefinition & BlockDefine,float InScale,const FLayoutBlockTextContext & InTextContext) const
```

Границы Ctags · строки 2828–2934

```
2830 Объявляет — const FTextRange& SizeRange = BlockDefine.ActualRange;
2832 Если ( MeasuredRanges.Num() == 0 )
2834   Объявляет — FTextRange RunRange = Run->GetTextRange();
2835   Возвращает Run->CreateBlock( BlockDefine.ActualRange.BeginIndex, BlockDefine.ActualRange.EndIndex, Run->Measure( SizeRange.BeginIndex, SizeRange.EndIndex, InScale, InTextContext ), InTextContext, BlockDefine.Renderer )
2838 Объявляет — int32 StartRangeIndex = 0;
2839 Объявляет — int32 EndRangeIndex = 0;
2841 Если ( MeasuredRanges.Num() > 16 )
2843   Если ( SizeRange.BeginIndex != 0 )
2845     Записывает в StartRangeIndex значение BinarySearchForBeginIndex( MeasuredRanges, SizeRange.BeginIndex )
2846     Вызывает check( StartRangeIndex != INDEX_NONE)
2849   Записывает в EndRangeIndex значение StartRangeIndex
2850   Если ( StartRangeIndex != MeasuredRanges.Num() - 1 )
2852     Записывает в EndRangeIndex значение BinarySearchForEndIndex( MeasuredRanges, StartRangeIndex, SizeRange.EndIndex )
2853     Вызывает check( EndRangeIndex != INDEX_NONE)
2856 Иначе
2858   Объявляет — const int32 MaxValidIndex = MeasuredRanges.Num() - 1;
2860   Если ( SizeRange.BeginIndex != 0 )
2862     Объявляет — bool FoundBeginIndexMatch = false;
2863     Цикл — for (; StartRangeIndex < MaxValidIndex; StartRangeIndex++)
2865       Записывает в FoundBeginIndexMatch значение MeasuredRanges[ StartRangeIndex ].BeginIndex >= SizeRange.BeginIndex
2866       Если ( FoundBeginIndexMatch )
2868         Выходит из ближайшего цикла или switch — break;
2871     Вызывает check( FoundBeginIndexMatch == true || StartRangeIndex == MaxValidIndex )
2874   Записывает в EndRangeIndex значение StartRangeIndex
2875   Если ( StartRangeIndex != MaxValidIndex )
2877     Объявляет — bool FoundEndIndexMatch = false;
2878     Цикл — for (; EndRangeIndex < MeasuredRanges.Num(); EndRangeIndex++)
2880       Записывает в FoundEndIndexMatch значение MeasuredRanges[ EndRangeIndex ].EndIndex >= SizeRange.EndIndex
2881       Если ( FoundEndIndexMatch )
2883         Выходит из ближайшего цикла или switch — break;
2886     Вызывает check( FoundEndIndexMatch == true || EndRangeIndex == MaxValidIndex )
2890 Объявляет — FVector2D BlockSize( ForceInitToZero );
2891 Если ( StartRangeIndex == EndRangeIndex )
2893   Если ( MeasuredRanges[ StartRangeIndex ].BeginIndex == SizeRange.BeginIndex && MeasuredRanges[ StartRangeIndex ].EndIndex == SizeRange.EndIndex )
2896     Обновляет BlockSize операцией += с FVector2D(MeasuredRangeSizes[StartRangeIndex])
2898   Иначе
2900     Обновляет BlockSize операцией += с Run->Measure( SizeRange.BeginIndex, SizeRange.EndIndex, InScale, InTextContext )
2903 Иначе
2905   Если ( MeasuredRanges[ StartRangeIndex ].BeginIndex == SizeRange.BeginIndex )
2907     Обновляет BlockSize операцией += с FVector2D(MeasuredRangeSizes[StartRangeIndex])
2909   Иначе
2911     Обновляет BlockSize операцией += с Run->Measure( SizeRange.BeginIndex, MeasuredRanges[ StartRangeIndex ].EndIndex, InScale, InTextContext )
2914   Цикл — for (int32 Index = StartRangeIndex + 1; Index < EndRangeIndex; Index++)
2916     Обновляет BlockSize.X операцией += с MeasuredRangeSizes[Index].X
2917     Записывает в BlockSize.Y значение FMath::Max(MeasuredRangeSizes[Index].Y, BlockSize.Y)
2920   Если ( MeasuredRanges[ EndRangeIndex ].EndIndex == SizeRange.EndIndex )
2922     Обновляет BlockSize.X операцией += с MeasuredRangeSizes[EndRangeIndex].X
2923     Записывает в BlockSize.Y значение FMath::Max(MeasuredRangeSizes[EndRangeIndex].Y, BlockSize.Y)
2925   Иначе
2927     Объявляет — FVector2D Size = Run->Measure( MeasuredRanges[ EndRangeIndex ].BeginIndex, SizeRange.EndIndex, InScale, InTextContext );
2928     Обновляет BlockSize.X операцией += с Size.X
2929     Записывает в BlockSize.Y значение FMath::Max( Size.Y, BlockSize.Y )
2933 Возвращает Run->CreateBlock( BlockDefine.ActualRange.BeginIndex, BlockDefine.ActualRange.EndIndex, BlockSize, InTextContext, BlockDefine.Renderer )
```

<a id="sym-1556866"></a>

## FTextLayout::FRunModel::BinarySearchForEndIndex

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2936 · function

```
int32 FTextLayout::FRunModel::BinarySearchForEndIndex(const TArray<FTextRange> & Ranges,int32 RangeBeginIndex,int32 EndIndex)
```

Границы Ctags · строки 2936–2959

```
2938 Объявляет — int32 Min = RangeBeginIndex;
2939 Объявляет — int32 Mid = 0;
2940 Объявляет — int32 Max = Ranges.Num() - 1;
2941 Цикл с условием — while (Max >= Min)
2943   Записывает в Mid значение Min + ((Max - Min) / 2)
2944   Если ( Ranges[Mid].EndIndex == EndIndex )
2946     Возвращает Mid
2948   Иначе
2948     Если ( Ranges[Mid].EndIndex < EndIndex )
2950       Записывает в Min значение Mid + 1
2952     Иначе
2954       Записывает в Max значение Mid - 1
2958 Возвращает Mid
```

<a id="sym-1556867"></a>

## FTextLayout::FRunModel::BinarySearchForBeginIndex

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2961 · function

```
int32 FTextLayout::FRunModel::BinarySearchForBeginIndex(const TArray<FTextRange> & Ranges,int32 BeginIndex)
```

Границы Ctags · строки 2961–2984

```
2963 Объявляет — int32 Min = 0;
2964 Объявляет — int32 Mid = 0;
2965 Объявляет — int32 Max = Ranges.Num() - 1;
2966 Цикл с условием — while (Max >= Min)
2968   Записывает в Mid значение Min + ((Max - Min) / 2)
2969   Если ( Ranges[Mid].BeginIndex == BeginIndex )
2971     Возвращает Mid
2973   Иначе
2973     Если ( Ranges[Mid].BeginIndex < BeginIndex )
2975       Записывает в Min значение Mid + 1
2977     Иначе
2979       Записывает в Max значение Mid - 1
2983 Возвращает Mid
```

<a id="sym-1556868"></a>

## FTextLayout::FRunModel::GetKerning

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2986 · function

```
int8 FTextLayout::FRunModel::GetKerning(int32 CurrentIndex,float InScale,const FRunTextContext & InTextContext)
```

Возвращает результат Run->GetKerning с аргументами CurrentIndex, InScale, InTextContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2986–2989

```
2988 Возвращает Run->GetKerning(CurrentIndex, InScale, InTextContext)
```

<a id="sym-1556869"></a>

## FTextLayout::FRunModel::Measure

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 2991 · function

```
FVector2D FTextLayout::FRunModel::Measure(int32 BeginIndex,int32 EndIndex,float InScale,const FRunTextContext & InTextContext)
```

Границы Ctags · строки 2991–2999

```
2993 Объявляет — FVector2D Size = Run->Measure(BeginIndex, EndIndex, InScale, InTextContext);
2995 Вызывает MeasuredRanges.Add( FTextRange( BeginIndex, EndIndex ) )
2996 Вызывает MeasuredRangeSizes.Add(Size)
2998 Возвращает Size
```

<a id="sym-1556870"></a>

## FTextLayout::FRunModel::GetMaxHeight

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 3001 · function

```
int16 FTextLayout::FRunModel::GetMaxHeight(float InScale) const
```

Возвращает результат Run->GetMaxHeight с аргументами InScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3001–3004

```
3003 Возвращает Run->GetMaxHeight(InScale)
```

<a id="sym-1556871"></a>

## FTextLayout::FRunModel::GetBaseLine

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 3006 · function

```
int16 FTextLayout::FRunModel::GetBaseLine(float InScale) const
```

Возвращает результат Run->GetBaseLine с аргументами InScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3006–3009

```
3008 Возвращает Run->GetBaseLine(InScale)
```

<a id="sym-1556872"></a>

## FTextLayout::FRunModel::GetTextRange

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 3011 · function

```
FTextRange FTextLayout::FRunModel::GetTextRange() const
```

Возвращает результат Run->GetTextRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3011–3014

```
3013 Возвращает Run->GetTextRange()
```

<a id="sym-1556873"></a>

## FTextLayout::FRunModel::SetTextRange

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 3016 · function

```
void FTextLayout::FRunModel::SetTextRange(const FTextRange & Value)
```

Передаёт управление Run->SetTextRange с аргументами  Value . Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 3016–3019

```
3018 Вызывает Run->SetTextRange( Value )
```

<a id="sym-1556874"></a>

## FTextLayout::FRunModel::EndLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 3021 · function

```
void FTextLayout::FRunModel::EndLayout()
```

Передаёт управление Run->EndLayout без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 3021–3024

```
3023 Вызывает Run->EndLayout()
```

<a id="sym-1556875"></a>

## FTextLayout::FRunModel::BeginLayout

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 3026 · function

```
void FTextLayout::FRunModel::BeginLayout()
```

Передаёт управление Run->BeginLayout без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 3026–3029

```
3028 Вызывает Run->BeginLayout()
```

<a id="sym-1556876"></a>

## FTextLayout::FRunModel::GetRun

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 3031 · function

```
TSharedRef<IRun> FTextLayout::FRunModel::GetRun() const
```

Границы Ctags · строки 3031–3034

```
3033 Возвращает Run
```

<a id="sym-1556877"></a>

## FTextLayout::FRunModel::FRunModel

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 3036 · function

```
FTextLayout::FRunModel::FRunModel(const TSharedRef<IRun> & InRun)
```

Передаёт управление SLATE_CROSS_THREAD_CHECK без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 3036–3040

```
3039 Вызывает SLATE_CROSS_THREAD_CHECK()
```

<a id="sym-1556878"></a>

## FTextLayout::FTextOffsetLocations::TextLocationToOffset

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 3042 · function

```
int32 FTextLayout::FTextOffsetLocations::TextLocationToOffset(const FTextLocation & InLocation) const
```

Границы Ctags · строки 3042–3051

```
3044 Объявляет — const int32 LineIndex = InLocation.GetLineIndex();
3045 Если (LineIndex >= 0 && LineIndex < OffsetData.Num())
3047   Объявляет — const FOffsetEntry& OffsetEntry = OffsetData[LineIndex];
3048   Возвращает OffsetEntry.FlatStringIndex + InLocation.GetOffset()
3050 Возвращает INDEX_NONE
```

<a id="sym-1556879"></a>

## FTextLayout::FTextOffsetLocations::OffsetToTextLocation

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 3053 · function

```
FTextLocation FTextLayout::FTextOffsetLocations::OffsetToTextLocation(const int32 InOffset) const
```

Границы Ctags · строки 3053–3066

```
3055 Цикл — for(int32 OffsetEntryIndex = 0; OffsetEntryIndex < OffsetData.Num(); ++OffsetEntryIndex)
3057   Объявляет — const FOffsetEntry& OffsetEntry = OffsetData[OffsetEntryIndex];
3058   Объявляет — const FTextRange FlatLineRange(OffsetEntry.FlatStringIndex, OffsetEntry.FlatStringIndex + OffsetEntry.DocumentLineLength);
3059   Если (FlatLineRange.InclusiveContains(InOffset))
3061     Объявляет — const int32 OffsetWithinLine = InOffset - OffsetEntry.FlatStringIndex;
3062     Возвращает FTextLocation(OffsetEntryIndex, OffsetWithinLine)
3065 Возвращает FTextLocation()
```

<a id="sym-1556880"></a>

## FTextLayout::FTextOffsetLocations::GetTextLength

Source/Runtime/Slate/Private/Framework/Text/TextLayout.cpp, строка 3068 · function

```
int32 FTextLayout::FTextOffsetLocations::GetTextLength() const
```

Границы Ctags · строки 3068–3076

```
3070 Если (OffsetData.Num())
3072   Объявляет — const FOffsetEntry& OffsetEntry = OffsetData.Last();
3073   Возвращает OffsetEntry.FlatStringIndex + OffsetEntry.DocumentLineLength
3075 Возвращает 0
```

<a id="sym-1556881"></a>

## DebugCandidateWidgets::GetDirectionToConsoleVariableMap

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 41 · function

```
TMap<EUINavigation,TAutoConsoleVariable<bool> * > & DebugCandidateWidgets::GetDirectionToConsoleVariableMap()
```

Границы Ctags · строки 41–51

```
43 Объявляет — static TMap<EUINavigation, TAutoConsoleVariable<bool>*> DirectionToCVar = { { EUINavigation::Left, &CVarDisplayCandidateWidgets_Left }, { EUINavigation::Right, &CVarDisplayCandidateWidgets_Right }, { EUINavigation::Up, &CVarDisplayCandidateWidgets_Up }, { EUINavigation::Down, &CVarDisplayCandidateWidgets_Down }, };
50 Возвращает DirectionToCVar
```

<a id="sym-1556882"></a>

## DebugCandidateWidgets::__anoncedf88880102

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 57 · function

```
DebugCandidateWidgets::__anoncedf88880102(const TArray<FString>& InArgs)
```

Лямбда AST · строки 57–67

```
56 Захват лямбды — []
58 Если (!InArgs.IsEmpty())
60   Объявляет — const bool bEnableAll = InArgs[0].ToBool();
62   Перебор — for (TPair<EUINavigation, TAutoConsoleVariable<bool>*>& DirectionToCVarPair : GetDirectionToConsoleVariableMap())
64     Вызывает DirectionToCVarPair.Value->AsVariable()->Set(bEnableAll, EConsoleVariableFlags::ECVF_SetByConsole)
```

<a id="sym-1556883"></a>

## DebugCandidateWidgets::ShouldDisplayCandidateWidgetsFor

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 69 · function

```
bool DebugCandidateWidgets::ShouldDisplayCandidateWidgetsFor(const EUINavigation InDirection)
```

AST · строки 69–73

```
71 Объявляет — const TAutoConsoleVariable<bool>* const * ConsoleObject = GetDirectionToConsoleVariableMap().Find(InDirection);
72 Возвращает ConsoleObject && (*ConsoleObject)->GetValueOnAnyThread()
```

<a id="sym-1556884"></a>

## DebugCandidateWidgets::ShouldDisplayAnyCandidateWidgets

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 75 · function

```
bool DebugCandidateWidgets::ShouldDisplayAnyCandidateWidgets()
```

AST · строки 75–86

```
77 Перебор — for (TPair<EUINavigation, TAutoConsoleVariable<bool>*>& DirectionToCVarPair : GetDirectionToConsoleVariableMap())
79   Если (DirectionToCVarPair.Value->GetValueOnAnyThread())
81     Возвращает true
85 Возвращает false
```

<a id="sym-1556885"></a>

## ArrowGeometryHelpers::GetOpposingDirection

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 99 · function

```
EUINavigation ArrowGeometryHelpers::GetOpposingDirection(const EUINavigation InNavDirection)
```

AST · строки 99–119

```
101 Если (InNavDirection == EUINavigation::Up)
103   Возвращает EUINavigation::Down
105 Иначе
105   Если (InNavDirection == EUINavigation::Down)
107     Возвращает EUINavigation::Up
109   Иначе
109     Если (InNavDirection == EUINavigation::Left)
111       Возвращает EUINavigation::Right
113     Иначе
113       Если (InNavDirection == EUINavigation::Right)
115         Возвращает EUINavigation::Left
118 Возвращает InNavDirection
```

<a id="sym-1556886"></a>

## ArrowGeometryHelpers::GetArrowCoordinatesForLine

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 121 · function

```
FVector2f ArrowGeometryHelpers::GetArrowCoordinatesForLine(const EUINavigation InNavDirection)
```

AST · строки 121–143

```
123 Объявляет — FVector2f Coordinates = FVector2f::ZeroVector;
125 Если (InNavDirection == EUINavigation::Up)
127   Записывает в Coordinates значение FVector2f(0.5f, 0.0f)
129 Иначе
129   Если (InNavDirection == EUINavigation::Down)
131     Записывает в Coordinates значение FVector2f(0.5f, 1.0f)
133   Иначе
133     Если (InNavDirection == EUINavigation::Left)
135       Записывает в Coordinates значение FVector2f(0.0f, 0.5f)
137     Иначе
137       Если (InNavDirection == EUINavigation::Right)
139         Записывает в Coordinates значение FVector2f(1.0f, 0.5f)
142 Возвращает Coordinates
```

<a id="sym-1556887"></a>

## ArrowGeometryHelpers::IsWidgetOutOfViewport

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 145 · function

```
bool ArrowGeometryHelpers::IsWidgetOutOfViewport(const FSlateUserNavigationData & InNavigationData,TSharedRef<const SWidget> InWidget)
```

AST · строки 145–158

```
147 Вызывает check(InNavigationData.CanPaint())
149 Объявляет — TSharedRef<SWidget> ViewportWidget = InNavigationData.ViewportWidget.ToSharedRef();
151 Объявляет — const FGeometry ViewportGeometry = ViewportWidget->GetPaintSpaceGeometry();
152 Объявляет — const FSlateRect ViewportRect = FSlateRect::FromPointAndExtent(ViewportGeometry.GetAbsolutePosition(), ViewportGeometry.GetAbsoluteSize());
154 Объявляет — const FGeometry WidgetGeometry = InWidget->GetPaintSpaceGeometry();
155 Объявляет — const FSlateRect WidgetRect = FSlateRect::FromPointAndExtent(WidgetGeometry.GetAbsolutePosition(), WidgetGeometry.GetAbsoluteSize());
157 Возвращает !FSlateRect::DoRectanglesIntersect(ViewportRect, WidgetRect)
```

<a id="sym-1556888"></a>

## ArrowGeometryHelpers::GetArrowGeometryForWidget_OnScreen

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 160 · function

```
FGeometry ArrowGeometryHelpers::GetArrowGeometryForWidget_OnScreen(const FSlateUserNavigationData & InNavigationData,const EUINavigation InNavDirection,const FGeometry & InWidgetGeometry)
```

AST · строки 160–205

```
162 Вызывает check(InNavigationData.CanPaint())
164 Объявляет — const FVector2f WidgetSize = InWidgetGeometry.GetAbsoluteSize();
165 Объявляет — const FVector2f DefaultArrowTextureSize = ArrowGeometryHelpers::ArrowBrushSize;
167 Объявляет — const bool bArrowsWiderThanWidget = WidgetSize.X - (4.0f * DefaultArrowTextureSize.X) <= 0.0f;
168 Объявляет — const bool bArrowsTallerThanWidget = WidgetSize.Y - (4.0f * DefaultArrowTextureSize.Y) <= 0.0f;
169 Объявляет — const bool bScaleDownArrows = bArrowsWiderThanWidget || bArrowsTallerThanWidget;
170 Объявляет — const float ScaledDownArrowSize = FMath::Min(WidgetSize.X, WidgetSize.Y) * 0.25f;
172 Объявляет — const FVector2f ArrowTextureSize = bScaleDownArrows ? FVector2f(ScaledDownArrowSize) : DefaultArrowTextureSize;
174 Объявляет — FVector2f ArrowPosition;
176 Если (InNavDirection == EUINavigation::Up)
178   Объявляет — const FVector2f TopCenter = InWidgetGeometry.GetAbsolutePositionAtCoordinates(FVector2f(0.5f, 0.0f));
179   Записывает в ArrowPosition значение TopCenter + FVector2f(ArrowTextureSize.X * -0.5f, 0.0f)
181 Иначе
181   Если (InNavDirection == EUINavigation::Down)
183     Объявляет — const FVector2f BottomCenter = InWidgetGeometry.GetAbsolutePositionAtCoordinates(FVector2f(0.5f, 1.0f));
184     Записывает в ArrowPosition значение BottomCenter + FVector2f(ArrowTextureSize.X * -0.5f, -1.0f * ArrowTextureSize.Y)
186   Иначе
186     Если (InNavDirection == EUINavigation::Left)
188       Объявляет — const FVector2f LeftMiddle = InWidgetGeometry.GetAbsolutePositionAtCoordinates(FVector2f(0.0f, 0.5f));
189       Записывает в ArrowPosition значение LeftMiddle + FVector2f(0.0f, ArrowTextureSize.Y * -0.5f)
191     Иначе
191       Если (InNavDirection == EUINavigation::Right)
193         Объявляет — const FVector2f RightMiddle = InWidgetGeometry.GetAbsolutePositionAtCoordinates(FVector2f(1.0f, 0.5f));
194         Записывает в ArrowPosition значение RightMiddle + FVector2f(-1.0f * ArrowTextureSize.X, ArrowTextureSize.Y * -0.5f)
196       Иначе
198         Записывает в ArrowPosition значение InWidgetGeometry.GetAbsolutePositionAtCoordinates(FVector2f(0.5f, 0.5f))
201 Объявляет — const FGeometry ViewportWidgetGeometry = InNavigationData.ViewportWidget->GetPaintSpaceGeometry();
202 Объявляет — const FVector2f ArrowPositionInViewport = ViewportWidgetGeometry.AbsoluteToLocal(ArrowPosition);
204 Возвращает ViewportWidgetGeometry.MakeChild(ArrowTextureSize, FSlateLayoutTransform(1.0f, ArrowPositionInViewport))
```

<a id="sym-1556889"></a>

## ArrowGeometryHelpers::GetArrowGeometryForWidget_OffScreen

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 207 · function

```
FGeometry ArrowGeometryHelpers::GetArrowGeometryForWidget_OffScreen(const FSlateUserNavigationData & InNavigationData,const EUINavigation InNavDirection,const FNavigationDebuggingStyle::EArrowType InArrowType,TSharedRef<const SWidget> InWidget)
```

AST · строки 207–258

```
209 Вызывает check(InNavigationData.CanPaint())
211 Объявляет — TSharedRef<SWindow> WindowWidget = InNavigationData.WindowWidget.ToSharedRef();
212 Объявляет — TSharedPtr<SWidget> ViewportWidget = InNavigationData.ViewportWidget.ToSharedRef();
214 Объявляет — const FGeometry ViewportWidgetGeometry = ViewportWidget->GetPaintSpaceGeometry();
215 Объявляет — const FGeometry WidgetGeometry = InWidget->GetPaintSpaceGeometry();
216 Объявляет — const FVector2f WidgetPosition = WidgetGeometry.GetAbsolutePosition();
218 Объявляет — const bool bIsFocusArrow = InArrowType == FNavigationDebuggingStyle::EArrowType::Focus;
219 Объявляет — const EUINavigation ArrowDirection = bIsFocusArrow ? InNavDirection : GetOpposingDirection(InNavDirection);
221 Объявляет — const FGeometry OnScreenArrowGeometry = GetArrowGeometryForWidget_OnScreen(InNavigationData, ArrowDirection, WidgetGeometry);
222 Объявляет — const FVector2f ArrowCenter = OnScreenArrowGeometry.GetAbsolutePositionAtCoordinates(FVector2f(0.5f, 0.5f));
224 Объявляет — const FVector2f ViewportTopLeft = ViewportWidgetGeometry.GetAbsolutePositionAtCoordinates(FVector2f(0.0f, 0.0f));
225 Объявляет — const FVector2f ViewportExtents = ViewportWidgetGeometry.GetAbsolutePositionAtCoordinates(FVector2f(1.0f, 1.0f));
226 Объявляет — const FVector2f ClampedWidgetPosition = FVector2f::Clamp(ArrowCenter, FVector2f(0.0f, 0.0f), ViewportExtents);
228 Объявляет — const FVector2f ArrowTextureSize = ArrowGeometryHelpers::ArrowBrushSize;
229 Объявляет — const FVector2f HalfArrowSize = (ArrowTextureSize * 0.5f);
231 Объявляет — FVector2f ArrowPositionForWidget = ClampedWidgetPosition - HalfArrowSize;
233 Объявляет — const bool bIsBelowViewport = WidgetPosition.Y > ViewportExtents.Y;
234 Если (bIsBelowViewport)
236   Обновляет ArrowPositionForWidget.Y операцией -= с HalfArrowSize.Y
239 Объявляет — const bool bIsAboveViewport = (WidgetPosition.Y + HalfArrowSize.Y) < ViewportTopLeft.Y;
240 Если (bIsAboveViewport)
242   Обновляет ArrowPositionForWidget.Y операцией += с HalfArrowSize.Y
245 Объявляет — const bool bIsRightViewport = (WidgetPosition.X + HalfArrowSize.X) > ViewportExtents.X;
246 Если (bIsRightViewport)
248   Обновляет ArrowPositionForWidget.X операцией -= с HalfArrowSize.X
251 Объявляет — const bool bIsLeftViewport = WidgetPosition.X < ViewportTopLeft.X;
252 Если (bIsLeftViewport)
254   Обновляет ArrowPositionForWidget.X операцией += с HalfArrowSize.X
257 Возвращает ViewportWidgetGeometry.MakeChild(ArrowTextureSize, FSlateLayoutTransform(1.0f, ViewportWidgetGeometry.AbsoluteToLocal(ArrowPositionForWidget)))
```

<a id="sym-1556890"></a>

## ArrowGeometryHelpers::DrawArrow

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 260 · function

```
void ArrowGeometryHelpers::DrawArrow(const FGeometry & InArrowGeometry,const FSlateBrush * InArrowBrush,float ColorAlpha,FSlateWindowElementList & OutDrawElements,int32 LayerId)
```

AST · строки 260–276

```
262 Объявляет — const FVector2f ArrowSize = InArrowGeometry.GetAbsoluteSize();
263 Объявляет — const bool bIsTooSmall = ArrowSize.X < MinimumArrowGeometrySizeToPaint || ArrowSize.Y < MinimumArrowGeometrySizeToPaint;
265 Если (!bIsTooSmall)
267   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, InArrowGeometry.ToPaintGeometry(), InArrowBrush, ESlateDrawEffect::None, FLinearColor::White.CopyWithNewOpacity(ColorAlpha) )
```

<a id="sym-1556891"></a>

## FNavigationDebuggingStyle::FNavigationDebuggingStyle

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 279 · function

```
FNavigationDebuggingStyle::FNavigationDebuggingStyle()
```

AST · строки 279–350

```
280 Инициализирует — : FSlateStyleSet(FName(TEXT("NavigationDebuggingStyle")))
282 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Slate") / TEXT("Icons")/ TEXT("Navigation"))
283 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate") / TEXT("Icons") / TEXT("Navigation"))
286 Объявляет — const FVector2f ArrowTextureSize = FVector2f(64.0f, 64.0f);
287 Объявляет — FSlateVectorImageBrush* Navigation_Focus_Left = new CORE_IMAGE_BRUSH_SVG("focus-arrow-left", ArrowTextureSize);
288 Объявляет — FSlateVectorImageBrush* Navigation_Focus_Right = new CORE_IMAGE_BRUSH_SVG("focus-arrow-right", ArrowTextureSize);
289 Объявляет — FSlateVectorImageBrush* Navigation_Focus_Up = new CORE_IMAGE_BRUSH_SVG("focus-arrow-up", ArrowTextureSize);
290 Объявляет — FSlateVectorImageBrush* Navigation_Focus_Down = new CORE_IMAGE_BRUSH_SVG("focus-arrow-down", ArrowTextureSize);
292 Объявляет — FSlateVectorImageBrush* Navigation_Candidate_Left = new CORE_IMAGE_BRUSH_SVG("candidate-arrow-left", ArrowTextureSize);
293 Объявляет — FSlateVectorImageBrush* Navigation_Candidate_Right = new CORE_IMAGE_BRUSH_SVG("candidate-arrow-right", ArrowTextureSize);
294 Объявляет — FSlateVectorImageBrush* Navigation_Candidate_Up = new CORE_IMAGE_BRUSH_SVG("candidate-arrow-up", ArrowTextureSize);
295 Объявляет — FSlateVectorImageBrush* Navigation_Candidate_Down = new CORE_IMAGE_BRUSH_SVG("candidate-arrow-down", ArrowTextureSize);
297 Объявляет — FSlateVectorImageBrush* Navigation_Target_Left = new CORE_IMAGE_BRUSH_SVG("target-arrow-left", ArrowTextureSize);
298 Объявляет — FSlateVectorImageBrush* Navigation_Target_Right = new CORE_IMAGE_BRUSH_SVG("target-arrow-right", ArrowTextureSize);
299 Объявляет — FSlateVectorImageBrush* Navigation_Target_Up = new CORE_IMAGE_BRUSH_SVG("target-arrow-up", ArrowTextureSize);
300 Объявляет — FSlateVectorImageBrush* Navigation_Target_Down = new CORE_IMAGE_BRUSH_SVG("target-arrow-down", ArrowTextureSize);
302 Записывает в NavigationArrowBrushes значение TMap<EUINavigation, TMap<EArrowType, const FSlateBrush*>>( { { EUINavigation::Up, TMap<EArrowType, const FSlateBrush*>( { { EArrowType::Focus, { Navigation_Focus_Up } }, { EArrowType::Candidate, { Navigation_Candidate_Up } }, { EArrowType::Target, { Navigation_Target_Up } }, }) }, { EUINavigation::Down, TMap<EArrowType, const FSlateBrush*>( { { EArrowType::Focus, { Navigation_Focus_Down } }, { EArrowType::Candidate, { Navigation_Candidate_Down } }, { EArrowType::Target, { Navigation_Target_Down } }, }) }, { EUINavigation::Left, TMap<EArrowType, const FSlateBrush*>( { { EArrowType::Focus, { Navigation_Focus_Left } }, { EArrowType::Candidate, { Navigation_Candidate_Left } }, { EArrowType::Target, { Navigation_Target_Left } }, }) }, { EUINavigation::Right, TMap<EArrowType, const FSlateBrush*>( { { EArrowType::Focus, { Navigation_Focus_Right } }, { EArrowType::Candidate, { Navigation_Candidate_Right } }, { EArrowType::Target, { Navigation_Target_Right } }, }) } })
334 Вызывает Set("Debug.Navigation.Focus.Left", Navigation_Focus_Left)
335 Вызывает Set("Debug.Navigation.Focus.Right", Navigation_Focus_Right)
336 Вызывает Set("Debug.Navigation.Focus.Up", Navigation_Focus_Up)
337 Вызывает Set("Debug.Navigation.Focus.Down", Navigation_Focus_Down)
339 Вызывает Set("Debug.Navigation.Candidate.Left", Navigation_Candidate_Left)
340 Вызывает Set("Debug.Navigation.Candidate.Right", Navigation_Candidate_Right)
341 Вызывает Set("Debug.Navigation.Candidate.Up", Navigation_Candidate_Up)
342 Вызывает Set("Debug.Navigation.Candidate.Down", Navigation_Candidate_Down)
344 Вызывает Set("Debug.Navigation.Target.Left", Navigation_Target_Left)
345 Вызывает Set("Debug.Navigation.Target.Right", Navigation_Target_Right)
346 Вызывает Set("Debug.Navigation.Target.Up", Navigation_Target_Up)
347 Вызывает Set("Debug.Navigation.Target.Down", Navigation_Target_Down)
349 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-1556892"></a>

## FNavigationDebuggingStyle::~FNavigationDebuggingStyle

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 352 · function

```
FNavigationDebuggingStyle::~FNavigationDebuggingStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-1556893"></a>

## FNavigationDebuggingStyle::GetFocusedWidgetColor

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 357 · function

```
FLinearColor FNavigationDebuggingStyle::GetFocusedWidgetColor() const
```

AST · строки 357–360

```
359 Возвращает FLinearColor::Green
```

<a id="sym-1556894"></a>

## FNavigationDebuggingStyle::GetTargetWidgetColor

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 362 · function

```
FLinearColor FNavigationDebuggingStyle::GetTargetWidgetColor() const
```

AST · строки 362–365

```
364 Возвращает FLinearColor::Red
```

<a id="sym-1556895"></a>

## FNavigationDebuggingStyle::GetArrowBrush

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 367 · function

```
const FSlateBrush * FNavigationDebuggingStyle::GetArrowBrush(const EUINavigation InNavigation,const EArrowType InArrow) const
```

AST · строки 367–372

```
369 Объявляет — const TMap<EArrowType, const FSlateBrush*>* FoundKeyOne = NavigationArrowBrushes.Find(InNavigation);
370 Объявляет — const FSlateBrush* const * FoundKeyTwo = FoundKeyOne ? FoundKeyOne->Find(InArrow) : nullptr;
371 Возвращает FoundKeyTwo ? *FoundKeyTwo : nullptr
```

<a id="sym-1556896"></a>

## FNavigationDebuggingStyle::Get

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 374 · function

```
FNavigationDebuggingStyle & FNavigationDebuggingStyle::Get()
```

Границы Ctags · строки 374–378

```
376 Объявляет — static FNavigationDebuggingStyle Instance;
377 Возвращает Instance
```

<a id="sym-1556897"></a>

## FSlateNavigationDebugger::Get

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 380 · function

```
FSlateNavigationDebugger & FSlateNavigationDebugger::Get()
```

Границы Ctags · строки 380–384

```
382 Объявляет — static FSlateNavigationDebugger Instance;
383 Возвращает Instance
```

<a id="sym-1556898"></a>

## FSlateUserNavigationData::CanPaint

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 386 · function

```
bool FSlateUserNavigationData::CanPaint() const
```

AST · строки 386–389

```
388 Возвращает FocusedWidgetPath->IsValid() && ViewportWidget.IsValid() && FocusedWidget.IsValid() && WindowWidget.IsValid()
```

<a id="sym-1556899"></a>

## FSlateUserNavigationData::FSlateUserNavigationData

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 391 · function

```
FSlateUserNavigationData::FSlateUserNavigationData(FSlateUser & InSlateUser)
```

AST · строки 391–408

```
392 Инициализирует — : FocusedWidgetPath(InSlateUser.GetFocusPath())
394 Если (FocusedWidgetPath->IsValid())
396   Записывает в WindowWidget значение FocusedWidgetPath->GetWindow()
397   Записывает в FocusedWidget значение FocusedWidgetPath->GetLastWidget()
399   Объявляет — TSharedPtr<ISlateViewport> ViewportInterface = WindowWidget.IsValid() ? WindowWidget->GetViewport() : nullptr;
400   Объявляет — TWeakPtr<SWidget> WeakViewportWidget = ViewportInterface.IsValid() ? ViewportInterface->GetWidget() : nullptr;
401   Записывает в ViewportWidget значение WeakViewportWidget.IsValid() ? WeakViewportWidget.Pin() : nullptr
404 Если (CanPaint())
406   Записывает в WindowGeometry значение WindowWidget->GetPaintSpaceGeometry()
```

<a id="sym-1556900"></a>

## FSlateNavigationDebugger::SetListenToHitTestGrid

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 410 · function

```
void FSlateNavigationDebugger::SetListenToHitTestGrid(const bool bBind,TArray<FHittestGrid::FDebuggingFindNextFocusableWidgetArgs> & InContainer,FDelegateHandle & InHandle) const
```

AST · строки 410–424

```
412 Если (bBind)
414   Записывает в InHandle значение FHittestGrid::OnFindNextFocusableWidgetExecuted.AddLambda( [&InContainer](const FHittestGrid* /*HittestGrid*/, const FHittestGrid::FDebuggingFindNextFocusableWidgetArgs& Info) { InContainer.Add(Info); })
420 Иначе
422   Вызывает FHittestGrid::OnFindNextFocusableWidgetExecuted.Remove(InHandle)
```

<a id="sym-1556901"></a>

## FSlateNavigationDebugger::SetListenToHitTestGrid::__anoncedf88880202

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 416 · function

```
FSlateNavigationDebugger::SetListenToHitTestGrid::__anoncedf88880202(const FHittestGrid* , const FHittestGrid::FDebuggingFindNextFocusableWidgetArgs& Info)
```

Лямбда AST · строки 416–418

```
415 Захват лямбды — [&InContainer]
417 Вызывает InContainer.Add(Info)
```

<a id="sym-1556902"></a>

## FSlateNavigationDebugger::SimulateNavigationDirection

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 426 · function

```
TMap<EUINavigation,TSharedRef<SWidget>> FSlateNavigationDebugger::SimulateNavigationDirection(const FSlateUserNavigationData & InNavigationData,const int32 SlateUserIndex) const
```

AST · строки 426–483

```
428 Вызывает check(InNavigationData.CanPaint())
430 Объявляет — TMap<EUINavigation, TSharedRef<SWidget>> ReturnValue;
432 Объявляет — const TSet<EUINavigation> DirectionsToDebug = TSet<EUINavigation> ({ EUINavigation::Left, EUINavigation::Right, EUINavigation::Up, EUINavigation::Down, });
440 Перебор — for (const EUINavigation& NavigationDirection : DirectionsToDebug)
442   Цикл — for (int32 WidgetIndex = InNavigationData.FocusedWidgetPath->Widgets.Num() - 1; WidgetIndex >= 0; --WidgetIndex)
444     Объявляет — FArrangedWidget& SomeWidgetGettingEvent = InNavigationData.FocusedWidgetPath->Widgets[WidgetIndex];
445     Если (SomeWidgetGettingEvent.Widget->IsEnabled())
447       Объявляет — const FNavigationReply FocusedNavigationReply = InNavigationData.FocusedWidget->OnNavigation(SomeWidgetGettingEvent.Geometry, NavigationDirection);
449       Если (FocusedNavigationReply.GetBoundaryRule() != EUINavigationRule::Escape || SomeWidgetGettingEvent.Widget == InNavigationData.WindowWidget || WidgetIndex == 0)
451         Объявляет — FSlateApplication::FNavigationResult NavigationResult = FSlateApplication::Get().CalculateDestinationWidget( InNavigationData.FocusedWidgetPath.Get(), FocusedNavigationReply, NavigationDirection, SlateUserIndex, SomeWidgetGettingEvent);
458         Объявляет — const bool bFoundKeyboardFocusableWidget = NavigationResult.DestinationWidget.IsValid() && NavigationResult.DestinationWidget->SupportsKeyboardFocus();
459         Если (bFoundKeyboardFocusableWidget)
461           Объявляет — bool bIsViewportWidgetChild = false;
462           Объявляет — TSharedRef<SWidget> ViewportWidgetRef = InNavigationData.ViewportWidget.ToSharedRef();
463           Объявляет — TSharedPtr<SWidget> WidgetTreeTraverse = NavigationResult.DestinationWidget.ToSharedRef();
465           Цикл с условием — while (WidgetTreeTraverse.IsValid() && !bIsViewportWidgetChild)
467             Записывает в bIsViewportWidgetChild значение WidgetTreeTraverse.IsValid() && WidgetTreeTraverse.ToSharedRef() == ViewportWidgetRef
468             Объявляет — TSharedPtr<SWidget> Parent = WidgetTreeTraverse.IsValid() ? WidgetTreeTraverse->GetParentWidget() : nullptr;
469             Записывает в WidgetTreeTraverse значение Parent
472           Если (bIsViewportWidgetChild)
474             Вызывает ReturnValue.Emplace(NavigationDirection, NavigationResult.DestinationWidget.ToSharedRef())
482 Возвращает ReturnValue
```

<a id="sym-1556903"></a>

## FSlateNavigationDebugger::PaintOnScreenWidgetArrow

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 485 · function

```
FGeometry FSlateNavigationDebugger::PaintOnScreenWidgetArrow(const FSlateUserNavigationData & InNavigationData,const EUINavigation InNavDirection,const FGeometry & InWidgetGeometry,const FNavigationDebuggingStyle::EArrowType InArrowType,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 485–499

```
487 Объявляет — const bool bIsFocusedWidget = InArrowType == FNavigationDebuggingStyle::EArrowType::Focus;
488 Объявляет — const EUINavigation DirectionForArrow = bIsFocusedWidget ? InNavDirection : ArrowGeometryHelpers::GetOpposingDirection(InNavDirection);
489 Объявляет — const FGeometry OnScreenWidgetArrowGeometry = ArrowGeometryHelpers::GetArrowGeometryForWidget_OnScreen(InNavigationData, DirectionForArrow, InWidgetGeometry);
491 Объявляет — const FSlateBrush* BrushToUse = FNavigationDebuggingStyle::Get().GetArrowBrush(InNavDirection, InArrowType);
492 Если (ensure(BrushToUse))
494   Объявляет — const float ColorAlpha = InArrowType == FNavigationDebuggingStyle::EArrowType::Candidate ? ArrowGeometryHelpers::CandidateColorAlpha : 1.0f;
495   Вызывает ArrowGeometryHelpers::DrawArrow(OnScreenWidgetArrowGeometry, BrushToUse, ColorAlpha, OutDrawElements, LayerId)
498 Возвращает OnScreenWidgetArrowGeometry
```

<a id="sym-1556904"></a>

## FSlateNavigationDebugger::PaintOffScreenWidgetArrow

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 501 · function

```
FGeometry FSlateNavigationDebugger::PaintOffScreenWidgetArrow(const FSlateUserNavigationData & InNavigationData,const EUINavigation InNavDirection,TSharedRef<const SWidget> InWidget,const FNavigationDebuggingStyle::EArrowType InArrowType,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 501–513

```
503 Объявляет — const FGeometry OffscreenArrowIndicator = ArrowGeometryHelpers::GetArrowGeometryForWidget_OffScreen(InNavigationData, InNavDirection, InArrowType, InWidget);
505 Объявляет — const FSlateBrush* BrushToUse = FNavigationDebuggingStyle::Get().GetArrowBrush(ArrowGeometryHelpers::GetOpposingDirection(InNavDirection), InArrowType);
506 Если (ensure(BrushToUse))
508   Объявляет — const float ColorAlpha = InArrowType == FNavigationDebuggingStyle::EArrowType::Candidate ? ArrowGeometryHelpers::CandidateColorAlpha : 1.0f;
509   Вызывает ArrowGeometryHelpers::DrawArrow(OffscreenArrowIndicator, BrushToUse, ColorAlpha, OutDrawElements, LayerId)
512 Возвращает OffscreenArrowIndicator
```

<a id="sym-1556905"></a>

## FSlateNavigationDebugger::PaintGeometryOutline

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 515 · function

```
void FSlateNavigationDebugger::PaintGeometryOutline(const FGeometry & InGeometry,const FLinearColor & InColor,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 515–526

```
517 Вызывает FSlateDrawElement::MakeGeometryOutline( OutDrawElements, LayerId, InGeometry.ToPaintGeometry(), InColor, ESlateDrawEffect::None, ArrowGeometryHelpers::bAntiAlias, ArrowGeometryHelpers::LineThickness )
```

<a id="sym-1556906"></a>

## FSlateNavigationDebugger::PaintDashedLine

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 528 · function

```
void FSlateNavigationDebugger::PaintDashedLine(const FSlateUserNavigationData & InNavigationData,TArray<FVector2f> && PointsToConnect,const FLinearColor & InColor,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 528–543

```
530 Вызывает check(InNavigationData.CanPaint())
532 Вызывает FSlateDrawElement::MakeDashedLines( OutDrawElements, LayerId, InNavigationData.WindowGeometry.ToPaintGeometry(), MoveTemp(PointsToConnect), ESlateDrawEffect::None, InColor, ArrowGeometryHelpers::LineThickness, ArrowGeometryHelpers::DashLineLength, 0.0f )
```

<a id="sym-1556907"></a>

## FSlateNavigationDebugger::PaintCandidateWidgets

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 545 · function

```
int32 FSlateNavigationDebugger::PaintCandidateWidgets(const FSlateUserNavigationData & InNavigationData,const TArray<FHittestGrid::FDebuggingFindNextFocusableWidgetArgs> & InCandidateWidgets,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 545–595

```
547 Если (DebugCandidateWidgets::ShouldDisplayAnyCandidateWidgets())
549   Вызывает check(InNavigationData.CanPaint())
551   Объявляет — TMap<TSharedRef<const SWidget>, TSet<EUINavigation>> HighlightedCandidateWidgets;
553   Перебор — for (const FHittestGrid::FDebuggingFindNextFocusableWidgetArgs& Info : InCandidateWidgets)
555     Перебор — for (const FHittestGrid::FDebuggingFindNextFocusableWidgetArgs::FWidgetResult& Result : Info.IntermediateResults)
557       Если (Result.Widget.IsValid())
559         Объявляет — TSharedRef<const SWidget> CandidateWidgetRef = Result.Widget.ToSharedRef();
561         Объявляет — const bool bNotCandidate = Result.Result.EqualTo(HittestGridDebuggingText::Valid);
563         Объявляет — const bool bDebuggingDirection = DebugCandidateWidgets::ShouldDisplayCandidateWidgetsFor(Info.Direction);
564         Объявляет — const bool bAlreadyOutlined = HighlightedCandidateWidgets.Contains(CandidateWidgetRef);
565         Объявляет — const bool bAlreadyPaintedArrow = bAlreadyOutlined && HighlightedCandidateWidgets[CandidateWidgetRef].Contains(Info.Direction);
567         Объявляет — const bool bDisplayCandidateWidget = bDebuggingDirection && !bNotCandidate && !bAlreadyPaintedArrow;
568         Если (bDisplayCandidateWidget)
570           Вызывает HighlightedCandidateWidgets.FindOrAdd(CandidateWidgetRef).Add(Info.Direction)
572           Объявляет — const FGeometry CandidateWidgetGeometry = CandidateWidgetRef->GetPaintSpaceGeometry();
573           Если (!bAlreadyOutlined)
575             Объявляет — const FLinearColor OutlineColor = FNavigationDebuggingStyle::Get().GetTargetWidgetColor().CopyWithNewOpacity(ArrowGeometryHelpers::CandidateColorAlpha);
576             Вызывает PaintGeometryOutline(CandidateWidgetGeometry, OutlineColor, OutDrawElements, ++LayerId)
579           Объявляет — const bool bOnScreen = !Result.Result.EqualTo(HittestGridDebuggingText::DoesNotIntersect);
580           Если (bOnScreen)
582             Вызывает PaintOnScreenWidgetArrow(InNavigationData, Info.Direction, CandidateWidgetGeometry, FNavigationDebuggingStyle::EArrowType::Candidate, OutDrawElements, ++LayerId)
584           Иначе
586             Вызывает PaintOffScreenWidgetArrow(InNavigationData, Info.Direction, CandidateWidgetRef, FNavigationDebuggingStyle::EArrowType::Candidate, OutDrawElements, ++LayerId)
594 Возвращает LayerId
```

<a id="sym-1556908"></a>

## FSlateNavigationDebugger::PaintFocusTargetArrowsAndLines

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 597 · function

```
int32 FSlateNavigationDebugger::PaintFocusTargetArrowsAndLines(const TPair<EUINavigation,TSharedRef<SWidget>> & FocusedToDestination,const FSlateUserNavigationData & InNavigationData,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 597–643

```
599 Вызывает check(InNavigationData.CanPaint())
602 Объявляет — FVector2f TargetWidgetArrowPosition;
604 Объявляет — const bool bTargetWidgetInViewport = !ArrowGeometryHelpers::IsWidgetOutOfViewport(InNavigationData, FocusedToDestination.Value);
605 Если (bTargetWidgetInViewport)
607   Объявляет — const FGeometry TargetWidgetGeometry = FocusedToDestination.Value->GetPaintSpaceGeometry();
608   Объявляет — const FGeometry TargetArrowGeometry = PaintOnScreenWidgetArrow(InNavigationData, FocusedToDestination.Key, TargetWidgetGeometry, FNavigationDebuggingStyle::EArrowType::Target, OutDrawElements, ++LayerId);
609   Записывает в TargetWidgetArrowPosition значение TargetArrowGeometry.GetAbsolutePositionAtCoordinates(ArrowGeometryHelpers::GetArrowCoordinatesForLine(ArrowGeometryHelpers::GetOpposingDirection(FocusedToDestination.Key)))
611 Иначе
613   Объявляет — const FGeometry TargetArrowGeometry = PaintOffScreenWidgetArrow(InNavigationData, FocusedToDestination.Key, FocusedToDestination.Value, FNavigationDebuggingStyle::EArrowType::Target, OutDrawElements, ++LayerId);
614   Записывает в TargetWidgetArrowPosition значение TargetArrowGeometry.GetAbsolutePositionAtCoordinates(ArrowGeometryHelpers::GetArrowCoordinatesForLine(ArrowGeometryHelpers::GetOpposingDirection(FocusedToDestination.Key)))
619 Объявляет — FVector2f FocusedWidgetArrowPosition;
621 Объявляет — const bool bFocusWidgetInViewport = !ArrowGeometryHelpers::IsWidgetOutOfViewport(InNavigationData, InNavigationData.FocusedWidget.ToSharedRef());
622 Если (bFocusWidgetInViewport)
624   Объявляет — const FGeometry FocusedWidgetGeometry = InNavigationData.FocusedWidget->GetPaintSpaceGeometry();
625   Объявляет — const FGeometry FocusArrowGeometry = PaintOnScreenWidgetArrow(InNavigationData, FocusedToDestination.Key, FocusedWidgetGeometry, FNavigationDebuggingStyle::EArrowType::Focus, OutDrawElements, ++LayerId);
626   Записывает в FocusedWidgetArrowPosition значение FocusArrowGeometry.GetAbsolutePositionAtCoordinates(ArrowGeometryHelpers::GetArrowCoordinatesForLine(FocusedToDestination.Key))
628 Иначе
630   Объявляет — const FGeometry FocusArrowGeometry = PaintOffScreenWidgetArrow(InNavigationData, FocusedToDestination.Key, InNavigationData.FocusedWidget.ToSharedRef(), FNavigationDebuggingStyle::EArrowType::Focus, OutDrawElements, ++LayerId);
631   Записывает в FocusedWidgetArrowPosition значение FocusArrowGeometry.GetAbsolutePositionAtCoordinates(ArrowGeometryHelpers::GetArrowCoordinatesForLine(FocusedToDestination.Key))
636 Объявляет — TArray<FVector2f> FocusToTargetPoints;
637 Вызывает FocusToTargetPoints.Add(FocusedWidgetArrowPosition)
638 Вызывает FocusToTargetPoints.Add(TargetWidgetArrowPosition)
640 Вызывает PaintDashedLine(InNavigationData, MoveTemp(FocusToTargetPoints), FNavigationDebuggingStyle::Get().GetFocusedWidgetColor(), OutDrawElements, ++LayerId)
642 Возвращает LayerId
```

<a id="sym-1556909"></a>

## FSlateNavigationDebugger::PaintForUser

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 645 · function

```
int32 FSlateNavigationDebugger::PaintForUser(FSlateUser & InSlateUser,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 645–681

```
647 Объявляет — const FSlateUserNavigationData NavigationData = FSlateUserNavigationData(InSlateUser);
649 Если (NavigationData.CanPaint())
651   Объявляет — FDelegateHandle HittestGridHandle;
652   Объявляет — TArray<FHittestGrid::FDebuggingFindNextFocusableWidgetArgs> HitTestGridInfo;
655   Вызывает SetListenToHitTestGrid(true, HitTestGridInfo, HittestGridHandle)
658   Объявляет — TMap<EUINavigation, TSharedRef<SWidget>> DirectionToDestinationWidget = SimulateNavigationDirection(NavigationData, InSlateUser.GetUserIndex());
661   Записывает в LayerId значение PaintCandidateWidgets(NavigationData, HitTestGridInfo, OutDrawElements, LayerId)
664   Вызывает PaintGeometryOutline(NavigationData.FocusedWidget->GetPaintSpaceGeometry(), FNavigationDebuggingStyle::Get().GetFocusedWidgetColor(), OutDrawElements, ++LayerId)
667   Перебор — for (const TPair<EUINavigation, TSharedRef<SWidget>>& DirectionToWidget : DirectionToDestinationWidget)
670     Вызывает PaintGeometryOutline(DirectionToWidget.Value->GetPaintSpaceGeometry(), FNavigationDebuggingStyle::Get().GetTargetWidgetColor(), OutDrawElements, ++LayerId)
673     Записывает в LayerId значение PaintFocusTargetArrowsAndLines(DirectionToWidget, NavigationData, OutDrawElements, LayerId)
677   Вызывает SetListenToHitTestGrid(false, HitTestGridInfo, HittestGridHandle)
680 Возвращает LayerId
```

<a id="sym-1556910"></a>

## FSlateNavigationDebugger::Paint

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 683 · function

```
int32 FSlateNavigationDebugger::Paint(FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 683–694

```
685 Если (GSlateNavigationDebugging)
687   Вызывает FSlateApplication::Get().ForEachUser([&OutDrawElements, &LayerId](FSlateUser& SlateUser) -> void { LayerId = FSlateNavigationDebugger::Get().PaintForUser(SlateUser, OutDrawElements, LayerId); })
693 Возвращает LayerId
```

<a id="sym-1556911"></a>

## FSlateNavigationDebugger::Paint::__anoncedf88880302

Source/Runtime/Slate/Private/Navigation/SlateNavigationDebugger.cpp, строка 688 · function

```
void FSlateNavigationDebugger::Paint::__anoncedf88880302(FSlateUser& SlateUser)
```

Лямбда AST · строки 688–690

```
687 Захват лямбды — [&OutDrawElements, &LayerId]
689 Записывает в LayerId значение FSlateNavigationDebugger::Get().PaintForUser(SlateUser, OutDrawElements, LayerId)
```

<a id="sym-1556912"></a>

## FSlateModule::StartupModule

Source/Runtime/Slate/Private/SlateModule.cpp, строка 14 · function

```
void FSlateModule::StartupModule()
```

AST · строки 14–20

```
16 Вызывает FAnimatedAttributeManager::Get().SetupTick()
17 Ветка препроцессора — #if PLATFORM_MAC
18   Вызывает FModuleManager::Get().LoadModule("MacMenu")
```

<a id="sym-1556913"></a>

## FSlateModule::ShutdownModule

Source/Runtime/Slate/Private/SlateModule.cpp, строка 22 · function

```
void FSlateModule::ShutdownModule()
```

AST · строки 22–28

```
24 Вызывает FAnimatedAttributeManager::Get().TeardownTick()
25 Ветка препроцессора — #if PLATFORM_MAC
26   Вызывает FModuleManager::Get().UnloadModule("MacMenu")
```

<a id="sym-1556914"></a>

## IMPLEMENT_MODULE

Source/Runtime/Slate/Private/SlateModule.cpp, строка 32 · prototype

```
IMPLEMENT_MODULE(FSlateModule,Slate)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1556915"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::Outside

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 26 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::Outside()
```

Возвращает результат FVector2D с аргументами -10.0, -10.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает FVector2D(-10.0, -10.0)
```

<a id="sym-1556916"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::OutsideTopRight

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 27 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::OutsideTopRight()
```

Возвращает результат FVector2D с аргументами WindowSize + 10.0, -10.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FVector2D(WindowSize + 10.0, -10.0)
```

<a id="sym-1556917"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::OutsideBottomLeft

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 28 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::OutsideBottomLeft()
```

Возвращает результат FVector2D с аргументами -10.0, WindowSize + 10.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает FVector2D(-10.0, WindowSize + 10.0)
```

<a id="sym-1556918"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::OutsideBottomRight

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 29 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::OutsideBottomRight()
```

Возвращает результат FVector2D с аргументами WindowSize + 10.0, WindowSize + 10.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FVector2D(WindowSize + 10.0, WindowSize + 10.0)
```

<a id="sym-1556919"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::OutsideTop

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 30 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::OutsideTop()
```

Возвращает результат FVector2D с аргументами WindowSize / 2.0, -10.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FVector2D(WindowSize / 2.0, -10.0)
```

<a id="sym-1556920"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::OutsideBottom

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 31 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::OutsideBottom()
```

Возвращает результат FVector2D с аргументами WindowSize / 2.0, WindowSize + 10.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает FVector2D(WindowSize / 2.0, WindowSize + 10.0)
```

<a id="sym-1556921"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::TopLeft

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 34 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::TopLeft()
```

Возвращает результат FVector2D с аргументами 2.0, 2.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FVector2D(2.0, 2.0)
```

<a id="sym-1556922"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::Top

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 35 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::Top()
```

Возвращает результат FVector2D с аргументами WindowSize / 2.0, 2.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FVector2D(WindowSize / 2.0, 2.0)
```

<a id="sym-1556923"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::TopRight

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 36 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::TopRight()
```

Возвращает результат FVector2D с аргументами WindowSize - 2.0, 2.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FVector2D(WindowSize - 2.0, 2.0)
```

<a id="sym-1556924"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::Left

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 37 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::Left()
```

Возвращает результат FVector2D с аргументами 2.0, WindowSize / 2.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает FVector2D(2.0, WindowSize / 2.0)
```

<a id="sym-1556925"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::Right

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 38 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::Right()
```

Возвращает результат FVector2D с аргументами WindowSize - 2.0, WindowSize / 2.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает FVector2D(WindowSize - 2.0, WindowSize / 2.0)
```

<a id="sym-1556926"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::BottomLeft

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 39 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::BottomLeft()
```

Возвращает результат FVector2D с аргументами 2.0, WindowSize - 2.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает FVector2D(2.0, WindowSize - 2.0)
```

<a id="sym-1556927"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::Bottom

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 40 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::Bottom()
```

Возвращает результат FVector2D с аргументами WindowSize / 2.0, WindowSize - 2.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает FVector2D(WindowSize / 2.0, WindowSize - 2.0)
```

<a id="sym-1556928"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::BottomRight

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 41 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::BottomRight()
```

Возвращает результат FVector2D с аргументами WindowSize - 2.0, WindowSize - 2.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает FVector2D(WindowSize - 2.0, WindowSize - 2.0)
```

<a id="sym-1556929"></a>

## UE::Slate::Test::__anoneee46b310111::FTestPositions::Center

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 44 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::FTestPositions::Center()
```

Возвращает результат FVector2D с аргументами WindowSize / 2.0, WindowSize / 2.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает FVector2D(WindowSize / 2.0, WindowSize / 2.0)
```

<a id="sym-1556930"></a>

## UE::Slate::Test::__anoneee46b310111::FMockGenericWindow::FMockGenericWindow

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 50 · function

```
UE::Slate::Test::__anoneee46b310111::FMockGenericWindow::FMockGenericWindow(EWindowMode::Type InMockWindowMode)
```

AST · строки 50–53

```
51 Инициализирует — : MockWindowMode(InMockWindowMode)
52 Пустое тело функции.
```

<a id="sym-1556931"></a>

## UE::Slate::Test::__anoneee46b310111::FMockGenericWindow::SetWindowMode

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 55 · function

```
void UE::Slate::Test::__anoneee46b310111::FMockGenericWindow::SetWindowMode(EWindowMode::Type InNewWindowMode)
```

Выполняет присваивание MockWindowMode из InNewWindowMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в MockWindowMode значение InNewWindowMode
```

<a id="sym-1556932"></a>

## UE::Slate::Test::__anoneee46b310111::FMockGenericWindow::GetWindowMode

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 60 · function

```
EWindowMode::Type UE::Slate::Test::__anoneee46b310111::FMockGenericWindow::GetWindowMode() const
```

AST · строки 60–63

```
62 Возвращает MockWindowMode
```

<a id="sym-1556933"></a>

## UE::Slate::Test::__anoneee46b310111::FMockGenericWindow::IsMaximized

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 65 · function

```
bool UE::Slate::Test::__anoneee46b310111::FMockGenericWindow::IsMaximized() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–68

```
67 Возвращает false
```

<a id="sym-1556934"></a>

## UE::Slate::Test::__anoneee46b310111::SZoneOverrideWidget::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 77 · function

```
UE::Slate::Test::__anoneee46b310111::SZoneOverrideWidget::SLATE_BEGIN_ARGS(SZoneOverrideWidget)
```

AST · строки 77–80

```
78 Инициализирует — : _ZoneOverride(EWindowZone::Unspecified)
79 Пустое тело функции.
```

<a id="sym-1556935"></a>

## UE::Slate::Test::__anoneee46b310111::SZoneOverrideWidget::SLATE_ARGUMENT

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 81 · function

```
UE::Slate::Test::__anoneee46b310111::SZoneOverrideWidget::SLATE_ARGUMENT(EWindowZone::Type,ZoneOverride)
```

Выполняет присваивание ZoneOverride из InArgs._ZoneOverride. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 81–87

```
86 Записывает в ZoneOverride значение InArgs._ZoneOverride
```

<a id="sym-1556936"></a>

## UE::Slate::Test::__anoneee46b310111::SZoneOverrideWidget::ComputeDesiredSize

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 89 · function

```
FVector2D UE::Slate::Test::__anoneee46b310111::SZoneOverrideWidget::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами WindowSize, WindowSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает FVector2D(WindowSize, WindowSize)
```

<a id="sym-1556937"></a>

## UE::Slate::Test::__anoneee46b310111::SZoneOverrideWidget::OnPaint

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 94 · function

```
int32 UE::Slate::Test::__anoneee46b310111::SZoneOverrideWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 94–104

```
103 Возвращает LayerId
```

<a id="sym-1556938"></a>

## UE::Slate::Test::__anoneee46b310111::SZoneOverrideWidget::GetWindowZoneOverride

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 106 · function

```
EWindowZone::Type UE::Slate::Test::__anoneee46b310111::SZoneOverrideWidget::GetWindowZoneOverride() const
```

AST · строки 106–109

```
108 Возвращает ZoneOverride
```

<a id="sym-1556939"></a>

## UE::Slate::Test::__anoneee46b310111::CreateTestWindow

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 115 · function

```
TSharedRef<SWindow> UE::Slate::Test::__anoneee46b310111::CreateTestWindow(bool bUseOSWindowBorder,ESizingRule SizingRule,EWindowMode::Type WindowMode=EWindowMode::Windowed)
```

AST · строки 115–130

```
120 Объявляет — TSharedRef<SWindow> Result = SNew(SWindow) .UseOSWindowBorder(bUseOSWindowBorder) .ClientSize(FVector2D(WindowSize, WindowSize)) .ScreenPosition(FVector2f(256, 256)) .CreateTitleBar(false) .SizingRule(SizingRule) .UserResizeBorder(FMargin(ResizeBorderSize)) .Tag("Test");
128 Вызывает Result->SetNativeWindow(MakeShared<FMockGenericWindow>(WindowMode))
129 Возвращает Result
```

<a id="sym-1556940"></a>

## UE::Slate::Test::__anoneee46b310111::CreateTestWindow_ZoneOverride

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 132 · function

```
TSharedRef<SWindow> UE::Slate::Test::__anoneee46b310111::CreateTestWindow_ZoneOverride(bool bUseOSWindowBorder,ESizingRule SizingRule,EWindowZone::Type ZoneOverride,TSharedPtr<SZoneOverrideWidget> & OutZoneWidget,EWindowMode::Type WindowMode=EWindowMode::Windowed)
```

AST · строки 132–156

```
139 Объявляет — TSharedRef<SZoneOverrideWidget> ZoneWidget = SNew(SZoneOverrideWidget) .ZoneOverride(ZoneOverride);
141 Записывает в OutZoneWidget значение ZoneWidget
143 Объявляет — TSharedRef<SWindow> Result = SNew(SWindow) .UseOSWindowBorder(bUseOSWindowBorder) .ClientSize(FVector2D(WindowSize, WindowSize)) .ScreenPosition(FVector2f(100, 100)) .CreateTitleBar(false) .SizingRule(SizingRule) .UserResizeBorder(FMargin(ResizeBorderSize)) .Tag("Test") [ ZoneWidget ];
154 Вызывает Result->SetNativeWindow(MakeShared<FMockGenericWindow>(WindowMode))
155 Возвращает Result
```

<a id="sym-1556941"></a>

## UE::Slate::Test::__anoneee46b310111::FCursorModeScope::FCursorModeScope

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 161 · function

```
UE::Slate::Test::__anoneee46b310111::FCursorModeScope::FCursorModeScope(FAutomationTestBase & Test)
```

AST · строки 161–166

```
163 Объявляет — TSharedPtr<ICursor> Cursor = FSlateApplicationBase::Get().GetPlatformCursor();
164 Записывает в OriginalType значение Cursor->GetType()
165 Вызывает Cursor->SetType(EMouseCursor::Default)
```

<a id="sym-1556942"></a>

## UE::Slate::Test::__anoneee46b310111::FCursorModeScope::~FCursorModeScope

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 168 · function

```
UE::Slate::Test::__anoneee46b310111::FCursorModeScope::~FCursorModeScope()
```

AST · строки 168–171

```
170 Вызывает FSlateApplicationBase::Get().GetPlatformCursor()->SetType(OriginalType)
```

<a id="sym-1556943"></a>

## UE::Slate::Test::FSWindowZoneNotInWindowTest::RunTest

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 186 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSWindowZoneNotInWindowTest,"Slate.Window.GetCurrentWindowZone.NotInWindow",SlateWindowZoneTestFlags)bool UE::Slate::Test::FSWindowZoneNotInWindowTest::RunTest(const FString & Parameters)
```

AST · строки 186–214

```
188 Объявляет — FCursorModeScope CursorModeScope(*this);
189 Перебор — for (ESizingRule SizingRule : { ESizingRule::UserSized, ESizingRule::FixedSize, ESizingRule::Autosized })
191   Объявляет — TSharedRef<SWindow> Window = CreateTestWindow(/*bUseOSWindowBorder*/ true, SizingRule);
192   Перебор — for (const FVector2D& OutsidePos : { FTestPositions::Outside(), FTestPositions::OutsideTopRight(), FTestPositions::OutsideBottomLeft(), FTestPositions::OutsideBottomRight(), FTestPositions::OutsideTop(), FTestPositions::OutsideBottom(), })
201     Объявляет — constexpr const ANSICHAR* SizingRuleNames[] = { "UserSized", "FixedSize", "Autosized" };
203     Объявляет — const EWindowZone::Type ActualZone = Window->GetCurrentWindowZone(OutsidePos);
204     Вызывает TestEqual<int32>( FString::Printf(TEXT("%S at (%.0f,%.0f)"), SizingRuleNames[static_cast<int32>(SizingRule)], OutsidePos.X, OutsidePos.Y), ActualZone, EWindowZone::NotInWindow)
210   Вызывает FSlateApplication::Get().DestroyWindowImmediately(Window)
213 Возвращает true
```

<a id="sym-1556944"></a>

## UE::Slate::Test::FSWindowZoneWindowedFullscreenTest::RunTest

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 222 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSWindowZoneWindowedFullscreenTest,"Slate.Window.GetCurrentWindowZone.WindowedFullscreen",SlateWindowZoneTestFlags)bool UE::Slate::Test::FSWindowZoneWindowedFullscreenTest::RunTest(const FString & Parameters)
```

AST · строки 222–275

```
224 Объявляет — FCursorModeScope CursorModeScope(*this);
225 Перебор — for (bool bOsWindowBorder : { false, true })
229   Объявляет — TSharedRef<SWindow> Window = CreateTestWindow(bOsWindowBorder, ESizingRule::UserSized, EWindowMode::WindowedFullscreen);
231   Перебор — for (const FVector2D& Pos : { FTestPositions::TopLeft(), FTestPositions::Top(), FTestPositions::TopRight(), FTestPositions::Left(), FTestPositions::Center(), FTestPositions::Right(), FTestPositions::BottomLeft(), FTestPositions::Bottom(), FTestPositions::BottomRight(), })
243     Объявляет — const EWindowZone::Type ActualZone = Window->GetCurrentWindowZone(Pos);
244     Вызывает TestEqual<int32>( FString::Printf(TEXT("WindowedFullscreen %S at (%.0f,%.0f)"), bOsWindowBorder ? "with OS window border" : "without OS window border", Pos.X, Pos.Y), ActualZone, EWindowZone::ClientArea)
252   Вызывает FSlateApplication::Get().DestroyWindowImmediately(Window)
257   Объявляет — TSharedPtr<SZoneOverrideWidget> ZoneWidget;
258   Объявляет — TSharedRef<SWindow> Window = CreateTestWindow_ZoneOverride( bOsWindowBorder, ESizingRule::UserSized, EWindowZone::TitleBar, ZoneWidget, EWindowMode::WindowedFullscreen);
261   Вызывает FSlateApplication::Get().ForceRedrawWindow(Window)
263   Объявляет — const EWindowZone::Type ActualZone = Window->GetCurrentWindowZone(FTestPositions::Center());
264   Вызывает TestEqual<int32>( FString::Printf(TEXT("%S WindowedFullscreen respects widget override"), bOsWindowBorder ? "with OS window border" : "without OS window border"), ActualZone, EWindowZone::TitleBar)
270   Вызывает FSlateApplication::Get().DestroyWindowImmediately(Window)
274 Возвращает true
```

<a id="sym-1556945"></a>

## UE::Slate::Test::FSWindowZoneNonResizableTest::RunTest

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 285 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSWindowZoneNonResizableTest,"Slate.Window.GetCurrentWindowZone.NonResizable",SlateWindowZoneTestFlags)bool UE::Slate::Test::FSWindowZoneNonResizableTest::RunTest(const FString & Parameters)
```

AST · строки 285–345

```
287 Объявляет — FCursorModeScope CursorModeScope(*this);
288 Перебор — for (ESizingRule SizingRule : { ESizingRule::FixedSize, ESizingRule::Autosized })
292   Объявляет — TSharedRef<SWindow> Window = CreateTestWindow(/*bUseOSWindowBorder*/ true, SizingRule);
294   Перебор — for (const FVector2D& EdgePos : { FTestPositions::TopLeft(), FTestPositions::Top(), FTestPositions::TopRight(), FTestPositions::Left(), FTestPositions::Right(), FTestPositions::BottomLeft(), FTestPositions::Bottom(), FTestPositions::BottomRight(), })
305     Объявляет — const EWindowZone::Type ActualZone = Window->GetCurrentWindowZone(EdgePos);
306     Вызывает TestEqual<int32>( FString::Printf(TEXT("%S edge at (%.0f,%.0f)"), SizingRule == ESizingRule::FixedSize ? "FixedSize" : "Autosized", EdgePos.X, EdgePos.Y), ActualZone, EWindowZone::ClientArea)
314   Вызывает TestEqual<int32>( FString::Printf(TEXT("%S center"), SizingRule == ESizingRule::FixedSize ? "FixedSize" : "Autosized"), Window->GetCurrentWindowZone(FTestPositions::Center()), EWindowZone::ClientArea)
319   Вызывает FSlateApplication::Get().DestroyWindowImmediately(Window)
324   Объявляет — TSharedPtr<SZoneOverrideWidget> ZoneWidget;
325   Объявляет — TSharedRef<SWindow> Window = CreateTestWindow_ZoneOverride( /*bUseOSWindowBorder*/ true, SizingRule, EWindowZone::TitleBar, ZoneWidget);
331   Вызывает FSlateApplication::Get().ForceRedrawWindow(Window)
333   Объявляет — const EWindowZone::Type ActualZone = Window->GetCurrentWindowZone(FTestPositions::Center());
334   Вызывает TestEqual<int32>( FString::Printf(TEXT("%S respects TitleBar widget override"), SizingRule == ESizingRule::FixedSize ? "FixedSize" : "Autosized"), ActualZone, EWindowZone::TitleBar)
340   Вызывает FSlateApplication::Get().DestroyWindowImmediately(Window)
344 Возвращает true
```

<a id="sym-1556946"></a>

## UE::Slate::Test::FSWindowZoneUserSizedBordersTest::RunTest

Source/Runtime/Slate/Private/Test/SWindowZoneTest.cpp, строка 353 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSWindowZoneUserSizedBordersTest,"Slate.Window.GetCurrentWindowZone.UserSizedBorders",SlateWindowZoneTestFlags)bool UE::Slate::Test::FSWindowZoneUserSizedBordersTest::RunTest(const FString & Parameters)
```

AST · строки 353–384

```
355 Объявляет — FCursorModeScope CursorModeScope(*this);
356 Объявляет — struct FZoneTestCase { FVector2D Position; EWindowZone::Type ExpectedZone; const ANSICHAR* Name; } TestCases[] = { { FTestPositions::TopLeft(), EWindowZone::TopLeftBorder, "TopLeftBorder" }, { FTestPositions::Top(), EWindowZone::TopBorder, "TopBorder" }, { FTestPositions::TopRight(), EWindowZone::TopRightBorder, "TopRightBorder" }, { FTestPositions::Left(), EWindowZone::LeftBorder, "LeftBorder" }, { FTestPositions::Center(), EWindowZone::ClientArea, "ClientArea" }, { FTestPositions::Right(), EWindowZone::RightBorder, "RightBorder" }, { FTestPositions::BottomLeft(), EWindowZone::BottomLeftBorder, "BottomLeftBorder" }, { FTestPositions::Bottom(), EWindowZone::BottomBorder, "BottomBorder" }, { FTestPositions::BottomRight(), EWindowZone::BottomRightBorder, "BottomRightBorder" }, };
373 Объявляет — TSharedRef<SWindow> Window = CreateTestWindow(/*bUseOSWindowBorder*/ true, ESizingRule::UserSized);
375 Перебор — for (const FZoneTestCase& TestCase : TestCases)
377   Объявляет — const EWindowZone::Type ActualZone = Window->GetCurrentWindowZone(TestCase.Position);
378   Вызывает TestEqual<int32>(FString::Printf(TEXT("UserSized: %S"), TestCase.Name), ActualZone, TestCase.ExpectedZone)
381 Вызывает FSlateApplication::Get().DestroyWindowImmediately(Window)
383 Возвращает true
```

<a id="sym-1556947"></a>

## __anon6a5313490111::FMockForegroundWindow::FMockForegroundWindow

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 40 · function

```
__anon6a5313490111::FMockForegroundWindow::FMockForegroundWindow()
```

AST · строки 40–68

```
43 Записывает в Definition значение MakeShareable(new FGenericWindowDefinition())
44 Записывает в Definition->Type значение EWindowType::Normal
45 Записывает в Definition->XDesiredPositionOnScreen значение 0.0f
46 Записывает в Definition->YDesiredPositionOnScreen значение 0.0f
47 Записывает в Definition->WidthDesiredOnScreen значение 100.0f
48 Записывает в Definition->HeightDesiredOnScreen значение 100.0f
49 Записывает в Definition->TransparencySupport значение EWindowTransparency::None
50 Записывает в Definition->HasOSWindowBorder значение false
51 Записывает в Definition->AppearsInTaskbar значение false
52 Записывает в Definition->IsTopmostWindow значение false
53 Записывает в Definition->AcceptsInput значение true
54 Записывает в Definition->ActivationPolicy значение EWindowActivationPolicy::Always
55 Записывает в Definition->FocusWhenFirstShown значение true
56 Записывает в Definition->HasCloseButton значение false
57 Записывает в Definition->SupportsMinimize значение false
58 Записывает в Definition->SupportsMaximize значение false
59 Записывает в Definition->IsModalWindow значение false
60 Записывает в Definition->IsRegularWindow значение true
61 Записывает в Definition->HasSizingFrame значение false
62 Записывает в Definition->SizeWillChangeOften значение false
63 Записывает в Definition->ShouldPreserveAspectRatio значение false
64 Записывает в Definition->ExpectedMaxWidth значение 0
65 Записывает в Definition->ExpectedMaxHeight значение 0
66 Записывает в Definition->Opacity значение 1.0f
67 Записывает в Definition->CornerRadius значение 0
```

<a id="sym-1556948"></a>

## __anon6a5313490111::FMockForegroundWindow::IsForegroundWindow

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 70 · function

```
bool __anon6a5313490111::FMockForegroundWindow::IsForegroundWindow() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–73

```
72 Возвращает true
```

<a id="sym-1556949"></a>

## __anon6a5313490111::FMockForegroundWindow::GetDPIScaleFactor

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 75 · function

```
float __anon6a5313490111::FMockForegroundWindow::GetDPIScaleFactor() const
```

AST · строки 75–78

```
77 Возвращает 1.0f
```

<a id="sym-1556950"></a>

## __anon6a5313490111::FMockForegroundWindow::IsDefinitionValid

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 80 · function

```
bool __anon6a5313490111::FMockForegroundWindow::IsDefinitionValid() const
```

Возвращает результат Definition.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Definition.IsValid()
```

<a id="sym-1556951"></a>

## __anon6a5313490111::FMockForegroundWindow::GetDefinition

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 85 · function

```
const FGenericWindowDefinition & __anon6a5313490111::FMockForegroundWindow::GetDefinition() const
```

Границы Ctags · строки 85–88

```
87 Возвращает *Definition
```

<a id="sym-1556952"></a>

## __anon6a5313490111::FMockCursorForLockTest::FMockCursorForLockTest

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 97 · prototype

```
__anon6a5313490111::FMockCursorForLockTest::FMockCursorForLockTest()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1556953"></a>

## __anon6a5313490111::FMockCursorForLockTest::GetPosition

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 100 · function

```
FVector2D __anon6a5313490111::FMockCursorForLockTest::GetPosition() const
```

AST · строки 100–103

```
102 Возвращает CursorPosition
```

<a id="sym-1556954"></a>

## __anon6a5313490111::FMockCursorForLockTest::SetPosition

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 104 · function

```
void __anon6a5313490111::FMockCursorForLockTest::SetPosition(const int32 X,const int32 Y)
```

AST · строки 104–107

```
106 Записывает в CursorPosition значение FVector2D(X, Y)
```

<a id="sym-1556955"></a>

## __anon6a5313490111::FMockCursorForLockTest::SetType

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 108 · function

```
void __anon6a5313490111::FMockCursorForLockTest::SetType(const EMouseCursor::Type InNewCursor)
```

Выполняет присваивание CurrentType из InNewCursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в CurrentType значение InNewCursor
```

<a id="sym-1556956"></a>

## __anon6a5313490111::FMockCursorForLockTest::GetType

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 112 · function

```
EMouseCursor::Type __anon6a5313490111::FMockCursorForLockTest::GetType() const
```

AST · строки 112–115

```
114 Возвращает CurrentType
```

<a id="sym-1556957"></a>

## __anon6a5313490111::FMockCursorForLockTest::GetSize

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 116 · function

```
void __anon6a5313490111::FMockCursorForLockTest::GetSize(int32 & Width,int32 & Height) const
```

AST · строки 116–119

```
118 Записывает в Width значение 16
118 Записывает в Height значение 16
```

<a id="sym-1556958"></a>

## __anon6a5313490111::FMockCursorForLockTest::Show

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 120 · function

```
void __anon6a5313490111::FMockCursorForLockTest::Show(bool bShow)
```

Выполняет присваивание bIsVisible из bShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–123

```
122 Записывает в bIsVisible значение bShow
```

<a id="sym-1556959"></a>

## __anon6a5313490111::FMockCursorForLockTest::Lock

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 125 · function

```
void __anon6a5313490111::FMockCursorForLockTest::Lock(const RECT * const Bounds)
```

AST · строки 125–137

```
127 Записывает в bLockWasCalled значение true
128 Если (Bounds)
130   Записывает в bHasCapturedBounds значение true
131   Записывает в CapturedBounds значение *Bounds
133 Иначе
135   Записывает в bHasCapturedBounds значение false
```

<a id="sym-1556960"></a>

## __anon6a5313490111::FMockCursorForLockTest::SetTypeShape

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 139 · function

```
void __anon6a5313490111::FMockCursorForLockTest::SetTypeShape(EMouseCursor::Type InCursorType,void * CursorHandle)
```

AST · строки 139–141

```
140 Пустое тело функции.
```

<a id="sym-1556961"></a>

## __anon6a5313490111::FMockCursorForLockTest::Reset

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 144 · function

```
void __anon6a5313490111::FMockCursorForLockTest::Reset()
```

AST · строки 144–149

```
146 Записывает в bLockWasCalled значение false
147 Записывает в bHasCapturedBounds значение false
148 Записывает в CapturedBounds значение {}
```

<a id="sym-1556962"></a>

## __anon6a5313490111::STestWidgetWithKnownSize::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 166 · function

```
__anon6a5313490111::STestWidgetWithKnownSize::SLATE_BEGIN_ARGS(STestWidgetWithKnownSize)
```

AST · строки 166–169

```
167 Инициализирует — : _DesiredWidth(100.0f) , _DesiredHeight(100.0f)
169 Пустое тело функции.
```

<a id="sym-1556963"></a>

## __anon6a5313490111::STestWidgetWithKnownSize::SLATE_ARGUMENT

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 170 · function

```
__anon6a5313490111::STestWidgetWithKnownSize::SLATE_ARGUMENT(float,DesiredWidth)
```

Границы Ctags · строки 170–178

```
176 Записывает в DesiredWidth значение InArgs._DesiredWidth
177 Записывает в DesiredHeight значение InArgs._DesiredHeight
```

<a id="sym-1556964"></a>

## __anon6a5313490111::STestWidgetWithKnownSize::ComputeDesiredSize

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 180 · function

```
FVector2D __anon6a5313490111::STestWidgetWithKnownSize::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами DesiredWidth, DesiredHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает FVector2D(DesiredWidth, DesiredHeight)
```

<a id="sym-1556965"></a>

## __anon6a5313490111::STestWidgetWithKnownSize::OnPaint

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 185 · function

```
int32 __anon6a5313490111::STestWidgetWithKnownSize::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 185–190

```
189 Возвращает LayerId
```

<a id="sym-1556966"></a>

## __anon6a5313490111::SFractionalOffsetBox::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 204 · function

```
__anon6a5313490111::SFractionalOffsetBox::SLATE_BEGIN_ARGS(SFractionalOffsetBox)
```

AST · строки 204–207

```
205 Инициализирует — : _OffsetX(0.0f) , _OffsetY(0.0f)
207 Пустое тело функции.
```

<a id="sym-1556967"></a>

## __anon6a5313490111::SFractionalOffsetBox::SLATE_ARGUMENT

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 208 · function

```
__anon6a5313490111::SFractionalOffsetBox::SLATE_ARGUMENT(float,OffsetX)
```

Границы Ctags · строки 208–218

```
217 Пустое тело функции.
```

<a id="sym-1556968"></a>

## __anon6a5313490111::SFractionalOffsetBox::Construct

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 220 · function

```
void __anon6a5313490111::SFractionalOffsetBox::Construct(const FArguments & InArgs)
```

AST · строки 220–229

```
222 Записывает в OffsetX значение InArgs._OffsetX
223 Записывает в OffsetY значение InArgs._OffsetY
225 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1556969"></a>

## __anon6a5313490111::SFractionalOffsetBox::OnArrangeChildren

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 231 · function

```
void __anon6a5313490111::SFractionalOffsetBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 231–244

```
233 Если (ChildSlot.GetWidget()->GetVisibility() != EVisibility::Collapsed)
235   Объявляет — const FVector2D ChildDesiredSize = ChildSlot.GetWidget()->GetDesiredSize();
236   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( ChildSlot.GetWidget(), FVector2D(OffsetX, OffsetY), ChildDesiredSize ) )
```

<a id="sym-1556970"></a>

## __anon6a5313490111::SFractionalOffsetBox::GetChildren

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 246 · function

```
FChildren * __anon6a5313490111::SFractionalOffsetBox::GetChildren()
```

Применяет унарный оператор & к ChildSlot и возвращает результат.

AST · строки 246–249

```
248 Возвращает &ChildSlot
```

<a id="sym-1556971"></a>

## __anon6a5313490111::SFractionalOffsetBox::ComputeDesiredSize

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 251 · function

```
FVector2D __anon6a5313490111::SFractionalOffsetBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 251–255

```
253 Объявляет — const FVector2D ChildDesiredSize = ChildSlot.GetWidget()->GetDesiredSize();
254 Возвращает FVector2D(OffsetX + ChildDesiredSize.X, OffsetY + ChildDesiredSize.Y)
```

<a id="sym-1556972"></a>

## __anon6a5313490111::TestCursorLockRounding

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 291 · function

```
bool __anon6a5313490111::TestCursorLockRounding(FAutomationTestBase * Test,bool bUseOSWindowBorder,const FCursorLockTestCase & TestCase,const ANSICHAR * WindowDescription)
```

AST · строки 291–418

```
297 Если (!FSlateApplication::IsInitialized())
299   Вызывает Test->AddError(TEXT("FSlateApplication is not initialized"))
300   Возвращает false
304 Объявляет — const float ClientWidth = TestCase.OffsetX + TestCase.WidgetWidth;
305 Объявляет — const float ClientHeight = TestCase.OffsetY + TestCase.WidgetHeight;
308 Объявляет — TSharedRef<STestWidgetWithKnownSize> TestWidget = SNew(STestWidgetWithKnownSize) .DesiredWidth(TestCase.WidgetWidth) .DesiredHeight(TestCase.WidgetHeight);
313 Объявляет — TSharedRef<SFractionalOffsetBox> OffsetBox = SNew(SFractionalOffsetBox) .OffsetX(TestCase.OffsetX) .OffsetY(TestCase.OffsetY) [ TestWidget ];
321 Объявляет — TSharedRef<SWindow> TestWindow = SNew(SWindow) .UseOSWindowBorder(bUseOSWindowBorder) .ClientSize(FVector2f(FMath::CeilToFloat(ClientWidth), FMath::CeilToFloat(ClientHeight))) .ScreenPosition(FVector2f(WindowOriginX, WindowOriginY)) .AutoCenter(EAutoCenter::None) .CreateTitleBar(false) .SizingRule(ESizingRule::FixedSize) .SupportsMaximize(false) .SupportsMinimize(false) .HasCloseButton(false) [ OffsetBox ];
334 Объявляет — TSharedRef<FMockForegroundWindow> MockWindow = MakeShared<FMockForegroundWindow>();
335 Вызывает TestWindow->SetNativeWindow(MockWindow)
337 Вызывает FSlateApplication::Get().ForceRedrawWindow(TestWindow)
339 Объявляет — TSharedRef<FMockCursorForLockTest> MockCursor = MakeShared<FMockCursorForLockTest>();
340 Объявляет — TSharedPtr<FSlateUser> CursorUser = FSlateApplication::Get().GetCursorUser();
341 Если (!CursorUser.IsValid())
343   Вызывает Test->AddError(FString::Printf(TEXT("%S %S: Could not get cursor user"), WindowDescription, TestCase.Description))
344   Вызывает FSlateApplication::Get().DestroyWindowImmediately(TestWindow)
345   Возвращает false
349 Объявляет — bool bWasFastWidgetPathEnabled = GSlateFastWidgetPath;
350 Записывает в GSlateFastWidgetPath значение true
353 Объявляет — TSharedPtr<ICursor> OriginalCursor = CursorUser->GetCursor();
355 Вызывает CursorUser->OverrideCursor(MockCursor)
356 Вызывает CursorUser->LockCursor(TestWidget)
358 Объявляет — bool bTestPassed = true;
360 Если (!MockCursor->bLockWasCalled)
362   Вызывает Test->AddError(FString::Printf(TEXT("%S %S: Cursor Lock() was not called"), WindowDescription, TestCase.Description))
363   Записывает в bTestPassed значение false
365 Иначе
365   Если (!MockCursor->bHasCapturedBounds)
367     Вызывает Test->AddError(FString::Printf(TEXT("%S %S: Cursor Lock() was called with null bounds"), WindowDescription, TestCase.Description))
368     Записывает в bTestPassed значение false
370   Иначе
372     Объявляет — const RECT& CapturedRect = MockCursor->CapturedBounds;
374     Объявляет — const FDeprecateVector2DResult ClientLocation = OffsetBox->GetCachedGeometry().GetAbsolutePosition();
375     Объявляет — const float InputLeft = ClientLocation.X + TestCase.OffsetX;
376     Объявляет — const float InputTop = ClientLocation.Y + TestCase.OffsetY;
377     Объявляет — const float InputRight = InputLeft + TestCase.WidgetWidth;
378     Объявляет — const float InputBottom = InputTop + TestCase.WidgetHeight;
379     Объявляет — int32 OffsetExpectedLeft = ClientLocation.X + TestCase.ExpectedLeft;
380     Объявляет — int32 OffsetExpectedTop = ClientLocation.Y + TestCase.ExpectedTop;
381     Объявляет — int32 OffsetExpectedRight = ClientLocation.X + TestCase.ExpectedRight;
382     Объявляет — int32 OffsetExpectedBottom = ClientLocation.Y + TestCase.ExpectedBottom;
385     Если (CapturedRect.left != OffsetExpectedLeft)
387       Вызывает Test->AddError(FString::Printf(TEXT("%S %S: Clip rect left mismatch. Expected %i, got %i (input: %.1f)"), WindowDescription, TestCase.Description, OffsetExpectedLeft, CapturedRect.left, InputLeft))
389       Записывает в bTestPassed значение false
391     Если (CapturedRect.top != OffsetExpectedTop)
393       Вызывает Test->AddError(FString::Printf(TEXT("%S %S: Clip rect top mismatch. Expected %i, got %i (input: %.1f)"), WindowDescription, TestCase.Description, OffsetExpectedTop, CapturedRect.top, InputTop))
395       Записывает в bTestPassed значение false
397     Если (CapturedRect.right != OffsetExpectedRight)
399       Вызывает Test->AddError(FString::Printf(TEXT("%S %S: Clip rect right mismatch. Expected %i, got %i (input: %.1f)"), WindowDescription, TestCase.Description, OffsetExpectedRight, CapturedRect.right, InputRight))
401       Записывает в bTestPassed значение false
403     Если (CapturedRect.bottom != OffsetExpectedBottom)
405       Вызывает Test->AddError(FString::Printf(TEXT("%S %S: Clip rect bottom mismatch. Expected %i, got %i (input: %.1f)"), WindowDescription, TestCase.Description, OffsetExpectedBottom, CapturedRect.bottom, InputBottom))
407       Записывает в bTestPassed значение false
412 Вызывает CursorUser->UnlockCursor()
413 Вызывает CursorUser->OverrideCursor(OriginalCursor)
414 Записывает в GSlateFastWidgetPath значение bWasFastWidgetPathEnabled
415 Вызывает FSlateApplication::Get().DestroyWindowImmediately(TestWindow)
417 Возвращает bTestPassed
```

<a id="sym-1556973"></a>

## __anon6a5313490111::RunCursorLockRoundingTestsForWindowConfig

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 423 · function

```
bool __anon6a5313490111::RunCursorLockRoundingTestsForWindowConfig(FAutomationTestBase * Test,bool bUseOSWindowBorder,const ANSICHAR * WindowDescription)
```

AST · строки 423–481

```
441 Объявляет — const TArray<FCursorLockTestCase> TestCases = { // Fully integral case - should remain unchanged // Bounds: (100, 100, 200, 200) { 0.0f, 0.0f, 100.0f, 100.0f, 0, 0, 100, 100, "Integral bounds" }, // Left=.4, Top=.4 (OffsetX=0.4, OffsetY=0.4) { 0.4f, 0.4f, 100.0f, 100.0f, 1, 1, 100, 100, "L.4 T.4 R.4 B.4" }, { 0.4f, 0.4f, 100.0f, 100.2f, 1, 1, 100, 100, "L.4 T.4 R.4 B.6" }, { 0.4f, 0.4f, 100.2f, 100.0f, 1, 1, 100, 100, "L.4 T.4 R.6 B.4" }, { 0.4f, 0.4f, 100.2f, 100.2f, 1, 1, 100, 100, "L.4 T.4 R.6 B.6" }, // Left=.4, Top=.6 (OffsetX=0.4, OffsetY=0.6) { 0.4f, 0.6f, 99.8f, 99.8f, 1, 1, 100, 100, "L.4 T.6 R.4 B.4" }, { 0.4f, 0.6f, 99.8f, 100.0f, 1, 1, 100, 100, "L.4 T.6 R.4 B.6" }, { 0.4f, 0.6f, 100.0f, 99.8f, 1, 1, 100, 100, "L.4 T.6 R.6 B.4" }, { 0.4f, 0.6f, 100.0f, 100.0f, 1, 1, 100, 100, "L.4 T.6 R.6 B.6" }, // Left=.6, Top=.4 (OffsetX=0.6, OffsetY=0.4) { 0.6f, 0.4f, 99.8f, 99.8f, 1, 1, 100, 100, "L.6 T.4 R.4 B.4" }, { 0.6f, 0.4f, 99.8f, 100.0f, 1, 1, 100, 100, "L.6 T.4 R.4 B.6" }, { 0.6f, 0.4f, 100.0f, 99.8f, 1, 1, 100, 100, "L.6 T.4 R.6 B.4" }, { 0.6f, 0.4f, 100.0f, 100.0f, 1, 1, 100, 100, "L.6 T.4 R.6 B.6" }, // Left=.6, Top=.6 (OffsetX=0.6, OffsetY=0.6) { 0.6f, 0.6f, 99.8f, 99.8f, 1, 1, 100, 100, "L.6 T.6 R.4 B.4" }, { 0.6f, 0.6f, 99.8f, 100.0f, 1, 1, 100, 100, "L.6 T.6 R.4 B.6" }, { 0.6f, 0.6f, 100.0f, 99.8f, 1, 1, 100, 100, "L.6 T.6 R.6 B.4" }, { 0.6f, 0.6f, 100.0f, 100.0f, 1, 1, 100, 100, "L.6 T.6 R.6 B.6" }, };
471 Объявляет — bool bAllPassed = true;
472 Перебор — for (const FCursorLockTestCase& TestCase : TestCases)
474   Если (!TestCursorLockRounding(Test, bUseOSWindowBorder, TestCase, WindowDescription))
476     Записывает в bAllPassed значение false
480 Возвращает bAllPassed
```

<a id="sym-1556974"></a>

## UE::Slate::Test::FSlateUserCursorLockBorderlessTest::RunTest

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 492 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSlateUserCursorLockBorderlessTest,"Slate.User.CursorLock.Borderless",SlateUserCursorLockTestFlags)bool UE::Slate::Test::FSlateUserCursorLockBorderlessTest::RunTest(const FString & Parameters)
```

Возвращает результат RunCursorLockRoundingTestsForWindowConfig с аргументами this, /*bUseOSWindowBorder*/ false, "Borderless". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает RunCursorLockRoundingTestsForWindowConfig(this, /*bUseOSWindowBorder*/ false, "Borderless")
```

<a id="sym-1556975"></a>

## UE::Slate::Test::FSlateUserCursorLockBorderedTest::RunTest

Source/Runtime/Slate/Private/Test/SlateUserCursorLockTest.cpp, строка 499 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSlateUserCursorLockBorderedTest,"Slate.User.CursorLock.Bordered",SlateUserCursorLockTestFlags)bool UE::Slate::Test::FSlateUserCursorLockBorderedTest::RunTest(const FString & Parameters)
```

Возвращает результат RunCursorLockRoundingTestsForWindowConfig с аргументами this, /*bUseOSWindowBorder*/ true, "Bordered". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает RunCursorLockRoundingTestsForWindowConfig(this, /*bUseOSWindowBorder*/ true, "Bordered")
```

<a id="sym-1556976"></a>

## FSlateAccessibleButton::Activate

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 13 · function

```
void FSlateAccessibleButton::Activate()
```

AST · строки 13–19

```
15 Если (Widget.IsValid())
17   Вызывает StaticCastSharedPtr<SButton>(Widget.Pin())->ExecuteOnClick()
```

<a id="sym-1556977"></a>

## FSlateAccessibleCheckBox::Activate

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 21 · function

```
void FSlateAccessibleCheckBox::Activate()
```

AST · строки 21–27

```
23 Если (Widget.IsValid())
25   Вызывает StaticCastSharedPtr<SCheckBox>(Widget.Pin())->ToggleCheckedState()
```

<a id="sym-1556978"></a>

## FSlateAccessibleCheckBox::IsCheckable

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 29 · function

```
bool FSlateAccessibleCheckBox::IsCheckable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–31

```
30 Возвращает true
```

<a id="sym-1556979"></a>

## FSlateAccessibleCheckBox::GetCheckedState

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 33 · function

```
bool FSlateAccessibleCheckBox::GetCheckedState() const
```

AST · строки 33–40

```
35 Если (Widget.IsValid())
37   Возвращает StaticCastSharedPtr<SCheckBox>(Widget.Pin())->IsChecked()
39 Возвращает false
```

<a id="sym-1556980"></a>

## FSlateAccessibleCheckBox::GetValue

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 42 · function

```
FString FSlateAccessibleCheckBox::GetValue() const
```

AST · строки 42–46

```
44 Объявляет — bool bChecked = GetCheckedState();
45 Возвращает FString::FromInt(bChecked ? 1 : 0)
```

<a id="sym-1556981"></a>

## FSlateAccessibleCheckBox::GetValueAsVariant

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 48 · function

```
FVariant FSlateAccessibleCheckBox::GetValueAsVariant() const
```

AST · строки 48–52

```
50 Объявляет — bool bChecked = GetCheckedState();
51 Возвращает FVariant(bChecked)
```

<a id="sym-1556982"></a>

## FSlateAccessibleEditableText::GetText

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 54 · function

```
const FString & FSlateAccessibleEditableText::GetText() const
```

Границы Ctags · строки 54–62

```
56 Если (Widget.IsValid())
58   Возвращает StaticCastSharedPtr<SEditableText>(Widget.Pin())->GetText().ToString()
60 Объявляет — static FString EmptyString;
61 Возвращает EmptyString
```

<a id="sym-1556983"></a>

## FSlateAccessibleEditableText::IsPassword

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 64 · function

```
bool FSlateAccessibleEditableText::IsPassword() const
```

AST · строки 64–71

```
66 Если (Widget.IsValid())
68   Возвращает StaticCastSharedPtr<SEditableText>(Widget.Pin())->IsTextPassword()
70 Возвращает true
```

<a id="sym-1556984"></a>

## FSlateAccessibleEditableText::IsReadOnly

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 73 · function

```
bool FSlateAccessibleEditableText::IsReadOnly() const
```

AST · строки 73–80

```
75 Если (Widget.IsValid())
77   Возвращает StaticCastSharedPtr<SEditableText>(Widget.Pin())->IsTextReadOnly()
79 Возвращает true
```

<a id="sym-1556985"></a>

## FSlateAccessibleEditableText::GetValue

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 82 · function

```
FString FSlateAccessibleEditableText::GetValue() const
```

Возвращает результат GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает GetText()
```

<a id="sym-1556986"></a>

## FSlateAccessibleEditableText::GetValueAsVariant

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 87 · function

```
FVariant FSlateAccessibleEditableText::GetValueAsVariant() const
```

AST · строки 87–90

```
89 Возвращает FVariant(GetText())
```

<a id="sym-1556987"></a>

## FSlateAccessibleEditableText::SetValue

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 92 · function

```
void FSlateAccessibleEditableText::SetValue(const FString & Value)
```

AST · строки 92–98

```
94 Если (Widget.IsValid())
96   Вызывает StaticCastSharedPtr<SEditableText>(Widget.Pin())->SetText(FText::FromString(Value))
```

<a id="sym-1556988"></a>

## FSlateAccessibleEditableTextBox::GetText

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 100 · function

```
const FString & FSlateAccessibleEditableTextBox::GetText() const
```

Границы Ctags · строки 100–108

```
102 Если (Widget.IsValid())
104   Возвращает StaticCastSharedPtr<SEditableTextBox>(Widget.Pin())->GetText().ToString()
106 Объявляет — static FString EmptyString;
107 Возвращает EmptyString
```

<a id="sym-1556989"></a>

## FSlateAccessibleEditableTextBox::IsPassword

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 110 · function

```
bool FSlateAccessibleEditableTextBox::IsPassword() const
```

AST · строки 110–117

```
112 Если (Widget.IsValid())
114   Возвращает StaticCastSharedPtr<SEditableTextBox>(Widget.Pin())->IsPassword()
116 Возвращает true
```

<a id="sym-1556990"></a>

## FSlateAccessibleEditableTextBox::IsReadOnly

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 119 · function

```
bool FSlateAccessibleEditableTextBox::IsReadOnly() const
```

AST · строки 119–126

```
121 Если (Widget.IsValid())
123   Возвращает StaticCastSharedPtr<SEditableTextBox>(Widget.Pin())->IsReadOnly()
125 Возвращает true
```

<a id="sym-1556991"></a>

## FSlateAccessibleEditableTextBox::GetValue

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 128 · function

```
FString FSlateAccessibleEditableTextBox::GetValue() const
```

Возвращает результат GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает GetText()
```

<a id="sym-1556992"></a>

## FSlateAccessibleEditableTextBox::GetValueAsVariant

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 133 · function

```
FVariant FSlateAccessibleEditableTextBox::GetValueAsVariant() const
```

AST · строки 133–136

```
135 Возвращает FVariant(GetText())
```

<a id="sym-1556993"></a>

## FSlateAccessibleEditableTextBox::SetValue

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 138 · function

```
void FSlateAccessibleEditableTextBox::SetValue(const FString & Value)
```

AST · строки 138–144

```
140 Если (Widget.IsValid())
142   Вызывает StaticCastSharedPtr<SEditableTextBox>(Widget.Pin())->SetText(FText::FromString(Value))
```

<a id="sym-1556994"></a>

## FSlateAccessibleSlider::IsReadOnly

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 146 · function

```
bool FSlateAccessibleSlider::IsReadOnly() const
```

AST · строки 146–153

```
148 Если (Widget.IsValid())
150   Возвращает !Widget.Pin()->IsEnabled() || !Widget.Pin()->IsInteractable()
152 Возвращает true
```

<a id="sym-1556995"></a>

## FSlateAccessibleSlider::GetStepSize

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 155 · function

```
float FSlateAccessibleSlider::GetStepSize() const
```

AST · строки 155–162

```
157 Если (Widget.IsValid())
159   Возвращает StaticCastSharedPtr<SSlider>(Widget.Pin())->GetStepSize()
161 Возвращает 0.0f
```

<a id="sym-1556996"></a>

## FSlateAccessibleSlider::GetMaximum

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 164 · function

```
float FSlateAccessibleSlider::GetMaximum() const
```

AST · строки 164–171

```
166 Если (Widget.IsValid())
168   Возвращает StaticCastSharedPtr<SSlider>(Widget.Pin())->GetMaxValue()
170 Возвращает 1.0f
```

<a id="sym-1556997"></a>

## FSlateAccessibleSlider::GetMinimum

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 173 · function

```
float FSlateAccessibleSlider::GetMinimum() const
```

AST · строки 173–180

```
175 Если (Widget.IsValid())
177   Возвращает StaticCastSharedPtr<SSlider>(Widget.Pin())->GetMinValue()
179 Возвращает 0.0f
```

<a id="sym-1556998"></a>

## FSlateAccessibleSlider::GetValue

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 182 · function

```
FString FSlateAccessibleSlider::GetValue() const
```

AST · строки 182–189

```
184 Если (Widget.IsValid())
186   Возвращает FString::SanitizeFloat(StaticCastSharedPtr<SSlider>(Widget.Pin())->GetValue())
188 Возвращает FString::SanitizeFloat(0.0f)
```

<a id="sym-1556999"></a>

## FSlateAccessibleSlider::GetValueAsVariant

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 191 · function

```
FVariant FSlateAccessibleSlider::GetValueAsVariant() const
```

AST · строки 191–198

```
193 Если (Widget.IsValid())
195   Возвращает FVariant(StaticCastSharedPtr<SSlider>(Widget.Pin())->GetValue())
197 Возвращает FVariant()
```

<a id="sym-1557000"></a>

## FSlateAccessibleSlider::SetValue

Source/Runtime/Slate/Private/Widgets/Accessibility/SlateAccessibleWidgets.cpp, строка 200 · function

```
void FSlateAccessibleSlider::SetValue(const FString & Value)
```

AST · строки 200–206

```
202 Если (Widget.IsValid())
204   Вызывает StaticCastSharedPtr<SSlider>(Widget.Pin())->SetValue(FCString::Atof(*Value))
```

