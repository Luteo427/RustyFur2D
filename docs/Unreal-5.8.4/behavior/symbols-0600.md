# Записи 599001–600000

[По модулям](README.md) · [Предыдущий том](symbols-0599.md) · [Следующий том](symbols-0601.md)

<a id="sym-599001"></a>

## ULoadGuardSlot::SetVerticalAlignment

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 272 · function

```
void ULoadGuardSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

AST · строки 272–279

```
274 Записывает в VerticalAlignment значение InVerticalAlignment
275 Если (LoadGuard.IsValid())
277   Вызывает LoadGuard.Pin()->GetContentBorder()->SetVAlign(InVerticalAlignment)
```

<a id="sym-599002"></a>

## UCommonLoadGuard::UCommonLoadGuard

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 285 · function

```
UCommonLoadGuard::UCommonLoadGuard(const FObjectInitializer & Initializer)
```

AST · строки 285–295

```
286 Инициализирует — : Super(Initializer) , ThrobberAlignment(EHorizontalAlignment::HAlign_Center) , LoadingText(NSLOCTEXT("LoadGuard", "Loading", "Loading..."))
290 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
293 Записывает в LoadingBackgroundBrush.DrawAs значение ESlateBrushDrawType::NoDrawType
294 Записывает в LoadingThrobberBrush.DrawAs значение ESlateBrushDrawType::NoDrawType
```

<a id="sym-599003"></a>

## UCommonLoadGuard::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 297 · function

```
void UCommonLoadGuard::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 297–302

```
299 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
301 Вызывает MyLoadGuard.Reset()
```

<a id="sym-599004"></a>

## UCommonLoadGuard::SetLoadingText

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 304 · function

```
void UCommonLoadGuard::SetLoadingText(const FText & InLoadingText)
```

AST · строки 304–311

```
306 Записывает в LoadingText значение InLoadingText
307 Если (MyLoadGuard.IsValid())
309   Вызывает MyLoadGuard->SetGuardText(LoadingText)
```

<a id="sym-599005"></a>

## UCommonLoadGuard::SetIsLoading

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 313 · function

```
void UCommonLoadGuard::SetIsLoading(bool bInIsLoading)
```

AST · строки 313–319

```
315 Если (MyLoadGuard.IsValid())
317   Вызывает MyLoadGuard->SetForceShowSpinner(bInIsLoading)
```

<a id="sym-599006"></a>

## UCommonLoadGuard::IsLoading

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 321 · function

```
bool UCommonLoadGuard::IsLoading() const
```

AST · строки 321–324

```
323 Возвращает MyLoadGuard.IsValid() && MyLoadGuard->IsLoading()
```

<a id="sym-599007"></a>

## UCommonLoadGuard::BP_GuardAndLoadAsset

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 326 · function

```
void UCommonLoadGuard::BP_GuardAndLoadAsset(const TSoftObjectPtr<UObject> & InLazyAsset,const FOnAssetLoaded & OnAssetLoaded)
```

AST · строки 326–333

```
328 Вызывает GuardAndLoadAsset<UObject>(InLazyAsset, [OnAssetLoaded] (UObject* Asset) { OnAssetLoaded.ExecuteIfBound(Asset); })
```

<a id="sym-599008"></a>

## UCommonLoadGuard::BP_GuardAndLoadAsset::__anon9212bf0c0202

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 330 · function

```
UCommonLoadGuard::BP_GuardAndLoadAsset::__anon9212bf0c0202(UObject* Asset)
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — [OnAssetLoaded]
331 Вызывает OnAssetLoaded.ExecuteIfBound(Asset)
```

<a id="sym-599009"></a>

## UCommonLoadGuard::Serialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 335 · function

```
void UCommonLoadGuard::Serialize(FArchive & Ar)
```

AST · строки 335–339

```
337 Вызывает Super::Serialize(Ar)
338 Вызывает Ar.UsingCustomVersion(ECommonUIObjectVersion::Guid)
```

<a id="sym-599010"></a>

## UCommonLoadGuard::PostLoad

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 341 · function

```
void UCommonLoadGuard::PostLoad()
```

AST · строки 341–377

```
343 Вызывает Super::PostLoad()
345 Если (GetLinkerCustomVersion(ECommonUIObjectVersion::Guid) < ECommonUIObjectVersion::CreatedLoadGuardSlot)
348   Если (UPanelSlot* PanelSlot = GetContentSlot())
350     Объявляет — ULoadGuardSlot* LoadGuardSlot = NewObject<ULoadGuardSlot>(this);
351     Записывает в LoadGuardSlot->Content значение PanelSlot->Content
352     Записывает в LoadGuardSlot->Content->Slot значение LoadGuardSlot
353     Записывает в LoadGuardSlot->Parent значение this
356     Если (USizeBoxSlot* AsSizeBoxSlot = Cast<USizeBoxSlot>(PanelSlot))
358       Вызывает LoadGuardSlot->SetPadding(AsSizeBoxSlot->GetPadding())
359       Вызывает LoadGuardSlot->SetHorizontalAlignment(AsSizeBoxSlot->GetHorizontalAlignment())
360       Вызывает LoadGuardSlot->SetVerticalAlignment(AsSizeBoxSlot->GetVerticalAlignment())
362     Записывает в Slots[0] значение LoadGuardSlot
366 Ветка препроцессора — #if WITH_EDITOR
368   Если (!TextStyle && !bStyleNoLongerNeedsConversion && !IsRunningDedicatedServer())
370     Объявляет — UCommonUIEditorSettings& Settings = ICommonUIModule::GetEditorSettings();
371     Вызывает Settings.ConditionalPostLoad()
372     Записывает в TextStyle значение Settings.GetTemplateTextStyle()
375   Записывает в bStyleNoLongerNeedsConversion значение true
```

<a id="sym-599011"></a>

## UCommonLoadGuard::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 379 · function

```
TSharedRef<SWidget> UCommonLoadGuard::RebuildWidget()
```

AST · строки 379–395

```
381 Записывает в MyLoadGuard значение SNew(SLoadGuard) .GuardText(LoadingText) .GuardTextStyle(TextStyle) .GuardBackgroundBrush(&LoadingBackgroundBrush) .Throbber(LoadingThrobberBrush.DrawAs != ESlateBrushDrawType::NoDrawType ? SNew(SImage).Image(&LoadingThrobberBrush) : TSharedPtr<SWidget>(nullptr)) .ThrobberHAlign(ThrobberAlignment) .OnLoadingStateChanged_UObject(this, &UCommonLoadGuard::HandleLoadingStateChanged)
389 Если (GetChildrenCount() > 0)
391   Вызывает Cast<ULoadGuardSlot>(GetContentSlot())->BuildSlot(MyLoadGuard.ToSharedRef())
394 Возвращает MyLoadGuard.ToSharedRef()
```

<a id="sym-599012"></a>

## UCommonLoadGuard::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 397 · function

```
void UCommonLoadGuard::SynchronizeProperties()
```

AST · строки 397–419

```
399 Вызывает Super::SynchronizeProperties()
401 Если (MyLoadGuard.IsValid())
403   Если (const UCommonTextStyle* StyleCDO = TextStyle ? GetDefault<UCommonTextStyle>(TextStyle) : nullptr)
405     Объявляет — FTextBlockStyle GuardTextStyle;
406     Вызывает StyleCDO->ToTextBlockStyle(GuardTextStyle)
407     Вызывает MyLoadGuard->SetGuardTextStyle(GuardTextStyle)
410   Вызывает MyLoadGuard->SetGuardText(LoadingText)
411   Вызывает MyLoadGuard->SetThrobber(LoadingThrobberBrush.DrawAs != ESlateBrushDrawType::NoDrawType ? SNew(SImage).Image(&LoadingThrobberBrush) : TSharedPtr<SWidget>(nullptr))
412   Вызывает MyLoadGuard->SetThrobberHAlign(ThrobberAlignment)
413   Вызывает MyLoadGuard->SetGuardBackgroundBrush(&LoadingBackgroundBrush)
415   Ветка препроцессора — #if WITH_EDITORONLY_DATA
416     Вызывает MyLoadGuard->SetForceShowSpinner(bShowLoading)
```

<a id="sym-599013"></a>

## UCommonLoadGuard::OnSlotAdded

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 421 · function

```
void UCommonLoadGuard::OnSlotAdded(UPanelSlot * NewSlot)
```

AST · строки 421–427

```
423 Если (MyLoadGuard.IsValid())
425   Вызывает Cast<ULoadGuardSlot>(NewSlot)->BuildSlot(MyLoadGuard.ToSharedRef())
```

<a id="sym-599014"></a>

## UCommonLoadGuard::OnSlotRemoved

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 429 · function

```
void UCommonLoadGuard::OnSlotRemoved(UPanelSlot * OldSlot)
```

AST · строки 429–435

```
431 Если (MyLoadGuard.IsValid())
433   Вызывает MyLoadGuard->SetContent(SNullWidget::NullWidget)
```

<a id="sym-599015"></a>

## UCommonLoadGuard::OnCreationFromPalette

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 438 · function

```
void UCommonLoadGuard::OnCreationFromPalette()
```

AST · строки 438–446

```
440 Записывает в bStyleNoLongerNeedsConversion значение true
441 Если (!TextStyle)
443   Записывает в TextStyle значение ICommonUIModule::GetEditorSettings().GetTemplateTextStyle()
445 Вызывает Super::OnCreationFromPalette()
```

<a id="sym-599016"></a>

## UCommonLoadGuard::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 448 · function

```
const FText UCommonLoadGuard::GetPaletteCategory()
```

AST · строки 448–451

```
450 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-599017"></a>

## UCommonLoadGuard::HandleLoadingStateChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonLoadGuard.cpp, строка 454 · function

```
void UCommonLoadGuard::HandleLoadingStateChanged(bool bIsLoading)
```

AST · строки 454–457

```
456 Вызывает OnLoadingStateChanged().Broadcast(bIsLoading)
```

<a id="sym-599018"></a>

## UCommonNumericTextBlock::UCommonNumericTextBlock

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 15 · function

```
UCommonNumericTextBlock::UCommonNumericTextBlock(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–26

```
16 Инициализирует — : Super(ObjectInitializer) , CurrentNumericValue(0.0f) , NumericType(ECommonNumericType::Number) , EaseOutInterpolationExponent(1.5f) , InterpolationUpdateInterval(0.0f) , PostInterpolationShrinkDuration(0.25f) , PerformSizeInterpolation(true) , IsPercentage_DEPRECATED(false) , CurrentInterpolationState(EInterpolationState::None)
25 Пустое тело функции.
```

<a id="sym-599019"></a>

## UCommonNumericTextBlock::Tick

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 28 · function

```
void UCommonNumericTextBlock::Tick(float DeltaSeconds)
```

AST · строки 28–89

```
31 Если (CurrentInterpolationState == EInterpolationState::None)
34   Завершает вызов без значения
38 Если (!GetCachedWidget().IsValid())
40   Завершает вызов без значения
44 Объявляет — float CurrentStateDuration;
45 Выбор ветви — switch (CurrentInterpolationState)
47   Ветка EInterpolationState::NumericInterpolation
48     Записывает в CurrentStateDuration значение NumericInterpolationState.Duration
49     Выходит из ближайшего цикла или switch — break;
50   Ветка EInterpolationState::SizeInterpolation
51     Записывает в CurrentStateDuration значение SizeInterpolationState.Duration
52     Выходит из ближайшего цикла или switch — break;
53   Ветка default
54     Записывает в CurrentStateDuration значение 0.0f
55     Выходит из ближайшего цикла или switch — break;
59 Объявляет — const float CurrentStateOverage = FMath::Max(0.0f, InterpolationState.ElapsedStateDuration + DeltaSeconds - CurrentStateDuration);
60 Записывает в InterpolationState.ElapsedStateDuration значение FMath::Min(InterpolationState.ElapsedStateDuration + DeltaSeconds, CurrentStateDuration)
62 Объявляет — const EInterpolationState PreTickInterpolationState = CurrentInterpolationState;
65 Выбор ветви — switch (CurrentInterpolationState)
67   Ветка EInterpolationState::NumericInterpolation
68     Вызывает UpdateNumericInterpolation()
69     Выходит из ближайшего цикла или switch — break;
70   Ветка EInterpolationState::SizeInterpolation
71     Вызывает UpdateSizeInterpolation()
72     Выходит из ближайшего цикла или switch — break;
76 Если (CurrentInterpolationState != PreTickInterpolationState)
78   Записывает в InterpolationState.ElapsedStateDuration значение CurrentStateOverage
79   Выбор ветви — switch (CurrentInterpolationState)
81     Ветка EInterpolationState::NumericInterpolation
82       Вызывает UpdateNumericInterpolation()
83       Выходит из ближайшего цикла или switch — break;
84     Ветка EInterpolationState::SizeInterpolation
85       Вызывает UpdateSizeInterpolation()
86       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-599020"></a>

## UCommonNumericTextBlock::OnTimerTick

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 91 · function

```
void UCommonNumericTextBlock::OnTimerTick()
```

AST · строки 91–125

```
94 Объявляет — UWorld* const World = GetWorld();
95 Если (!World)
97   Завершает вызов без значения
101 Объявляет — const float CurrentTickTime = World->GetTimeSeconds();
102 Объявляет — const float DeltaSeconds = CurrentTickTime - LastTimerTickTime;
104 Объявляет — static const float MinimumUpdateInterval = 0.05f;
105 Объявляет — const float UpdateRate = FMath::Max(InterpolationUpdateInterval, MinimumUpdateInterval);
107 Если (DeltaSeconds > UpdateRate)
110   Вызывает Tick(DeltaSeconds)
113   Записывает в LastTimerTickTime значение CurrentTickTime
116   Если (CurrentInterpolationState == EInterpolationState::None)
118     Вызывает World->GetTimerManager().ClearTimer(TimerTickHandle)
119     Завершает вызов без значения
124 Записывает в TimerTickHandle значение World->GetTimerManager().SetTimerForNextTick(this, &ThisClass::OnTimerTick)
```

<a id="sym-599021"></a>

## UCommonNumericTextBlock::CanEditChange

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 129 · function

```
bool UCommonNumericTextBlock::CanEditChange(const FProperty * InProperty) const
```

AST с фрагментами · строки 129–145

```
131 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
132 Если (bIsEditable && InProperty)
134   Объявляет — const FName PropertyName = InProperty->GetFName();
135   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // this should be move in a customizaer if (PropertyName == GET_MEMBER_NAME_CHECKED(UTextBlock, MinDesiredWidth))
139   Записывает в bIsEditable значение PerformSizeInterpolation != true
141   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
144 Возвращает bIsEditable
```

<a id="sym-599022"></a>

## UCommonNumericTextBlock::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 147 · function

```
const FText UCommonNumericTextBlock::GetPaletteCategory()
```

AST · строки 147–150

```
149 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-599023"></a>

## UCommonNumericTextBlock::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 153 · function

```
void UCommonNumericTextBlock::SynchronizeProperties()
```

AST · строки 153–158

```
155 Вызывает UpdateUnderlyingText()
157 Вызывает Super::SynchronizeProperties()
```

<a id="sym-599024"></a>

## UCommonNumericTextBlock::GetTargetValue

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 160 · function

```
float UCommonNumericTextBlock::GetTargetValue() const
```

AST · строки 160–163

```
162 Возвращает IsInterpolatingNumericValue() ? NumericInterpolationState.DestinationValue : CurrentNumericValue
```

<a id="sym-599025"></a>

## UCommonNumericTextBlock::SetCurrentValue

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 165 · function

```
void UCommonNumericTextBlock::SetCurrentValue(const float NewValue)
```

AST · строки 165–173

```
168 Вызывает CancelInterpolation()
171 Записывает в CurrentNumericValue значение NewValue
172 Вызывает UpdateUnderlyingText()
```

<a id="sym-599026"></a>

## UCommonNumericTextBlock::InterpolateToValue

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 175 · function

```
void UCommonNumericTextBlock::InterpolateToValue(const float InTargetValue,float InMaximumInterpolationDuration,float InMinimumChangeRate,float InOutroOffset)
```

AST · строки 175–214

```
177 Объявляет — const bool bWasTimerActive = TimerTickHandle.IsValid();
180 Вызывает CancelInterpolation()
183 Вызывает ensureAlways(InMaximumInterpolationDuration > 0.0f)
184 Вызывает ensureAlways(InOutroOffset <= InMaximumInterpolationDuration)
185 Вызывает ensureAlways(InMinimumChangeRate >= 0.0f)
186 Записывает в InMaximumInterpolationDuration значение FMath::Max(0.0f, InMaximumInterpolationDuration)
187 Записывает в InOutroOffset значение FMath::Clamp(InOutroOffset, 0.0f, InMaximumInterpolationDuration)
188 Записывает в InMinimumChangeRate значение FMath::Max(0.0f, InMinimumChangeRate)
191 Если (InTargetValue == CurrentNumericValue)
193   Завершает вызов без значения
197 Объявляет — const float InterpolationDuration = CalculateInterpolationDuration(InTargetValue, InMinimumChangeRate, InMaximumInterpolationDuration);
198 Объявляет — const float OutroOffset = FMath::Clamp(InOutroOffset, 0.0f, InterpolationDuration);
199 Вызывает EnterNumericInterpolation(CurrentNumericValue, InTargetValue, InterpolationDuration, OutroOffset)
202 Объявляет — UWorld* const World = GetWorld();
203 Если (World && CurrentInterpolationState != EInterpolationState::None)
206   Если (!bWasTimerActive)
208     Записывает в LastTimerTickTime значение World->GetTimeSeconds()
212   Записывает в TimerTickHandle значение World->GetTimerManager().SetTimerForNextTick(this, &ThisClass::OnTimerTick)
```

<a id="sym-599027"></a>

## UCommonNumericTextBlock::CalculateInterpolationDuration

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 216 · function

```
float UCommonNumericTextBlock::CalculateInterpolationDuration(const float InTargetValue,const float InMinimumChangeRate,const float InMaximumInterpolationDuration) const
```

AST · строки 216–258

```
219 Объявляет — const float SignedMinimumChangeRate = InMinimumChangeRate * FMath::Sign(InTargetValue - CurrentNumericValue);
223 Если (FMath::Abs(SignedMinimumChangeRate) < FMath::Abs(InTargetValue - CurrentNumericValue))
249   Объявляет — const float DurationBasedOnMinimumChangeRate = 1.0 / (-FMath::Pow(-SignedMinimumChangeRate / (InTargetValue - CurrentNumericValue) + 1.0, 1.0 / EaseOutInterpolationExponent) + 1.0);
251   Возвращает FMath::Clamp(DurationBasedOnMinimumChangeRate, 0.0f, InMaximumInterpolationDuration)
254 Иначе
256   Возвращает FMath::Clamp((InTargetValue - CurrentNumericValue) / SignedMinimumChangeRate, 0.0f, InMaximumInterpolationDuration)
```

<a id="sym-599028"></a>

## UCommonNumericTextBlock::IsInterpolatingNumericValue

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 260 · function

```
bool UCommonNumericTextBlock::IsInterpolatingNumericValue() const
```

Результат определяет оператор == для левого операнда CurrentInterpolationState и правого операнда EInterpolationState::NumericInterpolation.

AST · строки 260–263

```
262 Возвращает CurrentInterpolationState == EInterpolationState::NumericInterpolation
```

<a id="sym-599029"></a>

## UCommonNumericTextBlock::SetNumericType

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 266 · function

```
void UCommonNumericTextBlock::SetNumericType(ECommonNumericType InNumericType)
```

AST · строки 266–270

```
268 Записывает в NumericType значение InNumericType
269 Вызывает UpdateUnderlyingText()
```

<a id="sym-599030"></a>

## UCommonNumericTextBlock::MakeNumberFormattingOptions

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 272 · function

```
FNumberFormattingOptions UCommonNumericTextBlock::MakeNumberFormattingOptions() const
```

AST · строки 272–283

```
274 Объявляет — FNumberFormattingOptions NumberFormattingOptions;
275 Записывает в NumberFormattingOptions.RoundingMode значение FormattingSpecification.RoundingMode
276 Записывает в NumberFormattingOptions.AlwaysSign значение FormattingSpecification.AlwaysSign
277 Записывает в NumberFormattingOptions.UseGrouping значение FormattingSpecification.UseGrouping
278 Записывает в NumberFormattingOptions.MinimumIntegralDigits значение FormattingSpecification.MinimumIntegralDigits
279 Записывает в NumberFormattingOptions.MaximumIntegralDigits значение FormattingSpecification.MaximumIntegralDigits
280 Записывает в NumberFormattingOptions.MinimumFractionalDigits значение FormattingSpecification.MinimumFractionalDigits
281 Записывает в NumberFormattingOptions.MaximumFractionalDigits значение FormattingSpecification.MaximumFractionalDigits
282 Возвращает NumberFormattingOptions
```

<a id="sym-599031"></a>

## UCommonNumericTextBlock::FormatText

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 285 · function

```
FText UCommonNumericTextBlock::FormatText(float InCurrentNumericValue,const FNumberFormattingOptions & InNumberFormattingOptions) const
```

AST · строки 285–309

```
287 Выбор ветви — switch (NumericType)
289   Ветка ECommonNumericType::Number
290     Возвращает FText::AsNumber(InCurrentNumericValue, &InNumberFormattingOptions)
291   Ветка ECommonNumericType::Percentage
292     Возвращает FText::AsPercent(InCurrentNumericValue, &InNumberFormattingOptions)
293   Ветка ECommonNumericType::Seconds
295     Объявляет — FTimespan CurrentSeconds = FTimespan::FromSeconds(InCurrentNumericValue);
296     Возвращает FText::AsTimespan(CurrentSeconds)
298   Ветка ECommonNumericType::Distance
300     Объявляет — FNumericUnit<float> DisplayUnit = FUnitConversion::QuantizeUnitsToBestFit<float>(InCurrentNumericValue, EUnit::Centimeters);
302     Возвращает FText::Format(FText::FromString(TEXT("{0} {1}")), FText::AsNumber(DisplayUnit.Value, &InNumberFormattingOptions), FText::FromString(FUnitConversion::GetUnitDisplayString(DisplayUnit.Units)))
308 Возвращает FText::GetEmpty()
```

<a id="sym-599032"></a>

## UCommonNumericTextBlock::UpdateUnderlyingText

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 311 · function

```
void UCommonNumericTextBlock::UpdateUnderlyingText()
```

AST · строки 311–316

```
313 Объявляет — const FNumberFormattingOptions& NumberFormattingOptions = MakeNumberFormattingOptions();
314 Объявляет — const FText NumeralText = FormatText(CurrentNumericValue, NumberFormattingOptions);
315 Вызывает SetText(NumeralText)
```

<a id="sym-599033"></a>

## UCommonNumericTextBlock::EnterNumericInterpolation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 318 · function

```
void UCommonNumericTextBlock::EnterNumericInterpolation(const float InitialValue,const float FinalValue,const float Duration,const float OutroOffset)
```

AST · строки 318–334

```
320 Вызывает OnInterpolationStartedEvent.Broadcast(this)
322 Записывает в CurrentInterpolationState значение EInterpolationState::NumericInterpolation
325 Записывает в InterpolationState.ElapsedStateDuration значение 0.0f
326 Записывает в NumericInterpolationState.SourceValue значение InitialValue
327 Записывает в NumericInterpolationState.DestinationValue значение FinalValue
328 Записывает в NumericInterpolationState.OutroOffset значение OutroOffset
329 Записывает в NumericInterpolationState.HasTriggeredOutro значение false
330 Записывает в NumericInterpolationState.Duration значение Duration
333 Вызывает UpdateNumericInterpolation()
```

<a id="sym-599034"></a>

## UCommonNumericTextBlock::UpdateNumericInterpolation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 336 · function

```
void UCommonNumericTextBlock::UpdateNumericInterpolation()
```

AST · строки 336–372

```
338 Если (PerformSizeInterpolation)
341   Вызывает SetMinDesiredWidth(GetDesiredSize().X)
344 Объявляет — const float LastNumericValue = CurrentNumericValue;
347 Объявляет — const float Alpha = FMath::Clamp(InterpolationState.ElapsedStateDuration / NumericInterpolationState.Duration, 0.0f, 1.0f);
348 Записывает в CurrentNumericValue значение FMath::InterpEaseOut(NumericInterpolationState.SourceValue, NumericInterpolationState.DestinationValue, Alpha, EaseOutInterpolationExponent)
349 Вызывает UpdateUnderlyingText()
351 Вызывает OnInterpolationUpdatedEvent.Broadcast(this, LastNumericValue, CurrentNumericValue)
354 Объявляет — const bool ShouldHaveTriggeredOutro = InterpolationState.ElapsedStateDuration >= NumericInterpolationState.Duration - NumericInterpolationState.OutroOffset;
355 Если (!NumericInterpolationState.HasTriggeredOutro && ShouldHaveTriggeredOutro)
357   Записывает в NumericInterpolationState.HasTriggeredOutro значение true
358   Вызывает OnOutroEvent.Broadcast(this)
362 Объявляет — const bool HasNumericInterpolationDurationElapsed = InterpolationState.ElapsedStateDuration >= NumericInterpolationState.Duration;
363 Если (HasNumericInterpolationDurationElapsed)
365   Вызывает ExitNumericInterpolation(true)
367   Если (PerformSizeInterpolation)
369     Вызывает EnterSizeInterpolation(PostInterpolationShrinkDuration)
```

<a id="sym-599035"></a>

## UCommonNumericTextBlock::ExitNumericInterpolation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 374 · function

```
void UCommonNumericTextBlock::ExitNumericInterpolation(const bool HasCompleted)
```

AST · строки 374–379

```
376 Записывает в CurrentInterpolationState значение EInterpolationState::None
378 Вызывает OnInterpolationEndedEvent.Broadcast(this, HasCompleted)
```

<a id="sym-599036"></a>

## UCommonNumericTextBlock::EnterSizeInterpolation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 381 · function

```
void UCommonNumericTextBlock::EnterSizeInterpolation(const float Duration)
```

AST · строки 381–392

```
383 Записывает в CurrentInterpolationState значение EInterpolationState::SizeInterpolation
386 Записывает в InterpolationState.ElapsedStateDuration значение 0.0f
387 Записывает в SizeInterpolationState.InitialWidth значение GetDesiredSize().X
388 Записывает в SizeInterpolationState.Duration значение Duration
391 Вызывает UpdateSizeInterpolation()
```

<a id="sym-599037"></a>

## UCommonNumericTextBlock::UpdateSizeInterpolation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 394 · function

```
void UCommonNumericTextBlock::UpdateSizeInterpolation()
```

AST · строки 394–411

```
397 Вызывает SetMinDesiredWidth(0)
398 Объявляет — const TSharedRef<STextBlock> UnderlyingWidget = StaticCastSharedRef<STextBlock>(TakeWidget());
399 Объявляет — const int32 TargetDesiredWidth = UnderlyingWidget->ComputeDesiredSize(FSlateApplication::Get().GetApplicationScale()).X;
402 Объявляет — const float Alpha = FMath::Clamp(InterpolationState.ElapsedStateDuration / SizeInterpolationState.Duration, 0.0f, 1.0f);
403 Вызывает SetMinDesiredWidth(FMath::InterpEaseOut(SizeInterpolationState.InitialWidth, TargetDesiredWidth, Alpha, EaseOutInterpolationExponent))
406 Объявляет — const bool HasSizeInterpolationDurationElapsed = InterpolationState.ElapsedStateDuration >= SizeInterpolationState.Duration;
407 Если (HasSizeInterpolationDurationElapsed)
409   Вызывает ExitSizeInterpolation()
```

<a id="sym-599038"></a>

## UCommonNumericTextBlock::ExitSizeInterpolation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 413 · function

```
void UCommonNumericTextBlock::ExitSizeInterpolation()
```

AST · строки 413–419

```
416 Вызывает SetMinDesiredWidth(0)
418 Записывает в CurrentInterpolationState значение EInterpolationState::None
```

<a id="sym-599039"></a>

## UCommonNumericTextBlock::CancelInterpolation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 421 · function

```
void UCommonNumericTextBlock::CancelInterpolation()
```

AST · строки 421–448

```
423 Выбор ветви — switch (CurrentInterpolationState)
425   Ветка EInterpolationState::NumericInterpolation
426     Вызывает ExitNumericInterpolation()
428     Если (PerformSizeInterpolation)
431       Вызывает EnterSizeInterpolation(0.0f)
432       Вызывает ExitSizeInterpolation()
434     Выходит из ближайшего цикла или switch — break;
435   Ветка EInterpolationState::SizeInterpolation
436     Вызывает ExitSizeInterpolation()
437     Выходит из ближайшего цикла или switch — break;
441 Если (CurrentInterpolationState == EInterpolationState::None && TimerTickHandle.IsValid())
443   Если (UWorld* const World = GetWorld())
445     Вызывает World->GetTimerManager().ClearTimer(TimerTickHandle)
```

<a id="sym-599040"></a>

## UCommonNumericTextBlock::Serialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 450 · function

```
void UCommonNumericTextBlock::Serialize(FArchive & Ar)
```

AST · строки 450–455

```
452 Вызывает Super::Serialize(Ar)
454 Вызывает Ar.UsingCustomVersion(FCommonCustomVersion::GUID)
```

<a id="sym-599041"></a>

## UCommonNumericTextBlock::PostLoad

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonNumericTextBlock.cpp, строка 457 · function

```
void UCommonNumericTextBlock::PostLoad()
```

AST · строки 457–467

```
459 Вызывает Super::PostLoad()
461 Объявляет — const int32 PaperVer = GetLinkerCustomVersion(FCommonCustomVersion::GUID);
463 Если (PaperVer < FCommonCustomVersion::RemovingIsPercentage)
465   Записывает в NumericType значение IsPercentage_DEPRECATED ? ECommonNumericType::Percentage : ECommonNumericType::Number
```

<a id="sym-599042"></a>

## FCommonRichTextDecorator::CreateInstance

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 65 · function

```
TSharedRef<FCommonRichTextDecorator> FCommonRichTextDecorator::CreateInstance(UCommonRichTextBlock & InOwner)
```

AST · строки 65–68

```
67 Возвращает MakeShareable(new FCommonRichTextDecorator(InOwner))
```

<a id="sym-599043"></a>

## FCommonRichTextDecorator::~FCommonRichTextDecorator

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 70 · function

```
FCommonRichTextDecorator::~FCommonRichTextDecorator()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-599044"></a>

## FCommonRichTextDecorator::Supports

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 72 · function

```
bool FCommonRichTextDecorator::Supports(const FTextRunParseResults & RunParseResult,const FString & Text) const
```

Результат определяет оператор == для левого операнда RunParseResult.Name и правого операнда SupportedMarkupKeys::Text.

AST · строки 72–76

```
75 Возвращает RunParseResult.Name == SupportedMarkupKeys::Text
```

<a id="sym-599045"></a>

## FCommonRichTextDecorator::Create

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 78 · function

```
TSharedRef<ISlateRun> FCommonRichTextDecorator::Create(const TSharedRef<class FTextLayout> & TextLayout,const FTextRunParseResults & RunParseResult,const FString & OriginalText,const TSharedRef<FString> & InOutModelText,const ISlateStyle * Style)
```

AST · строки 78–179

```
80 Объявляет — FTextRange ModelRange;
81 Записывает в ModelRange.BeginIndex значение InOutModelText->Len()
83 Объявляет — FTextRunInfo RunInfo(RunParseResult.Name, FText::FromString(OriginalText.Mid(RunParseResult.ContentRange.BeginIndex, RunParseResult.ContentRange.EndIndex - RunParseResult.ContentRange.BeginIndex)));
84 Перебор — for (const TPair<FString, FTextRange>& Pair : RunParseResult.MetaData)
86   Вызывает RunInfo.MetaData.Add(Pair.Key, OriginalText.Mid(Pair.Value.BeginIndex, Pair.Value.EndIndex - Pair.Value.BeginIndex))
89 Объявляет — FTextBlockStyle TextStyle = Owner->GetCurrentDefaultTextStyle();
90 Перебор — for (const auto& TagValuePair : RunInfo.MetaData)
92   Объявляет — const FString& Tag = TagValuePair.Key;
93   Объявляет — const FString& Value = TagValuePair.Value;
94   Если (Tag == SupportedMarkupKeys::Color)
96     Вызывает TextStyle.SetColorAndOpacity(FLinearColor::FromSRGBColor(FColor::FromHex(Value)))
98   Иначе
98     Если (Tag == SupportedMarkupKeys::FontFace)
100       Вызывает TextStyle.SetTypefaceFontName(*Value)
102     Иначе
102       Если (Tag == SupportedMarkupKeys::Size)
104         Объявляет — float FontSize;
105         Вызывает LexFromString(FontSize, *Value)
106         Вызывает TextStyle.SetFontSize(FontSize)
108       Иначе
108         Если (Tag == SupportedMarkupKeys::Case)
110           Если (Value == SupportedMarkupKeys::Case_Lower)
112             Записывает в RunInfo.Content значение RunInfo.Content.ToLower()
114           Иначе
114             Если (Value == SupportedMarkupKeys::Case_Upper)
116               Записывает в RunInfo.Content значение RunInfo.Content.ToUpper()
119         Иначе
119           Если (Tag == SupportedMarkupKeys::Material)
121             Если (Value.IsEmpty())
123               Записывает в TextStyle.Font.FontMaterial значение nullptr
128 Если (CommonUIUtils::ShouldScaleText() && UE::CommonUI::CommonRichTextBlock::bApplyMobileScaleOnTextRuns)
130   Объявляет — float Scale = 1.0f;
131   Если (CommonUIUtils::ShouldDisplayMobileUISizes())
133     Записывает в Scale значение Owner->GetMobileTextBlockScale()
135   Иначе
135     Если (CommonUIUtils::UISmallTextScaling > 0.0f)
137       Если (TextStyle.Font.Size <= CommonUIUtils::UISmallTextScalingThresholdMax)
139         Записывает в Scale значение CommonUIUtils::UISmallTextScaling
142     Иначе
144       Вызывает checkNoEntry()
147   Вызывает TextStyle.SetFontSize(TextStyle.Font.Size * Scale)
150 Объявляет — TSharedPtr<ISlateRun> SlateRun;
151 Объявляет — TSharedPtr<SWidget> DecoratorWidget = CreateDecoratorWidget(RunInfo, TextStyle);
152 Если (DecoratorWidget.IsValid())
154   Обновляет *InOutModelText операцией += с TEXT('\u200B')
155   Записывает в ModelRange.EndIndex значение InOutModelText->Len()
159   Объявляет — const FSlateFontInfo Font = TextStyle.Font;
160   Объявляет — const float ShadowOffsetY = FMath::Min(0.0f, TextStyle.ShadowOffset.Y);
162   Объявляет — TAttribute<int16> GetBaseline = TAttribute<int16>::CreateLambda([Font, ShadowOffsetY]() { const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService(); return FontMeasure->GetBaseline(Font) - ShadowOffsetY; });
168   Объявляет — FSlateWidgetRun::FWidgetRunInfo WidgetRunInfo(DecoratorWidget.ToSharedRef(), GetBaseline);
169   Записывает в SlateRun значение FSlateWidgetRun::Create(TextLayout, RunInfo, InOutModelText, WidgetRunInfo, ModelRange)
171 Иначе
173   Обновляет *InOutModelText операцией += с RunInfo.Content.ToString()
174   Записывает в ModelRange.EndIndex значение InOutModelText->Len()
175   Записывает в SlateRun значение FSlateTextRun::Create(RunInfo, InOutModelText, TextStyle, ModelRange)
178 Возвращает SlateRun.ToSharedRef()
```

<a id="sym-599046"></a>

## FCommonRichTextDecorator::Create::__anon6039688f0102

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 163 · function

```
FCommonRichTextDecorator::Create::__anon6039688f0102()
```

Лямбда AST · строки 163–166

```
162 Захват лямбды — [Font, ShadowOffsetY]
164 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
165 Возвращает FontMeasure->GetBaseline(Font) - ShadowOffsetY
```

<a id="sym-599047"></a>

## FCommonRichTextDecorator::FCommonRichTextDecorator

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 182 · function

```
FCommonRichTextDecorator::FCommonRichTextDecorator(UCommonRichTextBlock & InOwner)
```

AST · строки 182–184

```
183 Инициализирует — : Owner(&InOwner)
184 Пустое тело функции.
```

<a id="sym-599048"></a>

## FCommonRichTextDecorator::CreateDecoratorWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 186 · function

```
TSharedPtr<SWidget> FCommonRichTextDecorator::CreateDecoratorWidget(const FTextRunInfo & RunInfo,const FTextBlockStyle & DefaultTextStyle) const
```

AST · строки 186–189

```
188 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-599049"></a>

## FInlineIconEntry::FInlineIconEntry

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 200 · function

```
FInlineIconEntry::FInlineIconEntry()
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-599050"></a>

## FInlineIconEntry::FInlineIconEntry

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 201 · function

```
FInlineIconEntry::FInlineIconEntry(const FText & InName,const FVector2D & InImageSize,const TSoftObjectPtr<UObject> & InResourceObject)
```

AST · строки 201–205

```
202 Инициализирует — : Name(InName) , ImageSize(InImageSize) , ResourceObject(InResourceObject)
205 Пустое тело функции.
```

<a id="sym-599051"></a>

## SCommonInlineIcon::SLATE_BEGIN_ARGS

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 211 · function

```
SCommonInlineIcon::SLATE_BEGIN_ARGS(SCommonInlineIcon)
```

AST · строки 211–216

```
212 Инициализирует — : _DisplayMode(ERichTextInlineIconDisplayMode::IconAndText) , _IconScale(0.75f) , _bTintIcon(false) , _TransformPolicy(ETextTransformPolicy::None)
216 Пустое тело функции.
```

<a id="sym-599052"></a>

## SCommonInlineIcon::Construct

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 224 · function

```
void SCommonInlineIcon::Construct(const FArguments & InArgs,const FInlineIconEntry & Entry,const FTextBlockStyle & TextStyle)
```

AST · строки 224–257

```
226 Объявляет — TSharedPtr<SWidget> ContentWidget;
228 Выбор ветви — switch (InArgs._DisplayMode)
230   Ветка ERichTextInlineIconDisplayMode::IconOnly
231     Записывает в ContentWidget значение CreateIconWidget(Entry, TextStyle, InArgs._IconScale, InArgs._bTintIcon)
232     Выходит из ближайшего цикла или switch — break;
233   Ветка ERichTextInlineIconDisplayMode::TextOnly
234     Записывает в ContentWidget значение CreateTextWidget(Entry, TextStyle, InArgs._TransformPolicy)
235     Выходит из ближайшего цикла или switch — break;
236   Ветка ERichTextInlineIconDisplayMode::IconAndText
237     Записывает в ContentWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 8.f, 0.f) [ CreateIconWidget(Entry, TextStyle, InArgs._IconScale, InArgs._bTintIcon) ] + SHorizontalBox::Slot() .AutoWidth() [ CreateTextWidget(Entry, TextStyle, InArgs._TransformPolicy) ]
250     Выходит из ближайшего цикла или switch — break;
253 Операция — ChildSlot [ ContentWidget.IsValid() ? ContentWidget.ToSharedRef() : SNullWidget::NullWidget ]
```

<a id="sym-599053"></a>

## SCommonInlineIcon::AddReferencedObjects

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 259 · function

```
void SCommonInlineIcon::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление IconBrush.AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает IconBrush.AddReferencedObjects(Collector)
```

<a id="sym-599054"></a>

## SCommonInlineIcon::GetReferencerName

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 263 · function

```
FString SCommonInlineIcon::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SCommonInlineIcon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает TEXT("SCommonInlineIcon")
```

<a id="sym-599055"></a>

## SCommonInlineIcon::CreateIconWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 269 · function

```
TSharedRef<SWidget> SCommonInlineIcon::CreateIconWidget(const FInlineIconEntry & Entry,const FTextBlockStyle & TextStyle,float IconScale,bool bTintIcon)
```

AST · строки 269–313

```
271 Ветка препроцессора — #if UE_BUILD_SHIPPING
272   Если (Entry.ResourceObject.IsNull())
275     Возвращает SNullWidget::NullWidget
278 Записывает в IconBrush.ImageSize значение Entry.ImageSize
279 Объявляет — TSoftObjectPtr<UObject> LazyAsset = Entry.ResourceObject;
280 Если (!LazyAsset.IsValid())
282   Объявляет — TWeakPtr<SCommonInlineIcon> LocalWeakThis = SharedThis(this);
283   Вызывает UAssetManager::GetStreamableManager().RequestAsyncLoad(LazyAsset.ToSoftObjectPath(), [this, LocalWeakThis, LazyAsset]() { if (LocalWeakThis.IsValid() && LazyAsset.IsValid()) { IconBrush.SetResourceObject(LazyAsset.Get()); } }, FStreamableManager::AsyncLoadHighPriority)
292 Иначе
294   Вызывает IconBrush.SetResourceObject(LazyAsset.Get())
297 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
298 Объявляет — const float MaxTextHeight = (float)FontMeasure->GetMaxCharacterHeight(TextStyle.Font);
299 Объявляет — const float IconSize = FMath::Min(MaxTextHeight * IconScale, IconBrush.ImageSize.Y);
300 Записывает в IconBrush.ImageSize.X значение IconSize
301 Записывает в IconBrush.ImageSize.Y значение IconSize
303 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .HeightOverride(MaxTextHeight) .WidthOverride(MaxTextHeight) [ SNew(SImage) .Image(&IconBrush) .ColorAndOpacity(bTintIcon ? TextStyle.ColorAndOpacity : FLinearColor::White) ]
```

<a id="sym-599056"></a>

## SCommonInlineIcon::CreateIconWidget::__anon6039688f0202

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 285 · function

```
SCommonInlineIcon::CreateIconWidget::__anon6039688f0202()
```

Лямбда AST · строки 285–290

```
284 Захват лямбды — [this, LocalWeakThis, LazyAsset]
286 Если (LocalWeakThis.IsValid() && LazyAsset.IsValid())
288   Вызывает IconBrush.SetResourceObject(LazyAsset.Get())
```

<a id="sym-599057"></a>

## SCommonInlineIcon::CreateTextWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 315 · function

```
TSharedRef<SWidget> SCommonInlineIcon::CreateTextWidget(const FInlineIconEntry & Entry,const FTextBlockStyle & TextStyle,ETextTransformPolicy TransformPolicy)
```

AST · строки 315–321

```
317 Возвращает SNew(STextBlock) .Text(Entry.Name) .TransformPolicy(TransformPolicy) .TextStyle(&TextStyle)
```

<a id="sym-599058"></a>

## FCommonDecorator_InlineIcon::CreateInstance

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 329 · function

```
TSharedRef<FCommonDecorator_InlineIcon> FCommonDecorator_InlineIcon::CreateInstance(UCommonRichTextBlock & InOwner)
```

AST · строки 329–332

```
331 Возвращает MakeShareable(new FCommonDecorator_InlineIcon(InOwner))
```

<a id="sym-599059"></a>

## FCommonDecorator_InlineIcon::Supports

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 334 · function

```
bool FCommonDecorator_InlineIcon::Supports(const FTextRunParseResults & RunParseResult,const FString & Text) const
```

AST · строки 334–337

```
336 Возвращает InlineIconsByTag.Contains(RunParseResult.Name.ToLower())
```

<a id="sym-599060"></a>

## FCommonDecorator_InlineIcon::CreateDecoratorWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 340 · function

```
TSharedPtr<SWidget> FCommonDecorator_InlineIcon::CreateDecoratorWidget(const FTextRunInfo & RunInfo,const FTextBlockStyle & TextStyle) const
```

AST · строки 340–371

```
342 Объявляет — FTextBlockStyle ModifiedTextStyle = TextStyle;
343 Если (const FString* HexColor = RunInfo.MetaData.Find(SupportedMarkupKeys::Color))
345   Вызывает ModifiedTextStyle.SetColorAndOpacity(FLinearColor::FromSRGBColor(FColor::FromHex(*HexColor)))
348 Объявляет — float IconScale = 0.75f;
349 Если (const FString* ScaleString = RunInfo.MetaData.Find(TEXT("scale")))
351   Вызывает FDefaultValueHelper::ParseFloat(*ScaleString, IconScale)
354 Объявляет — FString InlineIconEntryName = RunInfo.Name.ToLower();
355 Объявляет — const FInlineIconEntry* InlineIconEntry = InlineIconsByTag.Find(InlineIconEntryName);
356 Если (ensure(InlineIconEntry))
361   Объявляет — ERichTextInlineIconDisplayMode EntryDisplayMode = InlineIconEntryName == TEXT("cash") ? ERichTextInlineIconDisplayMode::TextOnly : Owner->InlineIconDisplayMode;
364   Возвращает SNew(SCommonInlineIcon, *InlineIconEntry, ModifiedTextStyle) .DisplayMode(EntryDisplayMode) .IconScale(IconScale) .bTintIcon(Owner->bTintInlineIcon) .TransformPolicy(Owner->GetTextTransformPolicy())
370 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-599061"></a>

## FCommonDecorator_InlineIcon::FCommonDecorator_InlineIcon

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 376 · function

```
FCommonDecorator_InlineIcon::FCommonDecorator_InlineIcon(UCommonRichTextBlock & InOwner)
```

AST · строки 376–392

```
377 Инициализирует — : FCommonRichTextDecorator(InOwner)
379 Если (InlineIconsByTag.Num() == 0)
381   Если (UCommonUIRichTextData* RichTextData = UCommonUIRichTextData::Get())
383     Перебор — for (const TPair<FName, uint8*>& IconPair : RichTextData->GetIconMap())
385       Если (FRichTextIconData* IconData = (FRichTextIconData*)IconPair.Value)
387         Вызывает InlineIconsByTag.Add(IconPair.Key.ToString(), FInlineIconEntry(IconData->DisplayName, IconData->ImageSize, IconData->ResourceObject))
```

<a id="sym-599062"></a>

## UCommonRichTextBlock::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 396 · function

```
void UCommonRichTextBlock::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 396–401

```
398 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
400 Вызывает MyTextScroller.Reset()
```

<a id="sym-599063"></a>

## UCommonRichTextBlock::Serialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 403 · function

```
void UCommonRichTextBlock::Serialize(FArchive & Ar)
```

AST · строки 403–412

```
405 Вызывает Super::Serialize(Ar)
407 Если (Ar.IsLoading() && bDisplayAllCaps_DEPRECATED)
409   Вызывает SetTextTransformPolicy(ETextTransformPolicy::ToUpper)
410   Записывает в bDisplayAllCaps_DEPRECATED значение false
```

<a id="sym-599064"></a>

## UCommonRichTextBlock::SetText

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 414 · function

```
void UCommonRichTextBlock::SetText(const FText & InText)
```

AST · строки 414–430

```
416 Вызывает Super::SetText(InText)
417 Если (MyRichTextBlock.IsValid())
419   Если (CommonUIUtils::ShouldScaleText())
421     Вызывает ApplyTextBlockScale()
423   Вызывает MyRichTextBlock->SetText(InText)
426 Если (bAutoCollapseWithEmptyText)
428   Вызывает SetVisibility(InText.IsEmpty() ? ESlateVisibility::Collapsed : ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-599065"></a>

## UCommonRichTextBlock::SetStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 432 · function

```
void UCommonRichTextBlock::SetStyle(const TSubclassOf<UCommonTextStyle> & InStyle)
```

AST · строки 432–436

```
434 Записывает в DefaultTextStyleOverrideClass значение InStyle
435 Вызывает SynchronizeProperties()
```

<a id="sym-599066"></a>

## UCommonRichTextBlock::SetScrollingEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 438 · function

```
void UCommonRichTextBlock::SetScrollingEnabled(bool bInIsScrollingEnabled)
```

AST · строки 438–442

```
440 Записывает в bIsScrollingEnabled значение bInIsScrollingEnabled
441 Вызывает SynchronizeProperties()
```

<a id="sym-599067"></a>

## UCommonRichTextBlock::OnCreationFromPalette

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 446 · function

```
void UCommonRichTextBlock::OnCreationFromPalette()
```

AST · строки 446–450

```
448 Записывает в DefaultTextStyleOverrideClass значение ICommonUIModule::GetEditorSettings().GetTemplateTextStyle()
449 Вызывает RefreshOverrideStyle()
```

<a id="sym-599068"></a>

## UCommonRichTextBlock::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 452 · function

```
const FText UCommonRichTextBlock::GetPaletteCategory()
```

AST · строки 452–455

```
454 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-599069"></a>

## UCommonRichTextBlock::CanEditChange

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 457 · function

```
bool UCommonRichTextBlock::CanEditChange(const FProperty * InProperty) const
```

AST с фрагментами · строки 457–478

```
459 Объявляет — const FName PropertyName = InProperty->GetFName();
461 Если (DefaultTextStyleOverrideClass)
463   Если (PropertyName.IsEqual(TEXT("DefaultTextStyleOverride")) || PropertyName.IsEqual(TEXT("MinDesiredWidth")))
466     Возвращает false
470 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (bAutoCollapseWithEmptyText && PropertyName.IsEqual(GET_MEMBER_NAME_CHECKED(UCommonRichTextBlock, Visibility)))
473 Возвращает false
475 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Super::CanEditChange(InProperty);
```

<a id="sym-599070"></a>

## UCommonRichTextBlock::EscapeStringForRichText

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 482 · function

```
FString UCommonRichTextBlock::EscapeStringForRichText(FString InString)
```

AST · строки 482–498

```
484 Объявляет — TSharedRef<FDefaultRichTextMarkupWriter> Writer = FDefaultRichTextMarkupWriter::GetStaticInstance();
485 Объявляет — FString Result;
486 Объявляет — TArray<IRichTextMarkupWriter::FRichTextLine> Line;
487 Вызывает Line.Add( IRichTextMarkupWriter::FRichTextLine { { IRichTextMarkupWriter::FRichTextRun(FRunInfo(), MoveTemp(InString)) } } )
495 Вызывает Writer->Write(Line, Result)
497 Возвращает Result
```

<a id="sym-599071"></a>

## UCommonRichTextBlock::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 500 · function

```
TSharedRef<SWidget> UCommonRichTextBlock::RebuildWidget()
```

AST · строки 500–531

```
502 Объявляет — const UCommonTextScrollStyle* TextScrollStyle = ScrollStyle.GetDefaultObject();
503 Если (!TextScrollStyle)
505   Возвращает Super::RebuildWidget()
510 Если (GetClipping() == EWidgetClipping::Inherit)
512   Вызывает SetClipping(EWidgetClipping::OnDemand)
515 Записывает в MyTextScroller значение SNew(STextScroller) .ScrollOptions(TextScrollStyle->ToScrollOptions()) .ScrollOrientation(ScrollOrientation) [ Super::RebuildWidget() ]
524 Вызывает MyRichTextBlock->SetVisibility(EVisibility::SelfHitTestInvisible)
526 Ветка препроцессора — #if WIDGET_INCLUDE_RELFECTION_METADATA
527   Вызывает MyRichTextBlock->AddMetadata<FReflectionMetaData>(MakeShared<FReflectionMetaData>(GetFName(), GetClass(), this, GetSourceAssetOrClass()))
530 Возвращает MyTextScroller.ToSharedRef()
```

<a id="sym-599072"></a>

## UCommonRichTextBlock::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 533 · function

```
void UCommonRichTextBlock::SynchronizeProperties()
```

AST · строки 533–573

```
535 Вызывает Super::SynchronizeProperties()
537 Если (bAutoCollapseWithEmptyText)
539   Вызывает SetVisibility(GetText().IsEmpty() ? ESlateVisibility::Collapsed : ESlateVisibility::SelfHitTestInvisible)
542 Вызывает RefreshOverrideStyle()
544 Если (MyRichTextBlock.IsValid())
546   Если (CommonUIUtils::ShouldScaleText() && DefaultTextStyleOverrideClass.GetDefaultObject() == nullptr)
548     Вызывает ApplyTextBlockScale()
552 Если (MyTextScroller.IsValid())
554   Если (bIsScrollingEnabled)
556     Вызывает MyTextScroller->StartScrolling()
558     Если (MyRichTextBlock.IsValid())
560       Вызывает MyRichTextBlock->SetOverflowPolicy(ETextOverflowPolicy::Clip)
563   Иначе
565     Вызывает MyTextScroller->SuspendScrolling()
567     Если (MyRichTextBlock.IsValid())
569       Вызывает MyRichTextBlock->SetOverflowPolicy(TOptional<ETextOverflowPolicy>())
```

<a id="sym-599073"></a>

## UCommonRichTextBlock::ApplyUpdatedDefaultTextStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 575 · function

```
void UCommonRichTextBlock::ApplyUpdatedDefaultTextStyle()
```

AST · строки 575–583

```
577 Вызывает Super::ApplyUpdatedDefaultTextStyle()
579 Если (CommonUIUtils::ShouldScaleText())
581   Вызывает ApplyTextBlockScale()
```

<a id="sym-599074"></a>

## UCommonRichTextBlock::CreateDecorators

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 585 · function

```
void UCommonRichTextBlock::CreateDecorators(TArray<TSharedRef<ITextDecorator>> & OutDecorators)
```

AST · строки 585–591

```
587 Вызывает Super::CreateDecorators(OutDecorators)
589 Вызывает OutDecorators.Add(FCommonRichTextDecorator::CreateInstance(*this))
590 Вызывает OutDecorators.Add(FCommonDecorator_InlineIcon::CreateInstance(*this))
```

<a id="sym-599075"></a>

## UCommonRichTextBlock::RefreshOverrideStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 593 · function

```
void UCommonRichTextBlock::RefreshOverrideStyle()
```

AST · строки 593–602

```
595 Если (const UCommonTextStyle* DefaultStyleClass = DefaultTextStyleOverrideClass.GetDefaultObject())
597   Объявляет — FTextBlockStyle DefaultStyle;
598   Вызывает DefaultStyleClass->ToTextBlockStyle(DefaultStyle)
600   Вызывает SetDefaultTextStyle(DefaultStyle)
```

<a id="sym-599076"></a>

## UCommonRichTextBlock::ApplyTextBlockScale

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRichTextBlock.cpp, строка 604 · function

```
void UCommonRichTextBlock::ApplyTextBlockScale() const
```

AST · строки 604–626

```
606 Если (MyRichTextBlock.IsValid())
608   Объявляет — float Scale = 1.0f;
609   Если (CommonUIUtils::ShouldDisplayMobileUISizes())
611     Записывает в Scale значение GetMobileTextBlockScale()
613   Иначе
613     Если (CommonUIUtils::UISmallTextScaling > 0.0f)
615       Если (GetCurrentDefaultTextStyle().Font.Size <= CommonUIUtils::UISmallTextScalingThresholdMax)
617         Записывает в Scale значение CommonUIUtils::UISmallTextScaling
620     Иначе
622       Вызывает checkNoEntry()
624   Вызывает MyRichTextBlock->SetTextBlockScale(Scale)
```

<a id="sym-599077"></a>

## UCommonRotator::UCommonRotator

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRotator.cpp, строка 13 · function

```
UCommonRotator::UCommonRotator(const FObjectInitializer & ObjectInitializer)
```

Передаёт управление SetIsFocusable с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает SetIsFocusable(true)
```

<a id="sym-599078"></a>

## UCommonRotator::Initialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRotator.cpp, строка 18 · function

```
bool UCommonRotator::Initialize()
```

AST · строки 18–28

```
20 Если (Super::Initialize())
22   Вызывает OnNavigation.BindUObject(this, &UCommonRotator::HandleNavigation)
24   Возвращает true
27 Возвращает false
```

<a id="sym-599079"></a>

## UCommonRotator::NativeOnNavigation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRotator.cpp, строка 30 · function

```
FNavigationReply UCommonRotator::NativeOnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent,const FNavigationReply & InDefaultReply)
```

AST · строки 30–40

```
32 Выбор ветви — switch (InNavigationEvent.GetNavigationType())
34   Ветка EUINavigation::Left
35   Ветка EUINavigation::Right
36     Возвращает FNavigationReply::Custom(OnNavigation)
37   Ветка default
38     Возвращает InDefaultReply
```

<a id="sym-599080"></a>

## UCommonRotator::HandleNavigation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRotator.cpp, строка 42 · function

```
TSharedPtr<SWidget> UCommonRotator::HandleNavigation(EUINavigation UINavigation)
```

AST · строки 42–54

```
44 Если (UINavigation == EUINavigation::Left)
46   Вызывает ShiftTextLeftInternal(true)
48 Иначе
48   Если (UINavigation == EUINavigation::Right)
50     Вызывает ShiftTextRightInternal(true)
53 Возвращает nullptr
```

<a id="sym-599081"></a>

## UCommonRotator::PopulateTextLabels

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRotator.cpp, строка 56 · function

```
void UCommonRotator::PopulateTextLabels(TArray<FText> Labels)
```

AST · строки 56–62

```
58 Записывает в TextLabels значение Labels
59 Записывает в SelectedIndex значение 0
61 Вызывает BP_OnOptionsPopulated(TextLabels.Num())
```

<a id="sym-599082"></a>

## UCommonRotator::GetSelectedText

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRotator.cpp, строка 64 · function

```
FText UCommonRotator::GetSelectedText() const
```

Возвращает результат MyText->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает MyText->GetText()
```

<a id="sym-599083"></a>

## UCommonRotator::SetSelectedItem

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRotator.cpp, строка 69 · function

```
void UCommonRotator::SetSelectedItem(int32 InIndex)
```

AST · строки 69–82

```
71 Если (TextLabels.IsValidIndex(InIndex))
73   Записывает в SelectedIndex значение InIndex
74   Вызывает MyText->SetText(TextLabels[SelectedIndex])
76   Вызывает BP_OnOptionSelected(SelectedIndex)
78 Иначе
80   Вызывает UE_LOGF(LogCommonUI, Warning, "Trying to set CommonRotator to an out of bounds index: %i", InIndex)
```

<a id="sym-599084"></a>

## UCommonRotator::ShiftTextLeft

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRotator.cpp, строка 84 · function

```
void UCommonRotator::ShiftTextLeft()
```

Передаёт управление ShiftTextLeftInternal с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает ShiftTextLeftInternal(false)
```

<a id="sym-599085"></a>

## UCommonRotator::ShiftTextLeftInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRotator.cpp, строка 89 · function

```
void UCommonRotator::ShiftTextLeftInternal(bool bFromNavigation)
```

AST с фрагментами · строки 89–121

```
91 Если (IsInteractionEnabled())
93   Если (SelectedIndex <= 0)
95     Записывает в SelectedIndex значение TextLabels.Num() - 1
97   Иначе
99     Операция — SelectedIndex--
102   Если (TextLabels.IsValidIndex(SelectedIndex))
104     Вызывает SetSelectedItem(SelectedIndex)
106     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (OnRotated.IsBound())
109     Вызывает OnRotated.Broadcast(SelectedIndex)
111     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (OnRotatedWithDirection.IsBound())
115     Вызывает OnRotatedWithDirection.Broadcast(SelectedIndex, ERotatorDirection::Left)
118     Вызывает OnRotatedEvent.Broadcast(SelectedIndex, bFromNavigation)
```

<a id="sym-599086"></a>

## UCommonRotator::ShiftTextRight

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRotator.cpp, строка 123 · function

```
void UCommonRotator::ShiftTextRight()
```

Передаёт управление ShiftTextRightInternal с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает ShiftTextRightInternal(false)
```

<a id="sym-599087"></a>

## UCommonRotator::ShiftTextRightInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonRotator.cpp, строка 128 · function

```
void UCommonRotator::ShiftTextRightInternal(bool bFromNavigation)
```

AST с фрагментами · строки 128–160

```
130 Если (IsInteractionEnabled())
132   Если (SelectedIndex >= TextLabels.Num() - 1)
134     Записывает в SelectedIndex значение 0
136   Иначе
138     Операция — SelectedIndex++
141   Если (TextLabels.IsValidIndex(SelectedIndex))
143     Вызывает SetSelectedItem(SelectedIndex)
145     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (OnRotated.IsBound())
148     Вызывает OnRotated.Broadcast(SelectedIndex)
150     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (OnRotatedWithDirection.IsBound())
154     Вызывает OnRotatedWithDirection.Broadcast(SelectedIndex, ERotatorDirection::Right)
157     Вызывает OnRotatedEvent.Broadcast(SelectedIndex, bFromNavigation)
```

<a id="sym-599088"></a>

## UCommonTabListWidgetBase::UCommonTabListWidgetBase

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 14 · function

```
UCommonTabListWidgetBase::UCommonTabListWidgetBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–26

```
15 Инициализирует — : Super(ObjectInitializer) , bAutoListenForInput(false) , bDeferRebuildingTabList(false) , TabButtonGroup(nullptr) , bIsListeningForInput(false) , RegisteredTabsByID() , TabButtonWidgetPool(*this) , ActiveTabID(NAME_None) , bIsRebuildingList(false) , bPendingRebuild(false)
25 Пустое тело функции.
```

<a id="sym-599089"></a>

## UCommonTabListWidgetBase::SetLinkedSwitcher

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 28 · function

```
void UCommonTabListWidgetBase::SetLinkedSwitcher(UCommonAnimatedSwitcher * CommonSwitcher)
```

AST · строки 28–36

```
30 Если (LinkedSwitcher.Get() != CommonSwitcher)
32   Вызывает HandlePreLinkedSwitcherChanged()
33   Записывает в LinkedSwitcher значение CommonSwitcher
34   Вызывает HandlePostLinkedSwitcherChanged()
```

<a id="sym-599090"></a>

## UCommonTabListWidgetBase::GetLinkedSwitcher

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 38 · function

```
UCommonAnimatedSwitcher * UCommonTabListWidgetBase::GetLinkedSwitcher() const
```

Возвращает результат LinkedSwitcher.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LinkedSwitcher.Get()
```

<a id="sym-599091"></a>

## UCommonTabListWidgetBase::RegisterTab

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 43 · function

```
bool UCommonTabListWidgetBase::RegisterTab(FName TabNameID,TSubclassOf<UCommonButtonBase> ButtonWidgetType,UWidget * ContentWidget,const int32 TabIndex)
```

AST · строки 43–134

```
45 Объявляет — bool bAreParametersValid = true;
48 Если (RegisteredTabsByID.Contains(TabNameID))
50   Записывает в bAreParametersValid значение false
51   Вызывает UE_LOGF(LogCommonUI, Warning, "RegisteredTabsByID already contains a tab called [%ls]", *TabNameID.ToString())
55 Если (ButtonWidgetType == nullptr)
57   Записывает в bAreParametersValid значение false
58   Вызывает UE_LOGF(LogCommonUI, Warning, "RegisteredTabsByID missing ButtonWidgetType [%ls]", *TabNameID.ToString())
63 Если (TabButtonGroup == nullptr)
65   Записывает в bAreParametersValid значение false
66   Вызывает UE_LOGF(LogCommonUI, Warning, "RegisteredTabsByID missing TabButtonGroup [%ls]", *TabNameID.ToString())
69 Если (!bAreParametersValid)
71   Возвращает false
75 Объявляет — UCommonButtonBase* const NewTabButton = TabButtonWidgetPool.GetOrCreateInstance<UCommonButtonBase>(ButtonWidgetType);
76 Если (!ensureMsgf(NewTabButton, TEXT("Failed to create tab button. Aborting tab registration.")))
78   Возвращает false
81 Объявляет — const int32 NumRegisteredTabs = RegisteredTabsByID.Num();
82 Объявляет — const int32 NewTabIndex = (TabIndex == INDEX_NONE) ? NumRegisteredTabs : FMath::Clamp(TabIndex, 0, NumRegisteredTabs);
85 Объявляет — const bool bRequiresRebuild = !IsRebuildingList() && (NewTabIndex < NumRegisteredTabs);
87 Если (bRequiresRebuild)
89   Перебор — for (TPair<FName, FCommonRegisteredTabInfo>& Pair : RegisteredTabsByID)
91     Если (NewTabIndex <= Pair.Value.TabIndex)
94       Операция — Pair.Value.TabIndex++
100 Объявляет — FCommonRegisteredTabInfo NewTabInfo;
101 Записывает в NewTabInfo.TabIndex значение NewTabIndex
102 Записывает в NewTabInfo.TabButtonClass значение ButtonWidgetType
103 Записывает в NewTabInfo.TabButton значение NewTabButton
104 Записывает в NewTabInfo.ContentInstance значение ContentWidget
105 Вызывает RegisteredTabsByID.Add(TabNameID, NewTabInfo)
108 Вызывает NewTabButton->SetIsSelectable(true)
109 Вызывает NewTabButton->SetIsToggleable(false)
111 Вызывает TabButtonGroup->AddWidget(NewTabButton)
112 Вызывает HandleTabCreation(TabNameID, NewTabInfo.TabButton)
114 Вызывает OnTabButtonCreation.Broadcast(TabNameID, NewTabInfo.TabButton)
116 Если (bRequiresRebuild)
118   Если (bDeferRebuildingTabList)
120     Если (!bPendingRebuild)
122       Записывает в bPendingRebuild значение true
124       Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UCommonTabListWidgetBase::DeferredRebuildTabList))
127   Иначе
129     Вызывает RebuildTabList()
133 Возвращает true
```

<a id="sym-599092"></a>

## UCommonTabListWidgetBase::RemoveTab

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 136 · function

```
bool UCommonTabListWidgetBase::RemoveTab(FName TabNameID)
```

AST · строки 136–160

```
138 Объявляет — const FCommonRegisteredTabInfo* TabInfo = RegisteredTabsByID.Find(TabNameID);
140 Если (!TabInfo)
142   Возвращает false
145 Если (TabInfo->TabIndex >= 0)
147   Перебор — for (TPair<FName, FCommonRegisteredTabInfo>& RegisteredTabByID : RegisteredTabsByID)
149     Если (RegisteredTabByID.Value.TabIndex > TabInfo->TabIndex)
152       Операция — RegisteredTabByID.Value.TabIndex--
157 Вызывает RemoveTab_Internal(TabNameID, *TabInfo)
159 Возвращает true
```

<a id="sym-599093"></a>

## UCommonTabListWidgetBase::RemoveAllTabs

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 162 · function

```
void UCommonTabListWidgetBase::RemoveAllTabs()
```

AST · строки 162–171

```
164 Объявляет — TArray<FName> RegisteredTabIDs;
165 Вызывает RegisteredTabsByID.GetKeys(RegisteredTabIDs)
166 Перебор — for (const FName& RegisteredTabID : RegisteredTabIDs)
169   Вызывает RemoveTab(RegisteredTabID)
```

<a id="sym-599094"></a>

## UCommonTabListWidgetBase::GetTabCount

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 173 · function

```
int32 UCommonTabListWidgetBase::GetTabCount() const
```

Возвращает результат RegisteredTabsByID.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает RegisteredTabsByID.Num()
```

<a id="sym-599095"></a>

## UCommonTabListWidgetBase::SetListeningForInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 178 · function

```
void UCommonTabListWidgetBase::SetListeningForInput(bool bShouldListen)
```

AST · строки 178–197

```
180 Если (bShouldListen && !TabButtonGroup)
183   Завершает вызов без значения
186 Если (GetUISubsystem() == nullptr)
189   Завершает вызов без значения
192 Если (bShouldListen != bIsListeningForInput)
194   Записывает в bIsListeningForInput значение bShouldListen
195   Вызывает UpdateBindings()
```

<a id="sym-599096"></a>

## UCommonTabListWidgetBase::UpdateBindings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 199 · function

```
void UCommonTabListWidgetBase::UpdateBindings()
```

AST · строки 199–228

```
202 Если (bIsListeningForInput)
204   Объявляет — bool bIsEnhancedInputSupportEnabled = CommonUI::IsEnhancedInputSupportEnabled();
205   Если (bIsEnhancedInputSupportEnabled && NextTabEnhancedInputAction)
207     Записывает в NextTabActionHandle значение RegisterUIActionBinding(FBindUIActionArgs(NextTabEnhancedInputAction, false, FSimpleDelegate::CreateUObject(this, &UCommonTabListWidgetBase::HandleNextTabAction)))
209   Иначе
211     Записывает в NextTabActionHandle значение RegisterUIActionBinding(FBindUIActionArgs(NextTabInputActionData, false, FSimpleDelegate::CreateUObject(this, &UCommonTabListWidgetBase::HandleNextTabAction)))
214   Если (bIsEnhancedInputSupportEnabled && PreviousTabEnhancedInputAction)
216     Записывает в PrevTabActionHandle значение RegisterUIActionBinding(FBindUIActionArgs(PreviousTabEnhancedInputAction, false, FSimpleDelegate::CreateUObject(this, &UCommonTabListWidgetBase::HandlePreviousTabAction)))
218   Иначе
220     Записывает в PrevTabActionHandle значение RegisterUIActionBinding(FBindUIActionArgs(PreviousTabInputActionData, false, FSimpleDelegate::CreateUObject(this, &UCommonTabListWidgetBase::HandlePreviousTabAction)))
223 Иначе
225   Вызывает NextTabActionHandle.Unregister()
226   Вызывает PrevTabActionHandle.Unregister()
```

<a id="sym-599097"></a>

## UCommonTabListWidgetBase::IsRebuildingList

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 230 · function

```
bool UCommonTabListWidgetBase::IsRebuildingList() const
```

AST · строки 230–233

```
232 Возвращает bIsRebuildingList
```

<a id="sym-599098"></a>

## UCommonTabListWidgetBase::SelectTabByID

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 235 · function

```
bool UCommonTabListWidgetBase::SelectTabByID(FName TabNameID,bool bSuppressClickFeedback)
```

AST · строки 235–247

```
237 Перебор — for (auto& TabPair : RegisteredTabsByID)
239   Если (TabPair.Key == TabNameID && ensure(TabPair.Value.TabButton))
241     Вызывает TabPair.Value.TabButton->SetIsSelected(true, !bSuppressClickFeedback)
242     Возвращает true
246 Возвращает false
```

<a id="sym-599099"></a>

## UCommonTabListWidgetBase::GetSelectedTabId

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 249 · function

```
FName UCommonTabListWidgetBase::GetSelectedTabId() const
```

AST · строки 249–263

```
251 Объявляет — FName FoundId = NAME_None;
253 Перебор — for (auto& TabPair : RegisteredTabsByID)
255   Если (TabPair.Value.TabButton != nullptr && TabPair.Value.TabButton->GetSelected())
257     Записывает в FoundId значение TabPair.Key
258     Выходит из ближайшего цикла или switch — break;
262 Возвращает FoundId
```

<a id="sym-599100"></a>

## UCommonTabListWidgetBase::GetTabIdAtIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 265 · function

```
FName UCommonTabListWidgetBase::GetTabIdAtIndex(int32 Index) const
```

AST · строки 265–282

```
267 Объявляет — FName FoundId = NAME_None;
269 Если (ensure(Index < RegisteredTabsByID.Num()))
271   Перебор — for (auto& TabPair : RegisteredTabsByID)
273     Если (TabPair.Value.TabIndex == Index)
275       Записывает в FoundId значение TabPair.Key
276       Выходит из ближайшего цикла или switch — break;
281 Возвращает FoundId
```

<a id="sym-599101"></a>

## UCommonTabListWidgetBase::SetTabVisibility

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 284 · function

```
void UCommonTabListWidgetBase::SetTabVisibility(FName TabNameID,ESlateVisibility NewVisibility)
```

AST · строки 284–304

```
286 Перебор — for (auto& TabPair : RegisteredTabsByID)
288   Если (TabPair.Key == TabNameID && ensure(TabPair.Value.TabButton))
290     Вызывает TabPair.Value.TabButton->SetVisibility(NewVisibility)
292     Если (NewVisibility == ESlateVisibility::Collapsed || NewVisibility == ESlateVisibility::Hidden)
294       Вызывает TabPair.Value.TabButton->SetIsInteractionEnabled(false)
296     Иначе
298       Вызывает TabPair.Value.TabButton->SetIsInteractionEnabled(true)
301     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-599102"></a>

## UCommonTabListWidgetBase::SetTabEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 306 · function

```
void UCommonTabListWidgetBase::SetTabEnabled(FName TabNameID,bool bEnable)
```

AST · строки 306–324

```
308 Перебор — for (auto& TabPair : RegisteredTabsByID)
310   Если (TabPair.Key == TabNameID && ensure(TabPair.Value.TabButton))
312     Если (bEnable)
314       Вызывает TabPair.Value.TabButton->SetIsEnabled(true)
316     Иначе
318       Вызывает TabPair.Value.TabButton->SetIsEnabled(false)
321     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-599103"></a>

## UCommonTabListWidgetBase::SetTabInteractionEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 326 · function

```
void UCommonTabListWidgetBase::SetTabInteractionEnabled(FName TabNameID,bool bEnable)
```

AST · строки 326–344

```
328 Перебор — for (auto& TabPair : RegisteredTabsByID)
330   Если (TabPair.Key == TabNameID && ensure(TabPair.Value.TabButton))
332     Если (bEnable)
334       Вызывает TabPair.Value.TabButton->SetIsInteractionEnabled(true)
336     Иначе
338       Вызывает TabPair.Value.TabButton->SetIsInteractionEnabled(false)
341     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-599104"></a>

## UCommonTabListWidgetBase::DisableTabWithReason

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 346 · function

```
void UCommonTabListWidgetBase::DisableTabWithReason(FName TabNameID,const FText & Reason)
```

AST · строки 346–356

```
348 Перебор — for (auto& TabPair : RegisteredTabsByID)
350   Если (TabPair.Key == TabNameID && ensure(TabPair.Value.TabButton))
352     Вызывает TabPair.Value.TabButton->DisableButtonWithReason(Reason)
353     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-599105"></a>

## UCommonTabListWidgetBase::GetTabButtonBaseByID

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 358 · function

```
UCommonButtonBase * UCommonTabListWidgetBase::GetTabButtonBaseByID(FName TabNameID) const
```

AST · строки 358–366

```
360 Если (const FCommonRegisteredTabInfo* TabInfo = RegisteredTabsByID.Find(TabNameID))
362   Возвращает TabInfo->TabButton
365 Возвращает nullptr
```

<a id="sym-599106"></a>

## UCommonTabListWidgetBase::HasTabContentWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 368 · function

```
bool UCommonTabListWidgetBase::HasTabContentWidget(const FName TabNameId) const
```

AST · строки 368–372

```
370 Объявляет — const FCommonRegisteredTabInfo* FoundTabInfo = RegisteredTabsByID.Find(TabNameId);
371 Возвращает FoundTabInfo && FoundTabInfo->ContentInstance != nullptr
```

<a id="sym-599107"></a>

## UCommonTabListWidgetBase::RegisterTabContentWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 374 · function

```
bool UCommonTabListWidgetBase::RegisterTabContentWidget(const FName TabNameId,UWidget * ContentWidget)
```

AST · строки 374–409

```
376 Если (!ensure(ContentWidget))
378   Возвращает false
381 Объявляет — FCommonRegisteredTabInfo* FoundTabInfo = RegisteredTabsByID.Find(TabNameId);
382 Если (!ensure(FoundTabInfo))
384   Возвращает false
387 Объявляет — UWidget* OldContentWidget = FoundTabInfo->ContentInstance;
388 Записывает в FoundTabInfo->ContentInstance значение ContentWidget
390 Если (UCommonAnimatedSwitcher* Switcher = LinkedSwitcher.Get())
393   Если (OldContentWidget != nullptr)
395     Вызывает Switcher->RemoveChild(OldContentWidget)
399   Вызывает Switcher->AddChild(ContentWidget)
402   Если (TabNameId == GetSelectedTabId())
404     Вызывает Switcher->SetActiveWidget(ContentWidget)
408 Возвращает true
```

<a id="sym-599108"></a>

## UCommonTabListWidgetBase::SetSelectionRequired

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 411 · function

```
void UCommonTabListWidgetBase::SetSelectionRequired(bool bSelectionRequired)
```

AST · строки 411–417

```
413 Если (TabButtonGroup)
415   Вызывает TabButtonGroup->SetSelectionRequired(bSelectionRequired)
```

<a id="sym-599109"></a>

## UCommonTabListWidgetBase::NativeOnInitialized

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 419 · function

```
void UCommonTabListWidgetBase::NativeOnInitialized()
```

AST · строки 419–427

```
421 Вызывает Super::NativeOnInitialized()
424 Записывает в TabButtonGroup значение NewObject<UCommonButtonGroupBase>(this)
425 Вызывает SetSelectionRequired(true)
426 Вызывает TabButtonGroup->OnSelectedButtonBaseChanged.AddDynamic(this, &UCommonTabListWidgetBase::HandleTabButtonSelected)
```

<a id="sym-599110"></a>

## UCommonTabListWidgetBase::NativeConstruct

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 429 · function

```
void UCommonTabListWidgetBase::NativeConstruct()
```

AST · строки 429–437

```
431 Вызывает Super::NativeConstruct()
433 Если (bAutoListenForInput)
435   Вызывает SetListeningForInput(true)
```

<a id="sym-599111"></a>

## UCommonTabListWidgetBase::NativeDestruct

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 439 · function

```
void UCommonTabListWidgetBase::NativeDestruct()
```

AST · строки 439–456

```
441 Вызывает Super::NativeDestruct()
443 Вызывает SetListeningForInput(false)
445 Записывает в ActiveTabID значение NAME_None
448 Вызывает SetSelectionRequired(false)
449 Вызывает RemoveAllTabs()
450 Вызывает SetSelectionRequired(true)
452 Если (TabButtonGroup)
454   Вызывает TabButtonGroup->RemoveAll()
```

<a id="sym-599112"></a>

## UCommonTabListWidgetBase::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 458 · function

```
void UCommonTabListWidgetBase::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 458–463

```
460 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
462 Вызывает TabButtonWidgetPool.ResetPool()
```

<a id="sym-599113"></a>

## UCommonTabListWidgetBase::HandlePreLinkedSwitcherChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 465 · function

```
void UCommonTabListWidgetBase::HandlePreLinkedSwitcherChanged()
```

Передаёт управление HandlePreLinkedSwitcherChanged_BP без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 465–468

```
467 Вызывает HandlePreLinkedSwitcherChanged_BP()
```

<a id="sym-599114"></a>

## UCommonTabListWidgetBase::HandlePostLinkedSwitcherChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 470 · function

```
void UCommonTabListWidgetBase::HandlePostLinkedSwitcherChanged()
```

Передаёт управление HandlePostLinkedSwitcherChanged_BP без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 470–473

```
472 Вызывает HandlePostLinkedSwitcherChanged_BP()
```

<a id="sym-599115"></a>

## UCommonTabListWidgetBase::HandleTabCreation_Implementation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 475 · function

```
void UCommonTabListWidgetBase::HandleTabCreation_Implementation(FName TabNameID,UCommonButtonBase * TabButton)
```

AST · строки 475–477

```
476 Пустое тело функции.
```

<a id="sym-599116"></a>

## UCommonTabListWidgetBase::HandleTabRemoval_Implementation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 479 · function

```
void UCommonTabListWidgetBase::HandleTabRemoval_Implementation(FName TabNameID,UCommonButtonBase * TabButton)
```

AST · строки 479–481

```
480 Пустое тело функции.
```

<a id="sym-599117"></a>

## UCommonTabListWidgetBase::GetRegisteredTabsByID

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 483 · function

```
const TMap<FName,FCommonRegisteredTabInfo> & UCommonTabListWidgetBase::GetRegisteredTabsByID() const
```

Границы Ctags · строки 483–486

```
485 Возвращает RegisteredTabsByID
```

<a id="sym-599118"></a>

## UCommonTabListWidgetBase::HandleTabButtonSelected

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 488 · function

```
void UCommonTabListWidgetBase::HandleTabButtonSelected(UCommonButtonBase * SelectedTabButton,int32 ButtonIndex)
```

AST · строки 488–507

```
490 Перебор — for (auto& TabPair : RegisteredTabsByID)
492   Объявляет — FCommonRegisteredTabInfo& TabInfo = TabPair.Value;
494   Если (TabInfo.TabButton == SelectedTabButton)
496     Записывает в ActiveTabID значение TabPair.Key
498     Если (TabInfo.ContentInstance && LinkedSwitcher.IsValid())
501       Вызывает LinkedSwitcher->SetActiveWidget(TabInfo.ContentInstance)
504     Вызывает OnTabSelected.Broadcast(TabPair.Key)
```

<a id="sym-599119"></a>

## UCommonTabListWidgetBase::HandleNextTabInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 509 · function

```
void UCommonTabListWidgetBase::HandleNextTabInputAction(bool & bPassThrough)
```

Передаёт управление HandleNextTabAction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 509–512

```
511 Вызывает HandleNextTabAction()
```

<a id="sym-599120"></a>

## UCommonTabListWidgetBase::HandleNextTabAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 514 · function

```
void UCommonTabListWidgetBase::HandleNextTabAction()
```

AST · строки 514–520

```
516 Если (ensure(TabButtonGroup))
518   Вызывает TabButtonGroup->SelectNextButton(bShouldWrapNavigation)
```

<a id="sym-599121"></a>

## UCommonTabListWidgetBase::HandlePreviousTabInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 522 · function

```
void UCommonTabListWidgetBase::HandlePreviousTabInputAction(bool & bPassThrough)
```

Передаёт управление HandlePreviousTabAction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 522–525

```
524 Вызывает HandlePreviousTabAction()
```

<a id="sym-599122"></a>

## UCommonTabListWidgetBase::HandlePreviousTabAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 527 · function

```
void UCommonTabListWidgetBase::HandlePreviousTabAction()
```

AST · строки 527–533

```
529 Если (ensure(TabButtonGroup))
531   Вызывает TabButtonGroup->SelectPreviousButton(bShouldWrapNavigation)
```

<a id="sym-599123"></a>

## UCommonTabListWidgetBase::DeferredRebuildTabList

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 535 · function

```
bool UCommonTabListWidgetBase::DeferredRebuildTabList(float DeltaTime)
```

AST · строки 535–540

```
537 Записывает в bPendingRebuild значение false
538 Вызывает RebuildTabList()
539 Возвращает false
```

<a id="sym-599124"></a>

## UCommonTabListWidgetBase::RebuildTabList

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 542 · function

```
void UCommonTabListWidgetBase::RebuildTabList()
```

AST · строки 542–585

```
545 Записывает в bIsRebuildingList значение true
548 Объявляет — TMap<FName, FCommonRegisteredTabInfo> CachedRegisteredTabsByID = RegisteredTabsByID;
551 Объявляет — const FName CachedActiveTabID = ActiveTabID;
554 Вызывает SetSelectionRequired(false)
555 Вызывает TabButtonGroup->DeselectAll()
558 Вызывает RemoveAllTabs()
561 Перебор — for (const TPair<FName, FCommonRegisteredTabInfo>& Pair : CachedRegisteredTabsByID)
563   Объявляет — const FName& TabID = Pair.Key;
564   Объявляет — const FCommonRegisteredTabInfo& TabInfo = Pair.Value;
565   Вызывает RegisterTab( TabID, TabInfo.TabButtonClass, TabInfo.ContentInstance, TabInfo.TabIndex )
574 Записывает в bIsRebuildingList значение false
577 Объявляет — constexpr bool bSuppressClickFeedback = true;
578 Вызывает SelectTabByID(CachedActiveTabID, bSuppressClickFeedback)
581 Вызывает SetSelectionRequired(true)
584 Вызывает OnTabListRebuilt.Broadcast()
```

<a id="sym-599125"></a>

## UCommonTabListWidgetBase::RemoveTab_Internal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTabListWidgetBase.cpp, строка 587 · function

```
void UCommonTabListWidgetBase::RemoveTab_Internal(const FName TabNameID,const FCommonRegisteredTabInfo & TabInfo)
```

AST · строки 587–603

```
589 Объявляет — UCommonButtonBase* const TabButton = TabInfo.TabButton;
591 Если (TabButton)
593   Вызывает TabButtonGroup->RemoveWidget(TabButton)
594   Вызывает TabButton->RemoveFromParent()
595   Вызывает TabButtonWidgetPool.Release(TabButton)
598 Вызывает RegisteredTabsByID.Remove(TabNameID)
601 Вызывает HandleTabRemoval(TabNameID, TabButton)
602 Вызывает OnTabButtonRemoval.Broadcast(TabNameID, TabButton)
```

<a id="sym-599126"></a>

## UCommonTextScrollStyle::ToScrollOptions

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 15 · function

```
FTextScrollerOptions UCommonTextScrollStyle::ToScrollOptions() const
```

AST · строки 15–24

```
17 Объявляет — FTextScrollerOptions ScrollOptions;
18 Записывает в ScrollOptions.Speed значение Speed
19 Записывает в ScrollOptions.StartDelay значение StartDelay
20 Записывает в ScrollOptions.EndDelay значение EndDelay
21 Записывает в ScrollOptions.FadeInDelay значение FadeInDelay
22 Записывает в ScrollOptions.FadeOutDelay значение FadeOutDelay
23 Возвращает ScrollOptions
```

<a id="sym-599127"></a>

## UCommonTextStyle::UCommonTextStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 29 · function

```
UCommonTextStyle::UCommonTextStyle()
```

AST · строки 29–34

```
30 Инициализирует — : Color(FLinearColor::Black) , LineHeightPercentage(1.0f) , ApplyLineHeightToBottomLine(true)
33 Пустое тело функции.
```

<a id="sym-599128"></a>

## UCommonTextStyle::GetFont

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 36 · function

```
void UCommonTextStyle::GetFont(FSlateFontInfo & OutFont) const
```

Выполняет присваивание OutFont из Font. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в OutFont значение Font
```

<a id="sym-599129"></a>

## UCommonTextStyle::GetColor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 41 · function

```
void UCommonTextStyle::GetColor(FLinearColor & OutColor) const
```

Выполняет присваивание OutColor из Color. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в OutColor значение Color
```

<a id="sym-599130"></a>

## UCommonTextStyle::GetMargin

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 46 · function

```
void UCommonTextStyle::GetMargin(FMargin & OutMargin) const
```

Выполняет присваивание OutMargin из Margin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в OutMargin значение Margin
```

<a id="sym-599131"></a>

## UCommonTextStyle::GetLineHeightPercentage

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 51 · function

```
float UCommonTextStyle::GetLineHeightPercentage() const
```

AST · строки 51–54

```
53 Возвращает LineHeightPercentage
```

<a id="sym-599132"></a>

## UCommonTextStyle::GetApplyLineHeightToBottomLine

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 56 · function

```
bool UCommonTextStyle::GetApplyLineHeightToBottomLine() const
```

AST · строки 56–59

```
58 Возвращает ApplyLineHeightToBottomLine
```

<a id="sym-599133"></a>

## UCommonTextStyle::GetShadowOffset

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 61 · function

```
void UCommonTextStyle::GetShadowOffset(FVector2D & OutShadowOffset) const
```

Выполняет присваивание OutShadowOffset из ShadowOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в OutShadowOffset значение ShadowOffset
```

<a id="sym-599134"></a>

## UCommonTextStyle::GetShadowColor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 66 · function

```
void UCommonTextStyle::GetShadowColor(FLinearColor & OutColor) const
```

Выполняет присваивание OutColor из ShadowColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в OutColor значение ShadowColor
```

<a id="sym-599135"></a>

## UCommonTextStyle::GetStrikeBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 71 · function

```
void UCommonTextStyle::GetStrikeBrush(FSlateBrush & OutStrikeBrush) const
```

Выполняет присваивание OutStrikeBrush из StrikeBrush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в OutStrikeBrush значение StrikeBrush
```

<a id="sym-599136"></a>

## UCommonTextStyle::ToTextBlockStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 76 · function

```
void UCommonTextStyle::ToTextBlockStyle(FTextBlockStyle & OutTextBlockStyle) const
```

AST · строки 76–83

```
78 Вызывает OutTextBlockStyle.SetFont(Font).SetColorAndOpacity(Color).SetStrikeBrush(StrikeBrush)
79 Если (bUsesDropShadow)
81   Вызывает OutTextBlockStyle.SetShadowOffset(ShadowOffset).SetShadowColorAndOpacity(ShadowColor)
```

<a id="sym-599137"></a>

## UCommonTextStyle::ApplyToTextBlock

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 85 · function

```
void UCommonTextStyle::ApplyToTextBlock(const TSharedRef<STextBlock> & TextBlock) const
```

AST · строки 85–103

```
87 Вызывает TextBlock->SetFont(Font)
88 Вызывает TextBlock->SetStrikeBrush(&StrikeBrush)
89 Вызывает TextBlock->SetMargin(Margin)
90 Вызывает TextBlock->SetLineHeightPercentage(LineHeightPercentage)
91 Вызывает TextBlock->SetApplyLineHeightToBottomLine(ApplyLineHeightToBottomLine)
92 Вызывает TextBlock->SetColorAndOpacity(Color)
93 Если (bUsesDropShadow)
95   Вызывает TextBlock->SetShadowOffset(ShadowOffset)
96   Вызывает TextBlock->SetShadowColorAndOpacity(ShadowColor)
98 Иначе
100   Вызывает TextBlock->SetShadowOffset(FVector2D::ZeroVector)
101   Вызывает TextBlock->SetShadowColorAndOpacity(FLinearColor::Transparent)
```

<a id="sym-599138"></a>

## UCommonTextBlock::UCommonTextBlock

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 108 · function

```
UCommonTextBlock::UCommonTextBlock(const FObjectInitializer & ObjectInitializer)
```

AST · строки 108–113

```
109 Инициализирует — : Super(ObjectInitializer)
111 Вызывает SetVisibilityInternal(ESlateVisibility::SelfHitTestInvisible)
112 Вызывает SetClipping(EWidgetClipping::Inherit)
```

<a id="sym-599139"></a>

## UCommonTextBlock::PostInitProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 115 · function

```
void UCommonTextBlock::PostInitProperties()
```

AST · строки 115–120

```
117 Вызывает Super::PostInitProperties()
119 Вызывает UpdateFromStyle()
```

<a id="sym-599140"></a>

## UCommonTextBlock::PostLoad

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 122 · function

```
void UCommonTextBlock::PostLoad()
```

AST · строки 122–295

```
124 Вызывает Super::PostLoad()
126 Ветка препроцессора — #if WITH_EDITOR
128   Если (!Style && !bStyleNoLongerNeedsConversion && !IsRunningDedicatedServer())
130     Объявляет — UCommonUIEditorSettings& Settings = ICommonUIModule::GetEditorSettings();
131     Вызывает Settings.ConditionalPostLoad()
132     Объявляет — TSubclassOf<UCommonTextStyle> DefaultStyle = Settings.GetTemplateTextStyle();
133     Объявляет — UCommonTextStyle* DefaultStyleCDO = DefaultStyle ? Cast<UCommonTextStyle>(DefaultStyle->GetDefaultObject(false)) : nullptr;
134     Если (DefaultStyleCDO)
136       Вызывает DefaultStyleCDO->ConditionalPostLoad()
137       Объявляет — UCommonTextBlock* CDO = CastChecked<UCommonTextBlock>(GetClass()->GetDefaultObject());
138       Объявляет — bool bAllDefaults = true;
142       Объявляет — bool bFontHasChanged = false;
143       Объявляет — FSlateFontInfo MyFont = GetFont();
144       Объявляет — const FSlateFontInfo& CDOFont = CDO->GetFont();
145       Если (MyFont.FontObject == CDOFont.FontObject)
147         Записывает в MyFont.FontObject значение DefaultStyleCDO->Font.FontObject
148         Записывает в bFontHasChanged значение true
150       Если (MyFont.FontMaterial == CDOFont.FontMaterial)
152         Записывает в MyFont.FontMaterial значение DefaultStyleCDO->Font.FontMaterial
153         Записывает в bFontHasChanged значение true
155       Если (MyFont.OutlineSettings.OutlineSize == CDOFont.OutlineSettings.OutlineSize)
157         Записывает в MyFont.OutlineSettings.OutlineSize значение DefaultStyleCDO->Font.OutlineSettings.OutlineSize
158         Записывает в bFontHasChanged значение true
160       Если (MyFont.OutlineSettings.bSeparateFillAlpha == CDOFont.OutlineSettings.bSeparateFillAlpha)
162         Записывает в MyFont.OutlineSettings.bSeparateFillAlpha значение DefaultStyleCDO->Font.OutlineSettings.bSeparateFillAlpha
163         Записывает в bFontHasChanged значение true
165       Если (MyFont.OutlineSettings.bApplyOutlineToDropShadows == CDOFont.OutlineSettings.bApplyOutlineToDropShadows)
167         Записывает в MyFont.OutlineSettings.bApplyOutlineToDropShadows значение DefaultStyleCDO->Font.OutlineSettings.bApplyOutlineToDropShadows
168         Записывает в bFontHasChanged значение true
170       Если (MyFont.OutlineSettings.OutlineMaterial == CDOFont.OutlineSettings.OutlineMaterial)
172         Записывает в MyFont.OutlineSettings.OutlineMaterial значение DefaultStyleCDO->Font.OutlineSettings.OutlineMaterial
173         Записывает в bFontHasChanged значение true
175       Если (MyFont.OutlineSettings.OutlineColor.R == CDOFont.OutlineSettings.OutlineColor.R)
177         Записывает в MyFont.OutlineSettings.OutlineColor.R значение DefaultStyleCDO->Font.OutlineSettings.OutlineColor.R
178         Записывает в bFontHasChanged значение true
180       Если (MyFont.OutlineSettings.OutlineColor.G == CDOFont.OutlineSettings.OutlineColor.G)
182         Записывает в MyFont.OutlineSettings.OutlineColor.G значение DefaultStyleCDO->Font.OutlineSettings.OutlineColor.G
183         Записывает в bFontHasChanged значение true
185       Если (MyFont.OutlineSettings.OutlineColor.B == CDOFont.OutlineSettings.OutlineColor.B)
187         Записывает в MyFont.OutlineSettings.OutlineColor.B значение DefaultStyleCDO->Font.OutlineSettings.OutlineColor.B
188         Записывает в bFontHasChanged значение true
190       Если (MyFont.OutlineSettings.OutlineColor.A == CDOFont.OutlineSettings.OutlineColor.A)
192         Записывает в MyFont.OutlineSettings.OutlineColor.A значение DefaultStyleCDO->Font.OutlineSettings.OutlineColor.A
193         Записывает в bFontHasChanged значение true
195       Если (MyFont.TypefaceFontName == CDOFont.TypefaceFontName)
197         Записывает в MyFont.TypefaceFontName значение DefaultStyleCDO->Font.TypefaceFontName
198         Записывает в bFontHasChanged значение true
200       Если (MyFont.Size == CDOFont.Size)
202         Записывает в MyFont.Size значение DefaultStyleCDO->Font.Size
203         Записывает в bFontHasChanged значение true
206       Если (bFontHasChanged)
208         Вызывает SetFont(MyFont)
210       Записывает в bAllDefaults значение bAllDefaults && !bFontHasChanged
214       Если (Margin.Left == CDO->Margin.Left)
214         Записывает в Margin.Left значение DefaultStyleCDO->Margin.Left
214       Иначе
214         Записывает в bAllDefaults значение false
215       Если (Margin.Top == CDO->Margin.Top)
215         Записывает в Margin.Top значение DefaultStyleCDO->Margin.Top
215       Иначе
215         Записывает в bAllDefaults значение false
216       Если (Margin.Right == CDO->Margin.Right)
216         Записывает в Margin.Right значение DefaultStyleCDO->Margin.Right
216       Иначе
216         Записывает в bAllDefaults значение false
217       Если (Margin.Bottom == CDO->Margin.Bottom)
217         Записывает в Margin.Bottom значение DefaultStyleCDO->Margin.Bottom
217       Иначе
217         Записывает в bAllDefaults значение false
220       Если (LineHeightPercentage == CDO->LineHeightPercentage)
220         Записывает в LineHeightPercentage значение DefaultStyleCDO->LineHeightPercentage
220       Иначе
220         Записывает в bAllDefaults значение false
223       Если (ApplyLineHeightToBottomLine == CDO->ApplyLineHeightToBottomLine)
223         Записывает в ApplyLineHeightToBottomLine значение DefaultStyleCDO->ApplyLineHeightToBottomLine
223       Иначе
223         Записывает в bAllDefaults значение false
226       Если (GetColorAndOpacity() == CDO->GetColorAndOpacity())
226         Вызывает SetColorAndOpacity(DefaultStyleCDO->Color)
226       Иначе
226         Записывает в bAllDefaults значение false
230       Объявляет — bool bShadowOffsetHasChanged = false;
231       Объявляет — FVector2D MyShadowOffset = GetShadowOffset();
232       Объявляет — const FVector2D CDOShadowOffset = CDO->GetShadowOffset();
233       Если (MyShadowOffset.X == CDOShadowOffset.X)
235         Операция — DefaultStyleCDO->bUsesDropShadow ? MyShadowOffset.X = DefaultStyleCDO->ShadowOffset.X : 0.f
236         Записывает в bShadowOffsetHasChanged значение true
238       Если (MyShadowOffset.Y == CDOShadowOffset.Y)
240         Операция — DefaultStyleCDO->bUsesDropShadow ? MyShadowOffset.Y = DefaultStyleCDO->ShadowOffset.Y : 0.f
241         Записывает в bShadowOffsetHasChanged значение true
244       Если (bShadowOffsetHasChanged)
246         Вызывает SetShadowOffset(MyShadowOffset)
248       Записывает в bAllDefaults значение bAllDefaults && !bShadowOffsetHasChanged
253       Объявляет — bool bShadowColorAndOpacityHasChanged = false;
254       Объявляет — FLinearColor MyShadowOffset = GetShadowColorAndOpacity();
255       Объявляет — const FLinearColor CDOShadowOffset = CDO->GetShadowColorAndOpacity();
256       Если (MyShadowOffset.R == CDOShadowOffset.R)
258         Операция — DefaultStyleCDO->bUsesDropShadow ? MyShadowOffset.R = DefaultStyleCDO->ShadowColor.R : 0.f
259         Записывает в bShadowColorAndOpacityHasChanged значение true
261       Если (MyShadowOffset.G == CDOShadowOffset.G)
263         Операция — DefaultStyleCDO->bUsesDropShadow ? MyShadowOffset.G = DefaultStyleCDO->ShadowColor.G : 0.f
264         Записывает в bShadowColorAndOpacityHasChanged значение true
266       Если (MyShadowOffset.B == CDOShadowOffset.B)
268         Операция — DefaultStyleCDO->bUsesDropShadow ? MyShadowOffset.B = DefaultStyleCDO->ShadowColor.B : 0.f
269         Записывает в bShadowColorAndOpacityHasChanged значение true
271       Если (MyShadowOffset.A == CDOShadowOffset.A)
273         Операция — DefaultStyleCDO->bUsesDropShadow ? MyShadowOffset.A = DefaultStyleCDO->ShadowColor.A : 0.f
274         Записывает в bShadowColorAndOpacityHasChanged значение true
277       Если (bShadowColorAndOpacityHasChanged)
279         Вызывает SetShadowColorAndOpacity(MyShadowOffset)
281       Записывает в bAllDefaults значение bAllDefaults && !bShadowColorAndOpacityHasChanged
284       Если (bAllDefaults)
286         Записывает в Style значение Settings.GetTemplateTextStyle()
291   Записывает в bStyleNoLongerNeedsConversion значение true
294 Вызывает UpdateFromStyle()
```

<a id="sym-599141"></a>

## UCommonTextBlock::Serialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 297 · function

```
void UCommonTextBlock::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 297–348

```
299 Ветка препроцессора — #if WITH_EDITORONLY_DATA
304   Если (Style && Ar.IsSaving())
306     Объявляет — FSlateFontInfo TempFont;
307     Объявляет — FSlateBrush TempStrikeBrush;
308     Объявляет — FMargin TempMargin;
309     Объявляет — float TempLineHeightPercentage = 1.f;
310     Объявляет — bool TempApplyLineHeightToBottomLine = true;
311     Объявляет — FSlateColor TempColorAndOpacity;
312     Объявляет — FVector2D TempShadowOffset = FVector2D::ZeroVector;
313     Объявляет — FLinearColor TempShadowColorAndOpacity = FLinearColor::Transparent;
315     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Swap(Font, TempFont);
317     Вызывает Swap(StrikeBrush, TempStrikeBrush)
318     Вызывает Swap(Margin, TempMargin)
319     Вызывает Swap(LineHeightPercentage, TempLineHeightPercentage)
320     Вызывает Swap(ApplyLineHeightToBottomLine, TempApplyLineHeightToBottomLine)
321     Вызывает Swap(ColorAndOpacity, TempColorAndOpacity)
322     Вызывает Swap(ShadowOffset, TempShadowOffset)
323     Вызывает Swap(ShadowColorAndOpacity, TempShadowColorAndOpacity)
325     Вызывает Super::Serialize(Ar)
327     Вызывает Swap(TempFont, Font)
328     Вызывает Swap(TempStrikeBrush, StrikeBrush)
329     Вызывает Swap(TempMargin, Margin)
330     Вызывает Swap(TempLineHeightPercentage, LineHeightPercentage)
331     Вызывает Swap(TempApplyLineHeightToBottomLine, ApplyLineHeightToBottomLine)
332     Вызывает Swap(TempColorAndOpacity, ColorAndOpacity)
333     Вызывает Swap(TempShadowOffset, ShadowOffset)
334     Вызывает Swap(TempShadowColorAndOpacity, ShadowColorAndOpacity)
335     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
337   Фрагмент с неоднозначным синтаксисом — else
340 Вызывает Super::Serialize(Ar)
342 Если (Ar.IsLoading() && bDisplayAllCaps_DEPRECATED)
344   Вызывает SetTextTransformPolicy(ETextTransformPolicy::ToUpper)
345   Записывает в bDisplayAllCaps_DEPRECATED значение false
```

<a id="sym-599142"></a>

## UCommonTextBlock::SetWrapTextWidth

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 350 · function

```
void UCommonTextBlock::SetWrapTextWidth(int32 InWrapTextAt)
```

Передаёт управление SetWrapTextAt с аргументами InWrapTextAt. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает SetWrapTextAt(InWrapTextAt)
```

<a id="sym-599143"></a>

## UCommonTextBlock::SetTextCase

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 355 · function

```
void UCommonTextBlock::SetTextCase(bool bUseAllCaps)
```

AST · строки 355–359

```
357 Вызывает SetTextTransformPolicy(bUseAllCaps ? ETextTransformPolicy::ToUpper : ETextTransformPolicy::None)
358 Вызывает SynchronizeProperties()
```

<a id="sym-599144"></a>

## UCommonTextBlock::SetLineHeightPercentage

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 361 · function

```
void UCommonTextBlock::SetLineHeightPercentage(float InLineHeightPercentage)
```

Передаёт управление UTextLayoutWidget::SetLineHeightPercentage с аргументами InLineHeightPercentage. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает UTextLayoutWidget::SetLineHeightPercentage(InLineHeightPercentage)
```

<a id="sym-599145"></a>

## UCommonTextBlock::SetApplyLineHeightToBottomLine

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 366 · function

```
void UCommonTextBlock::SetApplyLineHeightToBottomLine(bool InApplyLineHeightToBottomLine)
```

Передаёт управление UTextLayoutWidget::SetApplyLineHeightToBottomLine с аргументами InApplyLineHeightToBottomLine. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает UTextLayoutWidget::SetApplyLineHeightToBottomLine(InApplyLineHeightToBottomLine)
```

<a id="sym-599146"></a>

## UCommonTextBlock::SetStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 371 · function

```
void UCommonTextBlock::SetStyle(TSubclassOf<UCommonTextStyle> InStyle)
```

AST · строки 371–375

```
373 Записывает в Style значение InStyle
374 Вызывает SynchronizeProperties()
```

<a id="sym-599147"></a>

## UCommonTextBlock::SetScrollOrientation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 377 · function

```
void UCommonTextBlock::SetScrollOrientation(TEnumAsByte<EOrientation> InScrollOrientation)
```

AST · строки 377–381

```
379 Записывает в ScrollOrientation значение InScrollOrientation
380 Вызывает SynchronizeProperties()
```

<a id="sym-599148"></a>

## UCommonTextBlock::GetMargin

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 383 · function

```
const FMargin & UCommonTextBlock::GetMargin()
```

Границы Ctags · строки 383–386

```
385 Возвращает Margin
```

<a id="sym-599149"></a>

## UCommonTextBlock::SetMargin

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 388 · function

```
void UCommonTextBlock::SetMargin(const FMargin & InMargin)
```

Передаёт управление UTextLayoutWidget::SetMargin с аргументами InMargin. Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает UTextLayoutWidget::SetMargin(InMargin)
```

<a id="sym-599150"></a>

## UCommonTextBlock::ResetScrollState

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 393 · function

```
void UCommonTextBlock::ResetScrollState()
```

AST · строки 393–399

```
395 Если (TextScroller.IsValid())
397   Вызывает TextScroller->ResetScrollState()
```

<a id="sym-599151"></a>

## UCommonTextBlock::SetScrollingEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 401 · function

```
void UCommonTextBlock::SetScrollingEnabled(bool bInIsScrollingEnabled)
```

AST · строки 401–405

```
403 Записывает в bIsScrollingEnabled значение bInIsScrollingEnabled
404 Вызывает SynchronizeProperties()
```

<a id="sym-599152"></a>

## UCommonTextBlock::GetMobileFontSizeMultiplier

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 407 · function

```
float UCommonTextBlock::GetMobileFontSizeMultiplier() const
```

AST · строки 407–410

```
409 Возвращает MobileFontSizeMultiplier
```

<a id="sym-599153"></a>

## UCommonTextBlock::SetMobileFontSizeMultiplier

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 412 · function

```
void UCommonTextBlock::SetMobileFontSizeMultiplier(float InMobileFontSizeMultiplier)
```

AST · строки 412–423

```
414 Если (MobileFontSizeMultiplier != InMobileFontSizeMultiplier)
416   Записывает в MobileFontSizeMultiplier значение InMobileFontSizeMultiplier
418   Если (CommonUIUtils::ShouldScaleText())
420     Вызывает ApplyFontSizeMultiplier()
```

<a id="sym-599154"></a>

## UCommonTextBlock::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 425 · function

```
void UCommonTextBlock::SynchronizeProperties()
```

AST · строки 425–465

```
427 Вызывает UpdateFromStyle()
429 Вызывает Super::SynchronizeProperties()
431 Если (bAutoCollapseWithEmptyText)
433   Если (IsDesignTime())
435     Вызывает SetVisibility(GetText().IsEmpty() ? ESlateVisibility::Collapsed : ESlateVisibility::Visible)
437   Иначе
439     Вызывает SetVisibility(GetText().IsEmpty() ? ESlateVisibility::Collapsed : ESlateVisibility::SelfHitTestInvisible)
443 Если (CommonUIUtils::ShouldScaleText())
445   Вызывает ApplyFontSizeMultiplier()
448 Если (TextScroller.IsValid())
450   Если (bIsScrollingEnabled)
452     Вызывает TextScroller->StartScrolling()
455     Если (MyTextBlock.IsValid())
457       Вызывает MyTextBlock->SetOverflowPolicy(ETextOverflowPolicy::Clip)
460   Иначе
462     Вызывает TextScroller->SuspendScrolling()
```

<a id="sym-599155"></a>

## UCommonTextBlock::OnTextChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 467 · function

```
void UCommonTextBlock::OnTextChanged()
```

AST · строки 467–481

```
469 Вызывает Super::OnTextChanged()
470 Если (bAutoCollapseWithEmptyText)
472   Если (IsDesignTime())
474     Вызывает SetVisibility(GetText().IsEmpty() ? ESlateVisibility::Collapsed : ESlateVisibility::Visible)
476   Иначе
478     Вызывает SetVisibility(GetText().IsEmpty() ? ESlateVisibility::Collapsed : ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-599156"></a>

## UCommonTextBlock::OnFontChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 483 · function

```
void UCommonTextBlock::OnFontChanged()
```

AST · строки 483–490

```
485 Вызывает Super::OnFontChanged()
486 Если (CommonUIUtils::ShouldScaleText())
488   Вызывает ApplyFontSizeMultiplier()
```

<a id="sym-599157"></a>

## UCommonTextBlock::UpdateFromStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 492 · function

```
void UCommonTextBlock::UpdateFromStyle()
```

AST · строки 492–514

```
494 Если (const UCommonTextStyle* TextStyle = GetStyleCDO())
496   Вызывает SetFont(TextStyle->Font)
497   Вызывает SetStrikeBrush(TextStyle->StrikeBrush)
498   Записывает в Margin значение TextStyle->Margin
499   Записывает в LineHeightPercentage значение TextStyle->LineHeightPercentage
500   Записывает в ApplyLineHeightToBottomLine значение TextStyle->ApplyLineHeightToBottomLine
501   Вызывает SetColorAndOpacity(TextStyle->Color)
503   Если (TextStyle->bUsesDropShadow)
505     Вызывает SetShadowOffset(TextStyle->ShadowOffset)
506     Вызывает SetShadowColorAndOpacity(TextStyle->ShadowColor)
508   Иначе
510     Вызывает SetShadowOffset(FVector2D::ZeroVector)
511     Вызывает SetShadowColorAndOpacity(FLinearColor::Transparent)
```

<a id="sym-599158"></a>

## UCommonTextBlock::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 516 · function

```
void UCommonTextBlock::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 516–521

```
518 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
520 Вызывает TextScroller.Reset()
```

<a id="sym-599159"></a>

## UCommonTextBlock::OnCreationFromPalette

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 524 · function

```
void UCommonTextBlock::OnCreationFromPalette()
```

AST · строки 524–533

```
526 Записывает в bStyleNoLongerNeedsConversion значение true
527 Если (!Style)
529   Записывает в Style значение ICommonUIModule::GetEditorSettings().GetTemplateTextStyle()
530   Вызывает UpdateFromStyle()
532 Вызывает Super::OnCreationFromPalette()
```

<a id="sym-599160"></a>

## UCommonTextBlock::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 535 · function

```
const FText UCommonTextBlock::GetPaletteCategory()
```

AST · строки 535–538

```
537 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-599161"></a>

## UCommonTextBlock::CanEditChange

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 540 · function

```
bool UCommonTextBlock::CanEditChange(const FProperty * InProperty) const
```

AST с фрагментами · строки 540–588

```
542 Если (Super::CanEditChange(InProperty))
544   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bool bIsInvalidProperty = false;
547   Если (const UCommonTextStyle* TextStyle = GetStyleCDO())
549     Объявляет — static TArray<FName> InvalidPropertiesWithStyle = { GET_MEMBER_NAME_CHECKED(UCommonTextBlock, Font), GET_MEMBER_NAME_CHECKED(UCommonTextBlock, StrikeBrush), GET_MEMBER_NAME_CHECKED(UCommonTextBlock, Margin), GET_MEMBER_NAME_CHECKED(UCommonTextBlock, LineHeightPercentage), GET_MEMBER_NAME_CHECKED(UCommonTextBlock, ApplyLineHeightToBottomLine), GET_MEMBER_NAME_CHECKED(UCommonTextBlock, ColorAndOpacity), GET_MEMBER_NAME_CHECKED(UCommonTextBlock, ShadowOffset), GET_MEMBER_NAME_CHECKED(UCommonTextBlock, ShadowColorAndOpacity) };
561     Обновляет bIsInvalidProperty операцией |= с InvalidPropertiesWithStyle.Contains(InProperty->GetFName())
564   Если (const UCommonTextScrollStyle* TextScrollStyle = UCommonTextBlock::GetScrollStyleCDO())
566     Объявляет — static TArray<FName> InvalidPropertiesWithScrollStyle = { GET_MEMBER_NAME_CHECKED(UCommonTextBlock, Clipping) };
571     Обновляет bIsInvalidProperty операцией |= с InvalidPropertiesWithScrollStyle.Contains(InProperty->GetFName())
574   Если (bIsInvalidProperty)
576     Возвращает false
579   Если (bAutoCollapseWithEmptyText && InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UCommonTextBlock, Visibility))
581     Возвращает false
583   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
587 Возвращает false
```

<a id="sym-599162"></a>

## UCommonTextBlock::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 592 · function

```
TSharedRef<SWidget> UCommonTextBlock::RebuildWidget()
```

AST · строки 592–620

```
594 Объявляет — const UCommonTextScrollStyle* TextScrollStyle = UCommonTextBlock::GetScrollStyleCDO();
595 Если (!TextScrollStyle)
597   Возвращает Super::RebuildWidget()
600 Вызывает SetClipping(TextScrollStyle->Clipping)
603 Записывает в TextScroller значение SNew(STextScroller) .ScrollOptions(TextScrollStyle->ToScrollOptions()) .ScrollOrientation(ScrollOrientation) [ Super::RebuildWidget() ]
613 Вызывает MyTextBlock->SetVisibility(EVisibility::SelfHitTestInvisible)
615 Ветка препроцессора — #if WIDGET_INCLUDE_RELFECTION_METADATA
616   Вызывает MyTextBlock->AddMetadata<FReflectionMetaData>(MakeShared<FReflectionMetaData>(GetFName(), GetClass(), this, GetSourceAssetOrClass()))
619 Возвращает TextScroller.ToSharedRef()
```

<a id="sym-599163"></a>

## UCommonTextBlock::GetStyleCDO

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 622 · function

```
const UCommonTextStyle * UCommonTextBlock::GetStyleCDO() const
```

AST · строки 622–625

```
624 Возвращает Style ? Cast<UCommonTextStyle>(Style->GetDefaultObject(false)) : nullptr
```

<a id="sym-599164"></a>

## UCommonTextBlock::GetScrollStyleCDO

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 627 · function

```
const UCommonTextScrollStyle * UCommonTextBlock::GetScrollStyleCDO() const
```

AST · строки 627–630

```
629 Возвращает ScrollStyle ? Cast<UCommonTextScrollStyle>(ScrollStyle->GetDefaultObject(false)) : nullptr
```

<a id="sym-599165"></a>

## UCommonTextBlock::ApplyFontSizeMultiplier

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTextBlock.cpp, строка 632 · function

```
void UCommonTextBlock::ApplyFontSizeMultiplier() const
```

AST · строки 632–654

```
634 Если (MyTextBlock.IsValid())
636   Объявляет — FSlateFontInfo FontInfo = GetFont();
637   Если (CommonUIUtils::ShouldDisplayMobileUISizes())
639     Обновляет FontInfo.Size операцией *= с GetMobileFontSizeMultiplier()
641   Иначе
641     Если (CommonUIUtils::UISmallTextScaling > 0.0f)
643       Если (FontInfo.Size <= CommonUIUtils::UISmallTextScalingThresholdMax)
645         Обновляет FontInfo.Size операцией *= с CommonUIUtils::UISmallTextScaling
648     Иначе
650       Вызывает checkNoEntry()
652   Вызывает MyTextBlock->SetFont(FontInfo)
```

<a id="sym-599166"></a>

## UCommonTileView::UCommonTileView

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTileView.cpp, строка 10 · function

```
UCommonTileView::UCommonTileView(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bEnableScrollAnimation значение true
```

<a id="sym-599167"></a>

## UCommonTileView::RebuildListWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTileView.cpp, строка 16 · function

```
TSharedRef<STableViewBase> UCommonTileView::RebuildListWidget()
```

AST · строки 16–19

```
18 Возвращает ConstructTileView<SCommonTileView>()
```

<a id="sym-599168"></a>

## UCommonTileView::OnGenerateEntryWidgetInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTileView.cpp, строка 21 · function

```
UUserWidget & UCommonTileView::OnGenerateEntryWidgetInternal(UObject * Item,TSubclassOf<UUserWidget> DesiredEntryClass,const TSharedRef<STableViewBase> & OwnerTable)
```

Границы Ctags · строки 21–28

```
23 Если (DesiredEntryClass->IsChildOf<UCommonButtonBase>())
25   Возвращает GenerateTypedEntry<UUserWidget, SCommonButtonTableRow<UObject*>>(DesiredEntryClass, OwnerTable)
27 Возвращает GenerateTypedEntry(DesiredEntryClass, OwnerTable)
```

<a id="sym-599169"></a>

## UCommonTreeView::UCommonTreeView

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTreeView.cpp, строка 9 · function

```
UCommonTreeView::UCommonTreeView(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в bEnableScrollAnimation значение true
```

<a id="sym-599170"></a>

## UCommonTreeView::RebuildListWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTreeView.cpp, строка 15 · function

```
TSharedRef<STableViewBase> UCommonTreeView::RebuildListWidget()
```

AST · строки 15–18

```
17 Возвращает ConstructTreeView<SCommonTreeView>()
```

<a id="sym-599171"></a>

## UCommonTreeView::OnGenerateEntryWidgetInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonTreeView.cpp, строка 20 · function

```
UUserWidget & UCommonTreeView::OnGenerateEntryWidgetInternal(UObject * Item,TSubclassOf<UUserWidget> DesiredEntryClass,const TSharedRef<STableViewBase> & OwnerTable)
```

Границы Ctags · строки 20–27

```
22 Если (DesiredEntryClass->IsChildOf<UCommonButtonBase>())
24   Возвращает GenerateTypedEntry<UUserWidget, SCommonButtonTableRow<UObject*>>(DesiredEntryClass, OwnerTable)
26 Возвращает GenerateTypedEntry(DesiredEntryClass, OwnerTable)
```

<a id="sym-599172"></a>

## UCommonUIEditorSettings::UCommonUIEditorSettings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIEditorSettings.cpp, строка 9 · function

```
UCommonUIEditorSettings::UCommonUIEditorSettings(const FObjectInitializer & Initializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(Initializer) , bDefaultDataLoaded(false)
12 Пустое тело функции.
```

<a id="sym-599173"></a>

## UCommonUIEditorSettings::LoadData

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIEditorSettings.cpp, строка 15 · function

```
void UCommonUIEditorSettings::LoadData()
```

Передаёт управление LoadEditorData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает LoadEditorData()
```

<a id="sym-599174"></a>

## UCommonUIEditorSettings::PostEditChangeProperty

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIEditorSettings.cpp, строка 20 · function

```
void UCommonUIEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 20–24

```
22 Записывает в bDefaultDataLoaded значение false
23 Вызывает LoadData()
```

<a id="sym-599175"></a>

## UCommonUIEditorSettings::LoadEditorData

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIEditorSettings.cpp, строка 26 · function

```
void UCommonUIEditorSettings::LoadEditorData()
```

AST · строки 26–53

```
28 Если (!bDefaultDataLoaded)
31   Записывает в TemplateTextStyleClass значение TemplateTextStyle.LoadSynchronous()
32   Записывает в TemplateButtonStyleClass значение TemplateButtonStyle.LoadSynchronous()
33   Записывает в TemplateBorderStyleClass значение TemplateBorderStyle.LoadSynchronous()
35   Если (GUObjectArray.IsDisregardForGC(this))
37     Если (TemplateTextStyleClass)
39       Вызывает TemplateTextStyleClass->AddToRoot()
41     Если (TemplateButtonStyleClass)
43       Вызывает TemplateButtonStyleClass->AddToRoot()
45     Если (TemplateBorderStyleClass)
47       Вызывает TemplateBorderStyleClass->AddToRoot()
51   Записывает в bDefaultDataLoaded значение true
```

<a id="sym-599176"></a>

## UCommonUIEditorSettings::GetTemplateTextStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIEditorSettings.cpp, строка 55 · function

```
const TSubclassOf<UCommonTextStyle> & UCommonUIEditorSettings::GetTemplateTextStyle() const
```

Границы Ctags · строки 55–60

```
57 Вызывает ensure(bDefaultDataLoaded)
59 Возвращает TemplateTextStyleClass
```

<a id="sym-599177"></a>

## UCommonUIEditorSettings::GetTemplateButtonStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIEditorSettings.cpp, строка 62 · function

```
const TSubclassOf<UCommonButtonStyle> & UCommonUIEditorSettings::GetTemplateButtonStyle() const
```

Границы Ctags · строки 62–67

```
64 Вызывает ensure(bDefaultDataLoaded)
66 Возвращает TemplateButtonStyleClass
```

<a id="sym-599178"></a>

## UCommonUIEditorSettings::GetTemplateBorderStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIEditorSettings.cpp, строка 69 · function

```
const TSubclassOf<UCommonBorderStyle> & UCommonUIEditorSettings::GetTemplateBorderStyle() const
```

Границы Ctags · строки 69–74

```
71 Вызывает ensure(bDefaultDataLoaded)
73 Возвращает TemplateBorderStyleClass
```

<a id="sym-599179"></a>

## UCommonUILibrary::UCommonUILibrary

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUILibrary.cpp, строка 19 · function

```
UCommonUILibrary::UCommonUILibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–22

```
20 Инициализирует — : Super(ObjectInitializer)
21 Пустое тело функции.
```

<a id="sym-599180"></a>

## UCommonUILibrary::RefreshFocusIfLeafmostDescendant

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUILibrary.cpp, строка 24 · function

```
bool UCommonUILibrary::RefreshFocusIfLeafmostDescendant(UWidget * ContextWidget)
```

AST · строки 24–51

```
26 Если (!ContextWidget)
28   Вызывает UE_LOGF(LogCommonUI, Warning, "RefreshFocusIfLeafmostDescendant was called on/from a null widget.")
29   Возвращает false
32 Если (UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(*ContextWidget))
35   Если (UCommonActivatableWidget* ActivatableWidget = ActionRouter->GetLeafmostActivatableWidget())
38     Если (ActionRouter->IsWidgetInLeafmostNodeHierarchy(*ContextWidget))
40       Вызывает ActivatableWidget->RequestRefreshFocus()
41       Возвращает true
43     Иначе
45       Вызывает UE_LOGF(LogCommonUI, Warning, "RefreshFocusIfLeafmostDescendant was called on/from a widget(%ls) that was not a descendant of the leaf-most widget.", *ContextWidget->GetName())
50 Возвращает false
```

<a id="sym-599181"></a>

## UCommonUILibrary::FindParentWidgetOfType

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUILibrary.cpp, строка 53 · function

```
UWidget * UCommonUILibrary::FindParentWidgetOfType(UWidget * StartingWidget,TSubclassOf<UWidget> Type)
```

AST · строки 53–83

```
55 Цикл с условием — while ( StartingWidget )
57   Объявляет — UWidget* LocalRoot = StartingWidget;
58   Объявляет — UWidget* LocalParent = LocalRoot->GetParent();
59   Цикл с условием — while (LocalParent)
61     Если (LocalParent->IsA(Type))
63       Возвращает LocalParent
65     Записывает в LocalRoot значение LocalParent
66     Записывает в LocalParent значение LocalParent->GetParent()
69   Объявляет — UWidgetTree* WidgetTree = Cast<UWidgetTree>(LocalRoot->GetOuter());
70   Если ( WidgetTree == nullptr )
72     Выходит из ближайшего цикла или switch — break;
75   Записывает в StartingWidget значение Cast<UUserWidget>(WidgetTree->GetOuter())
76   Если ( StartingWidget && StartingWidget->IsA(Type) )
78     Возвращает StartingWidget
82 Возвращает nullptr
```

<a id="sym-599182"></a>

## UCommonUILibrary::FindParentWidgetImplementingInterface

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUILibrary.cpp, строка 85 · function

```
UWidget * UCommonUILibrary::FindParentWidgetImplementingInterface(UWidget * StartingWidget,TSubclassOf<UInterface> Interface)
```

AST · строки 85–124

```
87 Цикл с условием — while (StartingWidget)
89   Объявляет — UWidget* LocalRoot = StartingWidget;
90   Объявляет — UWidget* LocalParent = LocalRoot->GetParent();
91   Цикл с условием — while (LocalParent)
93     Если (UClass* LocalParentClass = LocalParent->GetClass())
95       Если (LocalParentClass->ImplementsInterface(Interface))
97         Возвращает LocalParent
100     Записывает в LocalRoot значение LocalParent
101     Записывает в LocalParent значение LocalParent->GetParent()
104   Объявляет — UWidgetTree* WidgetTree = Cast<UWidgetTree>(LocalRoot->GetOuter());
105   Если (WidgetTree == nullptr)
107     Выходит из ближайшего цикла или switch — break;
110   Записывает в StartingWidget значение Cast<UUserWidget>(WidgetTree->GetOuter())
111   Если (StartingWidget)
113     Если (UClass* StartingWidgetClass = StartingWidget->GetClass())
115       Если (StartingWidgetClass->ImplementsInterface(Interface))
117         Возвращает StartingWidget
123 Возвращает nullptr
```

<a id="sym-599183"></a>

## UCommonUILibrary::Conv_UITagToGameplayTag

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUILibrary.cpp, строка 126 · function

```
FGameplayTag UCommonUILibrary::Conv_UITagToGameplayTag(FUITag InValue)
```

AST · строки 126–129

```
128 Возвращает InValue
```

<a id="sym-599184"></a>

## UCommonUILibrary::Conv_UIActionTagToGameplayTag

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUILibrary.cpp, строка 131 · function

```
FGameplayTag UCommonUILibrary::Conv_UIActionTagToGameplayTag(FUIActionTag InValue)
```

AST · строки 131–134

```
133 Возвращает InValue
```

<a id="sym-599185"></a>

## FCommonUIModule::FCommonUIModule

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 24 · prototype

```
FCommonUIModule::FCommonUIModule()
```

[Разбор связанной реализации](symbols-0600.md#sym-599193)

<a id="sym-599186"></a>

## FCommonUIModule::StartupModule

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 25 · prototype

```
void FCommonUIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0600.md#sym-599194)

<a id="sym-599187"></a>

## FCommonUIModule::ShutdownModule

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 26 · prototype

```
void FCommonUIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0600.md#sym-599196)

<a id="sym-599188"></a>

## FCommonUIModule::GetStreamableManager

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 28 · prototype

```
FStreamableManager & FCommonUIModule::GetStreamableManager() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599197)

<a id="sym-599189"></a>

## FCommonUIModule::GetLazyLoadPriority

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 30 · prototype

```
TAsyncLoadPriority FCommonUIModule::GetLazyLoadPriority() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599198)

<a id="sym-599190"></a>

## FCommonUIModule::GetSettingsInstance

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 33 · prototype

```
UCommonUISettings * FCommonUIModule::GetSettingsInstance() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599199)

<a id="sym-599191"></a>

## FCommonUIModule::GetEditorSettingsInstance

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 36 · prototype

```
UCommonUIEditorSettings * FCommonUIModule::GetEditorSettingsInstance() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599200)

<a id="sym-599192"></a>

## FCommonUIModule::CreateUISettings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 40 · prototype

```
void FCommonUIModule::CreateUISettings()
```

[Разбор связанной реализации](symbols-0600.md#sym-599195)

<a id="sym-599193"></a>

## FCommonUIModule::FCommonUIModule

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 49 · function

```
FCommonUIModule::FCommonUIModule()
```

AST · строки 49–55

```
51 Записывает в CommonUISettings значение nullptr
52 Ветка препроцессора — #if WITH_EDITOR
53   Записывает в CommonUIEditorSettings значение nullptr
```

<a id="sym-599194"></a>

## FCommonUIModule::StartupModule

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 57 · function

```
void FCommonUIModule::StartupModule()
```

Передаёт управление CreateUISettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает CreateUISettings()
```

<a id="sym-599195"></a>

## FCommonUIModule::CreateUISettings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 62 · function

```
void FCommonUIModule::CreateUISettings()
```

AST · строки 62–100

```
64 Записывает в CommonUISettings значение NewObject<UCommonUISettings>(GetTransientPackage(), UCommonUISettings::StaticClass())
65 Вызывает check(CommonUISettings)
66 Вызывает CommonUISettings->AddToRoot()
68 Ветка препроцессора — #if WITH_EDITOR
70   Записывает в CommonUIEditorSettings значение NewObject<UCommonUIEditorSettings>(GetTransientPackage(), UCommonUIEditorSettings::StaticClass())
71   Вызывает check(CommonUIEditorSettings)
72   Вызывает CommonUIEditorSettings->AddToRoot()
75   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
77   Если (SettingsModule != nullptr)
79     Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "CommonUI", NSLOCTEXT("CommonUIPlugin", "CommonUISettingsName", "Common UI Framework"), NSLOCTEXT("CommonUIPlugin", "CommonUISettingsDescription", "Configure Common UI Framework defaults."), CommonUISettings);
84     Объявляет — ISettingsSectionPtr EditorSettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "CommonUIEditor", NSLOCTEXT("CommonUIPlugin", "CommonUIEditorSettingsName", "Common UI Editor"), NSLOCTEXT("CommonUIPlugin", "CommonUIEditorSettingsDescription", "Configure Common UI Editor defaults."), CommonUIEditorSettings);
89     Вызывает SettingsModule->RegisterSettings(TEXT("Project"), TEXT("Plugins"), TEXT("CommonUIInputSettings"), NSLOCTEXT("CommonUIPlugin", "CommonUIInputSettingsName", "Common UI Input Settings"), NSLOCTEXT("CommonUIPlugin", "CommonUIInputSettingsDescription", "Establish project-wide UI input settings and action mappings."), GetMutableDefault<UCommonUIInputSettings>())
96   Вызывает CommonUIEditorSettings->LoadData()
99 Вызывает CommonUISettings->AutoLoadData()
```

<a id="sym-599196"></a>

## FCommonUIModule::ShutdownModule

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 102 · function

```
void FCommonUIModule::ShutdownModule()
```

AST · строки 102–127

```
105 Ветка препроцессора — #if WITH_EDITOR
107   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
109   Если (SettingsModule != nullptr)
111     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "CommonUI")
112     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "CommonUIEditor")
115   Если (!GExitPurge)
117     Вызывает CommonUIEditorSettings->RemoveFromRoot()
119   Записывает в CommonUIEditorSettings значение nullptr
122 Если (!GExitPurge)
124   Вызывает CommonUISettings->RemoveFromRoot()
126 Записывает в CommonUISettings значение nullptr
```

<a id="sym-599197"></a>

## FCommonUIModule::GetStreamableManager

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 129 · function

```
FStreamableManager & FCommonUIModule::GetStreamableManager() const
```

Границы Ctags · строки 129–133

```
132 Возвращает UAssetManager::Get().GetStreamableManager()
```

<a id="sym-599198"></a>

## FCommonUIModule::GetLazyLoadPriority

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 135 · function

```
TAsyncLoadPriority FCommonUIModule::GetLazyLoadPriority() const
```

AST · строки 135–138

```
137 Возвращает 0
```

<a id="sym-599199"></a>

## FCommonUIModule::GetSettingsInstance

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 140 · function

```
UCommonUISettings * FCommonUIModule::GetSettingsInstance() const
```

AST · строки 140–143

```
142 Возвращает CommonUISettings
```

<a id="sym-599200"></a>

## FCommonUIModule::GetEditorSettingsInstance

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 146 · function

```
UCommonUIEditorSettings * FCommonUIModule::GetEditorSettingsInstance() const
```

AST · строки 146–149

```
148 Возвращает CommonUIEditorSettings
```

<a id="sym-599201"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 152 · prototype

```
IMPLEMENT_MODULE(FCommonUIModule,CommonUI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-599202"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIModule.cpp, строка 154 · prototype

```
DEFINE_LOG_CATEGORY(LogCommonUI)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-599203"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIPrivate.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCommonUI,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-599204"></a>

## UCommonUIRichTextData::Get

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIRichTextData.cpp, строка 10 · function

```
UCommonUIRichTextData * UCommonUIRichTextData::Get()
```

AST · строки 10–13

```
12 Возвращает ICommonUIModule::GetSettings().GetRichTextData()
```

<a id="sym-599205"></a>

## UCommonUIRichTextData::FindIcon

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIRichTextData.cpp, строка 15 · function

```
const FRichTextIconData * UCommonUIRichTextData::FindIcon(const FName & InKey)
```

AST · строки 15–19

```
17 Объявляет — FString ContextString = TEXT("UCommonUIRichTextData::FindIcon");
18 Возвращает InlineIconSet->FindRow<FRichTextIconData>(InKey, ContextString)
```

<a id="sym-599206"></a>

## UCommonUISettings::UCommonUISettings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 13 · function

```
UCommonUISettings::UCommonUISettings(const FObjectInitializer & Initializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(Initializer) , bAutoLoadData(true) , CommonButtonAcceptKeyHandling(ECommonButtonAcceptKeyHandling::Ignore) , bDefaultDataLoaded(false)
18 Пустое тело функции.
```

<a id="sym-599207"></a>

## UCommonUISettings::UCommonUISettings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 20 · function

```
UCommonUISettings::UCommonUISettings(FVTableHelper & Helper)
```

AST · строки 20–22

```
20 Инициализирует — : Super(Helper)
21 Пустое тело функции.
```

<a id="sym-599208"></a>

## UCommonUISettings::~UCommonUISettings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 24 · prototype

```
UCommonUISettings::~UCommonUISettings()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-599209"></a>

## UCommonUISettings::LoadData

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 26 · function

```
void UCommonUISettings::LoadData()
```

Передаёт управление LoadEditorData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает LoadEditorData()
```

<a id="sym-599210"></a>

## UCommonUISettings::PostEditChangeProperty

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 32 · function

```
void UCommonUISettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 32–39

```
34 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
36 Записывает в bDefaultDataLoaded значение false
37 Вызывает AutoLoadData()
38 Вызывает RebuildTraitContainer()
```

<a id="sym-599211"></a>

## UCommonUISettings::PostReloadConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 42 · function

```
void UCommonUISettings::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

AST · строки 42–48

```
44 Вызывает Super::PostReloadConfig(PropertyThatWasLoaded)
46 Вызывает RebuildTraitContainer()
47 Вызывает AutoLoadData()
```

<a id="sym-599212"></a>

## UCommonUISettings::PostInitProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 50 · function

```
void UCommonUISettings::PostInitProperties()
```

AST · строки 50–56

```
52 Вызывает Super::PostInitProperties()
54 Вызывает RebuildTraitContainer()
55 Вызывает AutoLoadData()
```

<a id="sym-599213"></a>

## UCommonUISettings::LoadEditorData

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 58 · function

```
void UCommonUISettings::LoadEditorData()
```

AST · строки 58–96

```
60 Если (HasAnyFlags(RF_ClassDefaultObject))
62   Завершает вызов без значения
65 Если (!bDefaultDataLoaded)
67   Записывает в DefaultImageResourceObjectInstance значение DefaultImageResourceObject.LoadSynchronous()
68   Записывает в DefaultThrobberMaterialInstance значение DefaultThrobberMaterial.LoadSynchronous()
70   Объявляет — TSubclassOf<UCommonUIRichTextData> RichTextDataClass = DefaultRichTextDataClass.LoadSynchronous();
71   Записывает в RichTextDataInstance значение RichTextDataClass.GetDefaultObject()
73   Если (GUObjectArray.IsDisregardForGC(this))
75     Если (DefaultImageResourceObjectInstance)
77       Вызывает DefaultImageResourceObjectInstance->AddToRoot()
79     Если (DefaultThrobberMaterialInstance)
81       Вызывает DefaultThrobberMaterialInstance->AddToRoot()
83     Если (RichTextDataInstance)
85       Вызывает RichTextDataInstance->AddToRoot()
89   Вызывает DefaultThrobberBrush.SetResourceObject(DefaultThrobberMaterialInstance)
90   Записывает в DefaultThrobberBrush.ImageSize значение FVector2D(64.f, 64.f)
91   Записывает в DefaultThrobberBrush.ImageType значение ESlateBrushImageType::FullColor
92   Записывает в DefaultThrobberBrush.DrawAs значение DefaultThrobberMaterialInstance ? ESlateBrushDrawType::Image : ESlateBrushDrawType::NoDrawType
94   Записывает в bDefaultDataLoaded значение true
```

<a id="sym-599214"></a>

## UCommonUISettings::RebuildTraitContainer

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 98 · function

```
void UCommonUISettings::RebuildTraitContainer()
```

AST · строки 98–112

```
100 Вызывает PlatformTraitContainer.Reset()
101 Перебор — for (FGameplayTag Trait : PlatformTraits)
103   Вызывает PlatformTraitContainer.AddTag(Trait)
106 Ветка препроцессора — #if WITH_EDITOR
107   Если (GIsEditor)
109     Вызывает PlatformTraitContainer.AddTag(TAG_PlatformTrait_PlayInEditor)
```

<a id="sym-599215"></a>

## UCommonUISettings::AutoLoadData

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 114 · function

```
void UCommonUISettings::AutoLoadData()
```

AST · строки 114–120

```
116 Если (bAutoLoadData)
118   Вызывает LoadData()
```

<a id="sym-599216"></a>

## UCommonUISettings::GetRichTextData

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 122 · function

```
UCommonUIRichTextData * UCommonUISettings::GetRichTextData() const
```

AST · строки 122–127

```
124 Вызывает ensure(bDefaultDataLoaded)
126 Возвращает RichTextDataInstance
```

<a id="sym-599217"></a>

## UCommonUISettings::GetDefaultThrobberBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 129 · function

```
const FSlateBrush & UCommonUISettings::GetDefaultThrobberBrush() const
```

Границы Ctags · строки 129–134

```
131 Вызывает ensure(bDefaultDataLoaded)
133 Возвращает DefaultThrobberBrush
```

<a id="sym-599218"></a>

## UCommonUISettings::GetDefaultImageResourceObject

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 136 · function

```
UObject * UCommonUISettings::GetDefaultImageResourceObject() const
```

AST · строки 136–141

```
138 Вызывает ensure(bDefaultDataLoaded)
140 Возвращает DefaultImageResourceObjectInstance
```

<a id="sym-599219"></a>

## UCommonUISettings::GetPlatformTraits

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 143 · function

```
const FGameplayTagContainer & UCommonUISettings::GetPlatformTraits() const
```

Границы Ctags · строки 143–183

```
145 Ветка препроцессора — #if WITH_EDITOR
146   Объявляет — const FName SimulatedPlatform = UPlatformSettingsManager::GetEditorSimulatedPlatform();
147   Если (SimulatedPlatform != NAME_None)
149     Объявляет — static FName LastSimulatedPlatform = NAME_None;
150     Объявляет — static FGameplayTagContainer SimulatedPlatformTraitContainer;
152     Если (SimulatedPlatform != LastSimulatedPlatform)
154       Записывает в LastSimulatedPlatform значение SimulatedPlatform
155       Вызывает SimulatedPlatformTraitContainer.Reset()
157       Если (FConfigCacheIni* PlatformIni = FConfigCacheIni::ForPlatform(SimulatedPlatform))
159         Объявляет — TArray<FString> Entries;
160         Вызывает PlatformIni->GetArray(*GetClass()->GetPathName(), GET_MEMBER_NAME_STRING_CHECKED(UCommonUISettings, PlatformTraits), Entries, TEXT("Game"))
162         Объявляет — UScriptStruct* GameplayTagStruct = StaticStruct<FGameplayTag>();
163         Объявляет — TArray<FGameplayTag> OtherPlatformTraits;
164         Перебор — for(FString Entry : Entries)
166           Объявляет — FGameplayTag Element;
167           Вызывает GameplayTagStruct->ImportText(*Entry, &Element, nullptr, EPropertyPortFlags::PPF_None, nullptr, GameplayTagStruct->GetName(), true)
168           Вызывает OtherPlatformTraits.Add(Element)
171         Перебор — for (FGameplayTag Trait : OtherPlatformTraits)
173           Вызывает SimulatedPlatformTraitContainer.AddTag(Trait)
178     Возвращает SimulatedPlatformTraitContainer
182 Возвращает PlatformTraitContainer
```

<a id="sym-599220"></a>

## UCommonUISettings::GetCommonButtonAcceptKeyHandling

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISettings.cpp, строка 185 · function

```
ECommonButtonAcceptKeyHandling UCommonUISettings::GetCommonButtonAcceptKeyHandling() const
```

AST · строки 185–188

```
187 Возвращает CommonButtonAcceptKeyHandling
```

<a id="sym-599221"></a>

## UCommonUISubsystemBase::Get

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISubsystemBase.cpp, строка 19 · function

```
UCommonUISubsystemBase * UCommonUISubsystemBase::Get(const UWidget & Widget)
```

AST · строки 19–22

```
21 Возвращает UGameInstance::GetSubsystem<UCommonUISubsystemBase>(Widget.GetGameInstance())
```

<a id="sym-599222"></a>

## UCommonUISubsystemBase::ShouldCreateSubsystem

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISubsystemBase.cpp, строка 24 · function

```
bool UCommonUISubsystemBase::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 24–27

```
26 Возвращает !CastChecked<UGameInstance>(Outer)->IsDedicatedServerInstance()
```

<a id="sym-599223"></a>

## UCommonUISubsystemBase::Initialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISubsystemBase.cpp, строка 29 · function

```
void UCommonUISubsystemBase::Initialize(FSubsystemCollectionBase & Collection)
```

Передаёт управление CommonUI::SetupStyles без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает CommonUI::SetupStyles()
```

<a id="sym-599224"></a>

## UCommonUISubsystemBase::SetAnalyticProvider

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISubsystemBase.cpp, строка 34 · function

```
void UCommonUISubsystemBase::SetAnalyticProvider(const TSharedPtr<IAnalyticsProviderET> & AnalyticProvider)
```

Выполняет присваивание AnalyticProviderWeakPtr из AnalyticProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в AnalyticProviderWeakPtr значение AnalyticProvider
```

<a id="sym-599225"></a>

## UCommonUISubsystemBase::GetInputActionButtonIcon

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISubsystemBase.cpp, строка 39 · function

```
FSlateBrush UCommonUISubsystemBase::GetInputActionButtonIcon(const FDataTableRowHandle & InputActionRowHandle,ECommonInputType InputType,const FName & GamepadName) const
```

AST · строки 39–61

```
41 Если (ensure(InputType != ECommonInputType::Count) && !InputActionRowHandle.IsNull())
43   Объявляет — const FCommonInputActionDataBase* InputActionData = CommonUI::GetInputActionData(InputActionRowHandle);
44   Если (ensure(InputActionData))
46     Объявляет — const FCommonInputTypeInfo& InputTypeInfo = InputActionData->GetInputTypeInfo(InputType, GamepadName);
47     Если (InputTypeInfo.OverrideBrush.DrawAs != ESlateBrushDrawType::NoDrawType)
49       Возвращает InputTypeInfo.OverrideBrush
52     Объявляет — FSlateBrush SlateBrush;
53     Если (UCommonInputPlatformSettings::Get()->TryGetInputBrush(SlateBrush, InputTypeInfo.GetKey(), InputType, GamepadName))
55       Возвращает SlateBrush
60 Возвращает *FStyleDefaults::GetNoBrush()
```

<a id="sym-599226"></a>

## UCommonUISubsystemBase::GetEnhancedInputActionButtonIcon

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISubsystemBase.cpp, строка 63 · function

```
FSlateBrush UCommonUISubsystemBase::GetEnhancedInputActionButtonIcon(const UInputAction * InputAction,const ULocalPlayer * LocalPlayer) const
```

AST · строки 63–71

```
65 Если (LocalPlayer)
67   Возвращает CommonUI::GetIconForEnhancedInputAction(UCommonInputSubsystem::Get(LocalPlayer), InputAction)
70 Возвращает *FStyleDefaults::GetNoBrush()
```

<a id="sym-599227"></a>

## UCommonUISubsystemBase::FireEvent_ButtonClicked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISubsystemBase.cpp, строка 82 · function

```
void UCommonUISubsystemBase::FireEvent_ButtonClicked(const FString & ButtonName,const FString & ABTestName,const FString & ExtraData) const
```

AST · строки 82–103

```
85 Ветка препроцессора — #if 0
86   Объявляет — const FString EventName = TEXT("CommonUI.ButtonClicked");
87   Объявляет — const FString Attrib_ButtonName = TEXT("ButtonName");
88   Объявляет — const FString Attrib_ABTestName = TEXT("ABTestName");
89   Объявляет — const FString Attrib_ExtraData = TEXT("ExtraData");
91   Объявляет — TSharedPtr<IAnalyticsProviderET> AnalyticsProvider = AnalyticProviderWeakPtr.Pin();
92   Если (AnalyticsProvider.IsValid())
94     Объявляет — TArray<FAnalyticsEventAttribute> ParamArray;
96     Вызывает ParamArray.Add(FAnalyticsEventAttribute(Attrib_ButtonName, ButtonName))
97     Вызывает ParamArray.Add(FAnalyticsEventAttribute(Attrib_ABTestName, ABTestName))
98     Вызывает ParamArray.Add(FAnalyticsEventAttribute(Attrib_ExtraData, ExtraData))
100     Вызывает AnalyticsProvider->RecordEvent(EventName, ParamArray)
```

<a id="sym-599228"></a>

## UCommonUISubsystemBase::FireEvent_PanelPushed

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISubsystemBase.cpp, строка 112 · function

```
void UCommonUISubsystemBase::FireEvent_PanelPushed(const FString & PanelName) const
```

AST · строки 112–129

```
115 Ветка препроцессора — #if 0
116   Объявляет — const FString EventName = TEXT("CommonUI.PanelPushed");
117   Объявляет — const FString Attrib_PanelName = TEXT("PanelName");
119   Объявляет — TSharedPtr<IAnalyticsProviderET> AnalyticsProvider = AnalyticProviderWeakPtr.Pin();
120   Если (AnalyticsProvider.IsValid())
122     Объявляет — TArray<FAnalyticsEventAttribute> ParamArray;
124     Вызывает ParamArray.Add(FAnalyticsEventAttribute(Attrib_PanelName, PanelName))
126     Вызывает AnalyticsProvider->RecordEvent(EventName, ParamArray)
```

<a id="sym-599229"></a>

## UCommonUISubsystemBase::SetInputAllowed

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISubsystemBase.cpp, строка 131 · function

```
void UCommonUISubsystemBase::SetInputAllowed(bool bEnabled,const FName & Reason,const ULocalPlayer & LocalPlayer)
```

AST · строки 131–139

```
133 Если (UCommonInputSubsystem* InputSubsystem = UCommonInputSubsystem::Get(&LocalPlayer))
135   Вызывает InputSubsystem->SetInputTypeFilter(ECommonInputType::MouseAndKeyboard, Reason, !bEnabled)
136   Вызывает InputSubsystem->SetInputTypeFilter(ECommonInputType::Gamepad, Reason, !bEnabled)
137   Вызывает InputSubsystem->SetInputTypeFilter(ECommonInputType::Touch, Reason, !bEnabled)
```

<a id="sym-599230"></a>

## UCommonUISubsystemBase::IsInputAllowed

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUISubsystemBase.cpp, строка 141 · function

```
bool UCommonUISubsystemBase::IsInputAllowed(const ULocalPlayer * LocalPlayer) const
```

AST · строки 141–152

```
143 Если (UCommonInputSubsystem* InputSubSystem = UCommonInputSubsystem::Get(LocalPlayer))
145   Объявляет — const bool bKeyboardAndMouseFiltered = InputSubSystem->GetInputTypeFilter(ECommonInputType::MouseAndKeyboard);
146   Объявляет — const bool bGamepadFiltered = InputSubSystem->GetInputTypeFilter(ECommonInputType::Gamepad);
147   Объявляет — const bool bTouchFiltered = InputSubSystem->GetInputTypeFilter(ECommonInputType::Touch);
148   Возвращает !bKeyboardAndMouseFiltered || !bGamepadFiltered || !bTouchFiltered
151 Возвращает true
```

<a id="sym-599231"></a>

## FCommonInputTypeInfo::FCommonInputTypeInfo

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 27 · function

```
FCommonInputTypeInfo::FCommonInputTypeInfo()
```

AST · строки 27–34

```
29 Записывает в OverrrideState значение EInputActionState::Enabled
30 Записывает в OverrideBrush.DrawAs значение ESlateBrushDrawType::NoDrawType
31 Записывает в bActionRequiresHold значение false
32 Записывает в HoldTime значение 0.5f
33 Записывает в HoldRollbackTime значение 0.0f
```

<a id="sym-599232"></a>

## FCommonInputTypeInfo::GetKey

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 36 · function

```
FKey FCommonInputTypeInfo::GetKey() const
```

Возвращает результат FPlatformInput::RemapKey с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FPlatformInput::RemapKey(Key)
```

<a id="sym-599233"></a>

## FCommonInputTypeInfo::GetAllKeys

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 41 · function

```
TArray<FKey> FCommonInputTypeInfo::GetAllKeys() const
```

AST · строки 41–58

```
43 Объявляет — TArray<FKey> AllKeys;
44 Объявляет — FKey PrimaryKey = GetKey();
45 Если (PrimaryKey.IsValid())
47   Вызывает AllKeys.Add(PrimaryKey)
49 Перебор — for (const FKey& AdditionalKey : AdditionalKeys)
51   Объявляет — FKey RemappedKey = FPlatformInput::RemapKey(AdditionalKey);
52   Если (RemappedKey.IsValid())
54     Вызывает AllKeys.Add(RemappedKey)
57 Возвращает AllKeys
```

<a id="sym-599234"></a>

## FCommonInputTypeInfo::IsKeyBound

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 60 · function

```
bool FCommonInputTypeInfo::IsKeyBound(const FKey & InKey) const
```

AST · строки 60–74

```
62 Если (InKey == GetKey())
64   Возвращает true
66 Перебор — for (const FKey& AdditionalKey : AdditionalKeys)
68   Если (InKey == FPlatformInput::RemapKey(AdditionalKey))
70     Возвращает true
73 Возвращает false
```

<a id="sym-599235"></a>

## FCommonInputActionDataBase::FCommonInputActionDataBase

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 76 · function

```
FCommonInputActionDataBase::FCommonInputActionDataBase()
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-599236"></a>

## FCommonInputActionDataBase::CanDisplayInReflector

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 80 · function

```
bool FCommonInputActionDataBase::CanDisplayInReflector(ECommonInputType InputType,const FName & GamepadName) const
```

AST · строки 80–97

```
82 Если (InputType == ECommonInputType::MouseAndKeyboard)
84   Возвращает true
86 Иначе
86   Если (InputType == ECommonInputType::Gamepad)
88     Объявляет — const FCommonInputTypeInfo& TypeInfo = GetInputTypeInfo(InputType, GamepadName);
89     Возвращает TypeInfo.GetKey().IsValid()
91   Иначе
91     Если (InputType == ECommonInputType::Touch)
93       Возвращает true
96 Возвращает false
```

<a id="sym-599237"></a>

## FCommonInputActionDataBase::GetCurrentInputTypeInfo

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 99 · function

```
const FCommonInputTypeInfo & FCommonInputActionDataBase::GetCurrentInputTypeInfo(const UCommonInputSubsystem * CommonInputSubsystem) const
```

Границы Ctags · строки 99–111

```
101 Объявляет — ECommonInputType CurrentInputType = ECommonInputType::MouseAndKeyboard;
102 Объявляет — FName CurrentGamepadName = FCommonInputDefaults::GamepadGeneric;
104 Если (CommonInputSubsystem)
106   Записывает в CurrentInputType значение CommonInputSubsystem->GetCurrentInputType()
107   Записывает в CurrentGamepadName значение CommonInputSubsystem->GetCurrentGamepadName()
110 Возвращает GetInputTypeInfo(CurrentInputType, CurrentGamepadName)
```

<a id="sym-599238"></a>

## FCommonInputActionDataBase::GetInputTypeInfo

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 113 · function

```
const FCommonInputTypeInfo & FCommonInputActionDataBase::GetInputTypeInfo(ECommonInputType InputType,const FName & GamepadName) const
```

Границы Ctags · строки 113–137

```
115 Если (InputType == ECommonInputType::MouseAndKeyboard)
117   Возвращает KeyboardInputTypeInfo
119 Иначе
119   Если (InputType == ECommonInputType::Gamepad)
121     Объявляет — const FCommonInputTypeInfo* GamepadTypeInfo = &DefaultGamepadInputTypeInfo;
122     Если (const FCommonInputTypeInfo* OverrideTypeInfo = GamepadInputOverrides.Find(GamepadName))
124       Записывает в GamepadTypeInfo значение OverrideTypeInfo
128     Вызывает UE_CLOGF(!GamepadTypeInfo->GetKey().IsValid(), LogCommonUI, Verbose, "Invalid default common action key for action \"%ls\"", *DisplayName.ToString())
129     Возвращает *GamepadTypeInfo
131   Иначе
131     Если (InputType == ECommonInputType::Touch)
133       Возвращает TouchInputTypeInfo
136 Возвращает KeyboardInputTypeInfo
```

<a id="sym-599239"></a>

## FCommonInputActionDataBase::IsKeyBoundToInputActionData

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 139 · function

```
bool FCommonInputActionDataBase::IsKeyBoundToInputActionData(const FKey & Key) const
```

AST · строки 139–156

```
141 Если (KeyboardInputTypeInfo.IsKeyBound(Key) || TouchInputTypeInfo.IsKeyBound(Key))
143   Возвращает true
146 Перебор — for (const FName& GamepadName : UCommonInputBaseControllerData::GetRegisteredGamepads())
148   Объявляет — const FCommonInputTypeInfo& TypeInfo = GetInputTypeInfo(ECommonInputType::Gamepad, GamepadName);
149   Если (TypeInfo.IsKeyBound(Key))
151     Возвращает true
155 Возвращает false
```

<a id="sym-599240"></a>

## FCommonInputActionDataBase::IsKeyBoundToInputActionData

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 158 · function

```
bool FCommonInputActionDataBase::IsKeyBoundToInputActionData(const FKey & Key,const UCommonInputSubsystem * CommonInputSubsystem) const
```

AST · строки 158–168

```
160 Объявляет — const FCommonInputTypeInfo& InputTypeInfo = GetCurrentInputTypeInfo(CommonInputSubsystem);
162 Если (InputTypeInfo.IsKeyBound(Key))
164   Возвращает true
167 Возвращает false
```

<a id="sym-599241"></a>

## FCommonInputActionDataBase::GetCurrentInputActionIcon

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 170 · function

```
FSlateBrush FCommonInputActionDataBase::GetCurrentInputActionIcon(const UCommonInputSubsystem * CommonInputSubsystem) const
```

AST · строки 170–186

```
172 Объявляет — const FCommonInputTypeInfo& CurrentInputTypeInfo = GetCurrentInputTypeInfo(CommonInputSubsystem);
179 Объявляет — FSlateBrush SlateBrush;
180 Если (UCommonInputPlatformSettings::Get()->TryGetInputBrush(SlateBrush, CurrentInputTypeInfo.GetKey(), CommonInputSubsystem->GetCurrentInputType(), CommonInputSubsystem->GetCurrentGamepadName()))
182   Возвращает SlateBrush
185 Возвращает *FStyleDefaults::GetNoBrush()
```

<a id="sym-599242"></a>

## FCommonInputActionDataBase::Serialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 188 · function

```
bool FCommonInputActionDataBase::Serialize(FArchive & Ar)
```

AST · строки 188–194

```
190 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
193 Возвращает false
```

<a id="sym-599243"></a>

## FCommonInputActionDataBase::PostSerialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 196 · function

```
void FCommonInputActionDataBase::PostSerialize(const FArchive & Ar)
```

AST · строки 196–227

```
200 Если (Ar.IsLoading())
202   Если (Ar.CustomVer(FFortniteReleaseBranchCustomObjectVersion::GUID) < FFortniteReleaseBranchCustomObjectVersion::CommonUIPlatformNamingUpgradeOption)
205     Объявляет — const TMap<FName, FName>& PlatformNameRedirects = GetDefault<UCommonInputSettings>()->GetPlatformNameUpgradeMap();
207     Перебор — for (const TPair<FName, FName>& Redirect : PlatformNameRedirects)
210       Объявляет — const FCommonInputTypeInfo* FromPadData = GamepadInputOverrides.Find(Redirect.Key);
211       Если (!FromPadData)
213         Переходит к следующей итерации — continue;
217       Если (GamepadInputOverrides.Contains(Redirect.Value))
219         Переходит к следующей итерации — continue;
223       Вызывает GamepadInputOverrides.Add(Redirect.Value, FCommonInputTypeInfo (*FromPadData))
```

<a id="sym-599244"></a>

## FCommonInputActionDataBase::OnPostDataImport

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 229 · function

```
void FCommonInputActionDataBase::OnPostDataImport(const UDataTable * InDataTable,const FName InRowName,TArray<FString> & OutCollectedImportProblems)
```

AST · строки 229–233

```
231 Ветка препроцессора — #if WITH_EDITOR
```

<a id="sym-599245"></a>

## FCommonInputActionDataBase::HasHoldBindings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 235 · function

```
bool FCommonInputActionDataBase::HasHoldBindings() const
```

AST · строки 235–261

```
237 Если (DefaultGamepadInputTypeInfo.bActionRequiresHold)
239   Возвращает true
242 Перебор — for (const TPair<FName, FCommonInputTypeInfo>& GamepadInfo : GamepadInputOverrides)
244   Если (GamepadInfo.Value.bActionRequiresHold)
246     Возвращает true
250 Если (KeyboardInputTypeInfo.bActionRequiresHold)
252   Возвращает true
255 Если (TouchInputTypeInfo.bActionRequiresHold)
257   Возвращает true
260 Возвращает false
```

<a id="sym-599246"></a>

## FCommonInputActionDataBase::GetDefaultGamepadInputTypeInfo

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 263 · function

```
const FCommonInputTypeInfo & FCommonInputActionDataBase::GetDefaultGamepadInputTypeInfo() const
```

Границы Ctags · строки 263–266

```
265 Возвращает DefaultGamepadInputTypeInfo
```

<a id="sym-599247"></a>

## FCommonInputActionDataBase::HasGamepadInputOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 268 · function

```
bool FCommonInputActionDataBase::HasGamepadInputOverride(const FName & GamepadName) const
```

Возвращает результат GamepadInputOverrides.Contains с аргументами GamepadName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает GamepadInputOverrides.Contains(GamepadName)
```

<a id="sym-599248"></a>

## FCommonInputActionDataBase::AddGamepadInputOverride

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 273 · function

```
void FCommonInputActionDataBase::AddGamepadInputOverride(const FName & GamepadName,const FCommonInputTypeInfo & InputInfo)
```

Передаёт управление GamepadInputOverrides.Add с аргументами GamepadName, InputInfo. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает GamepadInputOverrides.Add(GamepadName, InputInfo)
```

<a id="sym-599249"></a>

## UCommonMappingContextMetadata::GetCommonInputMetadata

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 278 · function

```
const UCommonInputMetadata * UCommonMappingContextMetadata::GetCommonInputMetadata(const UInputAction * InInputAction) const
```

AST · строки 278–286

```
280 Если (const TObjectPtr<const UCommonInputMetadata>* PerActionMetdata = PerActionEnhancedInputMetadata.Find(InInputAction))
282   Возвращает *PerActionMetdata
285 Возвращает EnhancedInputMetadata
```

<a id="sym-599250"></a>

## CommonUI::SetupStyles

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 288 · function

```
void CommonUI::SetupStyles()
```

AST · строки 288–294

```
290 Записывает в EmptyScrollBoxStyle.BottomShadowBrush.DrawAs значение ESlateBrushDrawType::NoDrawType
291 Записывает в EmptyScrollBoxStyle.TopShadowBrush.DrawAs значение ESlateBrushDrawType::NoDrawType
292 Записывает в EmptyScrollBoxStyle.LeftShadowBrush.DrawAs значение ESlateBrushDrawType::NoDrawType
293 Записывает в EmptyScrollBoxStyle.RightShadowBrush.DrawAs значение ESlateBrushDrawType::NoDrawType
```

<a id="sym-599251"></a>

## CommonUI::GetInputActionData

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 296 · function

```
const FCommonInputActionDataBase * CommonUI::GetInputActionData(const FDataTableRowHandle & InputActionRowHandle)
```

AST · строки 296–299

```
298 Возвращает InputActionRowHandle.GetRow<FCommonInputActionDataBase>(TEXT("CommonUIUtils::GetInputActionData couldn't find the row passed in, check data table if its missing."))
```

<a id="sym-599252"></a>

## CommonUI::GetIconForInputActions

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 301 · function

```
FSlateBrush CommonUI::GetIconForInputActions(const UCommonInputSubsystem * CommonInputSubsystem,const TArray<FDataTableRowHandle> & InputActions)
```

AST · строки 301–324

```
303 Объявляет — TArray<FKey> Keys;
304 Перебор — for (const FDataTableRowHandle& InputAction : InputActions)
306   Если (const FCommonInputActionDataBase* InputActionData = GetInputActionData(InputAction))
308     Объявляет — const FCommonInputTypeInfo& TypeInfo = InputActionData->GetCurrentInputTypeInfo(CommonInputSubsystem);
309     Вызывает Keys.Add(TypeInfo.GetKey())
311   Иначе
313     Возвращает *FStyleDefaults::GetNoBrush()
317 Объявляет — FSlateBrush SlateBrush;
318 Если (UCommonInputPlatformSettings::Get()->TryGetInputBrush(SlateBrush, Keys, CommonInputSubsystem->GetCurrentInputType(), CommonInputSubsystem->GetCurrentGamepadName()))
320   Возвращает SlateBrush
323 Возвращает *FStyleDefaults::GetNoBrush()
```

<a id="sym-599253"></a>

## CommonUI::IsEnhancedInputSupportEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 326 · function

```
bool CommonUI::IsEnhancedInputSupportEnabled()
```

AST · строки 326–335

```
328 Если (IsEngineExitRequested())
330   Возвращает false
333 Объявляет — static bool bEnabled = ICommonInputModule::Get().GetSettings().GetEnableEnhancedInputSupport();
334 Возвращает bEnabled
```

<a id="sym-599254"></a>

## CommonUI::GetEnhancedInputActionMetadata

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 337 · function

```
TObjectPtr<const UCommonInputMetadata> CommonUI::GetEnhancedInputActionMetadata(const UInputAction * InputAction)
```

AST · строки 337–350

```
339 Если (!InputAction->GetPlayerMappableKeySettings())
341   Возвращает nullptr
344 Если (ICommonMappingContextMetadataInterface* MappingContextMetadata = Cast<ICommonMappingContextMetadataInterface>(InputAction->GetPlayerMappableKeySettings()->Metadata))
346   Возвращает MappingContextMetadata->GetCommonInputMetadata(InputAction)
349 Возвращает nullptr
```

<a id="sym-599255"></a>

## CommonUI::GetEnhancedInputActionKeys

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 352 · function

```
void CommonUI::GetEnhancedInputActionKeys(const ULocalPlayer * LocalPlayer,const UInputAction * InputAction,TArray<FKey> & OutKeys)
```

AST · строки 352–361

```
354 Если (LocalPlayer)
356   Если (UEnhancedInputLocalPlayerSubsystem* EnhancedInputLocalPlayerSubsystem = LocalPlayer->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>())
358     Записывает в OutKeys значение EnhancedInputLocalPlayerSubsystem->QueryKeysMappedToAction(InputAction)
```

<a id="sym-599256"></a>

## CommonUI::InjectEnhancedInputForAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 363 · function

```
void CommonUI::InjectEnhancedInputForAction(const ULocalPlayer * LocalPlayer,const UInputAction * InputAction,FInputActionValue RawValue)
```

AST · строки 363–372

```
365 Если (LocalPlayer)
367   Если (UEnhancedInputLocalPlayerSubsystem* EnhancedInputLocalPlayerSubsystem = LocalPlayer->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>())
369     Вызывает EnhancedInputLocalPlayerSubsystem->InjectInputForAction(InputAction, RawValue, {}, {})
```

<a id="sym-599257"></a>

## CommonUI::GetIconForEnhancedInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 374 · function

```
FSlateBrush CommonUI::GetIconForEnhancedInputAction(const UCommonInputSubsystem * CommonInputSubsystem,const UInputAction * InputAction)
```

AST · строки 374–385

```
376 Объявляет — FKey FirstKeyForCurrentInput = GetFirstKeyForInputType(CommonInputSubsystem->GetLocalPlayer(), CommonInputSubsystem->GetCurrentInputType(), InputAction);
378 Объявляет — FSlateBrush SlateBrush;
379 Если (FirstKeyForCurrentInput.IsValid() && UCommonInputPlatformSettings::Get()->TryGetInputBrush(SlateBrush, FirstKeyForCurrentInput, CommonInputSubsystem->GetCurrentInputType(), CommonInputSubsystem->GetCurrentGamepadName()))
381   Возвращает SlateBrush
384 Возвращает *FStyleDefaults::GetNoBrush()
```

<a id="sym-599258"></a>

## CommonUI::ActionValidForInputType

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 387 · function

```
bool CommonUI::ActionValidForInputType(const ULocalPlayer * LocalPlayer,ECommonInputType InputType,const UInputAction * InputAction)
```

AST · строки 387–409

```
389 Если (!LocalPlayer || !InputAction)
391   Возвращает false
394 Объявляет — TArray<FKey> Keys;
395 Если (UEnhancedInputLocalPlayerSubsystem* EnhancedInputLocalPlayerSubsystem = LocalPlayer->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>())
397   Записывает в Keys значение EnhancedInputLocalPlayerSubsystem->QueryKeysMappedToAction(InputAction)
400 Перебор — for (const FKey& Key : Keys)
402   Если (IsKeyValidForInputType(Key, InputType))
404     Возвращает true
408 Возвращает false
```

<a id="sym-599259"></a>

## CommonUI::GetFirstKeyForInputType

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 411 · function

```
FKey CommonUI::GetFirstKeyForInputType(const ULocalPlayer * LocalPlayer,ECommonInputType InputType,const UInputAction * InputAction)
```

AST · строки 411–433

```
413 Если (!LocalPlayer || !InputAction)
415   Возвращает FKey()
418 Объявляет — TArray<FKey> Keys;
419 Если (UEnhancedInputLocalPlayerSubsystem* EnhancedInputLocalPlayerSubsystem = LocalPlayer->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>())
421   Записывает в Keys значение EnhancedInputLocalPlayerSubsystem->QueryKeysMappedToAction(InputAction)
424 Перебор — for (const FKey& Key : Keys)
426   Если (IsKeyValidForInputType(Key, InputType))
428     Возвращает Key
432 Возвращает FKey()
```

<a id="sym-599260"></a>

## CommonUI::ActionValidForInputType

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 435 · function

```
bool CommonUI::ActionValidForInputType(const ULocalPlayer * LocalPlayer,ECommonInputType InputType,const FCommonInputActionDataBase * InputAction)
```

AST · строки 435–445

```
437 Если (!LocalPlayer || !InputAction)
439   Возвращает false
442 Объявляет — UCommonInputSubsystem* InputSubsystem = LocalPlayer->GetSubsystem<UCommonInputSubsystem>();
443 Объявляет — const FCommonInputTypeInfo& TypeInfo = InputAction->GetInputTypeInfo(InputType, InputSubsystem->GetCurrentGamepadName());
444 Возвращает IsKeyValidForInputType(TypeInfo.GetKey(), InputType)
```

<a id="sym-599261"></a>

## CommonUI::IsKeyValidForInputType

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUITypes.cpp, строка 447 · function

```
bool CommonUI::IsKeyValidForInputType(const FKey & Key,ECommonInputType InputType)
```

AST · строки 447–467

```
449 Если (!Key.IsValid())
451   Возвращает false
454 Выбор ветви — switch (InputType)
456   Ветка ECommonInputType::MouseAndKeyboard
457     Возвращает !Key.IsTouch() && !Key.IsGamepadKey()
458   Ветка ECommonInputType::Gamepad
459     Возвращает Key.IsGamepadKey()
460   Ветка ECommonInputType::Touch
461     Возвращает Key.IsTouch()
462   Ветка ECommonInputType::Count
463   Ветка default
464     Вызывает checkNoEntry()
465     Возвращает false
```

<a id="sym-599262"></a>

## CommonUIUtils::ShouldDisplayMobileUISizes

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIUtils.cpp, строка 29 · function

```
bool CommonUIUtils::ShouldDisplayMobileUISizes()
```

AST · строки 29–36

```
31 Ветка препроцессора — #if PLATFORM_ANDROID || PLATFORM_IOS
32   Возвращает true
33   Ветка препроцессора — #else
34     Возвращает EnableMobileUITextScaling->GetInt() == 1
```

<a id="sym-599263"></a>

## CommonUIUtils::ShouldScaleText

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIUtils.cpp, строка 38 · function

```
bool CommonUIUtils::ShouldScaleText()
```

AST · строки 38–41

```
40 Возвращает ShouldDisplayMobileUISizes() || UISmallTextScaling > 0.0f
```

<a id="sym-599264"></a>

## CommonUIUtils::PrintAllOwningUserWidgets

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIUtils.cpp, строка 43 · function

```
FString CommonUIUtils::PrintAllOwningUserWidgets(const UWidget * Widget)
```

AST · строки 43–66

```
45 Объявляет — FString OutputString;
46 Объявляет — const UUserWidget* ParentWidget = nullptr;
47 Объявляет — const UWidget* CurrentWidget = Widget;
49 Цикл с условием — while (CurrentWidget)
51   Записывает в ParentWidget значение CommonUIUtils::GetOwningUserWidget<UUserWidget>(CurrentWidget)
52   Если (ParentWidget)
54     Если (OutputString.Len() > 0)
56       Вызывает OutputString.Append(TEXT(", "))
59     Вызывает OutputString.Append(ParentWidget->GetName())
62   Записывает в CurrentWidget значение ParentWidget
65 Возвращает MoveTemp(OutputString)
```

<a id="sym-599265"></a>

## CommonUIUtils::ValidateBoundWidgetHierarchy

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIUtils.cpp, строка 69 · function

```
void CommonUIUtils::ValidateBoundWidgetHierarchy(const UWidgetTree & WidgetTree,IWidgetCompilerLog & CompileLog,ECollisionPolicy CollisionPolicy,FName ParentWidgetName,TArray<FName> && ChildNames)
```

AST · строки 69–99

```
71 Если (UPanelWidget* ParentWidget = WidgetTree.FindWidget<UPanelWidget>(ParentWidgetName))
73   Объявляет — TArray<int32> ChildIndices;
74   Вызывает ChildIndices.Reserve(ChildNames.Num())
76   Перебор — for (FName ChildName : ChildNames)
78     Объявляет — int32 ChildIdx = INDEX_NONE;
79     Вызывает UWidgetTree::FindWidgetChild(ParentWidget, ChildName, ChildIdx)
81     Если (ChildIdx == INDEX_NONE)
83       Объявляет — const FText MissingChildError = LOCTEXT("Error_MissingBoundChild", "Bound widget \"{0}\" is expected to be a child of widget \"{1}\"");
84       Вызывает CompileLog.Error(FText::Format(MissingChildError, FText::FromName(ChildName), FText::FromName(ParentWidgetName)))
86     Иначе
86       Если (ChildIndices.Num() && (CollisionPolicy == ECollisionPolicy::Require) && !ChildIndices.Contains(ChildIdx))
88         Объявляет — const FText ChildCollisionRequiredError = LOCTEXT("Error_ChildSlotCollisionRequired", "Bound widget \"{0}\" is expected to be in the same slot of \"{1}\" as \"{2}\".");
89         Вызывает CompileLog.Error(FText::Format(ChildCollisionRequiredError, FText::FromName(ChildName), FText::FromName(ParentWidgetName), FText::FromName(ChildNames[0])))
91       Иначе
91         Если ((CollisionPolicy == ECollisionPolicy::Forbid) && ChildIndices.Contains(ChildIdx))
93           Объявляет — const FText ChildCollisionForbiddenError = LOCTEXT("Error_ChildSlotCollisionForbidden", "Bound widget \"{0}\" is in slot {1} of \"{2}\", but widget \"{3}\" is already there. These widgets are expected to be in different slots.");
94           Вызывает CompileLog.Error(FText::Format(ChildCollisionForbiddenError, FText::FromName(ChildName), FText::AsNumber(ChildIdx), FText::FromName(ParentWidgetName), FText::FromName(ChildNames[ChildIndices.FindLast(ChildIdx)])))
96     Вызывает ChildIndices.Add(ChildIdx)
```

<a id="sym-599266"></a>

## UCommonUIVisibilitySubsystem::Get

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIVisibilitySubsystem.cpp, строка 24 · function

```
UCommonUIVisibilitySubsystem * UCommonUIVisibilitySubsystem::Get(const ULocalPlayer * LocalPlayer)
```

AST · строки 24–27

```
26 Возвращает LocalPlayer ? LocalPlayer->GetSubsystem<UCommonUIVisibilitySubsystem>() : nullptr
```

<a id="sym-599267"></a>

## UCommonUIVisibilitySubsystem::GetChecked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIVisibilitySubsystem.cpp, строка 29 · function

```
UCommonUIVisibilitySubsystem * UCommonUIVisibilitySubsystem::GetChecked(const ULocalPlayer * LocalPlayer)
```

AST · строки 29–35

```
31 Вызывает check(LocalPlayer)
32 Объявляет — UCommonUIVisibilitySubsystem* Result = Get(LocalPlayer);
33 Вызывает check(Result)
34 Возвращает Result
```

<a id="sym-599268"></a>

## UCommonUIVisibilitySubsystem::UCommonUIVisibilitySubsystem

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIVisibilitySubsystem.cpp, строка 37 · function

```
UCommonUIVisibilitySubsystem::UCommonUIVisibilitySubsystem()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-599269"></a>

## UCommonUIVisibilitySubsystem::ShouldCreateSubsystem

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIVisibilitySubsystem.cpp, строка 41 · function

```
bool UCommonUIVisibilitySubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 41–54

```
43 Объявляет — const UGameInstance* GameInstance = CastChecked<ULocalPlayer>(Outer)->GetGameInstance();
44 Если (GameInstance && !GameInstance->IsDedicatedServerInstance())
46   Объявляет — TArray<UClass*> ChildClasses;
47   Вызывает GetDerivedClasses(GetClass(), ChildClasses, false)
50   Возвращает ChildClasses.Num() == 0
53 Возвращает false
```

<a id="sym-599270"></a>

## UCommonUIVisibilitySubsystem::Initialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIVisibilitySubsystem.cpp, строка 56 · function

```
void UCommonUIVisibilitySubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 56–67

```
58 Вызывает Super::Initialize(Collection)
59 Вызывает Collection.InitializeDependency<UCommonInputSubsystem>()
61 Если (UCommonInputSubsystem* Input = GetLocalPlayer()->GetSubsystem<UCommonInputSubsystem>())
63   Вызывает Input->OnInputMethodChangedNative.AddUObject(this, &ThisClass::OnInputMethodChanged)
66 Записывает в ComputedVisibilityTags значение ComputeVisibilityTags()
```

<a id="sym-599271"></a>

## UCommonUIVisibilitySubsystem::Deinitialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIVisibilitySubsystem.cpp, строка 69 · function

```
void UCommonUIVisibilitySubsystem::Deinitialize()
```

Передаёт управление Super::Deinitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Super::Deinitialize()
```

<a id="sym-599272"></a>

## UCommonUIVisibilitySubsystem::AddUserVisibilityCondition

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIVisibilitySubsystem.cpp, строка 74 · function

```
void UCommonUIVisibilitySubsystem::AddUserVisibilityCondition(const FGameplayTag UserTag)
```

AST · строки 74–78

```
76 Вызывает UserVisibilityTags.AddTag(UserTag)
77 Вызывает RefreshVisibilityTags()
```

<a id="sym-599273"></a>

## UCommonUIVisibilitySubsystem::RemoveUserVisibilityCondition

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIVisibilitySubsystem.cpp, строка 80 · function

```
void UCommonUIVisibilitySubsystem::RemoveUserVisibilityCondition(const FGameplayTag UserTag)
```

AST · строки 80–84

```
82 Вызывает UserVisibilityTags.RemoveTag(UserTag)
83 Вызывает RefreshVisibilityTags()
```

<a id="sym-599274"></a>

## UCommonUIVisibilitySubsystem::SetDebugVisibilityConditions

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIVisibilitySubsystem.cpp, строка 87 · function

```
void UCommonUIVisibilitySubsystem::SetDebugVisibilityConditions(const FGameplayTagContainer & TagsToEnable,const FGameplayTagContainer & TagsToSuppress)
```

AST · строки 87–96

```
89 Записывает в DebugTagsToEnable значение TagsToEnable
90 Записывает в DebugTagsToSuppress значение TagsToSuppress
92 Цикл — for (TObjectIterator<UCommonUIVisibilitySubsystem> SubsystemIt; SubsystemIt; ++SubsystemIt)
94   Вызывает SubsystemIt->RefreshVisibilityTags()
```

<a id="sym-599275"></a>

## UCommonUIVisibilitySubsystem::RefreshVisibilityTags

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIVisibilitySubsystem.cpp, строка 99 · function

```
void UCommonUIVisibilitySubsystem::RefreshVisibilityTags()
```

AST · строки 99–104

```
101 Записывает в ComputedVisibilityTags значение ComputeVisibilityTags()
103 Вызывает OnVisibilityTagsChanged.Broadcast(this)
```

<a id="sym-599276"></a>

## UCommonUIVisibilitySubsystem::ComputeVisibilityTags

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIVisibilitySubsystem.cpp, строка 106 · function

```
FGameplayTagContainer UCommonUIVisibilitySubsystem::ComputeVisibilityTags() const
```

AST · строки 106–139

```
108 Объявляет — FGameplayTagContainer ComputedTags = UserVisibilityTags;
110 Если (const UCommonInputSubsystem* CommonInputSubsystem = UCommonInputSubsystem::Get(GetLocalPlayer()))
112   Выбор ветви — switch(CommonInputSubsystem->GetCurrentInputType())
114     Ветка ECommonInputType::MouseAndKeyboard
115       Вызывает ComputedTags.AddTag(TAG_INPUT_MOUSEANDKEYBOARD)
116       Выходит из ближайшего цикла или switch — break;
117     Ветка ECommonInputType::Gamepad
118       Вызывает ComputedTags.AddTag(TAG_INPUT_GAMEPAD)
119       Выходит из ближайшего цикла или switch — break;
120     Ветка ECommonInputType::Touch
121       Вызывает ComputedTags.AddTag(TAG_INPUT_TOUCH)
122       Выходит из ближайшего цикла или switch — break;
126 Вызывает ComputedTags.AppendTags(ICommonUIModule::GetSettings().GetPlatformTraits())
128 Ветка препроцессора — #if WITH_EDITOR
129   Вызывает ComputedTags.AppendTags(DebugTagsToEnable)
130   Вызывает ComputedTags.RemoveTags(DebugTagsToSuppress)
134 Ветка препроцессора — #if 0
135   Вызывает UE_LOGF(LogInit, Log, "UCommonUIVisibilitySubsystem::ComputeVisibilityTags() -> %ls", *ComputedTags.ToString())
138 Возвращает ComputedTags
```

<a id="sym-599277"></a>

## UCommonUIVisibilitySubsystem::OnInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUIVisibilitySubsystem.cpp, строка 141 · function

```
void UCommonUIVisibilitySubsystem::OnInputMethodChanged(ECommonInputType CurrentInputType)
```

Передаёт управление RefreshVisibilityTags без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает RefreshVisibilityTags()
```

<a id="sym-599278"></a>

## UCommonUserWidget::UCommonUserWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 20 · function

```
UCommonUserWidget::UCommonUserWidget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–26

```
21 Инициализирует — : Super(ObjectInitializer)
23 Ветка препроцессора — #if WITH_EDITORONLY_DATA
24   Записывает в PaletteCategory значение FText::FromString(TEXT("Common UI"))
```

<a id="sym-599279"></a>

## UCommonUserWidget::SetConsumePointerInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 28 · function

```
void UCommonUserWidget::SetConsumePointerInput(bool bInConsumePointerInput)
```

Выполняет присваивание bConsumePointerInput из bInConsumePointerInput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в bConsumePointerInput значение bInConsumePointerInput
```

<a id="sym-599280"></a>

## UCommonUserWidget::GetInputSubsystem

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 33 · function

```
UCommonInputSubsystem * UCommonUserWidget::GetInputSubsystem() const
```

AST · строки 33–36

```
35 Возвращает UCommonInputSubsystem::Get(GetOwningLocalPlayer())
```

<a id="sym-599281"></a>

## UCommonUserWidget::GetUISubsystem

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 38 · function

```
UCommonUISubsystemBase * UCommonUserWidget::GetUISubsystem() const
```

AST · строки 38–41

```
40 Возвращает UGameInstance::GetSubsystem<UCommonUISubsystemBase>(GetGameInstance())
```

<a id="sym-599282"></a>

## UCommonUserWidget::GetOwnerSlateUser

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 43 · function

```
TSharedPtr<FSlateUser> UCommonUserWidget::GetOwnerSlateUser() const
```

AST · строки 43–47

```
45 Объявляет — ULocalPlayer* LocalPlayer = GetOwningLocalPlayer();
46 Возвращает LocalPlayer ? LocalPlayer->GetSlateUser() : nullptr
```

<a id="sym-599283"></a>

## UCommonUserWidget::NativeOnMouseButtonDown

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 49 · function

```
FReply UCommonUserWidget::NativeOnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 49–52

```
51 Возвращает bConsumePointerInput ? FReply::Handled() : Super::NativeOnMouseButtonDown(InGeometry, InMouseEvent)
```

<a id="sym-599284"></a>

## UCommonUserWidget::NativeOnMouseButtonUp

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 54 · function

```
FReply UCommonUserWidget::NativeOnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 54–57

```
56 Возвращает bConsumePointerInput ? FReply::Handled() : Super::NativeOnMouseButtonUp(InGeometry, InMouseEvent)
```

<a id="sym-599285"></a>

## UCommonUserWidget::NativeOnMouseWheel

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 59 · function

```
FReply UCommonUserWidget::NativeOnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 59–62

```
61 Возвращает bConsumePointerInput ? FReply::Handled() : Super::NativeOnMouseWheel(InGeometry, InMouseEvent)
```

<a id="sym-599286"></a>

## UCommonUserWidget::NativeOnMouseButtonDoubleClick

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 64 · function

```
FReply UCommonUserWidget::NativeOnMouseButtonDoubleClick(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 64–67

```
66 Возвращает bConsumePointerInput ? FReply::Handled() : Super::NativeOnMouseButtonDoubleClick(InGeometry, InMouseEvent)
```

<a id="sym-599287"></a>

## UCommonUserWidget::NativeOnTouchGesture

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 69 · function

```
FReply UCommonUserWidget::NativeOnTouchGesture(const FGeometry & InGeometry,const FPointerEvent & InGestureEvent)
```

AST · строки 69–72

```
71 Возвращает bConsumePointerInput ? FReply::Handled() : Super::NativeOnTouchGesture(InGeometry, InGestureEvent)
```

<a id="sym-599288"></a>

## UCommonUserWidget::NativeOnTouchStarted

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 74 · function

```
FReply UCommonUserWidget::NativeOnTouchStarted(const FGeometry & InGeometry,const FPointerEvent & InGestureEvent)
```

AST · строки 74–77

```
76 Возвращает bConsumePointerInput ? FReply::Handled() : Super::NativeOnTouchStarted(InGeometry, InGestureEvent)
```

<a id="sym-599289"></a>

## UCommonUserWidget::NativeOnTouchMoved

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 79 · function

```
FReply UCommonUserWidget::NativeOnTouchMoved(const FGeometry & InGeometry,const FPointerEvent & InGestureEvent)
```

AST · строки 79–82

```
81 Возвращает bConsumePointerInput ? FReply::Handled() : Super::NativeOnTouchMoved(InGeometry, InGestureEvent)
```

<a id="sym-599290"></a>

## UCommonUserWidget::NativeOnTouchEnded

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 84 · function

```
FReply UCommonUserWidget::NativeOnTouchEnded(const FGeometry & InGeometry,const FPointerEvent & InGestureEvent)
```

AST · строки 84–87

```
86 Возвращает bConsumePointerInput ? FReply::Handled() : Super::NativeOnTouchEnded(InGeometry, InGestureEvent)
```

<a id="sym-599291"></a>

## UCommonUserWidget::RegisterUIActionBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 89 · function

```
FUIActionBindingHandle UCommonUserWidget::RegisterUIActionBinding(const FBindUIActionArgs & BindActionArgs)
```

AST · строки 89–104

```
91 Если (UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(*this))
93   Объявляет — FBindUIActionArgs FinalBindActionArgs = BindActionArgs;
94   Если (bDisplayInActionBar && !BindActionArgs.bDisplayInActionBar)
96     Записывает в FinalBindActionArgs.bDisplayInActionBar значение true
98   Объявляет — FUIActionBindingHandle BindingHandle = ActionRouter->RegisterUIActionBinding(*this, FinalBindActionArgs);
99   Вызывает ActionBindings.Add(BindingHandle)
100   Возвращает BindingHandle
103 Возвращает FUIActionBindingHandle()
```

<a id="sym-599292"></a>

## UCommonUserWidget::RegisterUIAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 106 · function

```
FUIActionBindingHandle UCommonUserWidget::RegisterUIAction(const UInputAction * EnhancedInputAction,bool ShouldDisplayInActionBar)
```

AST · строки 106–111

```
109 Возвращает RegisterUIActionBinding( FBindUIActionArgs(EnhancedInputAction, ShouldDisplayInActionBar, FSimpleDelegate::CreateLambda([]{})))
```

<a id="sym-599293"></a>

## UCommonUserWidget::RegisterUIAction::__anon7e0b699c0102

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 110 · function

```
UCommonUserWidget::RegisterUIAction::__anon7e0b699c0102
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — []
110 Пустое тело функции.
```

<a id="sym-599294"></a>

## UCommonUserWidget::RegisterUIActionsFromMappingContext

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 113 · function

```
TArray<FUIActionBindingHandle> UCommonUserWidget::RegisterUIActionsFromMappingContext(const UInputMappingContext * MappingContext,bool ShouldDisplayInActionBar)
```

AST · строки 113–128

```
116 Если (MappingContext == nullptr)
118   Возвращает {}
121 Объявляет — TArray<FUIActionBindingHandle> ReturnActionBindings;
122 Перебор — for (const FEnhancedActionKeyMapping& Mapping : MappingContext->GetMappings())
124   Вызывает ReturnActionBindings.Add(RegisterUIAction(Mapping.Action, ShouldDisplayInActionBar))
127 Возвращает ReturnActionBindings
```

<a id="sym-599295"></a>

## UCommonUserWidget::RemoveUIAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 130 · function

```
void UCommonUserWidget::RemoveUIAction(FUIActionBindingHandle ActionBinding)
```

AST · строки 130–134

```
132 Вызывает ActionBinding.Unregister()
133 Вызывает RemoveActionBinding(ActionBinding)
```

<a id="sym-599296"></a>

## UCommonUserWidget::RemoveAllUIActionBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 136 · function

```
void UCommonUserWidget::RemoveAllUIActionBinding()
```

AST · строки 136–147

```
138 Если (UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(*this))
140   Перебор — for (FUIActionBindingHandle& ActionBinding : ActionBindings)
142     Вызывает ActionBinding.Unregister()
143     Вызывает ActionRouter->RemoveBinding(ActionBinding)
146 Вызывает ActionBindings.Reset()
```

<a id="sym-599297"></a>

## UCommonUserWidget::RemoveActionBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 149 · function

```
void UCommonUserWidget::RemoveActionBinding(FUIActionBindingHandle ActionBinding)
```

AST · строки 149–156

```
151 Вызывает ActionBindings.Remove(ActionBinding)
152 Если (UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(*this))
154   Вызывает ActionRouter->RemoveBinding(ActionBinding)
```

<a id="sym-599298"></a>

## UCommonUserWidget::AddActionBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 158 · function

```
void UCommonUserWidget::AddActionBinding(FUIActionBindingHandle ActionBinding)
```

AST · строки 158–165

```
160 Вызывает ActionBindings.Add(ActionBinding)
161 Если (UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(*this))
163   Вызывает ActionRouter->AddBinding(ActionBinding)
```

<a id="sym-599299"></a>

## UCommonUserWidget::RegisterScrollRecipient

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 167 · function

```
void UCommonUserWidget::RegisterScrollRecipient(const UWidget & AnalogScrollRecipient,ECommonUIScrollRecipientOwningNodeSource OwningNodeSource)
```

AST · строки 167–180

```
169 Если (!ScrollRecipients.Contains(&AnalogScrollRecipient))
171   Вызывает ScrollRecipients.AddUnique(&AnalogScrollRecipient)
172   Если (GetCachedWidget())
174     Если (UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(*this))
176       Вызывает ActionRouter->RegisterScrollRecipient(AnalogScrollRecipient, OwningNodeSource == ECommonUIScrollRecipientOwningNodeSource::RegisteringUserWidget ? this : nullptr)
```

<a id="sym-599300"></a>

## UCommonUserWidget::UnregisterScrollRecipient

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 182 · function

```
void UCommonUserWidget::UnregisterScrollRecipient(const UWidget & AnalogScrollRecipient,ECommonUIScrollRecipientOwningNodeSource OwningNodeSource)
```

AST · строки 182–191

```
184 Если (ScrollRecipients.Remove(&AnalogScrollRecipient) && GetCachedWidget())
186   Если (UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(*this))
188     Вызывает ActionRouter->UnregisterScrollRecipient(AnalogScrollRecipient, OwningNodeSource == ECommonUIScrollRecipientOwningNodeSource::RegisteringUserWidget ? this : nullptr)
```

<a id="sym-599301"></a>

## UCommonUserWidget::RegisterScrollRecipientExternal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 193 · function

```
void UCommonUserWidget::RegisterScrollRecipientExternal(const UWidget * AnalogScrollRecipient)
```

AST · строки 193–199

```
195 Если (AnalogScrollRecipient != nullptr)
197   Вызывает RegisterScrollRecipient(*AnalogScrollRecipient)
```

<a id="sym-599302"></a>

## UCommonUserWidget::UnregisterScrollRecipientExternal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 201 · function

```
void UCommonUserWidget::UnregisterScrollRecipientExternal(const UWidget * AnalogScrollRecipient)
```

AST · строки 201–207

```
203 Если (AnalogScrollRecipient != nullptr)
205   Вызывает UnregisterScrollRecipient(*AnalogScrollRecipient)
```

<a id="sym-599303"></a>

## UCommonUserWidget::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 209 · function

```
void UCommonUserWidget::OnWidgetRebuilt()
```

AST · строки 209–244

```
212 Если (!IsDesignTime())
215   Цикл — for (int32 BindingIdx = ActionBindings.Num() - 1; BindingIdx >= 0; --BindingIdx)
217     Если (!ActionBindings[BindingIdx].IsValid())
219       Вызывает ActionBindings.RemoveAt(BindingIdx)
223   Если (ActionBindings.Num() > 0)
225     Если (UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(*this))
227       Вызывает ActionRouter->NotifyUserWidgetConstructed(*this)
232 Вызывает Super::OnWidgetRebuilt()
234 Если (UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(*this))
236   Перебор — for (const TWeakObjectPtr<const UWidget>& WidgetPtr : GetScrollRecipients())
238     Если (const UWidget* Widget = WidgetPtr.Get())
240       Вызывает ActionRouter->RegisterScrollRecipient(*Widget)
```

<a id="sym-599304"></a>

## UCommonUserWidget::NativeDestruct

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 246 · function

```
void UCommonUserWidget::NativeDestruct()
```

AST · строки 246–257

```
248 Если (ActionBindings.Num() > 0)
250   Если (UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(*this))
252     Вызывает ActionRouter->NotifyUserWidgetDestructed(*this)
256 Вызывает Super::NativeDestruct()
```

<a id="sym-599305"></a>

## UCommonUserWidget::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 260 · function

```
const FText UCommonUserWidget::GetPaletteCategory()
```

AST · строки 260–263

```
262 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-599306"></a>

## UCommonUserWidget::GetWorld

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonUserWidget.cpp, строка 265 · function

```
UWorld * UCommonUserWidget::GetWorld() const
```

AST · строки 265–275

```
267 Объявляет — UWorld* World = Super::GetWorld();
269 Если (!World && (GEditor && !GEditor->PlayWorld) && !GIsPlayInEditorWorld)
271   Возвращает GWorld
274 Возвращает World
```

<a id="sym-599307"></a>

## UCommonVideoPlayer::UCommonVideoPlayer

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 18 · function

```
UCommonVideoPlayer::UCommonVideoPlayer(const FObjectInitializer & Initializer)
```

AST · строки 18–23

```
19 Инициализирует — : Super(Initializer)
21 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> VideoPlayerMaterialFinder(TEXT("/CommonUI/VideoPlayerMaterial"));
22 Записывает в VideoMaterial значение VideoPlayerMaterialFinder.Object
```

<a id="sym-599308"></a>

## UCommonVideoPlayer::PostInitProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 25 · function

```
void UCommonVideoPlayer::PostInitProperties()
```

AST · строки 25–55

```
27 Вызывает Super::PostInitProperties()
29 Если (!IsTemplate())
31   Записывает в MediaPlayer значение NewObject<UMediaPlayer>(this)
32   Записывает в MediaPlayer->PlayOnOpen значение false
33   Вызывает MediaPlayer->OnMediaEvent().AddUObject(this, &UCommonVideoPlayer::HandleMediaPlayerEvent)
35   Записывает в MediaTexture значение NewObject<UMediaTexture>(this)
36   Записывает в MediaTexture->AutoClear значение true
37   Вызывает MediaTexture->SetMediaPlayer(MediaPlayer)
38   Вызывает MediaTexture->UpdateResource()
40   Если (ensure(VideoMaterial))
42     Объявляет — UMaterialInstanceDynamic* VideoMID = UMaterialInstanceDynamic::Create(VideoMaterial, this);
43     Вызывает VideoMID->SetTextureParameterValue(TEXT("MediaTexture"), MediaTexture)
44     Вызывает VideoBrush.SetResourceObject(VideoMID)
47   Записывает в SoundComponent значение NewObject<UMediaSoundComponent>(this)
48   Записывает в SoundComponent->Channels значение EMediaSoundChannels::Stereo
49   Записывает в SoundComponent->bIsUISound значение true
51   Вызывает SoundComponent->SetMediaPlayer(MediaPlayer)
52   Вызывает SoundComponent->Initialize()
53   Вызывает SoundComponent->UpdatePlayer()
```

<a id="sym-599309"></a>

## UCommonVideoPlayer::SetVideo

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 57 · function

```
void UCommonVideoPlayer::SetVideo(UMediaSource * NewVideo)
```

AST · строки 57–64

```
59 Если (MediaPlayer->GetPlaylist()->Get(0) != NewVideo)
61   Вызывает MediaPlayer->Close()
62   Вызывает MediaPlayer->OpenSource(NewVideo)
```

<a id="sym-599310"></a>

## UCommonVideoPlayer::Seek

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 66 · function

```
void UCommonVideoPlayer::Seek(float PlaybackTime)
```

AST · строки 66–69

```
68 Вызывает MediaPlayer->Seek(FTimespan::FromSeconds(PlaybackTime))
```

<a id="sym-599311"></a>

## UCommonVideoPlayer::Close

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 71 · function

```
void UCommonVideoPlayer::Close()
```

AST · строки 71–77

```
73 Вызывает MediaPlayer->Close()
74 Вызывает SoundComponent->Stop()
76 Вызывает OnPlaybackComplete().Broadcast()
```

<a id="sym-599312"></a>

## UCommonVideoPlayer::SetPlaybackRate

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 79 · function

```
void UCommonVideoPlayer::SetPlaybackRate(float PlaybackRate)
```

Передаёт управление MediaPlayer->SetRate с аргументами PlaybackRate. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает MediaPlayer->SetRate(PlaybackRate)
```

<a id="sym-599313"></a>

## UCommonVideoPlayer::SetLooping

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 84 · function

```
void UCommonVideoPlayer::SetLooping(bool bShouldLoopPlayback)
```

Передаёт управление MediaPlayer->SetLooping с аргументами bShouldLoopPlayback. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает MediaPlayer->SetLooping(bShouldLoopPlayback)
```

<a id="sym-599314"></a>

## UCommonVideoPlayer::SetIsMuted

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 89 · function

```
void UCommonVideoPlayer::SetIsMuted(bool bInIsMuted)
```

AST · строки 89–100

```
91 Записывает в bIsMuted значение bInIsMuted
92 Если (bIsMuted)
94   Вызывает SoundComponent->Stop()
96 Иначе
96   Если (IsPlaying())
98     Вызывает SoundComponent->Start()
```

<a id="sym-599315"></a>

## UCommonVideoPlayer::SetShouldMatchSize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 102 · function

```
void UCommonVideoPlayer::SetShouldMatchSize(bool bInMatchSize)
```

AST · строки 102–116

```
104 Если (bMatchSize != bInMatchSize)
106   Записывает в bMatchSize значение bInMatchSize
107   Если (bMatchSize && MediaPlayer->IsReady())
109     Записывает в VideoBrush.ImageSize значение MediaPlayer->GetVideoTrackDimensions(INDEX_NONE, INDEX_NONE)
110     Если (MyImage)
112       Вызывает MyImage->InvalidateImage()
```

<a id="sym-599316"></a>

## UCommonVideoPlayer::Play

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 118 · function

```
void UCommonVideoPlayer::Play()
```

Передаёт управление SetPlaybackRate с аргументами 1.f. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает SetPlaybackRate(1.f)
```

<a id="sym-599317"></a>

## UCommonVideoPlayer::Reverse

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 123 · function

```
void UCommonVideoPlayer::Reverse()
```

Передаёт управление SetPlaybackRate с аргументами -1.f. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает SetPlaybackRate(-1.f)
```

<a id="sym-599318"></a>

## UCommonVideoPlayer::Pause

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 128 · function

```
void UCommonVideoPlayer::Pause()
```

Передаёт управление MediaPlayer->Pause без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает MediaPlayer->Pause()
```

<a id="sym-599319"></a>

## UCommonVideoPlayer::PlayFromStart

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 133 · function

```
void UCommonVideoPlayer::PlayFromStart()
```

AST · строки 133–137

```
135 Вызывает MediaPlayer->Rewind()
136 Вызывает Play()
```

<a id="sym-599320"></a>

## UCommonVideoPlayer::GetVideoDuration

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 139 · function

```
float UCommonVideoPlayer::GetVideoDuration() const
```

AST · строки 139–142

```
141 Возвращает MediaPlayer->GetDuration().GetTotalSeconds()
```

<a id="sym-599321"></a>

## UCommonVideoPlayer::GetPlaybackTime

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 144 · function

```
float UCommonVideoPlayer::GetPlaybackTime() const
```

AST · строки 144–147

```
146 Возвращает MediaPlayer->GetTime().GetTotalSeconds()
```

<a id="sym-599322"></a>

## UCommonVideoPlayer::GetPlaybackRate

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 149 · function

```
float UCommonVideoPlayer::GetPlaybackRate() const
```

Возвращает результат MediaPlayer->GetRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает MediaPlayer->GetRate()
```

<a id="sym-599323"></a>

## UCommonVideoPlayer::IsLooping

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 154 · function

```
bool UCommonVideoPlayer::IsLooping() const
```

Возвращает результат MediaPlayer->IsLooping без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает MediaPlayer->IsLooping()
```

<a id="sym-599324"></a>

## UCommonVideoPlayer::IsPaused

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 159 · function

```
bool UCommonVideoPlayer::IsPaused() const
```

Возвращает результат MediaPlayer->IsPaused без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает MediaPlayer->IsPaused()
```

<a id="sym-599325"></a>

## UCommonVideoPlayer::IsPlaying

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 164 · function

```
bool UCommonVideoPlayer::IsPlaying() const
```

Возвращает результат MediaPlayer->IsPlaying без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает MediaPlayer->IsPlaying()
```

<a id="sym-599326"></a>

## UCommonVideoPlayer::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 169 · function

```
TSharedRef<SWidget> UCommonVideoPlayer::RebuildWidget()
```

AST · строки 169–173

```
171 Возвращает SAssignNew(MyImage, SImage) .Image(&VideoBrush)
```

<a id="sym-599327"></a>

## UCommonVideoPlayer::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 175 · function

```
void UCommonVideoPlayer::SynchronizeProperties()
```

AST · строки 175–184

```
177 Вызывает Super::SynchronizeProperties()
179 Если (MediaPlayer == nullptr)
181   Завершает вызов без значения
183 Вызывает SetVideo(Video)
```

<a id="sym-599328"></a>

## UCommonVideoPlayer::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 186 · function

```
void UCommonVideoPlayer::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 186–190

```
188 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
189 Вызывает MyImage.Reset()
```

<a id="sym-599329"></a>

## UCommonVideoPlayer::PlayInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 192 · function

```
void UCommonVideoPlayer::PlayInternal() const
```

AST · строки 192–198

```
194 Если (MediaPlayer->IsReady() && !MediaPlayer->IsPlaying())
196   Вызывает MediaPlayer->Play()
```

<a id="sym-599330"></a>

## UCommonVideoPlayer::HandleMediaPlayerEvent

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 200 · function

```
void UCommonVideoPlayer::HandleMediaPlayerEvent(EMediaEvent EventType)
```

AST · строки 200–239

```
202 Выбор ветви — switch (EventType)
204   Ветка EMediaEvent::TracksChanged
205   Ветка EMediaEvent::MediaOpened
206     Если (bMatchSize)
208       Записывает в VideoBrush.ImageSize значение MediaPlayer->GetVideoTrackDimensions(INDEX_NONE, INDEX_NONE)
209       Если (MyImage)
211         Вызывает MyImage->InvalidateImage()
214     Выходит из ближайшего цикла или switch — break;
215   Ветка EMediaEvent::MediaClosed
216     Вызывает Close()
217     Выходит из ближайшего цикла или switch — break;
218   Ветка EMediaEvent::PlaybackEndReached
219     Если (!IsLooping())
221       Вызывает SoundComponent->Stop()
222       Вызывает OnPlaybackComplete().Broadcast()
224     Выходит из ближайшего цикла или switch — break;
225   Ветка EMediaEvent::PlaybackResumed
226     Если (!bIsMuted)
228       Вызывает SoundComponent->Start()
230     Если (MyImage)
232       Вызывает MyImage->RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateUObject(this, &UCommonVideoPlayer::HandlePlaybackTick))
234     Выходит из ближайшего цикла или switch — break;
235   Ветка EMediaEvent::PlaybackSuspended
236     Вызывает SoundComponent->Stop()
237     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-599331"></a>

## UCommonVideoPlayer::PlaybackTick

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 241 · function

```
void UCommonVideoPlayer::PlaybackTick(double InCurrentTime,float InDeltaTime)
```

AST · строки 241–247

```
243 Если (!bIsMuted)
245   Вызывает SoundComponent->UpdatePlayer()
```

<a id="sym-599332"></a>

## UCommonVideoPlayer::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 250 · function

```
const FText UCommonVideoPlayer::GetPaletteCategory()
```

AST · строки 250–253

```
252 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-599333"></a>

## UCommonVideoPlayer::HandlePlaybackTick

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVideoPlayer.cpp, строка 256 · function

```
EActiveTimerReturnType UCommonVideoPlayer::HandlePlaybackTick(double InCurrentTime,float InDeltaTime)
```

AST · строки 256–260

```
258 Вызывает PlaybackTick(InCurrentTime, InDeltaTime)
259 Возвращает MediaPlayer->IsPlaying() ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop
```

<a id="sym-599334"></a>

## UCommonVisibilitySwitcher::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 18 · function

```
void UCommonVisibilitySwitcher::OnWidgetRebuilt()
```

AST · строки 18–23

```
20 Вызывает Super::OnWidgetRebuilt()
22 Вызывает ResetSlotVisibilities()
```

<a id="sym-599335"></a>

## UCommonVisibilitySwitcher::SetActiveWidgetIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 25 · function

```
void UCommonVisibilitySwitcher::SetActiveWidgetIndex(int32 Index)
```

AST · строки 25–34

```
27 Если (ActiveWidgetIndex == Index)
29   Вызывает UE_LOGF(LogCommonUI, Verbose, "%ls [%ls] - [%d] is already the active index, doing nothing", ANSI_TO_TCHAR(__FUNCTION__), *GetName(), ActiveWidgetIndex)
30   Завершает вызов без значения
33 Вызывает SetActiveWidgetIndex_Internal(Index)
```

<a id="sym-599336"></a>

## UCommonVisibilitySwitcher::GetActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 36 · function

```
UWidget * UCommonVisibilitySwitcher::GetActiveWidget() const
```

Возвращает результат GetChildAt с аргументами ActiveWidgetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает GetChildAt(ActiveWidgetIndex)
```

<a id="sym-599337"></a>

## UCommonVisibilitySwitcher::SetActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 41 · function

```
void UCommonVisibilitySwitcher::SetActiveWidget(const UWidget * Widget)
```

AST · строки 41–52

```
43 Объявляет — const int32 ChildIndex = GetChildIndex(Widget);
45 Если (ChildIndex == INDEX_NONE && Widget)
47   Вызывает UE_LOGF(LogCommonUI, Verbose, "%ls [%ls] - [%ls] is not a child of the switcher, doing nothing", ANSI_TO_TCHAR(__FUNCTION__), *GetName(), *Widget->GetName())
48   Завершает вызов без значения
51 Вызывает SetActiveWidgetIndex(ChildIndex)
```

<a id="sym-599338"></a>

## UCommonVisibilitySwitcher::IncrementActiveWidgetIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 54 · function

```
void UCommonVisibilitySwitcher::IncrementActiveWidgetIndex(bool bAllowWrapping)
```

AST · строки 54–71

```
56 Объявляет — int32 NewIndex = ActiveWidgetIndex + 1;
58 Если (NewIndex == Slots.Num())
60   Если (bAllowWrapping)
62     Записывает в NewIndex значение 0
64   Иначе
66     Завершает вызов без значения
70 Вызывает SetActiveWidgetIndex(NewIndex)
```

<a id="sym-599339"></a>

## UCommonVisibilitySwitcher::DecrementActiveWidgetIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 73 · function

```
void UCommonVisibilitySwitcher::DecrementActiveWidgetIndex(bool bAllowWrapping)
```

AST · строки 73–90

```
75 Объявляет — int32 NewIndex = ActiveWidgetIndex - 1;
77 Если (NewIndex == -1)
79   Если (bAllowWrapping)
81     Записывает в NewIndex значение Slots.Num() - 1
83   Иначе
85     Завершает вызов без значения
89 Вызывает SetActiveWidgetIndex(NewIndex)
```

<a id="sym-599340"></a>

## UCommonVisibilitySwitcher::ActivateVisibleSlot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 92 · function

```
void UCommonVisibilitySwitcher::ActivateVisibleSlot()
```

AST · строки 92–99

```
94 Если (UCommonActivatableWidget* ActivatableWidget = Cast<UCommonActivatableWidget>(GetActiveWidget()))
96   Вызывает UE_LOGF(LogCommonUI, Verbose, "%ls [%ls] - Activating [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetName(), *ActivatableWidget->GetName())
97   Вызывает ActivatableWidget->ActivateWidget()
```

<a id="sym-599341"></a>

## UCommonVisibilitySwitcher::DeactivateVisibleSlot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 101 · function

```
void UCommonVisibilitySwitcher::DeactivateVisibleSlot()
```

AST · строки 101–108

```
103 Если (UCommonActivatableWidget* ActivatableWidget = Cast<UCommonActivatableWidget>(GetActiveWidget()))
105   Вызывает UE_LOGF(LogCommonUI, Verbose, "%ls [%ls] - Deactivating [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetName(), *ActivatableWidget->GetName())
106   Вызывает ActivatableWidget->DeactivateWidget()
```

<a id="sym-599342"></a>

## UCommonVisibilitySwitcher::GetWidgetAtIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 110 · function

```
UWidget * UCommonVisibilitySwitcher::GetWidgetAtIndex(int32 Index) const
```

AST · строки 110–113

```
112 Возвращает Slots.IsValidIndex(Index) ? Slots[Index]->Content : nullptr
```

<a id="sym-599343"></a>

## UCommonVisibilitySwitcher::SetActiveWidgetIndex_Internal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 115 · function

```
void UCommonVisibilitySwitcher::SetActiveWidgetIndex_Internal(int32 Index,bool bBroadcastChange)
```

AST · строки 115–158

```
117 Объявляет — TGuardValue<bool> bCurrentlySwitchingGuard(bCurrentlySwitching, true);
119 Если (Slots.IsValidIndex(ActiveWidgetIndex))
121   Если (UCommonVisibilitySwitcherSlot* OldActiveSlot = Cast<UCommonVisibilitySwitcherSlot>(Slots[ActiveWidgetIndex]))
123     Если (UCommonActivatableWidget* ActivatableWidget = Cast<UCommonActivatableWidget>(OldActiveSlot->Content))
125       Вызывает UE_LOGF(LogCommonUI, Verbose, "%ls [%ls] - Deactivating [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetName(), *ActivatableWidget->GetName())
126       Вызывает ActivatableWidget->DeactivateWidget()
129     Вызывает UE_LOGF(LogCommonUI, Verbose, "%ls [%ls] - Setting visibility of slot containing [%ls] to Collapsed", ANSI_TO_TCHAR(__FUNCTION__), *GetName(), *OldActiveSlot->GetName())
130     Вызывает OldActiveSlot->SetSlotVisibility(ESlateVisibility::Collapsed)
134 Записывает в ActiveWidgetIndex значение Index
136 Если (Slots.IsValidIndex(ActiveWidgetIndex))
138   Если (UCommonVisibilitySwitcherSlot* NewActiveSlot = Cast<UCommonVisibilitySwitcherSlot>(Slots[ActiveWidgetIndex]))
140     Если (bAutoActivateSlot)
142       Если (UCommonActivatableWidget* ActivatableWidget = Cast<UCommonActivatableWidget>(NewActiveSlot->Content))
144         Вызывает UE_LOGF(LogCommonUI, Verbose, "%ls [%ls] - Activating [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetName(), *ActivatableWidget->GetName())
145         Вызывает ActivatableWidget->ActivateWidget()
149     Вызывает UE_LOGF(LogCommonUI, Verbose, "%ls [%ls] - Setting visibility of slot containing [%ls] to [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetName(), *NewActiveSlot->GetName(), *StaticEnum<ESlateVisibility>()->GetDisplayValueAsText(ShownVisibility).ToString())
150     Вызывает NewActiveSlot->SetSlotVisibility(ShownVisibility)
154 Если (bBroadcastChange)
156   Вызывает OnActiveWidgetIndexChanged().Broadcast(ActiveWidgetIndex)
```

<a id="sym-599344"></a>

## UCommonVisibilitySwitcher::ResetSlotVisibilities

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 160 · function

```
void UCommonVisibilitySwitcher::ResetSlotVisibilities()
```

AST · строки 160–172

```
162 Перебор — for (UPanelSlot* PanelSlot : Slots)
164   Если (UCommonVisibilitySwitcherSlot* SwitcherSlot = Cast<UCommonVisibilitySwitcherSlot>(PanelSlot))
166     Вызывает SwitcherSlot->SetSlotVisibility(ESlateVisibility::Collapsed)
170 Объявляет — const bool bBroadcastChange = false;
171 Вызывает SetActiveWidgetIndex_Internal(ActiveWidgetIndex, bBroadcastChange)
```

<a id="sym-599345"></a>

## UCommonVisibilitySwitcher::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 174 · function

```
void UCommonVisibilitySwitcher::SynchronizeProperties()
```

AST · строки 174–184

```
176 Вызывает Super::SynchronizeProperties()
178 Ветка препроцессора — #if WITH_EDITOR
179   Если (IsDesignTime())
181     Вызывает ResetSlotVisibilities()
```

<a id="sym-599346"></a>

## UCommonVisibilitySwitcher::MoveChild

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 186 · function

```
void UCommonVisibilitySwitcher::MoveChild(int32 CurrentIdx,int32 NewIdx)
```

AST · строки 186–194

```
188 Если (Slots.IsValidIndex(CurrentIdx) && Slots.IsValidIndex(NewIdx))
190   Объявляет — UPanelSlot* PanelSlot = Slots[CurrentIdx];
191   Вызывает Slots.RemoveAt(CurrentIdx)
192   Вызывает Slots.Insert(PanelSlot, NewIdx)
```

<a id="sym-599347"></a>

## UCommonVisibilitySwitcher::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 197 · function

```
const FText UCommonVisibilitySwitcher::GetPaletteCategory()
```

AST · строки 197–200

```
199 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-599348"></a>

## UCommonVisibilitySwitcher::OnDescendantSelectedByDesigner

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 202 · function

```
void UCommonVisibilitySwitcher::OnDescendantSelectedByDesigner(UWidget * DescendantWidget)
```

AST · строки 202–211

```
204 Если (UWidget* SelectedChild = UWidget::FindChildContainingDescendant(this, DescendantWidget))
206   Объявляет — const int32 OverrideIndex = GetChildIndex(SelectedChild);
208   Записывает в DesignTime_ActiveIndex значение ActiveWidgetIndex
209   Вызывает SetActiveWidgetIndex_Internal(OverrideIndex)
```

<a id="sym-599349"></a>

## UCommonVisibilitySwitcher::OnDescendantDeselectedByDesigner

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 213 · function

```
void UCommonVisibilitySwitcher::OnDescendantDeselectedByDesigner(UWidget * DescendantWidget)
```

Передаёт управление SetActiveWidgetIndex_Internal с аргументами DesignTime_ActiveIndex. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает SetActiveWidgetIndex_Internal(DesignTime_ActiveIndex)
```

<a id="sym-599350"></a>

## UCommonVisibilitySwitcher::PostEditChangeProperty

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 218 · function

```
void UCommonVisibilitySwitcher::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 218–223

```
220 Записывает в ActiveWidgetIndex значение FMath::Clamp(ActiveWidgetIndex, -1, FMath::Max(0, Slots.Num() - 1))
222 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-599351"></a>

## UCommonVisibilitySwitcher::ValidateCompiledDefaults

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 225 · function

```
void UCommonVisibilitySwitcher::ValidateCompiledDefaults(IWidgetCompilerLog & CompileLog) const
```

AST · строки 225–245

```
227 Вызывает Super::ValidateCompiledDefaults(CompileLog)
229 Объявляет — const TArray<UWidget*>& AllChildren = GetAllChildren();
230 Перебор — for (UWidget* Child : AllChildren)
232   Если (UCommonActivatableWidget* ActivatableWidget = Cast<UCommonActivatableWidget>(Child))
234     Если (ActivatableWidget->SetsVisibilityOnActivated())
236       Вызывает CompileLog.Error(FText::Format(FText::FromString("{0} has bSetVisibilityOnActivated enabled but is in a switcher. Its visibility will be set by the switcher."), FText::FromString(ActivatableWidget->GetName())))
239     Если (ActivatableWidget->SetsVisibilityOnDeactivated())
241       Вызывает CompileLog.Error(FText::Format(FText::FromString("{0} has bSetVisibilityOnDeactivated enabled but is in a switcher. Its visibility will be set by the switcher."), FText::FromString(ActivatableWidget->GetName())))
```

<a id="sym-599352"></a>

## UCommonVisibilitySwitcher::GetSlotClass

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 248 · function

```
UClass * UCommonVisibilitySwitcher::GetSlotClass() const
```

Возвращает результат UCommonVisibilitySwitcherSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает UCommonVisibilitySwitcherSlot::StaticClass()
```

<a id="sym-599353"></a>

## UCommonVisibilitySwitcher::OnSlotAdded

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 253 · function

```
void UCommonVisibilitySwitcher::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 253–268

```
255 Если (MyOverlay.IsValid())
257   Если (UCommonVisibilitySwitcherSlot* SwitcherSlot = CastChecked<UCommonVisibilitySwitcherSlot>(InSlot))
259     Вызывает SwitcherSlot->BuildSlot(MyOverlay.ToSharedRef())
260     Вызывает SwitcherSlot->SetSlotVisibility(ESlateVisibility::Collapsed)
262     Если (Slots.Num() == 1 && bActivateFirstSlotOnAdding)
264       Вызывает SetActiveWidgetIndex(0)
```

<a id="sym-599354"></a>

## UCommonVisibilitySwitcher::OnSlotRemoved

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcher.cpp, строка 270 · function

```
void UCommonVisibilitySwitcher::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 270–281

```
272 Если (MyOverlay.IsValid())
274   Объявляет — UCommonVisibilitySwitcherSlot* SwitcherSlot = CastChecked<UCommonVisibilitySwitcherSlot>(InSlot);
275   Объявляет — const TSharedPtr<SBox>& VisibilityBox = SwitcherSlot ? SwitcherSlot->GetVisibilityBox() : nullptr;
276   Если (VisibilityBox.IsValid())
278     Вызывает MyOverlay->RemoveSlot(StaticCastSharedRef<SWidget>(VisibilityBox.ToSharedRef()))
```

<a id="sym-599355"></a>

## UCommonVisibilitySwitcherSlot::UCommonVisibilitySwitcherSlot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcherSlot.cpp, строка 10 · function

```
UCommonVisibilitySwitcherSlot::UCommonVisibilitySwitcherSlot(const FObjectInitializer & Initializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(Initializer)
13 Вызывает SetHorizontalAlignment(EHorizontalAlignment::HAlign_Fill)
14 Вызывает SetVerticalAlignment(EVerticalAlignment::VAlign_Fill)
```

<a id="sym-599356"></a>

## UCommonVisibilitySwitcherSlot::BuildSlot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcherSlot.cpp, строка 17 · function

```
void UCommonVisibilitySwitcherSlot::BuildSlot(TSharedRef<SOverlay> Overlay)
```

AST · строки 17–30

```
19 Операция — Overlay->AddSlot() .Expose(Slot) .Padding(GetPadding()) .HAlign(GetHorizontalAlignment()) .VAlign(GetVerticalAlignment()) [ SAssignNew(VisibilityBox, SBox) [ Content ? Content->TakeWidget() : SNullWidget::NullWidget ] ]
```

<a id="sym-599357"></a>

## UCommonVisibilitySwitcherSlot::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcherSlot.cpp, строка 32 · function

```
void UCommonVisibilitySwitcherSlot::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 32–37

```
34 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
36 Вызывает VisibilityBox.Reset()
```

<a id="sym-599358"></a>

## UCommonVisibilitySwitcherSlot::SetSlotVisibility

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilitySwitcherSlot.cpp, строка 39 · function

```
void UCommonVisibilitySwitcherSlot::SetSlotVisibility(ESlateVisibility Visibility)
```

AST · строки 39–45

```
41 Если (SBox* Box = VisibilityBox.Get())
43   Вызывает Box->SetVisibility(UWidget::ConvertSerializedVisibilityToRuntime(Visibility))
```

<a id="sym-599359"></a>

## UDEPRECATED_UCommonVisibilityWidgetBase::UDEPRECATED_UCommonVisibilityWidgetBase

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilityWidgetBase.cpp, строка 11 · function

```
UDEPRECATED_UCommonVisibilityWidgetBase::UDEPRECATED_UCommonVisibilityWidgetBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–23

```
12 Инициализирует — : Super(ObjectInitializer) , bShowForGamepad(true) , bShowForMouseAndKeyboard(true) , bShowForTouch(true) , VisibleType(ESlateVisibility::SelfHitTestInvisible) , HiddenType(ESlateVisibility::Collapsed)
19 Перебор — for (const FName& RegisteredPlatform : FCommonInputPlatformBaseData::GetRegisteredPlatforms())
21   Вызывает VisibilityControls.Add(RegisteredPlatform, false)
```

<a id="sym-599360"></a>

## UDEPRECATED_UCommonVisibilityWidgetBase::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilityWidgetBase.cpp, строка 25 · function

```
void UDEPRECATED_UCommonVisibilityWidgetBase::OnWidgetRebuilt()
```

AST · строки 25–30

```
27 Вызывает Super::OnWidgetRebuilt()
28 Вызывает UpdateVisibility()
29 Вызывает ListenToInputMethodChanged()
```

<a id="sym-599361"></a>

## UDEPRECATED_UCommonVisibilityWidgetBase::UpdateVisibility

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilityWidgetBase.cpp, строка 32 · function

```
void UDEPRECATED_UCommonVisibilityWidgetBase::UpdateVisibility()
```

AST с фрагментами · строки 32–62

```
34 Если (!IsDesignTime())
36   Объявляет — const UCommonInputSubsystem* CommonInputSubsystem = UCommonInputSubsystem::Get(GetOwningLocalPlayer());
37   Если (ensure(CommonInputSubsystem))
39     Объявляет — bool bVisibleForInput = bShowForMouseAndKeyboard;
41     Если (CommonInputSubsystem->IsInputMethodActive(ECommonInputType::Gamepad))
43       Записывает в bVisibleForInput значение bShowForGamepad
45     Иначе
45       Если (CommonInputSubsystem->IsInputMethodActive(ECommonInputType::Touch))
47         Записывает в bVisibleForInput значение bShowForTouch
50     Если (bool* bVisibleForPlatform = VisibilityControls.Find(FCommonInputBase::GetCurrentPlatformName()))
52       Вызывает SetVisibility(*bVisibleForPlatform && bVisibleForInput ? VisibleType : HiddenType)
54     Иначе
57       Вызывает UE_LOGF(LogCommonUI, Warning, "Invalid platform: '%ls' used to control visibility.", *FCommonInputBase::GetCurrentPlatformName().ToString())
58       Вызывает SetVisibility(bVisibleForInput ? VisibleType : HiddenType)
```

<a id="sym-599362"></a>

## UDEPRECATED_UCommonVisibilityWidgetBase::ListenToInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilityWidgetBase.cpp, строка 64 · function

```
void UDEPRECATED_UCommonVisibilityWidgetBase::ListenToInputMethodChanged(bool bListen)
```

AST · строки 64–79

```
66 Если (IsDesignTime())
68   Завершает вызов без значения
71 Если (UCommonInputSubsystem* CommonInputSubsystem = UCommonInputSubsystem::Get(GetOwningLocalPlayer()))
73   Вызывает CommonInputSubsystem->OnInputMethodChangedNative.RemoveAll(this)
74   Если (bListen)
76     Вызывает CommonInputSubsystem->OnInputMethodChangedNative.AddUObject(this, &ThisClass::HandleInputMethodChanged)
```

<a id="sym-599363"></a>

## UDEPRECATED_UCommonVisibilityWidgetBase::HandleInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilityWidgetBase.cpp, строка 81 · function

```
void UDEPRECATED_UCommonVisibilityWidgetBase::HandleInputMethodChanged(ECommonInputType input)
```

Передаёт управление UpdateVisibility без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает UpdateVisibility()
```

<a id="sym-599364"></a>

## UDEPRECATED_UCommonVisibilityWidgetBase::GetRegisteredPlatforms

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisibilityWidgetBase.cpp, строка 86 · function

```
const TArray<FName> & UDEPRECATED_UCommonVisibilityWidgetBase::GetRegisteredPlatforms()
```

Возвращает результат FCommonInputPlatformBaseData::GetRegisteredPlatforms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–89

```
88 Возвращает FCommonInputPlatformBaseData::GetRegisteredPlatforms()
```

<a id="sym-599365"></a>

## UCommonVisualAttachment::UCommonVisualAttachment

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisualAttachment.cpp, строка 9 · function

```
UCommonVisualAttachment::UCommonVisualAttachment(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-599366"></a>

## UCommonVisualAttachment::GetContentAnchor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisualAttachment.cpp, строка 15 · function

```
FVector2D UCommonVisualAttachment::GetContentAnchor() const
```

AST с фрагментами · строки 15–20

```
17 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ContentAnchor;
19 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-599367"></a>

## UCommonVisualAttachment::SetContentAnchor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisualAttachment.cpp, строка 22 · function

```
void UCommonVisualAttachment::SetContentAnchor(FVector2D InContentAnchor)
```

AST · строки 22–31

```
24 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ContentAnchor = InContentAnchor;
26 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-599368"></a>

## UCommonVisualAttachment::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisualAttachment.cpp, строка 33 · function

```
void UCommonVisualAttachment::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 33–38

```
35 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
37 Вызывает MyAttachmentBox.Reset()
```

<a id="sym-599369"></a>

## UCommonVisualAttachment::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisualAttachment.cpp, строка 40 · function

```
TSharedRef<SWidget> UCommonVisualAttachment::RebuildWidget()
```

AST · строки 40–51

```
42 Записывает в MyAttachmentBox значение SNew(SVisualAttachmentBox)
43 Записывает в MySizeBox значение MyAttachmentBox
45 Если (GetChildrenCount() > 0)
47   Вызывает Cast<USizeBoxSlot>(GetContentSlot())->BuildSlot(MySizeBox.ToSharedRef())
50 Возвращает MySizeBox.ToSharedRef()
```

<a id="sym-599370"></a>

## UCommonVisualAttachment::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonVisualAttachment.cpp, строка 53 · function

```
void UCommonVisualAttachment::SynchronizeProperties()
```

AST · строки 53–61

```
55 Вызывает Super::SynchronizeProperties()
57 Если (MyAttachmentBox)
59   Вызывает MyAttachmentBox->SetContentAnchor(GetContentAnchor())
```

<a id="sym-599371"></a>

## UCommonWidgetCarousel::UCommonWidgetCarousel

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 8 · function

```
UCommonWidgetCarousel::UCommonWidgetCarousel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–16

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в bIsVariable значение true
12 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
14 Записывает в MoveSpeed значение 5.f
15 Записывает в bCacheChildren значение true
```

<a id="sym-599372"></a>

## UCommonWidgetCarousel::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 18 · function

```
void UCommonWidgetCarousel::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 18–26

```
20 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
22 Вызывает MyCommonWidgetCarousel.Reset()
23 Вызывает CachedSlotWidgets.Empty()
25 Вызывает EndAutoScrolling()
```

<a id="sym-599373"></a>

## UCommonWidgetCarousel::BeginAutoScrolling

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 28 · function

```
void UCommonWidgetCarousel::BeginAutoScrolling(float ScrollInterval)
```

AST · строки 28–32

```
30 Вызывает EndAutoScrolling()
31 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UCommonWidgetCarousel::AutoScrollCallback), ScrollInterval)
```

<a id="sym-599374"></a>

## UCommonWidgetCarousel::EndAutoScrolling

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 34 · function

```
void UCommonWidgetCarousel::EndAutoScrolling()
```

AST · строки 34–41

```
36 Если ( TickerHandle.IsValid() )
38   Вызывает FTSTicker::RemoveTicker(TickerHandle)
39   Вызывает TickerHandle.Reset()
```

<a id="sym-599375"></a>

## UCommonWidgetCarousel::AutoScrollCallback

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 43 · function

```
bool UCommonWidgetCarousel::AutoScrollCallback(float DeltaTime)
```

AST · строки 43–53

```
45 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UCommonWidgetCarousel_AutoScrollCallback)
47 Если ( MyCommonWidgetCarousel.IsValid() )
49   Вызывает MyCommonWidgetCarousel->SetPreviousWidget()
52 Возвращает true
```

<a id="sym-599376"></a>

## UCommonWidgetCarousel::NextPage

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 55 · function

```
void UCommonWidgetCarousel::NextPage()
```

AST · строки 55–61

```
57 Если ( MyCommonWidgetCarousel.IsValid() && Slots.Num() > 1 )
59   Вызывает MyCommonWidgetCarousel->SetNextWidget()
```

<a id="sym-599377"></a>

## UCommonWidgetCarousel::PreviousPage

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 63 · function

```
void UCommonWidgetCarousel::PreviousPage()
```

AST · строки 63–69

```
65 Если ( MyCommonWidgetCarousel.IsValid() && Slots.Num() > 1 )
67   Вызывает MyCommonWidgetCarousel->SetPreviousWidget()
```

<a id="sym-599378"></a>

## UCommonWidgetCarousel::SetMoveSpeed

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 71 · function

```
void UCommonWidgetCarousel::SetMoveSpeed(float InMoveSpeed)
```

AST · строки 71–81

```
73 Записывает в MoveSpeed значение InMoveSpeed
74 Если (MoveSpeed != InMoveSpeed)
76   Если (MyCommonWidgetCarousel.IsValid())
78     Вызывает MyCommonWidgetCarousel->SetMoveSpeed(MoveSpeed)
```

<a id="sym-599379"></a>

## UCommonWidgetCarousel::GetMoveSpeed

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 83 · function

```
float UCommonWidgetCarousel::GetMoveSpeed() const
```

AST · строки 83–91

```
85 Если (MyCommonWidgetCarousel.IsValid())
87   Возвращает MyCommonWidgetCarousel->GetMoveSpeed()
90 Возвращает MoveSpeed
```

<a id="sym-599380"></a>

## UCommonWidgetCarousel::SetCacheChildren

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 93 · function

```
void UCommonWidgetCarousel::SetCacheChildren(bool InCacheChildren)
```

AST · строки 93–113

```
95 Если (bCacheChildren != InCacheChildren)
97   Записывает в bCacheChildren значение InCacheChildren
98   Если (bCacheChildren)
100     Перебор — for (UPanelSlot* PanelSlot : Slots)
102       Если (PanelSlot->Content)
104         Вызывает CachedSlotWidgets.AddUnique(PanelSlot->Content->TakeWidget())
108   Иначе
110     Вызывает CachedSlotWidgets.Empty()
```

<a id="sym-599381"></a>

## UCommonWidgetCarousel::GetCacheChildren

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 115 · function

```
bool UCommonWidgetCarousel::GetCacheChildren() const
```

AST · строки 115–118

```
117 Возвращает bCacheChildren
```

<a id="sym-599382"></a>

## UCommonWidgetCarousel::GetActiveWidgetIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 120 · function

```
int32 UCommonWidgetCarousel::GetActiveWidgetIndex() const
```

AST · строки 120–128

```
122 Если ( MyCommonWidgetCarousel.IsValid() )
124   Возвращает MyCommonWidgetCarousel->GetWidgetIndex()
127 Возвращает ActiveWidgetIndex
```

<a id="sym-599383"></a>

## UCommonWidgetCarousel::SetActiveWidgetIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 130 · function

```
void UCommonWidgetCarousel::SetActiveWidgetIndex(int32 Index)
```

AST · строки 130–139

```
132 Записывает в ActiveWidgetIndex значение Index
133 Если ( MyCommonWidgetCarousel.IsValid() )
136   Объявляет — int32 SafeIndex = FMath::Clamp(ActiveWidgetIndex, 0, FMath::Max(0, Slots.Num() - 1));
137   Вызывает MyCommonWidgetCarousel->SetActiveWidgetIndex(SafeIndex)
```

<a id="sym-599384"></a>

## UCommonWidgetCarousel::SetActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 141 · function

```
void UCommonWidgetCarousel::SetActiveWidget(UWidget * Widget)
```

AST · строки 141–150

```
143 Записывает в ActiveWidgetIndex значение GetChildIndex(Widget)
144 Если ( MyCommonWidgetCarousel.IsValid() )
147   Объявляет — int32 SafeIndex = FMath::Clamp(ActiveWidgetIndex, 0, FMath::Max(0, Slots.Num() - 1));
148   Вызывает MyCommonWidgetCarousel->SetActiveWidgetIndex(SafeIndex)
```

<a id="sym-599385"></a>

## UCommonWidgetCarousel::GetWidgetAtIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 152 · function

```
UWidget * UCommonWidgetCarousel::GetWidgetAtIndex(int32 Index) const
```

AST · строки 152–160

```
154 Если ( Slots.IsValidIndex( Index ) )
156   Возвращает Slots[ Index ]->Content
159 Возвращает nullptr
```

<a id="sym-599386"></a>

## UCommonWidgetCarousel::GetSlotClass

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 162 · function

```
UClass * UCommonWidgetCarousel::GetSlotClass() const
```

Возвращает результат UPanelSlot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает UPanelSlot::StaticClass()
```

<a id="sym-599387"></a>

## UCommonWidgetCarousel::OnSlotAdded

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 167 · function

```
void UCommonWidgetCarousel::OnSlotAdded(UPanelSlot * InSlot)
```

AST · строки 167–182

```
169 Если (bCacheChildren && InSlot && InSlot->Content)
171   Объявляет — const TSharedPtr<SWidget> SafeWidget = InSlot->Content->TakeWidget();
172   Если (SafeWidget.IsValid())
174     Вызывает CachedSlotWidgets.AddUnique(SafeWidget.ToSharedRef())
178 Если (MyCommonWidgetCarousel)
180   Вызывает MyCommonWidgetCarousel->GenerateCurrentWidgets()
```

<a id="sym-599388"></a>

## UCommonWidgetCarousel::OnSlotRemoved

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 184 · function

```
void UCommonWidgetCarousel::OnSlotRemoved(UPanelSlot * InSlot)
```

AST · строки 184–194

```
186 Если (bCacheChildren && InSlot && InSlot->Content)
188   Объявляет — const TSharedPtr<SWidget> SafeWidget = InSlot->Content->GetCachedWidget();
189   Если (SafeWidget.IsValid())
191     Вызывает CachedSlotWidgets.Remove(SafeWidget.ToSharedRef())
```

<a id="sym-599389"></a>

## UCommonWidgetCarousel::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 196 · function

```
TSharedRef<SWidget> UCommonWidgetCarousel::RebuildWidget()
```

AST · строки 196–219

```
198 Записывает в MyCommonWidgetCarousel значение SNew(SWidgetCarousel<UPanelSlot*>) .WidgetItemsSource(&ToRawPtrTArrayUnsafe(Slots)) .FadeRate(0) .SlideValueLeftLimit(-1) .SlideValueRightLimit(1) .MoveSpeed(MoveSpeed) .OnGenerateWidget_UObject(this, &UCommonWidgetCarousel::OnGenerateWidgetForCarousel) .OnPageChanged_UObject(this, &UCommonWidgetCarousel::HandlePageChanged)
207 Вызывает CachedSlotWidgets.Empty()
209 Перебор — for (UPanelSlot* PanelSlot : Slots)
211   Записывает в PanelSlot->Parent значение this
212   Если (bCacheChildren && PanelSlot->Content)
214     Вызывает CachedSlotWidgets.AddUnique(PanelSlot->Content->TakeWidget())
218 Возвращает MyCommonWidgetCarousel.ToSharedRef()
```

<a id="sym-599390"></a>

## UCommonWidgetCarousel::OnGenerateWidgetForCarousel

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 221 · function

```
TSharedRef<SWidget> UCommonWidgetCarousel::OnGenerateWidgetForCarousel(UPanelSlot * PanelSlot)
```

AST · строки 221–229

```
223 Если ( UWidget* Content = PanelSlot->Content )
225   Возвращает Content->TakeWidget()
228 Возвращает SNullWidget::NullWidget
```

<a id="sym-599391"></a>

## UCommonWidgetCarousel::HandlePageChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 231 · function

```
void UCommonWidgetCarousel::HandlePageChanged(int32 PageIndex)
```

AST · строки 231–237

```
233 Если (!IsDesignTime())
235   Вызывает OnCurrentPageIndexChanged.Broadcast(this, PageIndex)
```

<a id="sym-599392"></a>

## UCommonWidgetCarousel::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 239 · function

```
void UCommonWidgetCarousel::SynchronizeProperties()
```

AST · строки 239–244

```
241 Вызывает Super::SynchronizeProperties()
243 Вызывает SetActiveWidgetIndex(ActiveWidgetIndex)
```

<a id="sym-599393"></a>

## UCommonWidgetCarousel::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 248 · function

```
const FText UCommonWidgetCarousel::GetPaletteCategory()
```

AST · строки 248–251

```
250 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-599394"></a>

## UCommonWidgetCarousel::OnDescendantSelectedByDesigner

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 253 · function

```
void UCommonWidgetCarousel::OnDescendantSelectedByDesigner(UWidget * DescendantWidget)
```

AST · строки 253–268

```
257 Объявляет — UWidget* SelectedChild = UWidget::FindChildContainingDescendant(this, DescendantWidget);
258 Если ( SelectedChild )
260   Объявляет — int32 OverrideIndex = GetChildIndex(SelectedChild);
261   Если ( OverrideIndex != INDEX_NONE && MyCommonWidgetCarousel.IsValid() )
264     Вызывает MyCommonWidgetCarousel->ResetTransition()
265     Вызывает MyCommonWidgetCarousel->SetActiveWidgetIndex(OverrideIndex)
```

<a id="sym-599395"></a>

## UCommonWidgetCarousel::OnDescendantDeselectedByDesigner

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 270 · function

```
void UCommonWidgetCarousel::OnDescendantDeselectedByDesigner(UWidget * DescendantWidget)
```

AST · строки 270–279

```
272 Если (MyCommonWidgetCarousel.IsValid())
275   Вызывает MyCommonWidgetCarousel->ResetTransition()
278 Вызывает SetActiveWidgetIndex(ActiveWidgetIndex)
```

<a id="sym-599396"></a>

## UCommonWidgetCarousel::PostEditChangeProperty

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarousel.cpp, строка 281 · function

```
void UCommonWidgetCarousel::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 281–286

```
283 Записывает в ActiveWidgetIndex значение FMath::Clamp(ActiveWidgetIndex, 0, FMath::Max(0, Slots.Num() - 1))
285 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-599397"></a>

## UCommonWidgetCarouselNavBar::UCommonWidgetCarouselNavBar

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarouselNavBar.cpp, строка 10 · function

```
UCommonWidgetCarouselNavBar::UCommonWidgetCarouselNavBar(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer) , ButtonPadding(0)
13 Пустое тело функции.
```

<a id="sym-599398"></a>

## UCommonWidgetCarouselNavBar::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarouselNavBar.cpp, строка 16 · function

```
void UCommonWidgetCarouselNavBar::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 16–21

```
18 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
20 Вызывает MyContainer.Reset()
```

<a id="sym-599399"></a>

## UCommonWidgetCarouselNavBar::SetLinkedCarousel

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarouselNavBar.cpp, строка 23 · function

```
void UCommonWidgetCarouselNavBar::SetLinkedCarousel(UCommonWidgetCarousel * CommonCarousel)
```

AST · строки 23–38

```
25 Если (LinkedCarousel)
27   Вызывает LinkedCarousel->OnCurrentPageIndexChanged.RemoveAll(this)
30 Записывает в LinkedCarousel значение CommonCarousel
32 Если (LinkedCarousel)
34   Вызывает LinkedCarousel->OnCurrentPageIndexChanged.AddDynamic(this, &UCommonWidgetCarouselNavBar::HandlePageChanged)
37 Вызывает RebuildButtons()
```

<a id="sym-599400"></a>

## UCommonWidgetCarouselNavBar::RebuildButtons

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarouselNavBar.cpp, строка 40 · function

```
void UCommonWidgetCarouselNavBar::RebuildButtons()
```

AST · строки 40–74

```
42 Вызывает ButtonGroup->RemoveAll()
43 Вызывает ButtonGroup->OnSelectedButtonBaseChanged.RemoveAll(this)
45 Если (ensure(MyContainer) && LinkedCarousel)
47   Вызывает MyContainer->ClearChildren()
49   Объявляет — const int32 NumPages = LinkedCarousel->GetChildrenCount();
50   Цикл — for (int32 CurPage = 0; CurPage < NumPages; CurPage++)
52     Объявляет — UCommonButtonBase* ButtonUserWidget = Cast<UCommonButtonBase>(CreateWidget(GetOwningPlayer(), ButtonWidgetType));
53     Если (ensure(ButtonUserWidget))
55       Вызывает Buttons.Add(ButtonUserWidget)
56       Вызывает ButtonGroup->AddWidget(ButtonUserWidget)
58       Объявляет — TSharedRef<SWidget> ButtonSWidget = ButtonUserWidget->TakeWidget();
59       Операция — MyContainer->AddSlot() .Padding(ButtonPadding) [ ButtonSWidget ]
67   Если (NumPages > 0)
69     Вызывает ButtonGroup->SelectButtonAtIndex(LinkedCarousel->GetActiveWidgetIndex())
71     Вызывает ButtonGroup->OnButtonBaseClicked.AddDynamic(this, &UCommonWidgetCarouselNavBar::HandleButtonClicked)
```

<a id="sym-599401"></a>

## UCommonWidgetCarouselNavBar::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarouselNavBar.cpp, строка 76 · function

```
TSharedRef<SWidget> UCommonWidgetCarouselNavBar::RebuildWidget()
```

AST · строки 76–84

```
78 Записывает в ButtonGroup значение NewObject<UCommonButtonGroupBase>()
79 Вызывает ButtonGroup->SetSelectionRequired(true)
81 Записывает в MyContainer значение SNew(SHorizontalBox)
83 Возвращает MyContainer.ToSharedRef()
```

<a id="sym-599402"></a>

## UCommonWidgetCarouselNavBar::HandlePageChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarouselNavBar.cpp, строка 86 · function

```
void UCommonWidgetCarouselNavBar::HandlePageChanged(UCommonWidgetCarousel * CommonCarousel,int32 PageIndex)
```

AST · строки 86–92

```
88 Если (ButtonGroup && ButtonGroup->GetSelectedButtonIndex() != PageIndex)
90   Вызывает ButtonGroup->SelectButtonAtIndex(PageIndex)
```

<a id="sym-599403"></a>

## UCommonWidgetCarouselNavBar::HandleButtonClicked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarouselNavBar.cpp, строка 94 · function

```
void UCommonWidgetCarouselNavBar::HandleButtonClicked(UCommonButtonBase * AssociatedButton,int32 ButtonIndex)
```

AST · строки 94–101

```
96 Если (LinkedCarousel && LinkedCarousel->GetActiveWidgetIndex() != ButtonIndex)
98   Вызывает LinkedCarousel->EndAutoScrolling()
99   Вызывает LinkedCarousel->SetActiveWidgetIndex(ButtonIndex)
```

<a id="sym-599404"></a>

## UCommonWidgetCarouselNavBar::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/CommonWidgetCarouselNavBar.cpp, строка 105 · function

```
const FText UCommonWidgetCarouselNavBar::GetPaletteCategory()
```

AST · строки 105–108

```
107 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-599405"></a>

## UCommonButtonGroupBase::UCommonButtonGroupBase

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 11 · function

```
UCommonButtonGroupBase::UCommonButtonGroupBase()
```

AST · строки 11–15

```
12 Инициализирует — : bSelectionRequired(false) , SelectedButtonIndex(INDEX_NONE)
14 Пустое тело функции.
```

<a id="sym-599406"></a>

## UCommonButtonGroupBase::SetSelectionRequired

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 17 · function

```
void UCommonButtonGroupBase::SetSelectionRequired(bool bRequireSelection)
```

AST · строки 17–31

```
19 Если (bSelectionRequired != bRequireSelection)
21   Записывает в bSelectionRequired значение bRequireSelection
23   Если (bSelectionRequired && Buttons.Num() > 0 && SelectedButtonIndex < 0)
28     Вызывает SelectButtonAtIndex(0)
```

<a id="sym-599407"></a>

## UCommonButtonGroupBase::GetSelectionRequired

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 33 · function

```
bool UCommonButtonGroupBase::GetSelectionRequired() const
```

AST · строки 33–36

```
35 Возвращает bSelectionRequired
```

<a id="sym-599408"></a>

## UCommonButtonGroupBase::DeselectAll

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 38 · function

```
void UCommonButtonGroupBase::DeselectAll()
```

AST · строки 38–55

```
40 Вызывает ensureMsgf(!bSelectionRequired, TEXT("BaseButton Groups that require selection should not deselect all."))
42 Перебор — for (auto& Button : Buttons)
44   Если (Button.IsValid() && Button->GetSelected())
46     Вызывает Button->SetSelectedInternal(false)
50 Если (SelectedButtonIndex != INDEX_NONE)
52   Записывает в SelectedButtonIndex значение INDEX_NONE
53   Вызывает OnSelectionCleared.Broadcast()
```

<a id="sym-599409"></a>

## UCommonButtonGroupBase::SelectNextButton

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 57 · function

```
void UCommonButtonGroupBase::SelectNextButton(bool bAllowWrap,const bool bAllowSound)
```

AST · строки 57–100

```
59 Объявляет — const int32 NumButtons = Buttons.Num();
60 Объявляет — int32 NumRecursiveSelections = 0;
62 Объявляет — std::function<void(int32, bool)> SelectNextButtonRecursive = [&](int32 SelectionIndex, bool bAllowWrap) { // We have recursively gone through every button in the group. Stop. if (NumRecursiveSelections > NumButtons) { return; } if (SelectionIndex < (NumButtons - 1)) { ++SelectionIndex; } else if (bAllowWrap) { SelectionIndex = 0; } else { // We are at the last button and aren't wrapping, so there isn't a next button. Stop. return; } if (Buttons.IsValidIndex(SelectionIndex)) { UCommonButtonBase* NextButton = GetButtonBaseAtIndex(SelectionIndex); if (NextButton && NextButton->IsInteractionEnabled()) { SelectButtonAtIndex(SelectionIndex, bAllowSound); } else { NumRecursiveSelections++; SelectNextButtonRecursive(SelectionIndex, bAllowWrap); } } };
99 Вызывает SelectNextButtonRecursive(SelectedButtonIndex, bAllowWrap)
```

<a id="sym-599410"></a>

## UCommonButtonGroupBase::SelectNextButton::__anon5f4bd8ec0102

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 63 · function

```
UCommonButtonGroupBase::SelectNextButton::__anon5f4bd8ec0102(int32 SelectionIndex, bool bAllowWrap)
```

Лямбда AST · строки 63–97

```
62 Захват лямбды — [&]
65 Если (NumRecursiveSelections > NumButtons)
67   Завершает вызов без значения
70 Если (SelectionIndex < (NumButtons - 1))
72   Операция — ++SelectionIndex
74 Иначе
74   Если (bAllowWrap)
76     Записывает в SelectionIndex значение 0
78   Иначе
81     Завершает вызов без значения
84 Если (Buttons.IsValidIndex(SelectionIndex))
86   Объявляет — UCommonButtonBase* NextButton = GetButtonBaseAtIndex(SelectionIndex);
87   Если (NextButton && NextButton->IsInteractionEnabled())
89     Вызывает SelectButtonAtIndex(SelectionIndex, bAllowSound)
91   Иначе
93     Операция — NumRecursiveSelections++
94     Вызывает SelectNextButtonRecursive(SelectionIndex, bAllowWrap)
```

<a id="sym-599411"></a>

## UCommonButtonGroupBase::SelectPreviousButton

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 102 · function

```
void UCommonButtonGroupBase::SelectPreviousButton(bool bAllowWrap,const bool bAllowSound)
```

AST · строки 102–145

```
104 Объявляет — const int32 NumButtons = Buttons.Num();
105 Объявляет — int32 NumRecursiveSelections = 0;
107 Объявляет — std::function<void(int32, bool)> SelectPrevButtonRecursive = [&](int32 SelectionIndex, bool bAllowWrap) { // We have recursively gone through every button in the group. Stop. if (NumRecursiveSelections > NumButtons) { return; } if (SelectionIndex > 0) { --SelectionIndex; } else if (bAllowWrap) { SelectionIndex = NumButtons - 1; } else { // We are at the last button and aren't wrapping, so there isn't a next button. Stop. return; } if (Buttons.IsValidIndex(SelectionIndex)) { UCommonButtonBase* PrevButton = GetButtonBaseAtIndex(SelectionIndex); if (PrevButton && PrevButton->IsInteractionEnabled()) { SelectButtonAtIndex(SelectionIndex, bAllowSound); } else { NumRecursiveSelections++; SelectPrevButtonRecursive(SelectionIndex, bAllowWrap); } } };
144 Вызывает SelectPrevButtonRecursive(SelectedButtonIndex, bAllowWrap)
```

<a id="sym-599412"></a>

## UCommonButtonGroupBase::SelectPreviousButton::__anon5f4bd8ec0202

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 108 · function

```
UCommonButtonGroupBase::SelectPreviousButton::__anon5f4bd8ec0202(int32 SelectionIndex, bool bAllowWrap)
```

Лямбда AST · строки 108–142

```
107 Захват лямбды — [&]
110 Если (NumRecursiveSelections > NumButtons)
112   Завершает вызов без значения
115 Если (SelectionIndex > 0)
117   Операция — --SelectionIndex
119 Иначе
119   Если (bAllowWrap)
121     Записывает в SelectionIndex значение NumButtons - 1
123   Иначе
126     Завершает вызов без значения
129 Если (Buttons.IsValidIndex(SelectionIndex))
131   Объявляет — UCommonButtonBase* PrevButton = GetButtonBaseAtIndex(SelectionIndex);
132   Если (PrevButton && PrevButton->IsInteractionEnabled())
134     Вызывает SelectButtonAtIndex(SelectionIndex, bAllowSound)
136   Иначе
138     Операция — NumRecursiveSelections++
139     Вызывает SelectPrevButtonRecursive(SelectionIndex, bAllowWrap)
```

<a id="sym-599413"></a>

## UCommonButtonGroupBase::SelectButtonAtIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 147 · function

```
void UCommonButtonGroupBase::SelectButtonAtIndex(int32 ButtonIndex,const bool bAllowSound)
```

AST · строки 147–162

```
149 Если (ButtonIndex < 0 || ButtonIndex >= Buttons.Num())
151   Вызывает DeselectAll()
153 Иначе
153   Если (ButtonIndex != SelectedButtonIndex)
155     Объявляет — UCommonButtonBase* ButtonToSelect = GetButtonBaseAtIndex(ButtonIndex);
156     Если (ButtonToSelect && !ButtonToSelect->GetSelected() && ButtonToSelect->GetIsEnabled())
158       Записывает в SelectedButtonIndex значение ButtonIndex
159       Вызывает ButtonToSelect->SetSelectedInternal(true, bAllowSound)
```

<a id="sym-599414"></a>

## UCommonButtonGroupBase::GetSelectedButtonIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 164 · function

```
int32 UCommonButtonGroupBase::GetSelectedButtonIndex() const
```

AST · строки 164–167

```
166 Возвращает SelectedButtonIndex
```

<a id="sym-599415"></a>

## UCommonButtonGroupBase::GetHoveredButtonIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 169 · function

```
int32 UCommonButtonGroupBase::GetHoveredButtonIndex() const
```

AST · строки 169–172

```
171 Возвращает HoveredButtonIndex
```

<a id="sym-599416"></a>

## UCommonButtonGroupBase::FindButtonIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 174 · function

```
int32 UCommonButtonGroupBase::FindButtonIndex(const UCommonButtonBase * ButtonToFind) const
```

AST · строки 174–180

```
176 Возвращает Buttons.IndexOfByPredicate([ButtonToFind](const TWeakObjectPtr<UCommonButtonBase>& Element) { return (Element.Get() == ButtonToFind); })
```

<a id="sym-599417"></a>

## UCommonButtonGroupBase::FindButtonIndex::__anon5f4bd8ec0302

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 177 · function

```
UCommonButtonGroupBase::FindButtonIndex::__anon5f4bd8ec0302(const TWeakObjectPtr<UCommonButtonBase>& Element)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [ButtonToFind]
178 Возвращает (Element.Get() == ButtonToFind)
```

<a id="sym-599418"></a>

## UCommonButtonGroupBase::ForEach

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 182 · function

```
void UCommonButtonGroupBase::ForEach(TFunctionRef<void (UCommonButtonBase &,int32)> Functor)
```

AST · строки 182–192

```
184 Цикл — for (int32 ButtonIndex = 0; ButtonIndex < Buttons.Num(); ButtonIndex++)
186   Объявляет — UCommonButtonBase* Button = GetButtonBaseAtIndex(ButtonIndex);
187   Если (Button)
189     Вызывает Functor(*Button, ButtonIndex)
```

<a id="sym-599419"></a>

## UCommonButtonGroupBase::HasAnyButtons

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 194 · function

```
bool UCommonButtonGroupBase::HasAnyButtons() const
```

AST · строки 194–197

```
196 Возвращает Buttons.Num() > 0
```

<a id="sym-599420"></a>

## UCommonButtonGroupBase::GetButtonCount

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 199 · function

```
int32 UCommonButtonGroupBase::GetButtonCount() const
```

Возвращает результат Buttons.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает Buttons.Num()
```

<a id="sym-599421"></a>

## UCommonButtonGroupBase::OnWidgetAdded

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 204 · function

```
void UCommonButtonGroupBase::OnWidgetAdded(UWidget * NewWidget)
```

AST · строки 204–224

```
206 Если (UCommonButtonBase* Button = Cast<UCommonButtonBase>(NewWidget))
208   Вызывает Button->OnSelectedChangedBase.AddUniqueDynamic(this, &UCommonButtonGroupBase::OnSelectionStateChangedBase)
209   Вызывает Button->OnButtonBaseClicked.AddUniqueDynamic(this, &UCommonButtonGroupBase::OnHandleButtonBaseClicked)
210   Вызывает Button->OnButtonBaseDoubleClicked.AddUniqueDynamic(this, &UCommonButtonGroupBase::OnHandleButtonBaseDoubleClicked)
211   Вызывает Button->OnButtonBaseHovered.AddUniqueDynamic(this, &UCommonButtonGroupBase::OnButtonBaseHovered)
212   Вызывает Button->OnButtonBaseUnhovered.AddUniqueDynamic(this, &UCommonButtonGroupBase::OnButtonBaseUnhovered)
213   Вызывает Button->OnButtonBaseLockClicked.AddUniqueDynamic(this, &UCommonButtonGroupBase::OnHandleButtonBaseLockClicked)
214   Вызывает Button->OnButtonBaseLockDoubleClicked.AddUniqueDynamic(this, &UCommonButtonGroupBase::OnHandleButtonBaseLockDoubleClicked)
216   Вызывает Buttons.Emplace(Button)
219   Если (bSelectionRequired && Buttons.Num() == 1 && !Button->GetSelected())
221     Вызывает Button->SetSelectedInternal(true, false)
```

<a id="sym-599422"></a>

## UCommonButtonGroupBase::OnWidgetRemoved

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 226 · function

```
void UCommonButtonGroupBase::OnWidgetRemoved(UWidget * OldWidget)
```

AST · строки 226–271

```
228 Если (UCommonButtonBase* Button = Cast<UCommonButtonBase>(OldWidget))
230   Объявляет — const int32 ButtonIndex = FindButtonIndex(Button);
232   Вызывает Button->OnSelectedChangedBase.RemoveDynamic(this, &UCommonButtonGroupBase::OnSelectionStateChangedBase)
233   Вызывает Button->OnButtonBaseClicked.RemoveDynamic(this, &UCommonButtonGroupBase::OnHandleButtonBaseClicked)
234   Вызывает Button->OnButtonBaseDoubleClicked.RemoveDynamic(this, &UCommonButtonGroupBase::OnHandleButtonBaseDoubleClicked)
235   Вызывает Button->OnButtonBaseHovered.RemoveDynamic(this, &UCommonButtonGroupBase::OnButtonBaseHovered)
236   Вызывает Button->OnButtonBaseUnhovered.RemoveDynamic(this, &UCommonButtonGroupBase::OnButtonBaseUnhovered)
237   Вызывает Button->OnButtonBaseLockClicked.RemoveDynamic(this, &UCommonButtonGroupBase::OnHandleButtonBaseLockClicked)
238   Вызывает Button->OnButtonBaseLockDoubleClicked.RemoveDynamic(this, &UCommonButtonGroupBase::OnHandleButtonBaseLockDoubleClicked)
240   Вызывает Buttons.RemoveAll( [Button]( TWeakObjectPtr<UCommonButtonBase> Entry ) { return Entry == Button || !Entry.IsValid(); } )
242   Если (Button->GetSelected())
244     Объявляет — constexpr bool bAllowSound = false;
245     Вызывает Button->SetSelectedInternal(false, bAllowSound)
248   Если (ButtonIndex == SelectedButtonIndex)
250     Записывает в SelectedButtonIndex значение INDEX_NONE
252     Если (bSelectionRequired && Buttons.Num() > 0)
254       Цикл — for (int32 NewButtonIndex = 0; NewButtonIndex < Buttons.Num(); NewButtonIndex++)
256         Объявляет — UCommonButtonBase* NewButtonToSelect = GetButtonBaseAtIndex(NewButtonIndex);
257         Если (NewButtonToSelect && NewButtonToSelect->bSelectable)
259           Вызывает SelectButtonAtIndex(NewButtonIndex)
260           Завершает вызов без значения
263       Вызывает ensureMsgf(false, TEXT("Button group requires selection, but no button is selectable"))
265     Иначе
267       Вызывает OnSelectionCleared.Broadcast()
```

<a id="sym-599423"></a>

## UCommonButtonGroupBase::OnWidgetRemoved::__anon5f4bd8ec0402

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 240 · function

```
UCommonButtonGroupBase::OnWidgetRemoved::__anon5f4bd8ec0402( TWeakObjectPtr<UCommonButtonBase> Entry )
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — [Button]
240 Возвращает Entry == Button || !Entry.IsValid()
```

<a id="sym-599424"></a>

## UCommonButtonGroupBase::OnRemoveAll

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 273 · function

```
void UCommonButtonGroupBase::OnRemoveAll()
```

AST · строки 273–293

```
277 Записывает в SelectedButtonIndex значение INDEX_NONE
281 Объявляет — TGuardValue<bool> DisableSelectionRequiredGuard(bSelectionRequired, false);
283 Цикл с условием — while (Buttons.Num() > 0)
285   Если (UCommonButtonBase* Button = Buttons.Pop().Get())
287     Вызывает RemoveWidget(Button)
292 Вызывает OnSelectionCleared.Broadcast()
```

<a id="sym-599425"></a>

## UCommonButtonGroupBase::OnSelectionStateChangedBase

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 295 · function

```
void UCommonButtonGroupBase::OnSelectionStateChangedBase(UCommonButtonBase * BaseButton,bool bIsSelected)
```

AST · строки 295–352

```
297 Объявляет — UCommonButtonBase* PreviouslySelectedButton = GetButtonBaseAtIndex(SelectedButtonIndex);
299 Если (bIsSelected)
302   Записывает в SelectedButtonIndex значение INDEX_NONE
304   Объявляет — bool bFoundButton = false;
306   Цикл — for (int32 ButtonIndex = 0; ButtonIndex < Buttons.Num(); ButtonIndex++)
308     Объявляет — UCommonButtonBase* Button = GetButtonBaseAtIndex(ButtonIndex);
309     Если (Button)
311       Если (Button == BaseButton)
313         Записывает в SelectedButtonIndex значение ButtonIndex
314         Записывает в bFoundButton значение true
316       Иначе
316         Если (Button->GetSelected())
319           Вызывает Button->SetSelectedInternal(false)
325   Если (!bFoundButton)
327     Завершает вызов без значения
330   Вызывает NativeOnSelectedButtonBaseChanged.Broadcast(BaseButton, SelectedButtonIndex)
331   Вызывает OnSelectedButtonBaseChanged.Broadcast(BaseButton, SelectedButtonIndex)
332   Вызывает OnSelectedButtonLostSelection.Broadcast(PreviouslySelectedButton)
334 Иначе
336   Перебор — for ( auto& WeakButton : Buttons )
338     Если ( WeakButton.IsValid() && WeakButton->GetSelected() )
340       Завершает вызов без значения
344   Записывает в PreviouslySelectedButton значение GetButtonBaseAtIndex(SelectedButtonIndex)
345   Вызывает OnSelectedButtonLostSelection.Broadcast(PreviouslySelectedButton)
347   Записывает в SelectedButtonIndex значение INDEX_NONE
349   Вызывает NativeOnSelectionCleared.Broadcast()
350   Вызывает OnSelectionCleared.Broadcast()
```

<a id="sym-599426"></a>

## UCommonButtonGroupBase::OnButtonBaseHovered

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 354 · function

```
void UCommonButtonGroupBase::OnButtonBaseHovered(UCommonButtonBase * BaseButton)
```

AST · строки 354–362

```
356 Записывает в HoveredButtonIndex значение FindButtonIndex(BaseButton)
357 Если (HoveredButtonIndex != INDEX_NONE)
359   Вызывает NativeOnHoveredButtonBaseChanged.Broadcast(BaseButton, HoveredButtonIndex)
360   Вызывает OnHoveredButtonBaseChanged.Broadcast(BaseButton, HoveredButtonIndex)
```

<a id="sym-599427"></a>

## UCommonButtonGroupBase::OnButtonBaseUnhovered

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 364 · function

```
void UCommonButtonGroupBase::OnButtonBaseUnhovered(UCommonButtonBase * BaseButton)
```

AST · строки 364–373

```
366 Если (HoveredButtonIndex != INDEX_NONE && GetButtonBaseAtIndex(HoveredButtonIndex) == BaseButton)
368   Объявляет — UCommonButtonBase* EmptyButton = nullptr;
369   Записывает в HoveredButtonIndex значение INDEX_NONE
370   Вызывает NativeOnHoveredButtonBaseChanged.Broadcast(EmptyButton, HoveredButtonIndex)
371   Вызывает OnHoveredButtonBaseChanged.Broadcast(EmptyButton, HoveredButtonIndex)
```

<a id="sym-599428"></a>

## UCommonButtonGroupBase::OnHandleButtonBaseClicked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 375 · function

```
void UCommonButtonGroupBase::OnHandleButtonBaseClicked(UCommonButtonBase * BaseButton)
```

AST · строки 375–383

```
377 Объявляет — const int32 ClickedIdx = FindButtonIndex(BaseButton);
378 Если (ClickedIdx != INDEX_NONE)
380   Вызывает NativeOnButtonBaseClicked.Broadcast(BaseButton, ClickedIdx)
381   Вызывает OnButtonBaseClicked.Broadcast(BaseButton, ClickedIdx)
```

<a id="sym-599429"></a>

## UCommonButtonGroupBase::OnHandleButtonBaseDoubleClicked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 385 · function

```
void UCommonButtonGroupBase::OnHandleButtonBaseDoubleClicked(UCommonButtonBase * BaseButton)
```

AST · строки 385–393

```
387 Объявляет — const int32 ClickedIdx = FindButtonIndex(BaseButton);
388 Если (ClickedIdx != INDEX_NONE)
390   Вызывает NativeOnButtonBaseDoubleClicked.Broadcast(BaseButton, ClickedIdx)
391   Вызывает OnButtonBaseDoubleClicked.Broadcast(BaseButton, ClickedIdx)
```

<a id="sym-599430"></a>

## UCommonButtonGroupBase::OnHandleButtonBaseLockClicked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 395 · function

```
void UCommonButtonGroupBase::OnHandleButtonBaseLockClicked(UCommonButtonBase * BaseButton)
```

AST · строки 395–403

```
397 Объявляет — const int32 ClickedIdx = FindButtonIndex(BaseButton);
398 Если (ClickedIdx != INDEX_NONE)
400   Вызывает NativeOnButtonBaseLockClicked.Broadcast(BaseButton, ClickedIdx)
401   Вызывает OnButtonBaseLockClicked.Broadcast(BaseButton, ClickedIdx)
```

<a id="sym-599431"></a>

## UCommonButtonGroupBase::OnHandleButtonBaseLockDoubleClicked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 405 · function

```
void UCommonButtonGroupBase::OnHandleButtonBaseLockDoubleClicked(UCommonButtonBase * BaseButton)
```

AST · строки 405–413

```
407 Объявляет — const int32 ClickedIdx = FindButtonIndex(BaseButton);
408 Если (ClickedIdx != INDEX_NONE)
410   Вызывает NativeOnButtonBaseLockDoubleClicked.Broadcast(BaseButton, ClickedIdx)
411   Вызывает OnButtonBaseLockDoubleClicked.Broadcast(BaseButton, ClickedIdx)
```

<a id="sym-599432"></a>

## UCommonButtonGroupBase::GetButtonBaseAtIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 415 · function

```
UCommonButtonBase * UCommonButtonGroupBase::GetButtonBaseAtIndex(int32 Index) const
```

AST · строки 415–423

```
417 Если (Buttons.IsValidIndex(Index))
419   Возвращает Buttons[Index].Get()
422 Возвращает nullptr
```

<a id="sym-599433"></a>

## UCommonButtonGroupBase::GetSelectedButtonBase

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonButtonGroupBase.cpp, строка 425 · function

```
UCommonButtonBase * UCommonButtonGroupBase::GetSelectedButtonBase() const
```

Возвращает результат GetButtonBaseAtIndex с аргументами SelectedButtonIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает GetButtonBaseAtIndex(SelectedButtonIndex)
```

<a id="sym-599434"></a>

## UCommonWidgetGroupBase::UCommonWidgetGroupBase

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonWidgetGroupBase.cpp, строка 7 · function

```
UCommonWidgetGroupBase::UCommonWidgetGroupBase()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-599435"></a>

## UCommonWidgetGroupBase::AddWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonWidgetGroupBase.cpp, строка 11 · function

```
void UCommonWidgetGroupBase::AddWidget(UWidget * InWidget)
```

AST · строки 11–17

```
13 Если (ensure(InWidget) && InWidget->IsA(GetWidgetType()))
15   Вызывает OnWidgetAdded(InWidget)
```

<a id="sym-599436"></a>

## UCommonWidgetGroupBase::AddWidgets

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonWidgetGroupBase.cpp, строка 19 · function

```
void UCommonWidgetGroupBase::AddWidgets(const TArray<UWidget * > & Widgets)
```

AST · строки 19–25

```
21 Перебор — for (UWidget* Widget : Widgets)
23   Вызывает AddWidget(Widget)
```

<a id="sym-599437"></a>

## UCommonWidgetGroupBase::RemoveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonWidgetGroupBase.cpp, строка 27 · function

```
void UCommonWidgetGroupBase::RemoveWidget(UWidget * InWidget)
```

AST · строки 27–33

```
29 Если (ensure(InWidget) && InWidget->IsA(GetWidgetType()))
31   Вызывает OnWidgetRemoved(InWidget)
```

<a id="sym-599438"></a>

## UCommonWidgetGroupBase::RemoveAll

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Groups/CommonWidgetGroupBase.cpp, строка 35 · function

```
void UCommonWidgetGroupBase::RemoveAll()
```

Передаёт управление OnRemoveAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает OnRemoveAll()
```

<a id="sym-599439"></a>

## IsEligibleFakeKeyPointerEvent

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 46 · function

```
bool IsEligibleFakeKeyPointerEvent(const FPointerEvent & PointerEvent)
```

AST · строки 46–53

```
48 Объявляет — FKey EffectingButton = PointerEvent.GetEffectingButton();
49 Возвращает EffectingButton.IsMouseButton() && EffectingButton != EKeys::LeftMouseButton && EffectingButton != EKeys::RightMouseButton && EffectingButton != EKeys::MiddleMouseButton
```

<a id="sym-599440"></a>

## IsCursorWithinRenderBounds

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 55 · function

```
bool IsCursorWithinRenderBounds(TSharedRef<SWidget> Widget,FSlateApplication & SlateApp,TSharedRef<FSlateUser> SlateUser)
```

AST · строки 55–82

```
58 Объявляет — TOptional<FSlateClippingState> ClippingState = Widget->GetCurrentClippingState();
59 Если (ClippingState.IsSet() && !ClippingState->IsPointInside(SlateUser->GetCursorPosition()))
61   Возвращает false
63 Иначе
66   Объявляет — TSharedPtr<SWindow> FocusedWindow = SlateApp.FindWidgetWindow(Widget);
67   Если (!FocusedWindow.IsValid())
69     Возвращает true
72   Объявляет — const FGeometry Geometry = FocusedWindow->GetCachedGeometry();
73   Объявляет — const FVector2D LocalPoint = Geometry.AbsoluteToLocal(SlateUser->GetCursorPosition());
75   Если (LocalPoint.X < 0.0 || LocalPoint.Y < 0.0 || LocalPoint.X > Geometry.GetLocalSize().X || LocalPoint.Y > Geometry.GetLocalSize().Y)
77     Возвращает false
81 Возвращает true
```

<a id="sym-599441"></a>

## GetSimulatedMouseEventForOffscreenFocusedWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 84 · function

```
TOptional<FPointerEvent> GetSimulatedMouseEventForOffscreenFocusedWidget(const FKeyEvent & InKeyEvent,FSlateApplication & SlateApp,FWidgetPath & OutWidgetPath)
```

AST · строки 84–130

```
86 Объявляет — TSharedPtr<FSlateUser> SlateUser = SlateApp.GetUser(InKeyEvent);
87 Объявляет — TSharedPtr<SWidget> FocusedWidget = SlateApp.GetUserFocusedWidget(InKeyEvent.GetUserIndex());
88 Если (!SlateUser.IsValid() || !FocusedWidget.IsValid())
90   Возвращает TOptional<FPointerEvent>()
93 Если (IsCursorWithinRenderBounds(FocusedWidget.ToSharedRef(), SlateApp, SlateUser.ToSharedRef()))
95   Возвращает TOptional<FPointerEvent>()
98 Объявляет — FWidgetPath WidgetPathNoPointer;
99 Вызывает SlateApp.FindPathToWidget(FocusedWidget.ToSharedRef(), WidgetPathNoPointer)
101 Если (!WidgetPathNoPointer.IsValid())
103   Возвращает TOptional<FPointerEvent>()
106 Объявляет — TArray<FWidgetAndPointer> WidgetAndPointers;
107 Вызывает WidgetAndPointers.Reserve(WidgetPathNoPointer.Widgets.Num())
109 Цикл — for (int32 Index = 0; Index < WidgetPathNoPointer.Widgets.Num(); ++Index)
111   Объявляет — const FVirtualPointerPosition VirtualCursorPosition(SlateUser->GetCursorPosition(), SlateUser->GetPreviousCursorPosition());
112   Вызывает WidgetAndPointers.Add(FWidgetAndPointer(WidgetPathNoPointer.Widgets[Index], VirtualCursorPosition))
115 Записывает в OutWidgetPath значение FWidgetPath(WidgetAndPointers)
117 Объявляет — const bool bIsPrimaryUser = FSlateApplication::CursorUserIndex == SlateUser->GetUserIndex();
118 Объявляет — FPointerEvent MouseEvent( SlateUser->GetUserIndex(), FSlateApplication::CursorPointerIndex, SlateUser->GetCursorPosition(), SlateUser->GetPreviousCursorPosition(), bIsPrimaryUser ? SlateApp.GetPressedMouseButtons() : FTouchKeySet::EmptySet, EKeys::LeftMouseButton, 0, bIsPrimaryUser ? SlateApp.GetModifierKeys() : FModifierKeysState() );
129 Возвращает MouseEvent
```

<a id="sym-599442"></a>

## FCommonAnalogCursor::FCommonAnalogCursor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 132 · function

```
FCommonAnalogCursor::FCommonAnalogCursor(const UCommonUIActionRouterBase & InActionRouter)
```

AST · строки 132–138

```
133 Инициализирует — : ActionRouter(InActionRouter) , ActiveInputMethod(ECommonInputType::MouseAndKeyboard) , bShowVirtualPointer(false)
137 Записывает в bEnableCommonUIVirtualPointer значение CVarCommonUIVirtualPointer.AsVariable()->GetBool()
```

<a id="sym-599443"></a>

## FCommonAnalogCursor::Initialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 140 · function

```
void FCommonAnalogCursor::Initialize()
```

AST · строки 140–154

```
142 Вызывает RefreshCursorSettings()
144 Записывает в PointerButtonDownKeys значение FSlateApplication::Get().GetPressedMouseButtons()
145 Вызывает PointerButtonDownKeys.Remove(EKeys::LeftMouseButton)
146 Вызывает PointerButtonDownKeys.Remove(EKeys::RightMouseButton)
147 Вызывает PointerButtonDownKeys.Remove(EKeys::MiddleMouseButton)
149 Вызывает CVarCommonUIVirtualPointer.AsVariable()->OnChangedDelegate().AddRaw(this, &FCommonAnalogCursor::HandleOnEnableVirtualPointerChanged)
151 Объявляет — UCommonInputSubsystem& InputSubsystem = ActionRouter.GetInputSubsystem();
152 Вызывает InputSubsystem.OnInputMethodChangedNative.AddSP(this, &FCommonAnalogCursor::HandleInputMethodChanged)
153 Вызывает HandleInputMethodChanged(InputSubsystem.GetCurrentInputType())
```

<a id="sym-599444"></a>

## FCommonAnalogCursor::Deinitialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 156 · function

```
void FCommonAnalogCursor::Deinitialize()
```

AST · строки 156–176

```
159 Если (DefaultVirtualPointerLoadHandle.IsValid())
161   Вызывает DefaultVirtualPointerLoadHandle->CancelHandle()
162   Вызывает DefaultVirtualPointerLoadHandle.Reset()
165 Если (DefaultVirtualPointerWidget)
167   Записывает в DefaultVirtualPointerWidget значение nullptr
170 Вызывает LastAppliedSoftwareCursorWidget.Reset()
172 Вызывает CVarCommonUIVirtualPointer.AsVariable()->OnChangedDelegate().RemoveAll(this)
174 Объявляет — UCommonInputSubsystem& InputSubsystem = ActionRouter.GetInputSubsystem();
175 Вызывает InputSubsystem.OnInputMethodChangedNative.RemoveAll(this)
```

<a id="sym-599445"></a>

## IsViewportWindowInFocusPath

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 179 · prototype

```
bool IsViewportWindowInFocusPath(const UCommonUIActionRouterBase & Router)
```

Реализация для этой записи пока не установлена.

<a id="sym-599446"></a>

## FCommonAnalogCursor::Tick

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 182 · function

```
void FCommonAnalogCursor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

AST · строки 182–369

```
185 Вызывает RefreshCursorVisibility()
188 Объявляет — const bool bVPGamepadDriven = IsVirtualPointerEnabled() && bLastCursorInputWasGamepad;
190 Если ((IsUsingGamepad() || IsUsingVirtualPointer() || bVPGamepadDriven) && IsGameViewportInFocusPathWithoutCapture())
193   Объявляет — const TSharedRef<FSlateUser> SlateUser = SlateApp.GetUser(GetOwnerUserIndex()).ToSharedRef();
195   Ветка препроцессора — #if WITH_EDITOR
197     Вызывает RefreshCursorSettings()
198     Если (!IsViewportWindowInFocusPath(ActionRouter))
200       Вызывает LastCursorTarget.Reset()
201       Завершает вызов без значения
205   Если (bIsAnalogMovementEnabled || (IsUsingVirtualPointer() && bLastCursorInputWasGamepad))
207     Вызывает LastCursorTarget.Reset()
208     Объявляет — const FVector2D NewPosition = CalculateTickedCursorPosition(DeltaTime, SlateApp, SlateUser);
210     Объявляет — UCommonInputSubsystem& InputSubsystem = ActionRouter.GetInputSubsystem();
212     Записывает в bIgnoreNextMouseMove значение true
213     Вызывает InputSubsystem.SetCursorPosition(NewPosition, false)
215   Иначе
215     Если (UCommonUIInputSettings::Get().ShouldLinkCursorToGamepadFocus())
217       Объявляет — TSharedPtr<SWidget> PinnedLastCursorTarget = LastCursorTarget.Pin();
220       Объявляет — TSharedPtr<SWidget> CursorTarget = SlateUser->GetFocusedWidget();
221       Если (TSharedPtr<ITableViewMetadata> TableViewMetadata = CursorTarget ? CursorTarget->GetMetaData<ITableViewMetadata>() : nullptr)
224         Объявляет — TArray<TSharedPtr<ITableRow>> SelectedRows = TableViewMetadata->GatherSelectedRows();
225         Если (SelectedRows.Num() > 0 && ensure(SelectedRows[0].IsValid()))
228           Записывает в CursorTarget значение SelectedRows[0]->AsWidget()
232       Объявляет — FGeometry TargetGeometry;
233       Если (CursorTarget)
235         Если (CursorTarget == GetViewportClient()->GetGameViewportWidget())
238           Объявляет — TSharedPtr<IGameLayerManager> GameLayerManager = GetViewportClient()->GetGameLayerManager();
239           Если (ensure(GameLayerManager))
241             Записывает в TargetGeometry значение GameLayerManager->GetPlayerWidgetHostGeometry(ActionRouter.GetLocalPlayerChecked())
244         Иначе
246           Записывает в TargetGeometry значение CursorTarget->GetTickSpaceGeometry()
251       Если (CursorTarget != PinnedLastCursorTarget || (CursorTarget && TargetGeometry.GetAccumulatedRenderTransform() != LastCursorTargetTransform))
253         Ветка препроцессора — #if !UE_BUILD_SHIPPING
254           Если (CursorTarget != PinnedLastCursorTarget)
256             Вызывает UE_LOGF(LogCommonUI, Verbose, "User[%d] cursor target changed to [%ls]", GetOwnerUserIndex(), *FReflectionMetaData::GetWidgetDebugInfo(CursorTarget.Get()))
261         Если (PinnedLastCursorTarget != CursorTarget && SlateUser->HasCursorCapture() && !SlateUser->DoesWidgetHaveAnyCapture(CursorTarget))
263           Вызывает UE_LOGF(LogCommonUI, Log, "User[%d] focus changed while the cursor is captured - releasing now before moving cursor to focused widget.", GetOwnerUserIndex())
264           Вызывает SlateUser->ReleaseCursorCapture()
267         Записывает в LastCursorTarget значение CursorTarget
269         Объявляет — bool bHasValidCursorTarget = false;
270         Если (CursorTarget)
272           Если (TargetGeometry.GetLocalSize().X > UE_SMALL_NUMBER && TargetGeometry.GetLocalSize().Y > UE_SMALL_NUMBER)
274             Записывает в LastCursorTargetTransform значение TargetGeometry.GetAccumulatedRenderTransform()
276             Записывает в bHasValidCursorTarget значение true
278             Объявляет — const FVector2D AbsoluteWidgetCenter = TargetGeometry.GetAbsolutePositionAtCoordinates(FVector2D(0.5f, 0.5f));
279             Вызывает SlateUser->SetCursorPosition(AbsoluteWidgetCenter)
281             Вызывает UE_LOGF(LogCommonUI, Verbose, "User[%d] moving cursor to target [%ls] @ (%d, %d)", GetOwnerUserIndex(), *FReflectionMetaData::GetWidgetDebugInfo(CursorTarget.Get()), (int32)AbsoluteWidgetCenter.X, (int32)AbsoluteWidgetCenter.Y)
285         Если (!bHasValidCursorTarget)
287           Записывает в LastCursorTargetTransform значение FSlateRenderTransform()
288           Вызывает SetNormalizedCursorPosition(FVector2D::ZeroVector)
293   Если (bShouldHandleRightAnalog)
295     Обновляет TimeUntilScrollUpdate операцией -= с DeltaTime
296     Если (TimeUntilScrollUpdate <= 0.0f && GetAnalogValues(EAnalogStick::Right).SizeSquared() > FMath::Square(ScrollDeadZone))
299       Объявляет — const TArray<const UWidget*>& AnalogScrollRecipients = ActionRouter.GatherActiveAnalogScrollRecipients();
300       Если (AnalogScrollRecipients.Num() > 0)
302         Объявляет — const FCommonAnalogCursorSettings& CursorSettings = UCommonUIInputSettings::Get().GetAnalogCursorSettings();
303         Объявляет — const auto GetScrollAmountFunc = [&CursorSettings](float AnalogValue) { const float AmountBeyondDeadZone = FMath::Abs(AnalogValue) - CursorSettings.ScrollDeadZone; if (AmountBeyondDeadZone <= 0.f) { return 0.f; } return (AmountBeyondDeadZone / (1.f - CursorSettings.ScrollDeadZone)) * -FMath::Sign(AnalogValue) * CursorSettings.ScrollMultiplier; };
313         Объявляет — const FVector2D& RightStickValues = GetAnalogValues(EAnalogStick::Right);
314         Объявляет — const FVector2D ScrollAmounts(GetScrollAmountFunc(RightStickValues.X), GetScrollAmountFunc(RightStickValues.Y));
316         Перебор — for (const UWidget* ScrollRecipient : AnalogScrollRecipients)
318           Вызывает check(ScrollRecipient)
319           Если (ScrollRecipient->GetCachedWidget())
321             Объявляет — const EOrientation Orientation = DetermineScrollOrientation(*ScrollRecipient);
322             Объявляет — const float ScrollAmount = Orientation == Orient_Vertical ? ScrollAmounts.Y : ScrollAmounts.X;
323             Если (FMath::Abs(ScrollAmount) > SMALL_NUMBER)
325               Объявляет — const FVector2D WidgetCenter = ScrollRecipient->GetCachedGeometry().GetAbsolutePositionAtCoordinates(FVector2D(.5f, .5f));
326               Если (IsInViewport(WidgetCenter))
328                 Объявляет — FPointerEvent MouseEvent( SlateUser->GetUserIndex(), FSlateApplication::CursorPointerIndex, WidgetCenter, WidgetCenter, TSet<FKey>(), EKeys::MouseWheelAxis, ScrollAmount, FModifierKeysState());
338                 Объявляет — UCommonInputSubsystem& InputSubsystem = ActionRouter.GetInputSubsystem();
339                 Вызывает InputSubsystem.SetIsGamepadSimulatedClick(true)
340                 Вызывает SlateApp.ProcessMouseWheelOrGestureEvent(MouseEvent, nullptr)
341                 Вызывает InputSubsystem.SetIsGamepadSimulatedClick(false)
350 Иначе
353   Вызывает LastCursorTarget.Reset()
357 Если (bVirtualAcceptDown)
359   Обновляет HoldElapsedTime операцией += с DeltaTime
361 Иначе
363   Записывает в HoldElapsedTime значение 0.f
368 Вызывает UpdateVirtualPointerVisualState()
```

<a id="sym-599447"></a>

## FCommonAnalogCursor::Tick::__anon24406ce80102

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 304 · function

```
FCommonAnalogCursor::Tick::__anon24406ce80102(float AnalogValue)
```

Лямбда AST · строки 304–311

```
303 Захват лямбды — [&CursorSettings]
305 Объявляет — const float AmountBeyondDeadZone = FMath::Abs(AnalogValue) - CursorSettings.ScrollDeadZone;
306 Если (AmountBeyondDeadZone <= 0.f)
308   Возвращает 0.f
310 Возвращает (AmountBeyondDeadZone / (1.f - CursorSettings.ScrollDeadZone)) * -FMath::Sign(AnalogValue) * CursorSettings.ScrollMultiplier
```

<a id="sym-599448"></a>

## FCommonAnalogCursor::HandleKeyDownEvent

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 371 · function

```
bool FCommonAnalogCursor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 371–438

```
373 Если (IsRelevantInput(InKeyEvent))
375   Объявляет — const ULocalPlayer& LocalPlayer = *ActionRouter.GetLocalPlayerChecked();
376   Если (LocalPlayer.ViewportClient && LocalPlayer.ViewportClient->ViewportConsole && LocalPlayer.ViewportClient->ViewportConsole->ConsoleActive())
379     Возвращает false
382   Ветка препроцессора — #if !UE_BUILD_SHIPPING
383     Объявляет — const FKey& PressedKey = InKeyEvent.GetKey();
384     Если (PressedKey == EKeys::Gamepad_LeftShoulder)
384       Обновляет ShoulderButtonStatus операцией |= с EShoulderButtonFlags::LeftShoulder
385     Если (PressedKey == EKeys::Gamepad_RightShoulder)
385       Обновляет ShoulderButtonStatus операцией |= с EShoulderButtonFlags::RightShoulder
386     Если (PressedKey == EKeys::Gamepad_LeftTrigger)
386       Обновляет ShoulderButtonStatus операцией |= с EShoulderButtonFlags::LeftTrigger
387     Если (PressedKey == EKeys::Gamepad_RightTrigger)
387       Обновляет ShoulderButtonStatus операцией |= с EShoulderButtonFlags::RightTrigger
389     Если (ShoulderButtonStatus == EShoulderButtonFlags::All)
391       Записывает в ShoulderButtonStatus значение EShoulderButtonFlags::None
392       Записывает в bIsAnalogMovementEnabled значение !bIsAnalogMovementEnabled
398   Объявляет — const bool bIsVirtualAccept = InKeyEvent.GetKey() == EKeys::Virtual_Gamepad_Accept.GetVirtualKey();
399   Объявляет — const EInputEvent InputEventType = InKeyEvent.IsRepeat() ? IE_Repeat : IE_Pressed;
400   Если (bIsVirtualAccept)
402     Записывает в bVirtualAcceptDown значение true
403     Вызывает UpdateVirtualPointerVisualState()
405   Если (bIsVirtualAccept && ActionRouter.ProcessInput(InKeyEvent.GetKey(), InputEventType) == ERouteUIInputResult::Handled)
407     Возвращает true
409   Иначе
409     Если (!bIsVirtualAccept || ShouldVirtualAcceptSimulateMouseButton(InKeyEvent, IE_Pressed))
413       Если (bIsVirtualAccept && CVarShouldRouteOffscreenMouseButton.GetValueOnGameThread())
415         Объявляет — FWidgetPath FocusedWidgetPath;
416         Объявляет — TOptional<FPointerEvent> MouseEvent = GetSimulatedMouseEventForOffscreenFocusedWidget(InKeyEvent, SlateApp, FocusedWidgetPath);
417         Если (MouseEvent.IsSet())
419           Объявляет — UCommonInputSubsystem& InputSubsystem = ActionRouter.GetInputSubsystem();
420           Вызывает InputSubsystem.SetIsGamepadSimulatedClick(bIsVirtualAccept)
421           Объявляет — const bool bReturnValue = SlateApp.RoutePointerDownEvent(FocusedWidgetPath, MouseEvent.GetValue()).IsEventHandled();
422           Вызывает InputSubsystem.SetIsGamepadSimulatedClick(false)
424           Возвращает bReturnValue
429       Объявляет — UCommonInputSubsystem& InputSubsystem = ActionRouter.GetInputSubsystem();
430       Вызывает InputSubsystem.SetIsGamepadSimulatedClick(bIsVirtualAccept)
431       Объявляет — bool bReturnValue = FAnalogCursor::HandleKeyDownEvent(SlateApp, InKeyEvent);
432       Вызывает InputSubsystem.SetIsGamepadSimulatedClick(false)
434       Возвращает bReturnValue
437 Возвращает false
```

<a id="sym-599449"></a>

## FCommonAnalogCursor::HandleKeyUpEvent

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 440 · function

```
bool FCommonAnalogCursor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 440–488

```
446 Если (InKeyEvent.GetKey() == EKeys::Virtual_Gamepad_Accept.GetVirtualKey())
448   Записывает в bVirtualAcceptDown значение false
449   Записывает в HoldElapsedTime значение 0.f
450   Вызывает UpdateVirtualPointerVisualState()
453 Если (IsRelevantInput(InKeyEvent))
455   Ветка препроцессора — #if !UE_BUILD_SHIPPING
456     Объявляет — const FKey& PressedKey = InKeyEvent.GetKey();
457     Если (PressedKey == EKeys::Gamepad_LeftShoulder)
457       Обновляет ShoulderButtonStatus операцией ^= с EShoulderButtonFlags::LeftShoulder
458     Если (PressedKey == EKeys::Gamepad_RightShoulder)
458       Обновляет ShoulderButtonStatus операцией ^= с EShoulderButtonFlags::RightShoulder
459     Если (PressedKey == EKeys::Gamepad_LeftTrigger)
459       Обновляет ShoulderButtonStatus операцией ^= с EShoulderButtonFlags::LeftTrigger
460     Если (PressedKey == EKeys::Gamepad_RightTrigger)
460       Обновляет ShoulderButtonStatus операцией ^= с EShoulderButtonFlags::RightTrigger
463   Объявляет — TGuardValue<TOptional<FKeyEvent>> KeyUpEventGuard(ActiveKeyUpEvent, TOptional<FKeyEvent>(InKeyEvent));
465   Объявляет — const bool bIsVirtualAccept = InKeyEvent.GetKey() == EKeys::Virtual_Gamepad_Accept.GetVirtualKey();
466   Если (bIsVirtualAccept && ActionRouter.ProcessInput(InKeyEvent.GetKey(), IE_Released) == ERouteUIInputResult::Handled)
468     Возвращает true
470   Иначе
470     Если (!bIsVirtualAccept || ShouldVirtualAcceptSimulateMouseButton(InKeyEvent, IE_Released))
474       Если (bIsVirtualAccept && CVarShouldRouteOffscreenMouseButton.GetValueOnGameThread())
476         Объявляет — FWidgetPath FocusedWidgetPath;
477         Объявляет — TOptional<FPointerEvent> MouseEvent = GetSimulatedMouseEventForOffscreenFocusedWidget(InKeyEvent, SlateApp, FocusedWidgetPath);
478         Если (MouseEvent.IsSet())
480           Возвращает SlateApp.RoutePointerUpEvent(FocusedWidgetPath, MouseEvent.GetValue()).IsEventHandled()
484       Возвращает FAnalogCursor::HandleKeyUpEvent(SlateApp, InKeyEvent)
487 Возвращает false
```

<a id="sym-599450"></a>

## FCommonAnalogCursor::CanReleaseMouseCapture

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 490 · function

```
bool FCommonAnalogCursor::CanReleaseMouseCapture() const
```

AST · строки 490–494

```
492 Объявляет — EMouseCaptureMode MouseCapture = ActionRouter.GetActiveMouseCaptureMode();
493 Возвращает MouseCapture == EMouseCaptureMode::CaptureDuringMouseDown || MouseCapture == EMouseCaptureMode::CapturePermanently_IncludingInitialMouseDown
```

<a id="sym-599451"></a>

## FCommonAnalogCursor::HandleAnalogInputEvent

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 496 · function

```
bool FCommonAnalogCursor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 496–514

```
499 Если (InAnalogInputEvent.GetKey().IsGamepadKey() && !FMath::IsNearlyZero(InAnalogInputEvent.GetAnalogValue()))
501   Записывает в bLastCursorInputWasGamepad значение true
504 Если (IsRelevantInput(InAnalogInputEvent))
506   Объявляет — bool bParentHandled = FAnalogCursor::HandleAnalogInputEvent(SlateApp, InAnalogInputEvent);
507   Если (bIsAnalogMovementEnabled || IsUsingVirtualPointer())
509     Возвращает bParentHandled
513 Возвращает false
```

<a id="sym-599452"></a>

## FCommonAnalogCursor::HandleMouseMoveEvent

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 516 · function

```
bool FCommonAnalogCursor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 516–543

```
518 Ветка препроцессора — #if WITH_EDITOR
520   Если (GIntraFrameDebuggingGameThread)
522     Вызывает SlateApp.SetPlatformCursorVisibility(true)
523     Объявляет — TSharedPtr<FSlateUser> SlateUser = FSlateApplication::Get().GetUser(GetOwnerUserIndex());
524     Если (SlateUser)
526       Вызывает SlateUser->SetCursorVisibility(true)
533 Если (bIgnoreNextMouseMove)
535   Записывает в bIgnoreNextMouseMove значение false
537 Иначе
537   Если (!MouseEvent.GetCursorDelta().IsNearlyZero())
539     Записывает в bLastCursorInputWasGamepad значение false
542 Возвращает FAnalogCursor::HandleMouseMoveEvent(SlateApp, MouseEvent)
```

<a id="sym-599453"></a>

## FCommonAnalogCursor::HandleMouseButtonDownEvent

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 545 · function

```
bool FCommonAnalogCursor::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & PointerEvent)
```

AST · строки 545–582

```
547 Если (FAnalogCursor::IsRelevantInput(PointerEvent))
549   Ветка препроцессора — #if UE_COMMONUI_PLATFORM_REQUIRES_CURSOR_HIDDEN_FOR_TOUCH
551     Если (PointerEvent.IsTouchEvent() && ShouldHideCursor())
554       Вызывает HideCursor()
559   Объявляет — const FKey EffectingButton = PointerEvent.GetEffectingButton();
560   Если (EffectingButton.IsMouseButton() && EffectingButton != EKeys::LeftMouseButton && EffectingButton != EKeys::RightMouseButton && EffectingButton != EKeys::MiddleMouseButton)
565     Объявляет — UGameViewportClient* ViewportClient = GetViewportClient();
566     Если (TSharedPtr<SWidget> ViewportWidget = ViewportClient ? ViewportClient->GetGameViewportWidget() : nullptr)
568       Объявляет — const FWidgetPath WidgetsUnderCursor = SlateApp.LocateWindowUnderMouse(PointerEvent.GetScreenSpacePosition(), SlateApp.GetInteractiveTopLevelWindows());
569       Если (WidgetsUnderCursor.ContainsWidget(ViewportWidget.Get()))
571         Объявляет — FKeyEvent MouseKeyEvent(EffectingButton, PointerEvent.GetModifierKeys(), PointerEvent.GetUserIndex(), false, 0, 0);
572         Если (SlateApp.ProcessKeyDownEvent(MouseKeyEvent))
574           Вызывает PointerButtonDownKeys.Add(EffectingButton)
575           Возвращает true
581 Возвращает false
```

<a id="sym-599454"></a>

## FCommonAnalogCursor::HandleMouseButtonUpEvent

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 584 · function

```
bool FCommonAnalogCursor::HandleMouseButtonUpEvent(FSlateApplication & SlateApp,const FPointerEvent & PointerEvent)
```

AST · строки 584–604

```
586 Если (FAnalogCursor::IsRelevantInput(PointerEvent))
588   Объявляет — const bool bHadKeyDown = PointerButtonDownKeys.Remove(PointerEvent.GetEffectingButton()) > 0;
589   Если (bHadKeyDown || (IsEligibleFakeKeyPointerEvent(PointerEvent) && !SlateApp.HasUserMouseCapture(PointerEvent.GetUserIndex())))
593     Объявляет — FKeyEvent MouseKeyEvent(PointerEvent.GetEffectingButton(), PointerEvent.GetModifierKeys(), PointerEvent.GetUserIndex(), false, 0, 0);
594     Объявляет — bool bHandled = SlateApp.ProcessKeyUpEvent(MouseKeyEvent);
595     Если (bHadKeyDown)
598       Возвращает bHandled
603 Возвращает false
```

<a id="sym-599455"></a>

## FCommonAnalogCursor::GetOwnerUserIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 606 · function

```
int32 FCommonAnalogCursor::GetOwnerUserIndex() const
```

Возвращает результат ActionRouter.GetLocalPlayerIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает ActionRouter.GetLocalPlayerIndex()
```

<a id="sym-599456"></a>

## FCommonAnalogCursor::ShouldHandleRightAnalog

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 611 · function

```
void FCommonAnalogCursor::ShouldHandleRightAnalog(bool bInShouldHandleRightAnalog)
```

Выполняет присваивание bShouldHandleRightAnalog из bInShouldHandleRightAnalog. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 611–614

```
613 Записывает в bShouldHandleRightAnalog значение bInShouldHandleRightAnalog
```

<a id="sym-599457"></a>

## FCommonAnalogCursor::ShouldVirtualAcceptSimulateMouseButton

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 616 · function

```
bool FCommonAnalogCursor::ShouldVirtualAcceptSimulateMouseButton(const FKeyEvent & InKeyEvent,EInputEvent InputEvent) const
```

Возвращает результат CVarShouldVirtualAcceptSimulateMouseButton.GetValueOnGameThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–619

```
618 Возвращает CVarShouldVirtualAcceptSimulateMouseButton.GetValueOnGameThread()
```

<a id="sym-599458"></a>

## FCommonAnalogCursor::OnVirtualAcceptHoldCanceled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 621 · function

```
void FCommonAnalogCursor::OnVirtualAcceptHoldCanceled()
```

AST · строки 621–630

```
623 Если (ActiveKeyUpEvent.IsSet() && ActiveKeyUpEvent->GetKey() == EKeys::Virtual_Gamepad_Accept.GetVirtualKey() && ShouldVirtualAcceptSimulateMouseButton(ActiveKeyUpEvent.GetValue(), IE_Pressed))
625   Объявляет — UCommonInputSubsystem& InputSubsystem = ActionRouter.GetInputSubsystem();
626   Вызывает InputSubsystem.SetIsGamepadSimulatedClick(true)
627   Вызывает FAnalogCursor::HandleKeyDownEvent(FSlateApplication::Get(), ActiveKeyUpEvent.GetValue())
628   Вызывает InputSubsystem.SetIsGamepadSimulatedClick(false)
```

<a id="sym-599459"></a>

## FCommonAnalogCursor::GetLastCursorTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 632 · function

```
TWeakPtr<SWidget> FCommonAnalogCursor::GetLastCursorTarget() const
```

AST · строки 632–635

```
634 Возвращает LastCursorTarget
```

<a id="sym-599460"></a>

## FCommonAnalogCursor::DetermineScrollOrientation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 647 · function

```
EOrientation FCommonAnalogCursor::DetermineScrollOrientation(const UWidget & Widget) const
```

AST · строки 647–662

```
649 Если (const UListView* AsListView = Cast<const UListView>(&Widget))
651   Возвращает AsListView->GetOrientation()
653 Иначе
653   Если (const UScrollBar* AsScrollBar = Cast<const UScrollBar>(&Widget))
655     Возвращает AsScrollBar->GetOrientation()
657   Иначе
657     Если (const UScrollBox* AsScrollBox = Cast<const UScrollBox>(&Widget))
659       Возвращает AsScrollBox->GetOrientation()
661 Возвращает EOrientation::Orient_Vertical
```

<a id="sym-599461"></a>

## FCommonAnalogCursor::IsRelevantInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 664 · function

```
bool FCommonAnalogCursor::IsRelevantInput(const FKeyEvent & KeyEvent) const
```

AST · строки 664–667

```
666 Возвращает (IsUsingGamepad() || IsUsingVirtualPointer()) && FAnalogCursor::IsRelevantInput(KeyEvent) && (IsGameViewportInFocusPathWithoutCapture() || (KeyEvent.GetKey() == EKeys::Virtual_Gamepad_Accept.GetVirtualKey() && CanReleaseMouseCapture()))
```

<a id="sym-599462"></a>

## FCommonAnalogCursor::IsRelevantInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 669 · function

```
bool FCommonAnalogCursor::IsRelevantInput(const FAnalogInputEvent & AnalogInputEvent) const
```

AST · строки 669–672

```
671 Возвращает (IsUsingGamepad() || IsUsingVirtualPointer()) && FAnalogCursor::IsRelevantInput(AnalogInputEvent) && IsGameViewportInFocusPathWithoutCapture()
```

<a id="sym-599463"></a>

## FCommonAnalogCursor::GetViewportClient

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 680 · function

```
UGameViewportClient * FCommonAnalogCursor::GetViewportClient() const
```

AST · строки 680–683

```
682 Возвращает ActionRouter.GetLocalPlayerChecked()->ViewportClient
```

<a id="sym-599464"></a>

## FCommonAnalogCursor::IsGameViewportInFocusPathWithoutCapture

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 685 · function

```
bool FCommonAnalogCursor::IsGameViewportInFocusPathWithoutCapture() const
```

AST · строки 685–709

```
687 Если (const UGameViewportClient* ViewportClient = GetViewportClient())
689   Если (TSharedPtr<SViewport> GameViewportWidget = ViewportClient->GetGameViewportWidget())
691     Объявляет — TSharedPtr<FSlateUser> SlateUser = FSlateApplication::Get().GetUser(GetOwnerUserIndex());
693     Объявляет — const ECommonInputMode ActiveInputMode = ActionRouter.GetActiveInputMode();
694     Объявляет — const bool bIsInGameInputMode = (ActiveInputMode == ECommonInputMode::Game || ActiveInputMode == ECommonInputMode::All);
695     Объявляет — const bool bBypassCaptureCheck = bIsInGameInputMode && IsUsingVirtualPointer();
696     Если (SlateUser && (bBypassCaptureCheck || !SlateUser->DoesWidgetHaveCursorCapture(GameViewportWidget)))
698       Ветка препроцессора — #if PLATFORM_DESKTOP
700         Возвращает SlateUser->IsWidgetInFocusPath(GameViewportWidget)
701         Ветка препроцессора — #else
703           Возвращает true
708 Возвращает false
```

<a id="sym-599465"></a>

## FCommonAnalogCursor::HandleInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 711 · function

```
void FCommonAnalogCursor::HandleInputMethodChanged(ECommonInputType NewInputMethod)
```

AST · строки 711–719

```
713 Записывает в ActiveInputMethod значение NewInputMethod
714 Если (IsUsingGamepad() && !IsUsingVirtualPointer())
716   Вызывает LastCursorTarget.Reset()
718 Вызывает RefreshCursorVisibility()
```

<a id="sym-599466"></a>

## FCommonAnalogCursor::RefreshCursorSettings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 721 · function

```
void FCommonAnalogCursor::RefreshCursorSettings()
```

AST · строки 721–729

```
723 Объявляет — const FCommonAnalogCursorSettings& CursorSettings = UCommonUIInputSettings::Get().GetAnalogCursorSettings();
724 Записывает в Acceleration значение CursorSettings.CursorAcceleration
725 Записывает в MaxSpeed значение CursorSettings.CursorMaxSpeed
726 Записывает в DeadZone значение CursorSettings.CursorDeadZone
727 Записывает в StickySlowdown значение CursorSettings.HoverSlowdownFactor
728 Записывает в Mode значение CursorSettings.bEnableCursorAcceleration ? AnalogCursorMode::Accelerated : AnalogCursorMode::Direct
```

<a id="sym-599467"></a>

## FCommonAnalogCursor::RefreshCursorVisibility

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 731 · function

```
void FCommonAnalogCursor::RefreshCursorVisibility()
```

AST · строки 731–789

```
733 Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
734 Если (TSharedPtr<FSlateUser> SlateUser = SlateApp.GetUser(GetOwnerUserIndex()))
736   Объявляет — const bool bVirtualPointerEnabled = IsVirtualPointerEnabled();
737   Если (bVirtualPointerEnabled != bLastBroadcastVirtualPointerEnabled)
739     Записывает в bLastBroadcastVirtualPointerEnabled значение bVirtualPointerEnabled
740     Вызывает OnVirtualPointerEnabledChanged.Broadcast(bVirtualPointerEnabled)
743   Объявляет — const bool bIsUsingVirtualPointer = IsUsingVirtualPointer();
744   Объявляет — const bool bShowCursor = bIsAnalogMovementEnabled || ActionRouter.ShouldAlwaysShowCursor() || ActiveInputMethod == ECommonInputType::MouseAndKeyboard || bIsUsingVirtualPointer;
746   Если (!bShowCursor || bIsUsingVirtualPointer)
748     Вызывает SlateApp.SetPlatformCursorVisibility(false)
751   Если (ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(ActionRouter.GetLocalPlayer()))
753     Объявляет — APlayerController* PC = LocalPlayer->GetPlayerController(ActionRouter.GetWorld());
754     Если (PC)
756       Записывает в PC->CurrentMouseCursor значение bIsUsingVirtualPointer ? EMouseCursor::Custom : PC->DefaultMouseCursor.GetValue()
759     Если (TObjectPtr<class UGameViewportClient> ViewportClient = LocalPlayer->ViewportClient)
761       Если (UCommonGameViewportClient* CommonVC = Cast<UCommonGameViewportClient>(ViewportClient))
763         Вызывает CommonVC->SetUseVirtualPointerCursor(bIsUsingVirtualPointer)
766       Если (bIsUsingVirtualPointer)
769         Объявляет — UUserWidget* DesiredCursorWidget = GetOrLoadDefaultVirtualPointer();
770         Если (DesiredCursorWidget && LastAppliedSoftwareCursorWidget.Get() != DesiredCursorWidget)
772           Вызывает ViewportClient->SetSoftwareCursorWidget(EMouseCursor::Custom, DesiredCursorWidget)
774           Вызывает ViewportClient->SetUseSoftwareCursorWidgets(true)
775           Записывает в LastAppliedSoftwareCursorWidget значение DesiredCursorWidget
776           Вызывает FSlateApplication::Get().QueryCursor()
779       Иначе
779         Если (LastAppliedSoftwareCursorWidget.IsValid())
781           Вызывает ViewportClient->SetUseSoftwareCursorWidgets(false)
782           Вызывает LastAppliedSoftwareCursorWidget.Reset()
783           Вызывает FSlateApplication::Get().QueryCursor()
787   Вызывает SlateUser->SetCursorVisibility(bShowCursor)
```

<a id="sym-599468"></a>

## FCommonAnalogCursor::IsUsingGamepad

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 791 · function

```
bool FCommonAnalogCursor::IsUsingGamepad() const
```

Результат определяет оператор == для левого операнда ActiveInputMethod и правого операнда ECommonInputType::Gamepad.

AST · строки 791–794

```
793 Возвращает ActiveInputMethod == ECommonInputType::Gamepad
```

<a id="sym-599469"></a>

## FCommonAnalogCursor::IsUsingFakeTouch

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 796 · function

```
bool FCommonAnalogCursor::IsUsingFakeTouch() const
```

AST · строки 796–799

```
798 Возвращает FSlateApplication::Get().IsFakingTouchEvents() && ActiveInputMethod == ECommonInputType::Touch
```

<a id="sym-599470"></a>

## FCommonAnalogCursor::IsVirtualPointerEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 801 · function

```
bool FCommonAnalogCursor::IsVirtualPointerEnabled() const
```

AST · строки 801–804

```
803 Возвращает bEnableCommonUIVirtualPointer && bShowVirtualPointer
```

<a id="sym-599471"></a>

## FCommonAnalogCursor::IsUsingVirtualPointer

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 806 · function

```
bool FCommonAnalogCursor::IsUsingVirtualPointer() const
```

AST · строки 806–809

```
808 Возвращает (IsUsingGamepad() || IsUsingFakeTouch()) && IsVirtualPointerEnabled()
```

<a id="sym-599472"></a>

## FCommonAnalogCursor::SetVirtualPointerVisibility

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 811 · function

```
void FCommonAnalogCursor::SetVirtualPointerVisibility(bool bVisible)
```

AST · строки 811–824

```
813 Записывает в bShowVirtualPointer значение bVisible
814 Если (!bVisible)
816   Записывает в bVirtualAcceptDown значение false
817   Записывает в HoldElapsedTime значение 0.f
819 Вызывает RefreshCursorVisibility()
823 Вызывает UpdateVirtualPointerVisualState()
```

<a id="sym-599473"></a>

## FCommonAnalogCursor::GetOnVirtualPointerEnabledChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 826 · function

```
FVirtualPointerEnabledChanged & FCommonAnalogCursor::GetOnVirtualPointerEnabledChanged()
```

Границы Ctags · строки 826–829

```
828 Возвращает OnVirtualPointerEnabledChanged
```

<a id="sym-599474"></a>

## FCommonAnalogCursor::ShouldHideCursor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 831 · function

```
bool FCommonAnalogCursor::ShouldHideCursor() const
```

AST · строки 831–841

```
833 Объявляет — bool bUsingMouseForTouch = FSlateApplication::Get().IsFakingTouchEvents();
834 Объявляет — const ULocalPlayer& LocalPlayer = *ActionRouter.GetLocalPlayerChecked();
835 Если (UGameViewportClient* GameViewportClient = LocalPlayer.ViewportClient)
837   Обновляет bUsingMouseForTouch операцией |= с GameViewportClient->GetUseMouseForTouch()
840 Возвращает !bUsingMouseForTouch
```

<a id="sym-599475"></a>

## FCommonAnalogCursor::HideCursor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 843 · function

```
void FCommonAnalogCursor::HideCursor()
```

AST · строки 843–857

```
845 Объявляет — const TSharedPtr<FSlateUser> SlateUser = FSlateApplication::Get().GetUser(GetOwnerUserIndex());
846 Объявляет — const UWorld* World = ActionRouter.GetWorld();
847 Если (SlateUser && World && World->IsGameWorld())
849   Объявляет — UGameViewportClient* GameViewport = World->GetGameViewport();
850   Если (GameViewport && GameViewport->GetWindow().IsValid() && GameViewport->Viewport)
852     Объявляет — const FVector2D TopLeftPos = GameViewport->Viewport->ViewportToVirtualDesktopPixel(FVector2D(0.025f, 0.025f));
853     Вызывает SlateUser->SetCursorPosition(TopLeftPos)
854     Вызывает SlateUser->SetCursorVisibility(false)
```

<a id="sym-599476"></a>

## FCommonAnalogCursor::SetNormalizedCursorPosition

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 859 · function

```
void FCommonAnalogCursor::SetNormalizedCursorPosition(const FVector2D & RelativeNewPosition)
```

AST · строки 859–872

```
861 Объявляет — TSharedPtr<FSlateUser> SlateUser = FSlateApplication::Get().GetUser(GetOwnerUserIndex());
862 Если (SlateUser)
864   Объявляет — const UGameViewportClient* ViewportClient = GetViewportClient();
865   Если (TSharedPtr<SViewport> ViewportWidget = ViewportClient ? ViewportClient->GetGameViewportWidget() : nullptr)
867     Объявляет — const FVector2D ClampedNewPosition(FMath::Clamp(RelativeNewPosition.X, 0.0f, 1.0f), FMath::Clamp(RelativeNewPosition.Y, 0.0f, 1.0f));
868     Объявляет — const FVector2D AbsolutePosition = ViewportWidget->GetCachedGeometry().GetAbsolutePositionAtCoordinates(ClampedNewPosition);
869     Вызывает SlateUser->SetCursorPosition(AbsolutePosition)
```

<a id="sym-599477"></a>

## FCommonAnalogCursor::IsInViewport

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 874 · function

```
bool FCommonAnalogCursor::IsInViewport(const FVector2D & Position) const
```

AST · строки 874–882

```
876 Если (const UGameViewportClient* ViewportClient = GetViewportClient())
878   Объявляет — TSharedPtr<SViewport> ViewportWidget = ViewportClient->GetGameViewportWidget();
879   Возвращает ViewportWidget && ViewportWidget->GetCachedGeometry().GetLayoutBoundingRect().ContainsPoint(Position)
881 Возвращает false
```

<a id="sym-599478"></a>

## FCommonAnalogCursor::ClampPositionToViewport

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 884 · function

```
FVector2D FCommonAnalogCursor::ClampPositionToViewport(const FVector2D & InPosition) const
```

AST · строки 884–898

```
886 Объявляет — const UGameViewportClient* ViewportClient = GetViewportClient();
887 Если (TSharedPtr<SViewport> ViewportWidget = ViewportClient ? ViewportClient->GetGameViewportWidget() : nullptr)
889   Объявляет — const FGeometry& ViewportGeometry = ViewportWidget->GetCachedGeometry();
890   Объявляет — FVector2D LocalPosition = ViewportGeometry.AbsoluteToLocal(InPosition);
891   Записывает в LocalPosition.X значение FMath::Clamp(LocalPosition.X, 1.0f, ViewportGeometry.GetLocalSize().X - 1.0f)
892   Записывает в LocalPosition.Y значение FMath::Clamp(LocalPosition.Y, 1.0f, ViewportGeometry.GetLocalSize().Y - 1.0f)
894   Возвращает ViewportGeometry.LocalToAbsolute(LocalPosition)
897 Возвращает InPosition
```

<a id="sym-599479"></a>

## FCommonAnalogCursor::HandleOnEnableVirtualPointerChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 900 · function

```
void FCommonAnalogCursor::HandleOnEnableVirtualPointerChanged(IConsoleVariable * ConsoleVariable)
```

AST · строки 900–909

```
902 Если (bEnableCommonUIVirtualPointer == ConsoleVariable->GetBool())
904   Завершает вызов без значения
906 Записывает в bEnableCommonUIVirtualPointer значение ConsoleVariable->GetBool()
907 Вызывает UpdateInputPreProcessor()
908 Вызывает RefreshCursorVisibility()
```

<a id="sym-599480"></a>

## FCommonAnalogCursor::UpdateInputPreProcessor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 911 · function

```
void FCommonAnalogCursor::UpdateInputPreProcessor()
```

AST · строки 911–928

```
913 Объявляет — FSlateApplication& App = FSlateApplication::Get();
915 Объявляет — TSharedPtr<IInputProcessor> InputProcessor = SharedThis(this);
917 Если (bEnableCommonUIVirtualPointer)
919   Если (App.FindInputPreProcessor(InputProcessor, EInputPreProcessorType::Engine) == INDEX_NONE)
921     Вызывает App.RegisterInputPreProcessor(InputProcessor)
924 Иначе
924   Если (App.FindInputPreProcessor(InputProcessor, EInputPreProcessorType::Engine) != INDEX_NONE)
926     Вызывает App.UnregisterInputPreProcessor(InputProcessor)
```

<a id="sym-599481"></a>

## FCommonAnalogCursor::GetOrLoadDefaultVirtualPointer

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 930 · function

```
TObjectPtr<UUserWidget> FCommonAnalogCursor::GetOrLoadDefaultVirtualPointer()
```

AST · строки 930–978

```
933 Если (DefaultVirtualPointerWidget)
935   Возвращает DefaultVirtualPointerWidget
939 Если (bDefaultVirtualPointerLoadFailed)
941   Возвращает nullptr
944 Объявляет — const TSoftClassPtr<UUserWidget>& VirtualPointerClass = UCommonUIInputSettings::Get().GetDefaultVirtualPointerClass();
945 Если (VirtualPointerClass.IsNull())
947   Возвращает nullptr
952 Если (UClass* LoadedClass = VirtualPointerClass.Get())
954   Если (ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(ActionRouter.GetLocalPlayer()))
956     Если (APlayerController* PC = LocalPlayer->GetPlayerController(ActionRouter.GetWorld()))
958       Записывает в DefaultVirtualPointerWidget значение CreateWidget(PC, LoadedClass)
961   Возвращает DefaultVirtualPointerWidget
966 Если (DefaultVirtualPointerLoadHandle.IsValid() && DefaultVirtualPointerLoadHandle->IsActive())
968   Возвращает nullptr
973 Записывает в DefaultVirtualPointerLoadHandle значение UAssetManager::GetStreamableManager().RequestAsyncLoad( VirtualPointerClass.ToSoftObjectPath(), FStreamableDelegate::CreateSP(SharedThis(this), &FCommonAnalogCursor::OnDefaultVirtualPointerClassLoaded))
977 Возвращает nullptr
```

<a id="sym-599482"></a>

## FCommonAnalogCursor::OnDefaultVirtualPointerClassLoaded

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 980 · function

```
void FCommonAnalogCursor::OnDefaultVirtualPointerClassLoaded()
```

AST · строки 980–1006

```
982 Вызывает DefaultVirtualPointerLoadHandle.Reset()
984 Объявляет — const TSoftClassPtr<UUserWidget>& VirtualPointerClass = UCommonUIInputSettings::Get().GetDefaultVirtualPointerClass();
985 Объявляет — UClass* LoadedClass = VirtualPointerClass.Get();
986 Если (!LoadedClass)
989   Записывает в bDefaultVirtualPointerLoadFailed значение true
990   Завершает вызов без значения
993 Если (ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(ActionRouter.GetLocalPlayer()))
995   Если (APlayerController* PC = LocalPlayer->GetPlayerController(ActionRouter.GetWorld()))
997     Записывает в DefaultVirtualPointerWidget значение CreateWidget(PC, LoadedClass)
1000     Вызывает UpdateVirtualPointerVisualState()
```

<a id="sym-599483"></a>

## FCommonAnalogCursor::UpdateVirtualPointerVisualState

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 1008 · function

```
void FCommonAnalogCursor::UpdateVirtualPointerVisualState()
```

AST · строки 1008–1105

```
1010 Объявляет — UUserWidget* Widget = VirtualPointerWidget ? VirtualPointerWidget : DefaultVirtualPointerWidget;
1011 Если (!Widget || !Widget->Implements<UVirtualPointerVisualStateInterface>())
1013   Завершает вызов без значения
1016 Объявляет — ECursorVisualState NewStates = ECursorVisualState::Default;
1021 Если (IsUsingVirtualPointer())
1030   Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
1031   Если (TSharedPtr<FSlateUser> SlateUser = SlateApp.GetUser(GetOwnerUserIndex()))
1033     Объявляет — const FWeakWidgetPath WeakPath = SlateUser->GetLastWidgetsUnderCursor();
1034     Если (WeakPath.IsValid())
1036       Объявляет — const UGameViewportClient* ViewportClient = GetViewportClient();
1037       Объявляет — const TSharedPtr<SViewport> GameViewport = ViewportClient ? ViewportClient->GetGameViewportWidget() : nullptr;
1038       Объявляет — const TSharedPtr<SWidget> CursorSWidget = Widget->GetCachedWidget();
1040       Объявляет — auto IsCursorWidgetOrDescendant = [&CursorSWidget](const TSharedRef<SWidget>& In) -> bool { if (!CursorSWidget.IsValid()) { return false; } TSharedPtr<SWidget> Current = In; while (Current.IsValid()) { if (Current.Get() == CursorSWidget.Get()) { return true; } Current = Current->GetParentWidget(); } return false; };
1058       Перебор — for (const TWeakPtr<SWidget>& WeakHit : WeakPath.Widgets)
1060         Объявляет — TSharedPtr<SWidget> HitWidget = WeakHit.Pin();
1061         Если (!HitWidget.IsValid())
1063           Переходит к следующей итерации — continue;
1065         Объявляет — const bool bIsViewport = GameViewport.IsValid() && HitWidget.Get() == GameViewport.Get();
1066         Если (HitWidget->SupportsKeyboardFocus() && !bIsViewport && !IsCursorWidgetOrDescendant(HitWidget.ToSharedRef()))
1068           Обновляет NewStates операцией |= с ECursorVisualState::Hover
1069           Выходит из ближайшего цикла или switch — break;
1076   Если (bVirtualAcceptDown)
1078     Обновляет NewStates операцией |= с ECursorVisualState::Pressed
1080     Если (HoldElapsedTime > 0.f)
1082       Обновляет NewStates операцией |= с ECursorVisualState::Hold
1084       Объявляет — const FCommonAnalogCursorSettings& Settings = UCommonUIInputSettings::Get().GetAnalogCursorSettings();
1085       Объявляет — const float Progress = FMath::Clamp(HoldElapsedTime / FMath::Max(Settings.MaxHoldDuration, UE_SMALL_NUMBER), 0.f, 1.f);
1086       Вызывает IVirtualPointerVisualStateInterface::Execute_OnVirtualPointerHoldProgress(Widget, Progress)
1090     Если (GetAnalogValues(EAnalogStick::Left).SizeSquared() > FMath::Square(DeadZone))
1092       Обновляет NewStates операцией |= с ECursorVisualState::Drag
1097 Если (NewStates == CurrentVirtualPointerVisualState)
1099   Завершает вызов без значения
1102 Объявляет — const ECursorVisualState OldStates = CurrentVirtualPointerVisualState;
1103 Записывает в CurrentVirtualPointerVisualState значение NewStates
1104 Вызывает IVirtualPointerVisualStateInterface::Execute_OnVirtualPointerVisualStateChanged(Widget, OldStates, NewStates)
```

<a id="sym-599484"></a>

## FCommonAnalogCursor::UpdateVirtualPointerVisualState::__anon24406ce80202

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonAnalogCursor.cpp, строка 1041 · function

```
bool FCommonAnalogCursor::UpdateVirtualPointerVisualState::__anon24406ce80202(const TSharedRef<SWidget>& In)
```

Лямбда AST · строки 1041–1056

```
1040 Захват лямбды — [&CursorSWidget]
1042 Если (!CursorSWidget.IsValid())
1044   Возвращает false
1046 Объявляет — TSharedPtr<SWidget> Current = In;
1047 Цикл с условием — while (Current.IsValid())
1049   Если (Current.Get() == CursorSWidget.Get())
1051     Возвращает true
1053   Записывает в Current значение Current->GetParentWidget()
1055 Возвращает false
```

<a id="sym-599485"></a>

## UCommonBoundActionBar::SetDisplayOwningPlayerActionsOnly

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 31 · function

```
void UCommonBoundActionBar::SetDisplayOwningPlayerActionsOnly(bool bShouldOnlyDisplayOwningPlayerActions)
```

AST · строки 31–41

```
33 Если (bShouldOnlyDisplayOwningPlayerActions != bDisplayOwningPlayerActionsOnly)
35   Записывает в bDisplayOwningPlayerActionsOnly значение bShouldOnlyDisplayOwningPlayerActions
36   Если (!IsDesignTime())
38     Вызывает HandleBoundActionsUpdated(true)
```

<a id="sym-599486"></a>

## UCommonBoundActionBar::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 43 · function

```
void UCommonBoundActionBar::OnWidgetRebuilt()
```

AST · строки 43–66

```
45 Вызывает Super::OnWidgetRebuilt()
47 Если (const UGameInstance* GameInstance = GetGameInstance())
49   Если (GameInstance->GetGameViewportClient())
51     Вызывает GameInstance->GetGameViewportClient()->OnPlayerAdded().RemoveAll(this)
52     Вызывает GameInstance->GetGameViewportClient()->OnPlayerRemoved().RemoveAll(this)
54     Вызывает GameInstance->GetGameViewportClient()->OnPlayerAdded().AddUObject(this, &UCommonBoundActionBar::HandlePlayerAdded)
55     Вызывает GameInstance->GetGameViewportClient()->OnPlayerRemoved().AddUObject(this, &UCommonBoundActionBar::HandlePlayerRemoved)
58   Перебор — for (const ULocalPlayer* LocalPlayer : GameInstance->GetLocalPlayers())
60     Вызывает MonitorPlayerActions(LocalPlayer)
64   Вызывает HandleDeferredDisplayUpdate()
```

<a id="sym-599487"></a>

## UCommonBoundActionBar::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 68 · function

```
void UCommonBoundActionBar::SynchronizeProperties()
```

Передаёт управление Super::SynchronizeProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает Super::SynchronizeProperties()
```

<a id="sym-599488"></a>

## UCommonBoundActionBar::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 73 · function

```
void UCommonBoundActionBar::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 73–92

```
75 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
77 Если (const UGameInstance* GameInstance = GetGameInstance())
79   Перебор — for (const ULocalPlayer* LocalPlayer : GameInstance->GetLocalPlayers())
81     Если (const UCommonUIActionRouterBase* ActionRouter = ULocalPlayer::GetSubsystem<UCommonUIActionRouterBase>(LocalPlayer))
83       Вызывает ActionRouter->OnBoundActionsUpdated().RemoveAll(this)
86     Если (UCommonInputSubsystem* InputSubsystem = UCommonInputSubsystem::Get(LocalPlayer))
88       Вызывает InputSubsystem->OnInputMethodChangedNative.RemoveAll(this)
```

<a id="sym-599489"></a>

## UCommonBoundActionBar::ValidateCompiledDefaults

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 95 · function

```
void UCommonBoundActionBar::ValidateCompiledDefaults(IWidgetCompilerLog & CompileLog) const
```

AST · строки 95–108

```
97 Вызывает Super::ValidateCompiledDefaults(CompileLog)
99 Если (!ActionButtonClass)
101   Вызывает CompileLog.Error(FText::Format(LOCTEXT("Error_BoundActionBar_MissingButtonClass", "{0} has no ActionButtonClass specified."), FText::FromString(GetName())))
103 Иначе
103   Если (CompileLog.GetContextClass() && ActionButtonClass->IsChildOf(CompileLog.GetContextClass()))
105     Вызывает CompileLog.Error(FText::Format(LOCTEXT("Error_BoundActionBar_RecursiveButtonClass", "{0} has a recursive ActionButtonClass specified (reference itself)."), FText::FromString(GetName())))
```

<a id="sym-599490"></a>

## UCommonBoundActionBar::HandleBoundActionsUpdated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 111 · function

```
void UCommonBoundActionBar::HandleBoundActionsUpdated(bool bFromOwningPlayer)
```

AST · строки 111–117

```
113 Если (bFromOwningPlayer || !bDisplayOwningPlayerActionsOnly)
115   Вызывает UpdateDisplay()
```

<a id="sym-599491"></a>

## UCommonBoundActionBar::HandleInputMappingsRebuiltUpdated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 119 · function

```
void UCommonBoundActionBar::HandleInputMappingsRebuiltUpdated()
```

Передаёт управление UpdateDisplay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает UpdateDisplay()
```

<a id="sym-599492"></a>

## UCommonBoundActionBar::UpdateDisplay

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 124 · function

```
void UCommonBoundActionBar::UpdateDisplay()
```

AST · строки 124–140

```
126 Если (!bIsRefreshQueued)
128   Записывает в bIsRefreshQueued значение true
130   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [this](float InDelta) { if (IsSafeToUpdateDisplay()) { HandleDeferredDisplayUpdate(); return false; } return true; }))
```

<a id="sym-599493"></a>

## UCommonBoundActionBar::UpdateDisplay::__anon5d4a46e30102

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 131 · function

```
UCommonBoundActionBar::UpdateDisplay::__anon5d4a46e30102(float InDelta)
```

Лямбда AST · строки 131–138

```
130 Захват лямбды — [this]
132 Если (IsSafeToUpdateDisplay())
134   Вызывает HandleDeferredDisplayUpdate()
135   Возвращает false
137 Возвращает true
```

<a id="sym-599494"></a>

## UCommonBoundActionBar::IsSafeToUpdateDisplay

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 142 · function

```
bool UCommonBoundActionBar::IsSafeToUpdateDisplay() const
```

AST · строки 142–145

```
144 Возвращает !DoAnyActionButtonsHaveMouseCapture()
```

<a id="sym-599495"></a>

## UCommonBoundActionBar::HandleDeferredDisplayUpdate

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 147 · function

```
void UCommonBoundActionBar::HandleDeferredDisplayUpdate()
```

AST · строки 147–333

```
149 Вызывает ActionBarUpdateBegin()
151 Записывает в bIsRefreshQueued значение false
153 Вызывает ResetInternal()
155 Объявляет — const UGameInstance* GameInstance = GetGameInstance();
156 Вызывает check(GameInstance)
157 Объявляет — const ULocalPlayer* OwningLocalPlayer = GetOwningLocalPlayer();
160 Объявляет — TArray<ULocalPlayer*> SortedPlayers = GameInstance->GetLocalPlayers();
161 Вызывает SortedPlayers.StableSort( [&OwningLocalPlayer](const ULocalPlayer& PlayerA, const ULocalPlayer& PlayerB) { return &PlayerA != OwningLocalPlayer; })
167 Перебор — for (const ULocalPlayer* LocalPlayer : SortedPlayers)
169   Если (LocalPlayer == OwningLocalPlayer || !bDisplayOwningPlayerActionsOnly)
171     Если (IsEntryClassValid(ActionButtonClass))
173       Если (const UCommonUIActionRouterBase* ActionRouter = ULocalPlayer::GetSubsystem<UCommonUIActionRouterBase>(LocalPlayer))
175         Объявляет — const UCommonInputSubsystem& InputSubsystem = ActionRouter->GetInputSubsystem();
176         Объявляет — const ECommonInputType PlayerInputType = InputSubsystem.GetCurrentInputType();
177         Объявляет — const FName& PlayerGamepadName = InputSubsystem.GetCurrentGamepadName();
179         Объявляет — TSet<FName> AcceptedBindings;
180         Объявляет — TArray<FUIActionBindingHandle> FilteredBindings = ActionRouter->GatherActiveBindings().FilterByPredicate([ActionRouter, PlayerInputType, PlayerGamepadName, &AcceptedBindings, this](const FUIActionBindingHandle& Handle) mutable { if (TSharedPtr<FUIActionBinding> Binding = FUIActionBinding::FindBinding(Handle)) { if (!Binding->bDisplayInActionBar && !bActionBarIgnoreOptOut) { return false; } const bool bIsValidEnhancedInputAction = Binding->InputTypesExemptFromValidKeyCheck.Contains(PlayerInputType) || (CommonUI::IsEnhancedInputSupportEnabled() && CommonUI::ActionValidForInputType(ActionRouter->GetLocalPlayer(), PlayerInputType, Binding->InputAction.Get())); if (!bIsValidEnhancedInputAction) { const bool bIsValidDataTableInputAction = CommonUI::ActionValidForInputType(ActionRouter->GetLocalPlayer(), PlayerInputType, Binding->GetLegacyInputActionData()); if (!bIsValidDataTableInputAction) { return false; } } if (!bIgnoreDuplicateActions) { return true; } bool bAlreadyAccepted = false; AcceptedBindings.Add(Binding->ActionName, &bAlreadyAccepted); return !bAlreadyAccepted; } return false; });
214         Вызывает Algo::Sort(FilteredBindings, [ActionRouter, PlayerInputType, PlayerGamepadName](const FUIActionBindingHandle& A, const FUIActionBindingHandle& B) { TSharedPtr<FUIActionBinding> BindingA = FUIActionBinding::FindBinding(A); TSharedPtr<FUIActionBinding> BindingB = FUIActionBinding::FindBinding(B); if (ensureMsgf((BindingA && BindingB), TEXT("The array filter above should enforce that there are no null bindings"))) { auto IsKeyBackAction = [ActionRouter, PlayerInputType, PlayerGamepadName](FCommonInputActionDataBase* LegacyData, const UInputAction* InputAction) { if (LegacyData) { FKey Key = LegacyData->GetInputTypeInfo(PlayerInputType, PlayerGamepadName).GetKey(); // Fallback back to keyboard key when there is no key for touch if (PlayerInputType == ECommonInputType::Touch) { if (!Key.IsValid()) { Key = LegacyData->GetInputTypeInfo(ECommonInputType::MouseAndKeyboard, PlayerGamepadName).GetKey(); } } return Key == EKeys::Virtual_Gamepad_Back.GetVirtualKey() || Key == EKeys::Escape || Key == EKeys::Android_Back; } else if (InputAction) { FKey Key = CommonUI::GetFirstKeyForInputType(ActionRouter->GetLocalPlayer(), PlayerInputType, InputAction); // Fallback back to keyboard key when there is no key for touch if (PlayerInputType == ECommonInputType::Touch) { if (!Key.IsValid()) { Key = CommonUI::GetFirstKeyForInputType(ActionRouter->GetLocalPlayer(), ECommonInputType::MouseAndKeyboard, InputAction); } } return Key == EKeys::Virtual_Gamepad_Back.GetVirtualKey() || Key == EKeys::Escape || Key == EKeys::Android_Back; } return false; }; auto GetNavBarPriority = [](FCommonInputActionDataBase* LegacyData, const UInputAction* InputAction) { if (LegacyData) { return LegacyData->NavBarPriority; } else if (InputAction) { if (TObjectPtr<const UCommonInputMetadata> InputActionMetadata = CommonUI::GetEnhancedInputActionMetadata(InputAction)) { return InputActionMetadata->NavBarPriority; } } return 0; }; FCommonInputActionDataBase* LegacyDataA = BindingA->GetLegacyInputActionData(); FCommonInputActionDataBase* LegacyDataB = BindingB->GetLegacyInputActionData(); const UInputAction* InputActionA = nullptr; const UInputAction* InputActionB = nullptr; // InputActions will be null unless IsEnhancedInputSupportEnabled, so we don't have to check for support below if (CommonUI::IsEnhancedInputSupportEnabled()) { InputActionA = BindingA->InputAction.Get(); InputActionB = BindingB->InputAction.Get(); } bool bIsValidActionA = LegacyDataA || InputActionA; bool bIsValidActionB = LegacyDataB || InputActionB; if (ensureMsgf(bIsValidActionA, TEXT("Binding is invalid: %s"), *BindingA->ToDebugString()) && ensureMsgf(bIsValidActionB, TEXT("Binding is invalid: %s"), *BindingB->ToDebugString())) { bool bAIsBack = IsKeyBackAction(LegacyDataA, InputActionA); bool bBIsBack = IsKeyBackAction(LegacyDataB, InputActionB); if (bAIsBack && !bBIsBack) { return false; } int32 NavBarPriorityA = GetNavBarPriority(LegacyDataA, InputActionA); int32 NavBarPriorityB = GetNavBarPriority(LegacyDataB, InputActionB); if (NavBarPriorityA != NavBarPriorityB) { return NavBarPriorityA < NavBarPriorityB; } } return GetTypeHash(BindingA->Handle) < GetTypeHash(BindingB->Handle); } return true; // A < B by default })
317         Перебор — for (FUIActionBindingHandle BindingHandle : FilteredBindings)
319           Объявляет — ICommonBoundActionButtonInterface* ActionButton = Cast<ICommonBoundActionButtonInterface>(CreateActionButton(BindingHandle));
320           Если (ensure(ActionButton))
322             Вызывает ActionButton->SetRepresentedAction(BindingHandle)
323             Вызывает NativeOnActionButtonCreated(ActionButton, BindingHandle)
331 Вызывает OnActionBarUpdated.Broadcast()
332 Вызывает ActionBarUpdateEnd()
```

<a id="sym-599496"></a>

## UCommonBoundActionBar::HandleDeferredDisplayUpdate::__anon5d4a46e30202

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 163 · function

```
UCommonBoundActionBar::HandleDeferredDisplayUpdate::__anon5d4a46e30202(const ULocalPlayer& PlayerA, const ULocalPlayer& PlayerB)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [&OwningLocalPlayer]
164 Возвращает &PlayerA != OwningLocalPlayer
```

<a id="sym-599497"></a>

## UCommonBoundActionBar::HandleDeferredDisplayUpdate::__anon5d4a46e30302

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 181 · function

```
UCommonBoundActionBar::HandleDeferredDisplayUpdate::__anon5d4a46e30302(const FUIActionBindingHandle& Handle)
```

Лямбда AST · строки 181–210

```
180 Захват лямбды — [ActionRouter, PlayerInputType, PlayerGamepadName, &AcceptedBindings, this]
182 Если (TSharedPtr<FUIActionBinding> Binding = FUIActionBinding::FindBinding(Handle))
184   Если (!Binding->bDisplayInActionBar && !bActionBarIgnoreOptOut)
186     Возвращает false
189   Объявляет — const bool bIsValidEnhancedInputAction = Binding->InputTypesExemptFromValidKeyCheck.Contains(PlayerInputType) || (CommonUI::IsEnhancedInputSupportEnabled() && CommonUI::ActionValidForInputType(ActionRouter->GetLocalPlayer(), PlayerInputType, Binding->InputAction.Get()));
191   Если (!bIsValidEnhancedInputAction)
193     Объявляет — const bool bIsValidDataTableInputAction = CommonUI::ActionValidForInputType(ActionRouter->GetLocalPlayer(), PlayerInputType, Binding->GetLegacyInputActionData());
194     Если (!bIsValidDataTableInputAction)
196       Возвращает false
200   Если (!bIgnoreDuplicateActions)
202     Возвращает true
204   Объявляет — bool bAlreadyAccepted = false;
205   Вызывает AcceptedBindings.Add(Binding->ActionName, &bAlreadyAccepted)
206   Возвращает !bAlreadyAccepted
209 Возвращает false
```

<a id="sym-599498"></a>

## UCommonBoundActionBar::HandleDeferredDisplayUpdate::__anon5d4a46e30402

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 215 · function

```
UCommonBoundActionBar::HandleDeferredDisplayUpdate::__anon5d4a46e30402(const FUIActionBindingHandle& A, const FUIActionBindingHandle& B)
```

Лямбда AST · строки 215–314

```
214 Захват лямбды — [ActionRouter, PlayerInputType, PlayerGamepadName]
216 Объявляет — TSharedPtr<FUIActionBinding> BindingA = FUIActionBinding::FindBinding(A);
217 Объявляет — TSharedPtr<FUIActionBinding> BindingB = FUIActionBinding::FindBinding(B);
219 Если (ensureMsgf((BindingA && BindingB), TEXT("The array filter above should enforce that there are no null bindings")))
221   Объявляет — auto IsKeyBackAction = [ActionRouter, PlayerInputType, PlayerGamepadName](FCommonInputActionDataBase* LegacyData, const UInputAction* InputAction) { if (LegacyData) { FKey Key = LegacyData->GetInputTypeInfo(PlayerInputType, PlayerGamepadName).GetKey(); // Fallback back to keyboard key when there is no key for touch if (PlayerInputType == ECommonInputType::Touch) { if (!Key.IsValid()) { Key = LegacyData->GetInputTypeInfo(ECommonInputType::MouseAndKeyboard, PlayerGamepadName).GetKey(); } } return Key == EKeys::Virtual_Gamepad_Back.GetVirtualKey() || Key == EKeys::Escape || Key == EKeys::Android_Back; } else if (InputAction) { FKey Key = CommonUI::GetFirstKeyForInputType(ActionRouter->GetLocalPlayer(), PlayerInputType, InputAction); // Fallback back to keyboard key when there is no key for touch if (PlayerInputType == ECommonInputType::Touch) { if (!Key.IsValid()) { Key = CommonUI::GetFirstKeyForInputType(ActionRouter->GetLocalPlayer(), ECommonInputType::MouseAndKeyboard, InputAction); } } return Key == EKeys::Virtual_Gamepad_Back.GetVirtualKey() || Key == EKeys::Escape || Key == EKeys::Android_Back; } return false; };
257   Объявляет — auto GetNavBarPriority = [](FCommonInputActionDataBase* LegacyData, const UInputAction* InputAction) { if (LegacyData) { return LegacyData->NavBarPriority; } else if (InputAction) { if (TObjectPtr<const UCommonInputMetadata> InputActionMetadata = CommonUI::GetEnhancedInputActionMetadata(InputAction)) { return InputActionMetadata->NavBarPriority; } } return 0; };
274   Объявляет — FCommonInputActionDataBase* LegacyDataA = BindingA->GetLegacyInputActionData();
275   Объявляет — FCommonInputActionDataBase* LegacyDataB = BindingB->GetLegacyInputActionData();
277   Объявляет — const UInputAction* InputActionA = nullptr;
278   Объявляет — const UInputAction* InputActionB = nullptr;
281   Если (CommonUI::IsEnhancedInputSupportEnabled())
283     Записывает в InputActionA значение BindingA->InputAction.Get()
284     Записывает в InputActionB значение BindingB->InputAction.Get()
287   Объявляет — bool bIsValidActionA = LegacyDataA || InputActionA;
288   Объявляет — bool bIsValidActionB = LegacyDataB || InputActionB;
290   Если (ensureMsgf(bIsValidActionA, TEXT("Binding is invalid: %s"), *BindingA->ToDebugString()) && ensureMsgf(bIsValidActionB, TEXT("Binding is invalid: %s"), *BindingB->ToDebugString()))
293     Объявляет — bool bAIsBack = IsKeyBackAction(LegacyDataA, InputActionA);
294     Объявляет — bool bBIsBack = IsKeyBackAction(LegacyDataB, InputActionB);
296     Если (bAIsBack && !bBIsBack)
298       Возвращает false
301     Объявляет — int32 NavBarPriorityA = GetNavBarPriority(LegacyDataA, InputActionA);
302     Объявляет — int32 NavBarPriorityB = GetNavBarPriority(LegacyDataB, InputActionB);
304     Если (NavBarPriorityA != NavBarPriorityB)
306       Возвращает NavBarPriorityA < NavBarPriorityB
310   Возвращает GetTypeHash(BindingA->Handle) < GetTypeHash(BindingB->Handle)
313 Возвращает true
```

<a id="sym-599499"></a>

## UCommonBoundActionBar::HandleDeferredDisplayUpdate::__anon5d4a46e30402::__anon5d4a46e30502

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 222 · function

```
UCommonBoundActionBar::HandleDeferredDisplayUpdate::__anon5d4a46e30402::__anon5d4a46e30502(FCommonInputActionDataBase* LegacyData, const UInputAction* InputAction)
```

Лямбда AST · строки 222–255

```
221 Захват лямбды — [ActionRouter, PlayerInputType, PlayerGamepadName]
223 Если (LegacyData)
225   Объявляет — FKey Key = LegacyData->GetInputTypeInfo(PlayerInputType, PlayerGamepadName).GetKey();
228   Если (PlayerInputType == ECommonInputType::Touch)
230     Если (!Key.IsValid())
232       Записывает в Key значение LegacyData->GetInputTypeInfo(ECommonInputType::MouseAndKeyboard, PlayerGamepadName).GetKey()
236   Возвращает Key == EKeys::Virtual_Gamepad_Back.GetVirtualKey() || Key == EKeys::Escape || Key == EKeys::Android_Back
238 Иначе
238   Если (InputAction)
240     Объявляет — FKey Key = CommonUI::GetFirstKeyForInputType(ActionRouter->GetLocalPlayer(), PlayerInputType, InputAction);
243     Если (PlayerInputType == ECommonInputType::Touch)
245       Если (!Key.IsValid())
247         Записывает в Key значение CommonUI::GetFirstKeyForInputType(ActionRouter->GetLocalPlayer(), ECommonInputType::MouseAndKeyboard, InputAction)
251     Возвращает Key == EKeys::Virtual_Gamepad_Back.GetVirtualKey() || Key == EKeys::Escape || Key == EKeys::Android_Back
254 Возвращает false
```

<a id="sym-599500"></a>

## UCommonBoundActionBar::HandleDeferredDisplayUpdate::__anon5d4a46e30402::__anon5d4a46e30602

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 258 · function

```
UCommonBoundActionBar::HandleDeferredDisplayUpdate::__anon5d4a46e30402::__anon5d4a46e30602(FCommonInputActionDataBase* LegacyData, const UInputAction* InputAction)
```

Лямбда AST · строки 258–272

```
257 Захват лямбды — []
259 Если (LegacyData)
261   Возвращает LegacyData->NavBarPriority
263 Иначе
263   Если (InputAction)
265     Если (TObjectPtr<const UCommonInputMetadata> InputActionMetadata = CommonUI::GetEnhancedInputActionMetadata(InputAction))
267       Возвращает InputActionMetadata->NavBarPriority
271 Возвращает 0
```

<a id="sym-599501"></a>

## UCommonBoundActionBar::CreateActionButton

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 335 · function

```
UUserWidget * UCommonBoundActionBar::CreateActionButton(const FUIActionBindingHandle & BindingHandle)
```

Возвращает результат CreateEntryInternal с аргументами ActionButtonClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает CreateEntryInternal(ActionButtonClass)
```

<a id="sym-599502"></a>

## UCommonBoundActionBar::HandlePlayerAdded

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 340 · function

```
void UCommonBoundActionBar::HandlePlayerAdded(int32 PlayerIdx)
```

AST · строки 340–345

```
342 Объявляет — const ULocalPlayer* NewPlayer = GetGameInstance()->GetLocalPlayerByIndex(PlayerIdx);
343 Вызывает MonitorPlayerActions(NewPlayer)
344 Вызывает HandleBoundActionsUpdated(NewPlayer == GetOwningLocalPlayer())
```

<a id="sym-599503"></a>

## UCommonBoundActionBar::HandlePlayerRemoved

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 347 · function

```
void UCommonBoundActionBar::HandlePlayerRemoved(int32 PlayerIdx)
```

AST · строки 347–351

```
349 Объявляет — const ULocalPlayer* RemovedPlayer = GetGameInstance()->GetLocalPlayerByIndex(PlayerIdx);
350 Вызывает HandleBoundActionsUpdated(RemovedPlayer == GetOwningLocalPlayer())
```

<a id="sym-599504"></a>

## UCommonBoundActionBar::HandledInputTypeUpdated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 353 · function

```
void UCommonBoundActionBar::HandledInputTypeUpdated(ECommonInputType InputType)
```

Передаёт управление UpdateDisplay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 353–356

```
355 Вызывает UpdateDisplay()
```

<a id="sym-599505"></a>

## UCommonBoundActionBar::MonitorPlayerActions

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 358 · function

```
void UCommonBoundActionBar::MonitorPlayerActions(const ULocalPlayer * NewPlayer)
```

AST · строки 358–389

```
360 Если (const UCommonUIActionRouterBase* ActionRouter = ULocalPlayer::GetSubsystem<UCommonUIActionRouterBase>(NewPlayer))
362   Вызывает ActionRouter->OnBoundActionsUpdated().AddUObject(this, &UCommonBoundActionBar::HandleBoundActionsUpdated, NewPlayer == GetOwningLocalPlayer())
372 Если (UCommonInputSubsystem* InputSubsystem = UCommonInputSubsystem::Get(NewPlayer))
374   Вызывает InputSubsystem->OnInputMethodChangedNative.AddUObject(this, &UCommonBoundActionBar::HandledInputTypeUpdated)
377 Если (CommonUI::IsEnhancedInputSupportEnabled())
380   Объявляет — const bool bFromOwningPlayer = NewPlayer == GetOwningLocalPlayer();
381   Если (bFromOwningPlayer || !bDisplayOwningPlayerActionsOnly)
383     Если (UEnhancedInputLocalPlayerSubsystem* EnhancedInputLocalPlayerSubsystem = ULocalPlayer::GetSubsystem<UEnhancedInputLocalPlayerSubsystem>(NewPlayer))
385       Вызывает EnhancedInputLocalPlayerSubsystem->ControlMappingsRebuiltDelegate.AddUniqueDynamic(this, &UCommonBoundActionBar::HandleInputMappingsRebuiltUpdated)
```

<a id="sym-599506"></a>

## UCommonBoundActionBar::ActionBarUpdateBegin

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 391 · function

```
void UCommonBoundActionBar::ActionBarUpdateBegin()
```

Передаёт управление ActionBarUpdateBeginImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает ActionBarUpdateBeginImpl()
```

<a id="sym-599507"></a>

## UCommonBoundActionBar::ActionBarUpdateEnd

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 396 · function

```
void UCommonBoundActionBar::ActionBarUpdateEnd()
```

Передаёт управление ActionBarUpdateEndImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает ActionBarUpdateEndImpl()
```

<a id="sym-599508"></a>

## UCommonBoundActionBar::DoAnyActionButtonsHaveMouseCapture

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionBar.cpp, строка 401 · function

```
bool UCommonBoundActionBar::DoAnyActionButtonsHaveMouseCapture() const
```

AST · строки 401–422

```
403 Если (const ULocalPlayer* LocalPlayer = GetOwningLocalPlayer())
405   Если (TSharedPtr<const FSlateUser> SlateUser = LocalPlayer->GetSlateUser())
407     Если (SlateUser->HasAnyCapture())
409       Объявляет — const FWeakWidgetPath CapturePath = SlateUser->GetWeakCursorCapturePath();
410       Перебор — for (const UUserWidget* Element : GetAllEntries())
412         Если (CapturePath.ContainsWidget(Element->GetCachedWidget().Get()))
414           Возвращает true
421 Возвращает false
```

<a id="sym-599509"></a>

## UCommonBoundActionButton::SetRepresentedAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionButton.cpp, строка 15 · function

```
void UCommonBoundActionButton::SetRepresentedAction(FUIActionBindingHandle InBindingHandle)
```

AST · строки 15–35

```
17 Если (TSharedPtr<FUIActionBinding> OldBinding = FUIActionBinding::FindBinding(BindingHandle))
19   Вызывает OldBinding->OnHoldActionProgressed.RemoveAll(this)
22 Записывает в BindingHandle значение InBindingHandle
23 Вызывает UpdateInputActionWidget()
25 Если (TSharedPtr<FUIActionBinding> NewBinding = FUIActionBinding::FindBinding(InBindingHandle))
27   Вызывает NewBinding->OnHoldActionProgressed.AddUObject(this, &UCommonBoundActionButton::NativeOnActionProgress)
29   Если (bLinkRequiresHoldToBindingHold)
31     Объявляет — const FCommonInputActionDataBase* InputActionData = NewBinding->GetLegacyInputActionData();
32     Вызывает SetRequiresHold(InputActionData ? InputActionData->HasHoldBindings() : false)
```

<a id="sym-599510"></a>

## UCommonBoundActionButton::NativeOnClicked

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionButton.cpp, строка 37 · function

```
void UCommonBoundActionButton::NativeOnClicked()
```

AST · строки 37–45

```
39 Вызывает Super::NativeOnClicked()
41 Если (TSharedPtr<FUIActionBinding> ActionBinding = FUIActionBinding::FindBinding(BindingHandle))
43   Вызывает ActionBinding->OnExecuteAction.ExecuteIfBound()
```

<a id="sym-599511"></a>

## UCommonBoundActionButton::NativeOnCurrentTextStyleChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionButton.cpp, строка 47 · function

```
void UCommonBoundActionButton::NativeOnCurrentTextStyleChanged()
```

AST · строки 47–55

```
49 Вызывает Super::NativeOnCurrentTextStyleChanged()
51 Если (Text_ActionName)
53   Вызывает Text_ActionName->SetStyle(GetCurrentTextStyleClass())
```

<a id="sym-599512"></a>

## UCommonBoundActionButton::UpdateInputActionWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionButton.cpp, строка 57 · function

```
void UCommonBoundActionButton::UpdateInputActionWidget()
```

AST · строки 57–87

```
59 Если (InputActionWidget)
61   Вызывает InputActionWidget->SetInputActionBinding(BindingHandle)
63   Объявляет — FText ActionDisplayName = BindingHandle.GetDisplayName();
64   Если (BindingHandle.IsValid())
66     Объявляет — ULocalPlayer* BindingOwner = BindingHandle.GetBoundLocalPlayer();
67     Если (ensure(BindingOwner) && BindingOwner != GetOwningLocalPlayer())
69       Объявляет — TOptional<int32> BoundPlayerIndex = FSlateApplication::Get().GetUserIndexForController(BindingOwner->GetControllerId());
70       Если (BoundPlayerIndex.IsSet())
73         Записывает в ActionDisplayName значение FText::FormatNamed(LOCTEXT("OtherPlayerActionFormat", "[P{PlayerNum}] {ActionName}"), TEXT("PlayerNum"), FText::AsNumber(BoundPlayerIndex.GetValue() + 1), TEXT("ActionName"), ActionDisplayName)
80   Если (Text_ActionName)
82     Вызывает Text_ActionName->SetText(ActionDisplayName)
85   Вызывает OnUpdateInputAction()
```

<a id="sym-599513"></a>

## UCommonBoundActionButton::UpdateHoldData

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonBoundActionButton.cpp, строка 89 · function

```
void UCommonBoundActionButton::UpdateHoldData(ECommonInputType CurrentInputType)
```

AST · строки 89–107

```
91 Если (bLinkRequiresHoldToBindingHold)
93   Если (const TSharedPtr<FUIActionBinding> ActionBinding = FUIActionBinding::FindBinding(BindingHandle))
95     Если (const FCommonInputActionDataBase* DataTableRow = ActionBinding->GetLegacyInputActionData())
97       Объявляет — const FCommonInputTypeInfo InputTypeInfo = DataTableRow->GetCurrentInputTypeInfo(GetInputSubsystem());
98       Записывает в HoldTime значение InputTypeInfo.HoldTime
99       Записывает в HoldRollbackTime значение InputTypeInfo.HoldRollbackTime
103 Иначе
105   Вызывает Super::UpdateHoldData(CurrentInputType)
```

<a id="sym-599514"></a>

## UCommonGenericInputActionDataTable::UCommonGenericInputActionDataTable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonGenericInputActionDataTable.cpp, строка 8 · function

```
UCommonGenericInputActionDataTable::UCommonGenericInputActionDataTable()
```

AST · строки 8–11

```
10 Записывает в RowStruct значение FCommonInputActionDataBase::StaticStruct()
```

<a id="sym-599515"></a>

## UCommonGenericInputActionDataTable::PostLoad

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonGenericInputActionDataTable.cpp, строка 13 · function

```
void UCommonGenericInputActionDataTable::PostLoad()
```

AST · строки 13–27

```
15 Вызывает Super::PostLoad()
17 Объявляет — TArray<UClass*> ProcessorClasses;
18 Вызывает GetDerivedClasses(UCommonInputActionDataProcessor::StaticClass(), ProcessorClasses, false)
20 Перебор — for (UClass* ProcessorClass : ProcessorClasses)
22   Если (UCommonInputActionDataProcessor* ProcessorCDO = Cast<UCommonInputActionDataProcessor>(ProcessorClass->GetDefaultObject()))
24     Вызывает ProcessorCDO->ProcessInputActions(this)
```

<a id="sym-599516"></a>

## UCommonInputActionDataProcessor::ProcessInputActions

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonGenericInputActionDataTable.cpp, строка 29 · function

```
void UCommonInputActionDataProcessor::ProcessInputActions(UCommonGenericInputActionDataTable * InputActionDataTable)
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-599517"></a>

## FindOwningActivatable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 99 · function

```
UCommonActivatableWidget * FindOwningActivatable(const UWidget & Widget)
```

AST · строки 99–105

```
101 Объявляет — TSharedPtr<SWidget> CurWidget = Widget.GetCachedWidget();
102 Объявляет — ULocalPlayer* OwningLocalPlayer = Widget.GetOwningLocalPlayer();
104 Возвращает UCommonUIActionRouterBase::FindOwningActivatable(CurWidget, OwningLocalPlayer)
```

<a id="sym-599518"></a>

## FPersistentActionCollection::FPersistentActionCollection

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 114 · function

```
FPersistentActionCollection::FPersistentActionCollection(UCommonUIActionRouterBase & ActionRouter)
```

AST · строки 114–116

```
115 Инициализирует — : FActionRouterBindingCollection(ActionRouter)
116 Пустое тело функции.
```

<a id="sym-599519"></a>

## FPersistentActionCollection::DumpActionBindings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 118 · function

```
void FPersistentActionCollection::DumpActionBindings(FString & OutputStr) const
```

AST · строки 118–122

```
120 Вызывает OutputStr.Append(TEXT("\nPersistent Action Collection:"))
121 Вызывает DebugDumpActionBindings(OutputStr, 0)
```

<a id="sym-599520"></a>

## FPersistentActionCollection::DumpActionBindings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 124 · function

```
FString FPersistentActionCollection::DumpActionBindings() const
```

AST · строки 124–129

```
126 Объявляет — FString OutStr;
127 Вызывает DumpActionBindings(OutStr)
128 Возвращает OutStr
```

<a id="sym-599521"></a>

## UE::CommonUI::Private::ForEachParentWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 145 · function

```
void UE::CommonUI::Private::ForEachParentWidget(TSharedRef<SWidget> Widget,TPredicate Predicate)
```

AST · строки 145–162

```
147 Объявляет — TSharedPtr<SWidget> TestWidget = Widget;
148 Если (SearchType == ESearchType::ExcludeSelf)
150   Записывает в TestWidget значение Widget->GetParentWidget()
152 Цикл с условием — while (TestWidget)
154   Объявляет — const bool bContinueIterating = Predicate(TestWidget.ToSharedRef());
155   Если (!bContinueIterating)
157     Завершает вызов без значения
160   Записывает в TestWidget значение TestWidget->GetParentWidget()
```

<a id="sym-599522"></a>

## UE::CommonUI::Private::FindActivatableFromSlate

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 166 · function

```
UCommonActivatableWidget * UE::CommonUI::Private::FindActivatableFromSlate(TSharedPtr<SWidget> SlateWidget,ULocalPlayer * OwningLocalPlayer)
```

AST · строки 166–188

```
168 Объявляет — UCommonActivatableWidget* OwningActivatable = nullptr;
169 Если (SlateWidget.IsValid())
171   Вызывает ForEachParentWidget<SearchType>(SlateWidget.ToSharedRef(), [&OwningActivatable, OwningLocalPlayer](const TSharedRef<SWidget>& Widget) { if (Widget->GetMetaData<FCommonActivatableSlateMetaData>().IsValid()) { if (UCommonActivatableWidget* CandidateActivatable = Cast<UCommonActivatableWidget>(StaticCastSharedRef<SObjectWidget>(Widget)->GetWidgetObject())) { if (OwningLocalPlayer == nullptr || CandidateActivatable->GetOwningLocalPlayer() == OwningLocalPlayer) { OwningActivatable = CandidateActivatable; } return false; } } return true; })
187 Возвращает OwningActivatable
```

<a id="sym-599523"></a>

## UE::CommonUI::Private::FindActivatableFromSlate::__anonf277be300102

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 172 · function

```
UE::CommonUI::Private::FindActivatableFromSlate::__anonf277be300102(const TSharedRef<SWidget>& Widget)
```

Лямбда AST · строки 172–185

```
171 Захват лямбды — [&OwningActivatable, OwningLocalPlayer]
173 Если (Widget->GetMetaData<FCommonActivatableSlateMetaData>().IsValid())
175   Если (UCommonActivatableWidget* CandidateActivatable = Cast<UCommonActivatableWidget>(StaticCastSharedRef<SObjectWidget>(Widget)->GetWidgetObject()))
177     Если (OwningLocalPlayer == nullptr || CandidateActivatable->GetOwningLocalPlayer() == OwningLocalPlayer)
179       Записывает в OwningActivatable значение CandidateActivatable
181     Возвращает false
184 Возвращает true
```

<a id="sym-599524"></a>

## UCommonUIActionRouterBase::Get

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 191 · function

```
UCommonUIActionRouterBase * UCommonUIActionRouterBase::Get(const UWidget & ContextWidget)
```

AST · строки 191–194

```
193 Возвращает ULocalPlayer::GetSubsystem<UCommonUIActionRouterBase>(ContextWidget.GetOwningLocalPlayer())
```

<a id="sym-599525"></a>

## UCommonUIActionRouterBase::FindOwningActivatable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 196 · function

```
UCommonActivatableWidget * UCommonUIActionRouterBase::FindOwningActivatable(TSharedPtr<SWidget> Widget,ULocalPlayer * OwningLocalPlayer)
```

AST · строки 196–199

```
198 Возвращает UE::CommonUI::Private::FindActivatableFromSlate<UE::CommonUI::Private::ESearchType::ExcludeSelf>(Widget, OwningLocalPlayer)
```

<a id="sym-599526"></a>

## UCommonUIActionRouterBase::FindActivatable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 201 · function

```
UCommonActivatableWidget * UCommonUIActionRouterBase::FindActivatable(TSharedPtr<SWidget> Widget,ULocalPlayer * OwningLocalPlayer)
```

AST · строки 201–204

```
203 Возвращает UE::CommonUI::Private::FindActivatableFromSlate<UE::CommonUI::Private::ESearchType::IncludeSelf>(Widget, OwningLocalPlayer)
```

<a id="sym-599527"></a>

## UCommonUIActionRouterBase::UCommonUIActionRouterBase

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 206 · function

```
UCommonUIActionRouterBase::UCommonUIActionRouterBase()
```

AST · строки 206–221

```
207 Инициализирует — : PersistentActions(MakeShared<FPersistentActionCollection>(*this)) , InputConfigSources(TraceInputConfigNum, "None")
211 Если (!HasAnyFlags(RF_ClassDefaultObject))
214   Если (!IsRunningDedicatedServer())
216     Вызывает AHUD::OnShowDebugInfo.AddUObject(this, &UCommonUIActionRouterBase::OnShowDebugInfo)
219   Вызывает UConsole::RegisterConsoleAutoCompleteEntries.AddUObject(this, &UCommonUIActionRouterBase::PopulateAutoCompleteEntries)
```

<a id="sym-599528"></a>

## UCommonUIActionRouterBase::RegisterUIActionBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 223 · function

```
FUIActionBindingHandle UCommonUIActionRouterBase::RegisterUIActionBinding(const UWidget & Widget,const FBindUIActionArgs & BindActionArgs)
```

AST · строки 223–271

```
225 Объявляет — FUIActionBindingHandle BindingHandle = FUIActionBinding::TryCreate(Widget, BindActionArgs, GetLocalPlayerIndex());
226 Если (BindingHandle.IsValid())
228   Объявляет — FActivatableTreeNodePtr OwnerNode = nullptr;
229   Если (const UCommonActivatableWidget* ActivatableWidget = Cast<UCommonActivatableWidget>(&Widget))
233     Записывает в OwnerNode значение FindNode(ActivatableWidget)
235   Иначе
238     Записывает в OwnerNode значение FindOwningNode(Widget)
241   Если (OwnerNode)
243     Если (const TSharedPtr<FUIActionBinding> Binding = FUIActionBinding::FindBinding(BindingHandle))
245       Если (Binding->bIsPersistent)
247         Вызывает PersistentActions->AddBinding(*Binding)
249       Иначе
251         Вызывает OwnerNode->AddBinding(*Binding)
255     Если (UCommonActivatableWidget* ActivatableWidget = OwnerNode->GetWidget())
257       Вызывает ActivatableWidget->RegisterInputTreeNode(OwnerNode)
260   Иначе
260     Если (Widget.GetCachedWidget())
263       Объявляет — FPendingWidgetRegistration& PendingRegistration = GetOrCreatePendingRegistration(Widget);
264       Вызывает PendingRegistration.ActionBindings.AddUnique(BindingHandle)
267   Возвращает BindingHandle
270 Возвращает FUIActionBindingHandle()
```

<a id="sym-599529"></a>

## UCommonUIActionRouterBase::RegisterLinkedPreprocessor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 273 · function

```
bool UCommonUIActionRouterBase::RegisterLinkedPreprocessor(const UWidget & Widget,const TSharedRef<IInputProcessor> & InputPreprocessor,int32 DesiredIndex)
```

Возвращает результат RegisterLinkedPreprocessor с аргументами Widget, InputPreprocessor, FInputPreprocessorRegistrationKey{ EInputPreProcessorType::Game, DesiredIndex }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает RegisterLinkedPreprocessor(Widget, InputPreprocessor, FInputPreprocessorRegistrationKey{ EInputPreProcessorType::Game, DesiredIndex })
```

<a id="sym-599530"></a>

## UCommonUIActionRouterBase::RegisterLinkedPreprocessor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 278 · function

```
bool UCommonUIActionRouterBase::RegisterLinkedPreprocessor(const UWidget & Widget,const TSharedRef<IInputProcessor> & InputPreprocessor)
```

AST · строки 278–281

```
280 Возвращает RegisterLinkedPreprocessor(Widget, InputPreprocessor, FInputPreprocessorRegistrationKey())
```

<a id="sym-599531"></a>

## UCommonUIActionRouterBase::RegisterLinkedPreprocessor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 283 · function

```
bool UCommonUIActionRouterBase::RegisterLinkedPreprocessor(const UWidget & Widget,const TSharedRef<IInputProcessor> & InputPreprocessor,const FInputPreprocessorRegistrationKey & RegistrationInfo)
```

AST · строки 283–315

```
285 Если (FActivatableTreeNodePtr OwnerNode = FindOwningNode(Widget))
287   Вызывает OwnerNode->AddInputPreprocessor(InputPreprocessor, RegistrationInfo)
288   Возвращает true
290 Иначе
290   Если (Widget.GetCachedWidget())
293     Объявляет — FPendingWidgetRegistration& PendingRegistration = GetOrCreatePendingRegistration(Widget);
295     Объявляет — bool bAlreadyExists = false;
296     Перебор — for (FInputPreprocessorRegistration& Registration : PendingRegistration.InputPreProcessors)
298       Если (Registration.InputProcessor == InputPreprocessor)
300         Записывает в Registration.Info значение RegistrationInfo
301         Записывает в bAlreadyExists значение true
302         Выходит из ближайшего цикла или switch — break;
306     Если (!bAlreadyExists)
308       Вызывает PendingRegistration.InputPreProcessors.Add(FInputPreprocessorRegistration{ RegistrationInfo, InputPreprocessor })
311     Возвращает true
314 Возвращает false
```

<a id="sym-599532"></a>

## UCommonUIActionRouterBase::Initialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 317 · function

```
void UCommonUIActionRouterBase::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 317–346

```
319 Вызывает Super::Initialize(Collection)
320 Объявляет — UCommonInputSubsystem* InputSubsystem = Collection.InitializeDependency<UCommonInputSubsystem>();
322 Вызывает UCommonActivatableWidget::OnRebuilding.AddUObject(this, &UCommonUIActionRouterBase::HandleActivatableWidgetRebuilding)
323 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().AddUObject(this, &UCommonUIActionRouterBase::HandlePostGarbageCollect)
325 Если (FSlateApplication::IsInitialized())
327   Если (ensure(InputSubsystem))
329     Записывает в AnalogCursor значение MakeAnalogCursor()
330     Вызывает PostAnalogCursorCreate()
331     Вызывает AnalogCursor->GetOnVirtualPointerEnabledChanged().AddUObject(this, &UCommonUIActionRouterBase::HandleVirtualPointerEnabled)
333     Если (bCheckGameViewportClientValid && !GEngine->GameViewportClientClass->IsChildOf<UCommonGameViewportClient>())
335       Вызывает UE_LOGF(LogUIActionRouter, Error, "Using CommonUI without a CommonGameViewportClient derived game viewport client. CommonUI Input routing will not function correctly.\n" "To disable this warning set CommonUI.Debug.CheckGameViewportClientValid=0 under [SystemSettings] in your project's DefaultEngine.ini.")
339   Иначе
341     Вызывает UE_LOGF(LogUIActionRouter, Warning, "Input system not initialized before action router!")
344   Вызывает FSlateApplication::Get().OnFocusChanging().AddUObject(this, &UCommonUIActionRouterBase::HandleSlateFocusChanging)
```

<a id="sym-599533"></a>

## UCommonUIActionRouterBase::PostAnalogCursorCreate

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 348 · function

```
void UCommonUIActionRouterBase::PostAnalogCursorCreate()
```

Передаёт управление RegisterAnalogCursorTick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает RegisterAnalogCursorTick()
```

<a id="sym-599534"></a>

## UCommonUIActionRouterBase::RegisterAnalogCursorTick

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 353 · function

```
void UCommonUIActionRouterBase::RegisterAnalogCursorTick()
```

AST · строки 353–365

```
355 Если (GEngine->GameViewportClientClass->IsChildOf<UCommonGameViewportClient>())
357   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(AnalogCursor, UCommonUIInputSettings::Get().GetAnalogCursorSettings().PreprocessorRegistrationInfo)
360 Если (bIsActivatableTreeEnabled)
362   Вызывает FTSTicker::RemoveTicker(TickHandle)
363   Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UCommonUIActionRouterBase::Tick))
```

<a id="sym-599535"></a>

## UCommonUIActionRouterBase::Deinitialize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 367 · function

```
void UCommonUIActionRouterBase::Deinitialize()
```

AST · строки 367–399

```
369 Вызывает Super::Deinitialize()
371 Если (FSlateApplication::IsInitialized())
373   Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
375   Вызывает SlateApplication.OnFocusChanging().RemoveAll(this)
376   Вызывает SlateApplication.UnregisterInputPreProcessor(AnalogCursor)
377   Если (AnalogCursor.IsValid())
379     Вызывает AnalogCursor->GetOnVirtualPointerEnabledChanged().RemoveAll(this)
380     Вызывает AnalogCursor->Deinitialize()
381     Вызывает AnalogCursor.Reset()
384   Ветка препроцессора — #if WITH_EDITOR
385     Объявляет — ULocalPlayer* LocalPlayer = GetLocalPlayer();
386     Объявляет — const bool bCursorUser = IsValid(LocalPlayer) && LocalPlayer->GetSlateUser() == SlateApplication.GetCursorUser();
388     Если (bCursorUser)
391       Вызывает SlateApplication.UsePlatformCursorForCursorUser(true)
396 Вызывает FTSTicker::RemoveTicker(TickHandle)
397 Вызывает SetActiveRoot(nullptr)
398 Вызывает HeldKeys.Empty()
```

<a id="sym-599536"></a>

## UCommonUIActionRouterBase::ShouldCreateSubsystem

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 401 · function

```
bool UCommonUIActionRouterBase::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 401–410

```
403 Объявляет — TArray<UClass*> ChildClasses;
404 Вызывает GetDerivedClasses(GetClass(), ChildClasses, false)
406 Вызывает UE_LOGF(LogUIActionRouter, Display, "Found %i derived classes when attemping to create action router (%ls)", ChildClasses.Num(), *GetClass()->GetName())
409 Возвращает ChildClasses.Num() == 0
```

<a id="sym-599537"></a>

## UCommonUIActionRouterBase::SetIsActivatableTreeEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 412 · function

```
void UCommonUIActionRouterBase::SetIsActivatableTreeEnabled(bool bInIsTreeEnabled)
```

AST · строки 412–423

```
414 Записывает в bIsActivatableTreeEnabled значение bInIsTreeEnabled
415 Если (!bInIsTreeEnabled)
417   Вызывает SetActiveRoot(nullptr)
419 Иначе
421   Вызывает RefreshActionDomainLeafNodeConfig()
```

<a id="sym-599538"></a>

## UCommonUIActionRouterBase::RegisterScrollRecipient

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 425 · function

```
void UCommonUIActionRouterBase::RegisterScrollRecipient(const UWidget & ScrollableWidget,UWidget * OwningNodeWidget)
```

AST · строки 425–442

```
427 Если (OwningNodeWidget)
429   Если (FActivatableTreeNodePtr OwnerNode = FindOwningNode(*OwningNodeWidget))
431     Вызывает OwnerNode->AddScrollRecipient(ScrollableWidget)
434 Иначе
434   Если (FActivatableTreeNodePtr OwnerNode = FindOwningNode(ScrollableWidget))
436     Вызывает OwnerNode->AddScrollRecipient(ScrollableWidget)
438   Иначе
440     Записывает в GetOrCreatePendingRegistration(ScrollableWidget).bIsScrollRecipient значение true
```

<a id="sym-599539"></a>

## UCommonUIActionRouterBase::UnregisterScrollRecipient

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 444 · function

```
void UCommonUIActionRouterBase::UnregisterScrollRecipient(const UWidget & ScrollableWidget,UWidget * OwningNodeWidget)
```

AST · строки 444–461

```
446 Если (OwningNodeWidget)
448   Если (FActivatableTreeNodePtr OwnerNode = FindOwningNode(*OwningNodeWidget))
450     Вызывает OwnerNode->RemoveScrollRecipient(ScrollableWidget)
453 Иначе
453   Если (FActivatableTreeNodePtr OwnerNode = FindOwningNode(ScrollableWidget))
455     Вызывает OwnerNode->RemoveScrollRecipient(ScrollableWidget)
457   Иначе
457     Если (FPendingWidgetRegistration* PendingRegistration = PendingWidgetRegistrations.FindByKey(ScrollableWidget))
459       Записывает в PendingRegistration->bIsScrollRecipient значение false
```

<a id="sym-599540"></a>

## UCommonUIActionRouterBase::GatherActiveAnalogScrollRecipients

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 463 · function

```
TArray<const UWidget * > UCommonUIActionRouterBase::GatherActiveAnalogScrollRecipients() const
```

AST · строки 463–475

```
465 Если (ActiveRootNode)
467   Возвращает ActiveRootNode->GatherScrollRecipients()
469 Иначе
469   Если (FActivatableTreeRootPtr RootNode = FindActiveActionDomainRootNode())
471     Возвращает RootNode->GatherScrollRecipients()
474 Возвращает TArray<const UWidget*>()
```

<a id="sym-599541"></a>

## UCommonUIActionRouterBase::GatherActiveBindings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 477 · function

```
TArray<FUIActionBindingHandle> UCommonUIActionRouterBase::GatherActiveBindings() const
```

AST · строки 477–523

```
479 Объявляет — TArray<FUIActionBindingHandle> BindingHandles = PersistentActions->GetActionBindings();
481 Если (!bIsActivatableTreeEnabled)
484   Возвращает BindingHandles
487 Если (ActiveRootNode)
489   Вызывает ActiveRootNode->AppendAllActiveActions(BindingHandles)
492 Если (const UCommonInputActionDomainTable* ActionDomainTable = GetActionDomainTable())
494   Объявляет — bool bDomainHadActiveRoots = false;
496   Перебор — for (const UCommonInputActionDomain* ActionDomain : ActionDomainTable->ActionDomains)
498     Если (const FActionDomainSortedRootList* SortedRootList = ActionDomainRootNodes.Find(ActionDomain))
500       Перебор — for (const FActivatableTreeRootRef& RootNode : SortedRootList->GetRootList())
502         Если (RootNode->IsReceivingInput() && RootNode->IsWidgetActivated())
504           Вызывает RootNode->AppendAllActiveActions(BindingHandles)
505           Записывает в bDomainHadActiveRoots значение true
507           Если (ActionDomain && ActionDomain->ShouldBreakInnerEventFlow(false))
509             Выходит из ближайшего цикла или switch — break;
515     Если (ActionDomain && ActionDomain->ShouldBreakEventFlow(bDomainHadActiveRoots, false))
517       Выходит из ближайшего цикла или switch — break;
522 Возвращает BindingHandles
```

<a id="sym-599542"></a>

## UCommonUIActionRouterBase::MakeAnalogCursor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 525 · function

```
TSharedRef<FCommonAnalogCursor> UCommonUIActionRouterBase::MakeAnalogCursor() const
```

Возвращает результат FCommonAnalogCursor::CreateAnalogCursor с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–529

```
528 Возвращает FCommonAnalogCursor::CreateAnalogCursor(*this)
```

<a id="sym-599543"></a>

## UCommonUIActionRouterBase::ProcessInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 531 · function

```
ERouteUIInputResult UCommonUIActionRouterBase::ProcessInput(FKey Key,EInputEvent InputEvent) const
```

AST · строки 531–668

```
533 Ветка препроцессора — #if WITH_EDITOR
535   Если (GIsPlayInEditorWorld && InputEvent == IE_Pressed)
538     Объявляет — TSharedPtr<FUICommandInfo> StopCommand = FInputBindingManager::Get().FindCommandInContext("PlayWorld", "StopPlaySession");
539     Если (ensure(StopCommand))
541       Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
542       Объявляет — const FInputChord CheckChord( Key, EModifierKey::FromBools(ModifierKeys.IsControlDown(), ModifierKeys.IsAltDown(), ModifierKeys.IsShiftDown(), ModifierKeys.IsCommandDown()) );
545       Если (StopCommand->HasActiveChord(CheckChord))
547         Возвращает ERouteUIInputResult::Unhandled
554 Если (InputEvent == EInputEvent::IE_Pressed || InputEvent == EInputEvent::IE_Repeat)
556   Вызывает HeldKeys.AddUnique(Key)
558 Иначе
558   Если (InputEvent == EInputEvent::IE_Released)
560     Вызывает HeldKeys.RemoveSwap(Key)
563 Объявляет — const ECommonInputMode ActiveMode = GetActiveInputMode();
564 Объявляет — const int32 OwningUserIndex = GetLocalPlayerIndex();
568 Объявляет — const auto ProcessHoldInputFunc = [ActiveMode, Key, InputEvent, OwningUserIndex](const UCommonUIActionRouterBase& ActionRouter) { EProcessHoldActionResult ProcessHoldResult = ActionRouter.PersistentActions->ProcessHoldInput(ActiveMode, Key, InputEvent, OwningUserIndex); if (ProcessHoldResult == EProcessHoldActionResult::Unhandled && ActionRouter.bIsActivatableTreeEnabled) { if (ActionRouter.ActiveRootNode) { ProcessHoldResult = ActionRouter.ActiveRootNode->ProcessHoldInput(ActiveMode, Key, InputEvent, OwningUserIndex); } if (ProcessHoldResult == EProcessHoldActionResult::Unhandled) { ProcessHoldResult = ActionRouter.ProcessHoldInputOnActionDomains(ActiveMode, Key, InputEvent, OwningUserIndex); } } return ProcessHoldResult; };
588 Объявляет — const auto ProcessNormalInputFunc = [Key, ActiveMode, OwningUserIndex](const UCommonUIActionRouterBase& ActionRouter, EInputEvent Event) { bool bHandled = ActionRouter.PersistentActions->ProcessNormalInput(ActiveMode, Key, Event, OwningUserIndex); if (!bHandled && ActionRouter.bIsActivatableTreeEnabled) { if (ActionRouter.ActiveRootNode) { bHandled = ActionRouter.ActiveRootNode->ProcessNormalInput(ActiveMode, Key, Event, OwningUserIndex); } if (!bHandled) { bHandled = ActionRouter.ProcessInputOnActionDomains(ActiveMode, Key, Event, OwningUserIndex); } } return bHandled; };
608 Объявляет — const auto ProcessInputOnActionRouter = [&ProcessHoldInputFunc, &ProcessNormalInputFunc, &Key, InputEvent](const UCommonUIActionRouterBase& ActionRouter) { EProcessHoldActionResult ProcessHoldResult = ProcessHoldInputFunc(ActionRouter); if (ProcessHoldResult == EProcessHoldActionResult::Handled) { return true; } if (ProcessHoldResult == EProcessHoldActionResult::GeneratePress) { // A hold action was in progress but quickly aborted, so we want to generate a press action now for any normal bindings that are interested if (!ProcessNormalInputFunc(ActionRouter, IE_Pressed)) { if (Key == EKeys::Virtual_Gamepad_Accept.GetVirtualKey() && ActionRouter.AnalogCursor.IsValid()) { // If Virtual_Accept is bound to a Hold action, the Pressed event for it will not trigger a simulated click // but when a hold action is canceled fast enough, we want to trigger any "normal" actions bound to the same key // so we give the analog cursor a chance to trigger the simulated click here // This allows users to bind Hold actions to Virtual_Accept while still triggering focused button widgets with quick virtual_accept presses ActionRouter.AnalogCursor->OnVirtualAcceptHoldCanceled(); } } } // Even if no widget cares about this input, we don't want to let anything through to the actual game while we're in menu mode return ProcessNormalInputFunc(ActionRouter, InputEvent); };
636 Объявляет — bool bHandledInput = ProcessInputOnActionRouter(*this);
637 Если (bSupportMultiUserInput && !bHandledInput)
639   Объявляет — const ULocalPlayer* LocalPlayer = GetLocalPlayerChecked();
640   Если (const UGameInstance* GameInstance = LocalPlayer->GetGameInstance())
642     Перебор — for (const ULocalPlayer* OtherPlayer : GameInstance->GetLocalPlayers())
644       Если (OtherPlayer == LocalPlayer)
646         Переходит к следующей итерации — continue;
650       Если (const UCommonUIActionRouterBase* OtherActionRouter = ULocalPlayer::GetSubsystem<UCommonUIActionRouterBase>(OtherPlayer))
652         Если (ProcessInputOnActionRouter(*OtherActionRouter))
654           Записывает в bHandledInput значение true
655           Выходит из ближайшего цикла или switch — break;
662 Если (bHandledInput)
664   Возвращает ERouteUIInputResult::Handled
667 Возвращает CanProcessNormalGameInput() ? ERouteUIInputResult::Unhandled : ERouteUIInputResult::BlockGameInput
```

<a id="sym-599544"></a>

## UCommonUIActionRouterBase::ProcessInput::__anonf277be300202

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 569 · function

```
UCommonUIActionRouterBase::ProcessInput::__anonf277be300202(const UCommonUIActionRouterBase& ActionRouter)
```

Лямбда AST · строки 569–586

```
568 Захват лямбды — [ActiveMode, Key, InputEvent, OwningUserIndex]
570 Объявляет — EProcessHoldActionResult ProcessHoldResult = ActionRouter.PersistentActions->ProcessHoldInput(ActiveMode, Key, InputEvent, OwningUserIndex);
572 Если (ProcessHoldResult == EProcessHoldActionResult::Unhandled && ActionRouter.bIsActivatableTreeEnabled)
574   Если (ActionRouter.ActiveRootNode)
576     Записывает в ProcessHoldResult значение ActionRouter.ActiveRootNode->ProcessHoldInput(ActiveMode, Key, InputEvent, OwningUserIndex)
579   Если (ProcessHoldResult == EProcessHoldActionResult::Unhandled)
581     Записывает в ProcessHoldResult значение ActionRouter.ProcessHoldInputOnActionDomains(ActiveMode, Key, InputEvent, OwningUserIndex)
585 Возвращает ProcessHoldResult
```

<a id="sym-599545"></a>

## UCommonUIActionRouterBase::ProcessInput::__anonf277be300302

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 589 · function

```
UCommonUIActionRouterBase::ProcessInput::__anonf277be300302(const UCommonUIActionRouterBase& ActionRouter, EInputEvent Event)
```

Лямбда AST · строки 589–606

```
588 Захват лямбды — [Key, ActiveMode, OwningUserIndex]
590 Объявляет — bool bHandled = ActionRouter.PersistentActions->ProcessNormalInput(ActiveMode, Key, Event, OwningUserIndex);
592 Если (!bHandled && ActionRouter.bIsActivatableTreeEnabled)
594   Если (ActionRouter.ActiveRootNode)
596     Записывает в bHandled значение ActionRouter.ActiveRootNode->ProcessNormalInput(ActiveMode, Key, Event, OwningUserIndex)
599   Если (!bHandled)
601     Записывает в bHandled значение ActionRouter.ProcessInputOnActionDomains(ActiveMode, Key, Event, OwningUserIndex)
605 Возвращает bHandled
```

<a id="sym-599546"></a>

## UCommonUIActionRouterBase::ProcessInput::__anonf277be300402

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 609 · function

```
UCommonUIActionRouterBase::ProcessInput::__anonf277be300402(const UCommonUIActionRouterBase& ActionRouter)
```

Лямбда AST · строки 609–634

```
608 Захват лямбды — [&ProcessHoldInputFunc, &ProcessNormalInputFunc, &Key, InputEvent]
610 Объявляет — EProcessHoldActionResult ProcessHoldResult = ProcessHoldInputFunc(ActionRouter);
611 Если (ProcessHoldResult == EProcessHoldActionResult::Handled)
613   Возвращает true
616 Если (ProcessHoldResult == EProcessHoldActionResult::GeneratePress)
619   Если (!ProcessNormalInputFunc(ActionRouter, IE_Pressed))
621     Если (Key == EKeys::Virtual_Gamepad_Accept.GetVirtualKey() && ActionRouter.AnalogCursor.IsValid())
627       Вызывает ActionRouter.AnalogCursor->OnVirtualAcceptHoldCanceled()
633 Возвращает ProcessNormalInputFunc(ActionRouter, InputEvent)
```

<a id="sym-599547"></a>

## UCommonUIActionRouterBase::GetInputSubsystem

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 670 · function

```
UCommonInputSubsystem & UCommonUIActionRouterBase::GetInputSubsystem() const
```

Границы Ctags · строки 670–675

```
672 Объявляет — UCommonInputSubsystem* InputSubsytem = GetLocalPlayerChecked()->GetSubsystem<UCommonInputSubsystem>();
673 Вызывает check(InputSubsytem)
674 Возвращает *InputSubsytem
```

<a id="sym-599548"></a>

## UCommonUIActionRouterBase::FlushInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 677 · function

```
void UCommonUIActionRouterBase::FlushInput()
```

AST · строки 677–731

```
679 Объявляет — const ECommonInputMode ActiveMode = GetActiveInputMode();
680 Объявляет — const int32 OwningUserIndex = GetLocalPlayerIndex();
681 Объявляет — const auto FlushInputOnActionRouter = [ActiveMode, OwningUserIndex](const UCommonUIActionRouterBase& ActionRouter, const FKey& HeldKey) { EProcessHoldActionResult ProcessHoldResult = ActionRouter.PersistentActions->ProcessHoldInput(ActiveMode, HeldKey, IE_Released, OwningUserIndex); if (ActionRouter.bIsActivatableTreeEnabled && ProcessHoldResult == EProcessHoldActionResult::Unhandled) { if (ActionRouter.ActiveRootNode) { ProcessHoldResult = ActionRouter.ActiveRootNode->ProcessHoldInput(ActiveMode, HeldKey, IE_Released, OwningUserIndex); } if (ProcessHoldResult == EProcessHoldActionResult::Unhandled) { ProcessHoldResult = ActionRouter.ProcessHoldInputOnActionDomains(ActiveMode, HeldKey, IE_Released, OwningUserIndex); } } return ProcessHoldResult; };
700 Перебор — for (const FKey& HeldKey : HeldKeys)
702   Объявляет — EProcessHoldActionResult ProcessHoldResult = FlushInputOnActionRouter(*this, HeldKey);
704   Если (bSupportMultiUserInput && ProcessHoldResult == EProcessHoldActionResult::Unhandled)
706     Объявляет — ULocalPlayer* LocalPlayer = GetLocalPlayerChecked();
707     Если (UGameInstance* GameInstance = LocalPlayer->GetGameInstance())
709       Перебор — for (ULocalPlayer* OtherPlayer : GameInstance->GetLocalPlayers())
711         Если (OtherPlayer == LocalPlayer)
713           Переходит к следующей итерации — continue;
717         Если (const UCommonUIActionRouterBase* OtherActionRouter = ULocalPlayer::GetSubsystem<UCommonUIActionRouterBase>(OtherPlayer))
719           Записывает в ProcessHoldResult значение FlushInputOnActionRouter(*OtherActionRouter, HeldKey)
720           Если (ProcessHoldResult != EProcessHoldActionResult::Unhandled)
722             Выходит из ближайшего цикла или switch — break;
730 Вызывает HeldKeys.Empty()
```

<a id="sym-599549"></a>

## UCommonUIActionRouterBase::FlushInput::__anonf277be300502

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 682 · function

```
UCommonUIActionRouterBase::FlushInput::__anonf277be300502(const UCommonUIActionRouterBase& ActionRouter, const FKey& HeldKey)
```

Лямбда AST · строки 682–698

```
681 Захват лямбды — [ActiveMode, OwningUserIndex]
683 Объявляет — EProcessHoldActionResult ProcessHoldResult = ActionRouter.PersistentActions->ProcessHoldInput(ActiveMode, HeldKey, IE_Released, OwningUserIndex);
684 Если (ActionRouter.bIsActivatableTreeEnabled && ProcessHoldResult == EProcessHoldActionResult::Unhandled)
686   Если (ActionRouter.ActiveRootNode)
688     Записывает в ProcessHoldResult значение ActionRouter.ActiveRootNode->ProcessHoldInput(ActiveMode, HeldKey, IE_Released, OwningUserIndex)
691   Если (ProcessHoldResult == EProcessHoldActionResult::Unhandled)
693     Записывает в ProcessHoldResult значение ActionRouter.ProcessHoldInputOnActionDomains(ActiveMode, HeldKey, IE_Released, OwningUserIndex)
697 Возвращает ProcessHoldResult
```

<a id="sym-599550"></a>

## UCommonUIActionRouterBase::IsWidgetInActiveRoot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 733 · function

```
bool UCommonUIActionRouterBase::IsWidgetInActiveRoot(const UCommonActivatableWidget * Widget) const
```

AST · строки 733–756

```
735 Объявляет — FActivatableTreeRootPtr RootNode = ActiveRootNode ? ActiveRootNode : FindActiveActionDomainRootNode();
736 Если (Widget && RootNode)
738   Объявляет — TSharedPtr<SWidget> WidgetWalker = Widget->GetCachedWidget();
739   Цикл с условием — while (WidgetWalker)
741     Если (WidgetWalker->GetMetaData<FCommonActivatableSlateMetaData>().IsValid())
743       Если (UCommonActivatableWidget* CandidateActivatable = Cast<UCommonActivatableWidget>(StaticCastSharedPtr<SObjectWidget>(WidgetWalker)->GetWidgetObject()))
745         Если (CandidateActivatable == RootNode->GetWidget())
747           Возвращает true
751     Записывает в WidgetWalker значение WidgetWalker->GetParentWidget()
755 Возвращает false
```

<a id="sym-599551"></a>

## UCommonUIActionRouterBase::IsWidgetInLeafmostNodeHierarchy

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 758 · function

```
bool UCommonUIActionRouterBase::IsWidgetInLeafmostNodeHierarchy(const UWidget & Widget) const
```

AST · строки 758–767

```
760 Объявляет — FActivatableTreeRootPtr RootNode = ActiveRootNode ? ActiveRootNode : FindActiveActionDomainRootNode();
761 Если (!RootNode)
763   Возвращает false
766 Возвращает RootNode->IsWidgetInLeafmostNodeHierarchy(Widget)
```

<a id="sym-599552"></a>

## UCommonUIActionRouterBase::GetLeafmostActivatableWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 769 · function

```
UCommonActivatableWidget * UCommonUIActionRouterBase::GetLeafmostActivatableWidget() const
```

AST · строки 769–778

```
771 Объявляет — FActivatableTreeRootPtr RootNode = ActiveRootNode ? ActiveRootNode : FindActiveActionDomainRootNode();
772 Если (!RootNode)
774   Возвращает nullptr
777 Возвращает RootNode->GetLeafmostActivatableWidget()
```

<a id="sym-599553"></a>

## UCommonUIActionRouterBase::NotifyUserWidgetConstructed

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 780 · function

```
void UCommonUIActionRouterBase::NotifyUserWidgetConstructed(const UCommonUserWidget & Widget)
```

AST · строки 780–792

```
782 Вызывает check(Widget.GetCachedWidget().IsValid())
784 Если (FActivatableTreeNodePtr OwnerNode = FindOwningNode(Widget))
786   Вызывает RegisterWidgetBindings(OwnerNode, Widget.GetActionBindings())
788 Иначе
788   Если (Widget.GetActionBindings().Num() > 0)
790     Вызывает GetOrCreatePendingRegistration(Widget).ActionBindings.Append(Widget.GetActionBindings())
```

<a id="sym-599554"></a>

## UCommonUIActionRouterBase::NotifyUserWidgetDestructed

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 794 · function

```
void UCommonUIActionRouterBase::NotifyUserWidgetDestructed(const UCommonUserWidget & Widget)
```

AST · строки 794–811

```
796 Объявляет — const int32 PendingRegistrationIdx = PendingWidgetRegistrations.IndexOfByKey(Widget);
797 Если (PendingRegistrationIdx == INDEX_NONE)
801   Вызывает PersistentActions->RemoveBindings(Widget.GetActionBindings())
802   Если (FActivatableTreeNodePtr OwnerNode = FindOwningNode(Widget))
804     Вызывает OwnerNode->RemoveBindings(Widget.GetActionBindings())
807 Иначе
809   Вызывает PendingWidgetRegistrations.RemoveAt(PendingRegistrationIdx)
```

<a id="sym-599555"></a>

## UCommonUIActionRouterBase::AddBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 813 · function

```
void UCommonUIActionRouterBase::AddBinding(FUIActionBindingHandle Handle)
```

AST · строки 813–836

```
815 Если (TSharedPtr<FUIActionBinding> Binding = FUIActionBinding::FindBinding(Handle))
817   Если (const UWidget* BoundWidget = Binding->BoundWidget.Get())
819     Если (FActivatableTreeNodePtr OwnerNode = FindOwningNode(*BoundWidget))
821       Если (Binding->bIsPersistent)
823         Вызывает PersistentActions->AddBinding(*Binding)
825       Иначе
827         Вызывает OwnerNode->AddBinding(*Binding)
830     Иначе
830       Если (BoundWidget->GetCachedWidget())
832         Вызывает GetOrCreatePendingRegistration(*BoundWidget).ActionBindings.AddUnique(Handle)
```

<a id="sym-599556"></a>

## UCommonUIActionRouterBase::RemoveBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 838 · function

```
void UCommonUIActionRouterBase::RemoveBinding(FUIActionBindingHandle Handle)
```

AST · строки 838–851

```
840 Если (TSharedPtr<FUIActionBinding> Binding = FUIActionBinding::FindBinding(Handle))
842   Если (Binding->OwningCollection.IsValid())
844     Вызывает Binding->OwningCollection.Pin()->RemoveBinding(Handle)
846   Иначе
846     Если (FPendingWidgetRegistration* PendingRegistration = PendingWidgetRegistrations.FindByKey(Binding->BoundWidget.Get()))
848       Вызывает PendingRegistration->ActionBindings.Remove(Handle)
```

<a id="sym-599557"></a>

## UCommonUIActionRouterBase::GetLocalPlayerIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 853 · function

```
int32 UCommonUIActionRouterBase::GetLocalPlayerIndex() const
```

AST · строки 853–861

```
855 Объявляет — ULocalPlayer* LocalPlayer = GetLocalPlayerChecked();
856 Если (UGameInstance* GameInstance = LocalPlayer->GetGameInstance())
858   Возвращает GameInstance->GetLocalPlayers().Find(LocalPlayer)
860 Возвращает INDEX_NONE
```

<a id="sym-599558"></a>

## UCommonUIActionRouterBase::ShouldAlwaysShowCursor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 863 · function

```
bool UCommonUIActionRouterBase::ShouldAlwaysShowCursor() const
```

AST · строки 863–874

```
865 Объявляет — bool bUsingMouseForTouch = FSlateApplication::Get().IsFakingTouchEvents();
866 Объявляет — ULocalPlayer& LocalPlayer = *GetLocalPlayerChecked();
867 Если (UGameViewportClient* GameViewportClient = LocalPlayer.ViewportClient)
869   Обновляет bUsingMouseForTouch операцией |= с GameViewportClient->GetUseMouseForTouch()
871 Объявляет — bool bVirtualPointerEnabled = AnalogCursor.IsValid() ? AnalogCursor->IsVirtualPointerEnabled() : false;
873 Возвращает bAlwaysShowCursor || bUsingMouseForTouch || bVirtualPointerEnabled
```

<a id="sym-599559"></a>

## UCommonUIActionRouterBase::GetActiveInputMode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 876 · function

```
ECommonInputMode UCommonUIActionRouterBase::GetActiveInputMode(ECommonInputMode DefaultInputMode) const
```

AST · строки 876–879

```
878 Возвращает ActiveInputConfig.IsSet() ? ActiveInputConfig.GetValue().GetInputMode() : DefaultInputMode
```

<a id="sym-599560"></a>

## UCommonUIActionRouterBase::GetActiveMouseCaptureMode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 881 · function

```
EMouseCaptureMode UCommonUIActionRouterBase::GetActiveMouseCaptureMode(EMouseCaptureMode DefaultMouseCapture) const
```

AST · строки 881–894

```
883 Объявляет — EMouseCaptureMode Mode = ActiveInputConfig.IsSet() ? ActiveInputConfig.GetValue().GetMouseCaptureMode() : DefaultMouseCapture;
885 Объявляет — const bool bVirtualPointerEnabled = AnalogCursor.IsValid() ? AnalogCursor->IsVirtualPointerEnabled() : false;
886 Если (bVirtualPointerEnabled && Mode == EMouseCaptureMode::CapturePermanently)
890   Записывает в Mode значение EMouseCaptureMode::CapturePermanently_IncludingInitialMouseDown
893 Возвращает Mode
```

<a id="sym-599561"></a>

## UCommonUIActionRouterBase::HandleRootWidgetSlateReleased

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 896 · function

```
void UCommonUIActionRouterBase::HandleRootWidgetSlateReleased(TWeakPtr<FActivatableTreeRoot> WeakRoot)
```

AST · строки 896–970

```
898 Если (!WeakRoot.IsValid())
900   Завершает вызов без значения
903 Объявляет — FActivatableTreeRootRef RootNode = WeakRoot.Pin().ToSharedRef();
904 Если (UCommonActivatableWidget* ActivatableWidget = RootNode->GetWidget())
906   Вызывает ActivatableWidget->OnSlateReleased().RemoveAll(this)
909 Если (RootNodes.Contains(RootNode))
913   Если (ActiveRootNode == RootNode)
915     Если (ActiveRootNode->IsWidgetActivated() && ActiveRootNode->GetWidget())
917       Вызывает ActiveRootNode->GetWidget()->DeactivateWidget()
919     Вызывает HandleRootNodeDeactivated(ActiveRootNode)
922   Вызывает RootNodes.RemoveSwap(RootNode)
926   Если (RootNodes.Num() == 0)
929     Если (ActiveInputConfig.IsSet())
931       Если (ULocalPlayer* LocalPlayer = GetLocalPlayer())
933         Если (APlayerController* PC = LocalPlayer->GetPlayerController(GetWorld()))
935           Если (ActiveInputConfig->bIgnoreMoveInput)
937             Вызывает PC->SetIgnoreMoveInput(false)
940           Если (ActiveInputConfig->bIgnoreLookInput)
942             Вызывает PC->SetIgnoreLookInput(false)
946       Вызывает ActiveInputConfig.Reset()
949     Вызывает RefreshActionDomainLeafNodeConfig()
952 Иначе
954   Объявляет — int32 NumRemoved = 0;
955   Перебор — for (TPair<TObjectPtr<UCommonInputActionDomain>, FActionDomainSortedRootList>& Pair : ActionDomainRootNodes)
957     Объявляет — FActionDomainSortedRootList& ActionDomainRootList = Pair.Value;
958     Обновляет NumRemoved операцией += с ActionDomainRootList.Remove(RootNode)
959     Вызывает RootNode->OnLeafmostActiveNodeChanged.Unbind()
960     Вызывает RootNode->SetCanReceiveInput(false)
961     Вызывает RootNode->UpdateLeafNode()
964   Если (NumRemoved <= 0)
966     Объявляет — UCommonActivatableWidget* ActivatableWidget = RootNode->GetWidget();
967     Вызывает ensureAlwaysMsgf(false, TEXT("Root node could not be found during deactivation [%s]"), ActivatableWidget ? *ActivatableWidget->GetName() : TEXT("Unknown"))
```

<a id="sym-599562"></a>

## UCommonUIActionRouterBase::HandleRootNodeActivated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 972 · function

```
void UCommonUIActionRouterBase::HandleRootNodeActivated(TWeakPtr<FActivatableTreeRoot> WeakActivatedRoot)
```

AST · строки 972–1019

```
974 Объявляет — FActivatableTreeRootRef ActivatedRoot = WeakActivatedRoot.Pin().ToSharedRef();
975 Объявляет — UCommonActivatableWidget* NodeWidget = ActivatedRoot->GetWidget();
977 Если (RootNodes.Contains(ActivatedRoot))
979   Если (ActivatedRoot->GetLastPaintLayer() > 0)
981     Объявляет — const int32 CurrentRootLayer = ActiveRootNode ? ActiveRootNode->GetLastPaintLayer() : INDEX_NONE;
982     Если (ActivatedRoot->GetLastPaintLayer() > CurrentRootLayer)
985       Объявляет — const ULocalPlayer* LocalPlayer = GetLocalPlayer();
986       Если (LocalPlayer && LocalPlayer->ViewportClient)
988         Вызывает SetActiveRoot(ActivatedRoot)
993 Иначе
993   Если (UCommonInputActionDomain* WidgetActionDomain = NodeWidget ? NodeWidget->GetCalculatedActionDomain().Get() : nullptr)
995     Объявляет — const FActionDomainSortedRootList* ActionDomainRootList = ActionDomainRootNodes.Find(WidgetActionDomain);
996     Если (ActionDomainRootList && ensure(ActionDomainRootList->Contains(ActivatedRoot)))
998       Вызывает ActivatedRoot->SetCanReceiveInput(true)
999       Вызывает ActivatedRoot->OnLeafmostActiveNodeChanged.BindUObject(this, &UCommonUIActionRouterBase::HandleLeafmostActiveNodeChanged)
1001       Если (!ActiveRootNode.IsValid())
1003         Если (ActivatedRoot->GetLastPaintLayer() > 0)
1005           Если (ActivatedRoot == FindActiveActionDomainRootNode())
1008             Вызывает ActivatedRoot->UpdateLeafNode()
1009             Вызывает OnBoundActionsUpdated().Broadcast()
1012         Иначе
1014           Вызывает ActiveActionDomainRootsPendingPaint.Add(ActivatedRoot)
```

<a id="sym-599563"></a>

## UCommonUIActionRouterBase::HandleRootNodeDeactivated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1021 · function

```
void UCommonUIActionRouterBase::HandleRootNodeDeactivated(TWeakPtr<FActivatableTreeRoot> WeakDeactivatedRoot)
```

AST · строки 1021–1042

```
1023 Объявляет — FActivatableTreeRootPtr DeactivatedRoot = WeakDeactivatedRoot.Pin();
1024 Если (ActiveRootNode.IsValid() && ActiveRootNode == DeactivatedRoot)
1027   Вызывает SetActiveRoot(nullptr)
1031 Если (bIsActivatableTreeEnabled)
1033   Если (bWarnAllWidgetsDeactivated)
1035     Вызывает UE_LOGF(LogUIActionRouter, Warning, "All widgets deactivated. Existing input config set: %ls", ActiveInputConfig.IsSet() ? TEXT("Yes - the current input config is lingering from a deactivated widget.") : TEXT("No."))
1039   Вызывает RefreshActionDomainLeafNodeConfig()
1040   Вызывает OnBoundActionsUpdated().Broadcast()
```

<a id="sym-599564"></a>

## UCommonUIActionRouterBase::HandleLeafmostActiveNodeChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1044 · function

```
void UCommonUIActionRouterBase::HandleLeafmostActiveNodeChanged()
```

AST · строки 1044–1047

```
1046 Вызывает OnBoundActionsUpdated().Broadcast()
```

<a id="sym-599565"></a>

## UCommonUIActionRouterBase::HandleSlateFocusChanging

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1049 · function

```
void UCommonUIActionRouterBase::HandleSlateFocusChanging(const FFocusEvent & FocusEvent,const FWeakWidgetPath & OldFocusedWidgetPath,const TSharedPtr<SWidget> & OldFocusedWidget,const FWidgetPath & NewFocusedWidgetPath,const TSharedPtr<SWidget> & NewFocusedWidget)
```

AST · строки 1049–1059

```
1051 Если (FocusEvent.GetUser() == GetLocalPlayerIndex())
1053   Объявляет — FActivatableTreeRootPtr RootNode = ActiveRootNode ? ActiveRootNode : FindActiveActionDomainRootNode();
1054   Если (RootNode && RootNode->IsParentOfWidget(OldFocusedWidget, FActivatableTreeNode::IncludeSelf))
1056     Вызывает RootNode->RefreshCachedRestorationTarget()
```

<a id="sym-599566"></a>

## UCommonUIActionRouterBase::HandlePostGarbageCollect

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1061 · function

```
void UCommonUIActionRouterBase::HandlePostGarbageCollect()
```

AST · строки 1061–1084

```
1063 Вызывает FUIActionBinding::CleanRegistrations()
1066 Цикл — for (TArray<FActivatableTreeRootRef>::TIterator Iter = RootNodes.CreateIterator(); Iter; ++Iter)
1068   Если (!Iter->Get().IsWidgetValid())
1070     Вызывает Iter.RemoveCurrent()
1074 Перебор — for (TPair<TObjectPtr<UCommonInputActionDomain>, FActionDomainSortedRootList>& Pair : ActionDomainRootNodes)
1076   Цикл — for (TArray<FActivatableTreeRootRef>::TIterator Iter = Pair.Value.GetRootList().CreateIterator(); Iter; ++Iter)
1078     Если (!Iter->Get().IsWidgetValid())
1080       Вызывает Iter.RemoveCurrent()
```

<a id="sym-599567"></a>

## UCommonUIActionRouterBase::HandleVirtualPointerEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1086 · function

```
void UCommonUIActionRouterBase::HandleVirtualPointerEnabled(bool bEnabled)
```

Передаёт управление RefreshUIInputConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1086–1089

```
1088 Вызывает RefreshUIInputConfig()
```

<a id="sym-599568"></a>

## UCommonUIActionRouterBase::GetActionDomainTable

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1091 · function

```
const UCommonInputActionDomainTable * UCommonUIActionRouterBase::GetActionDomainTable() const
```

AST · строки 1091–1095

```
1093 Объявляет — UCommonInputSubsystem* InputSubsytem = GetLocalPlayerChecked()->GetSubsystem<UCommonInputSubsystem>();
1094 Возвращает InputSubsytem ? InputSubsytem->GetActionDomainTable() : nullptr
```

<a id="sym-599569"></a>

## UCommonUIActionRouterBase::ProcessInputOnActionDomains

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1097 · function

```
bool UCommonUIActionRouterBase::ProcessInputOnActionDomains(ECommonInputMode ActiveInputMode,FKey Key,EInputEvent InputEvent,int32 UserIndex) const
```

AST · строки 1097–1143

```
1099 Объявляет — const UCommonInputActionDomainTable* ActionDomainTable = GetActionDomainTable();
1100 Если (!ActionDomainTable)
1102   Возвращает false
1105 Объявляет — bool bInputEventHandledAtLeastOnce = false;
1107 Перебор — for (const UCommonInputActionDomain* ActionDomain : ActionDomainTable->ActionDomains)
1109   Объявляет — const FActionDomainSortedRootList* SortedRootList = ActionDomainRootNodes.Find(ActionDomain);
1110   Если (!SortedRootList)
1113     Переходит к следующей итерации — continue;
1116   Объявляет — bool bInputEventHandledInDomain = false;
1117   Объявляет — bool bDomainHadActiveRoots = false;
1119   Перебор — for (const FActivatableTreeRootRef& RootNode : SortedRootList->GetRootList())
1121     Если (RootNode->IsWidgetActivated())
1123       Объявляет — bool bInputEventHandled = RootNode->ProcessNormalInput(ActiveInputMode, Key, InputEvent, UserIndex);
1124       Обновляет bInputEventHandledInDomain операцией |= с bInputEventHandled
1125       Записывает в bDomainHadActiveRoots значение true
1127       Если (ActionDomain->ShouldBreakInnerEventFlow(bInputEventHandled))
1129         Выходит из ближайшего цикла или switch — break;
1134   Обновляет bInputEventHandledAtLeastOnce операцией |= с bInputEventHandledInDomain
1136   Если (ActionDomain->ShouldBreakEventFlow(bDomainHadActiveRoots, bInputEventHandledInDomain))
1138     Выходит из ближайшего цикла или switch — break;
1142 Возвращает bInputEventHandledAtLeastOnce
```

<a id="sym-599570"></a>

## UCommonUIActionRouterBase::ProcessHoldInputOnActionDomains

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1145 · function

```
EProcessHoldActionResult UCommonUIActionRouterBase::ProcessHoldInputOnActionDomains(ECommonInputMode ActiveInputMode,FKey Key,EInputEvent InputEvent,int32 UserIndex) const
```

AST · строки 1145–1190

```
1147 Объявляет — EProcessHoldActionResult HoldActionResult = EProcessHoldActionResult::Unhandled;
1149 Объявляет — const UCommonInputActionDomainTable* ActionDomainTable = GetActionDomainTable();
1150 Если (!ActionDomainTable)
1152   Возвращает HoldActionResult
1155 Перебор — for (const UCommonInputActionDomain* ActionDomain : ActionDomainTable->ActionDomains)
1157   Объявляет — const FActionDomainSortedRootList* SortedRootList = ActionDomainRootNodes.Find(ActionDomain);
1158   Если (!SortedRootList)
1161     Переходит к следующей итерации — continue;
1164   Объявляет — bool bInputEventHandledInDomain = false;
1165   Объявляет — bool bDomainHadActiveRoots = false;
1167   Перебор — for (const FActivatableTreeRootRef& RootNode : SortedRootList->GetRootList())
1169     Если (RootNode->IsReceivingInput() && HoldActionResult == EProcessHoldActionResult::Unhandled)
1171       Записывает в HoldActionResult значение RootNode->ProcessHoldInput(ActiveInputMode, Key, InputEvent, UserIndex)
1172       Обновляет bInputEventHandledInDomain операцией |= с HoldActionResult == EProcessHoldActionResult::Handled
1173       Записывает в bDomainHadActiveRoots значение true
1175       Если (ActionDomain->ShouldBreakInnerEventFlow(HoldActionResult == EProcessHoldActionResult::Handled))
1177         Выходит из ближайшего цикла или switch — break;
1183   Если (ActionDomain->ShouldBreakEventFlow(bDomainHadActiveRoots, bInputEventHandledInDomain))
1185     Выходит из ближайшего цикла или switch — break;
1189 Возвращает HoldActionResult
```

<a id="sym-599571"></a>

## UCommonUIActionRouterBase::GetGameplayTagsForInputMode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1192 · function

```
FGameplayTagContainer UCommonUIActionRouterBase::GetGameplayTagsForInputMode(const ECommonInputMode Mode) const
```

AST · строки 1192–1213

```
1194 Объявляет — FGameplayTagContainer Tags;
1196 Выбор ветви — switch (Mode)
1198   Ветка ECommonInputMode::Game
1199     Вызывает Tags.AddTag(TAG_InputModeGame)
1200     Выходит из ближайшего цикла или switch — break;
1202   Ветка ECommonInputMode::Menu
1203     Вызывает Tags.AddTag(TAG_InputModeMenu)
1204     Выходит из ближайшего цикла или switch — break;
1206   Ветка ECommonInputMode::All
1207     Вызывает Tags.AddTag(TAG_InputModeGame)
1208     Вызывает Tags.AddTag(TAG_InputModeMenu)
1209     Выходит из ближайшего цикла или switch — break;
1212 Возвращает Tags
```

<a id="sym-599572"></a>

## UCommonUIActionRouterBase::DebugDumpActionDomainRootNodes

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1215 · function

```
void UCommonUIActionRouterBase::DebugDumpActionDomainRootNodes(int32 UserIndex,int32 ControllerId,bool bIncludeActions,bool bIncludeChildren,bool bIncludeInactive) const
```

AST · строки 1215–1235

```
1217 Объявляет — FString ActionDomainsOutputStr;
1218 Вызывает ActionDomainsOutputStr.Append(TEXT("******** Start Debugging ActionDomainRootNodes ********\n"))
1219 Перебор — for (const TPair<TObjectPtr<UCommonInputActionDomain>, FActionDomainSortedRootList>& Pair : ActionDomainRootNodes)
1221   Вызывает ActionDomainsOutputStr.Append(TEXT("\n****** Dumping ActionDomainRootNodes for ActionDomain: "))
1222   Вызывает ActionDomainsOutputStr.Append(GetNameSafe(Pair.Key) + TEXT(" ******\n"))
1223   Если (Pair.Value.GetRootList().Num() > 0)
1225     Вызывает Pair.Value.DebugDumpRootList(ActionDomainsOutputStr, bIncludeActions, bIncludeChildren, bIncludeInactive)
1226     Вызывает ActionDomainsOutputStr.Append(TEXT("\n\n"))
1228   Иначе
1230     Вызывает ActionDomainsOutputStr.Append(TEXT("-No root nodes found\n"))
1233 Вызывает ActionDomainsOutputStr.Append(TEXT("\n******** End Debugging ActionDomainRootNodes ********\n"))
1234 Вызывает UE_LOGF(LogUIActionRouter, Display, "Dumping ActionDomainRootNodes for LocalPlayer [User %d, ControllerId %d]:\n%ls\n", UserIndex, ControllerId, *ActionDomainsOutputStr)
```

<a id="sym-599573"></a>

## UCommonUIActionRouterBase::ProcessRebuiltWidgets

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1237 · function

```
void UCommonUIActionRouterBase::ProcessRebuiltWidgets()
```

AST · строки 1237–1241

```
1239 Вызывает RefreshRootNodes()
1240 Вызывает RefreshBoundActions()
```

<a id="sym-599574"></a>

## UCommonUIActionRouterBase::RefreshRootNodes

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1243 · function

```
void UCommonUIActionRouterBase::RefreshRootNodes()
```

AST · строки 1243–1317

```
1246 Объявляет — TArray<UCommonActivatableWidget*> RootCandidates;
1247 Объявляет — TMap<UCommonActivatableWidget*, TArray<UCommonActivatableWidget*>> WidgetsByDirectParent;
1248 Перебор — for (TWeakObjectPtr<UCommonActivatableWidget> RebuiltWidget : RebuiltWidgetsPendingNodeAssignment)
1250   Если (RebuiltWidget.IsValid() && RebuiltWidget->GetCachedWidget())
1252     Если (UCommonActivatableWidget* ActivatableParent = !RebuiltWidget->IsModal() ? ::FindOwningActivatable(*RebuiltWidget) : nullptr)
1254       Вызывает WidgetsByDirectParent.FindOrAdd(ActivatableParent).Add(RebuiltWidget.Get())
1256     Иначе
1259       Вызывает RootCandidates.Add(RebuiltWidget.Get())
1263 Вызывает RebuiltWidgetsPendingNodeAssignment.Reset()
1266 Перебор — for (UCommonActivatableWidget* RootWidget : RootCandidates)
1268   Объявляет — FActivatableTreeRootRef RootNode = FActivatableTreeRoot::Create(*this, *RootWidget);
1270   Объявляет — TWeakPtr<FActivatableTreeRoot> WeakRoot(RootNode);
1271   Вызывает RootNode->OnActivated.BindUObject(this, &UCommonUIActionRouterBase::HandleRootNodeActivated, WeakRoot)
1272   Вызывает RootNode->OnDeactivated.BindUObject(this, &UCommonUIActionRouterBase::HandleRootNodeDeactivated, WeakRoot)
1273   Вызывает RootWidget->OnSlateReleased().AddUObject(this, &UCommonUIActionRouterBase::HandleRootWidgetSlateReleased, WeakRoot)
1275   Объявляет — UCommonInputActionDomain* ActionDomain = RootWidget->GetCalculatedActionDomain();
1276   Если (ActionDomain)
1278     Вызывает ActionDomainRootNodes.FindOrAdd(ActionDomain).Add(RootNode)
1280   Иначе
1282     Вызывает RootNodes.Add(RootNode)
1285   Вызывает AssembleTreeRecursive(RootNode, WidgetsByDirectParent)
1287   Если (RootWidget->IsActivated())
1290     Вызывает HandleRootNodeActivated(WeakRoot)
1295 Объявляет — int32 NumWidgetsLeft = INDEX_NONE;
1296 Цикл с условием — while (WidgetsByDirectParent.Num() > 0 && NumWidgetsLeft != WidgetsByDirectParent.Num())
1299   Записывает в NumWidgetsLeft значение WidgetsByDirectParent.Num()
1303   Перебор — for (const TPair<UCommonActivatableWidget*, TArray<UCommonActivatableWidget*>>& ParentChildrenPair : WidgetsByDirectParent)
1305     Если (FActivatableTreeNodePtr ExistingNode = FindNode(ParentChildrenPair.Key))
1307       Вызывает AssembleTreeRecursive(ExistingNode.ToSharedRef(), WidgetsByDirectParent)
1308       Выходит из ближайшего цикла или switch — break;
1313 Если (WidgetsByDirectParent.Num() > 0)
1315   Вызывает ensureAlwaysMsgf(false, TEXT("Somehow we rebuilt a widget that is owned by an activatable, but no node exists for that activatable. This *should* be completely impossible."))
```

<a id="sym-599575"></a>

## UCommonUIActionRouterBase::RefreshBoundActions

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1319 · function

```
void UCommonUIActionRouterBase::RefreshBoundActions()
```

AST · строки 1319–1351

```
1322 Перебор — for (const FPendingWidgetRegistration& PendingRegistration : PendingWidgetRegistrations)
1324   Объявляет — const UWidget* Widget = PendingRegistration.Widget.Get();
1325   Если (Widget && Widget->GetCachedWidget().IsValid())
1327     Объявляет — FActivatableTreeNodePtr OwnerNode = FindOwningNode(*Widget);
1328     Вызывает RegisterWidgetBindings(OwnerNode, PendingRegistration.ActionBindings)
1330     Если (UCommonActivatableWidget* OwnerWidget = OwnerNode ? OwnerNode->GetWidget() : nullptr)
1332       Вызывает OwnerWidget->RegisterInputTreeNode(OwnerNode)
1335     Если ((PendingRegistration.bIsScrollRecipient || PendingRegistration.InputPreProcessors.Num() > 0) && ensureMsgf(OwnerNode, TEXT("Widget [%s] does not have a parent activatable widget at any level - cannot register preprocessors or as a scroll recipient"), *Widget->GetName()))
1337       Если (PendingRegistration.bIsScrollRecipient)
1339         Вызывает OwnerNode->AddScrollRecipient(*Widget)
1342       Перебор — for (const auto& PreprocessorInfo : PendingRegistration.InputPreProcessors)
1344         Вызывает OwnerNode->AddInputPreprocessor(PreprocessorInfo.InputProcessor.ToSharedRef(), PreprocessorInfo.Info)
1350 Вызывает PendingWidgetRegistrations.Reset()
```

<a id="sym-599576"></a>

## UCommonUIActionRouterBase::AssembleTreeRecursive

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1353 · function

```
void UCommonUIActionRouterBase::AssembleTreeRecursive(const FActivatableTreeNodeRef & CurNode,TMap<UCommonActivatableWidget *,TArray<UCommonActivatableWidget * >> & WidgetsByDirectParent)
```

AST · строки 1353–1364

```
1355 Объявляет — TArray<UCommonActivatableWidget*> Children;
1356 Если (WidgetsByDirectParent.RemoveAndCopyValue(CurNode->GetWidget(), Children))
1358   Перебор — for (UCommonActivatableWidget* ActivatableWidget : Children)
1360     Объявляет — FActivatableTreeNodeRef NewNode = CurNode->AddChildNode(*ActivatableWidget);
1361     Вызывает AssembleTreeRecursive(NewNode, WidgetsByDirectParent)
```

<a id="sym-599577"></a>

## UCommonUIActionRouterBase::Tick

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1366 · function

```
bool UCommonUIActionRouterBase::Tick(float DeltaTime)
```

AST · строки 1366–1481

```
1368 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UCommonUIActionRouter_Tick)
1371 Перебор — for (TPair<TObjectPtr<UCommonInputActionDomain>, FActionDomainSortedRootList>& Pair : ActionDomainRootNodes)
1373   Вызывает Pair.Value.Sort()
1376 Если (PendingWidgetRegistrations.Num() > 0 || RebuiltWidgetsPendingNodeAssignment.Num() > 0)
1378   Вызывает ProcessRebuiltWidgets()
1381 Если (bIsActivatableTreeEnabled)
1383   Объявляет — int32 HighestPaintLayer = ActiveRootNode ? ActiveRootNode->GetLastPaintLayer() : INDEX_NONE;
1384   Объявляет — FActivatableTreeRootPtr NewActiveRoot = ActiveRootNode;
1385   Перебор — for (const FActivatableTreeRootRef& Root : RootNodes)
1387     Если (Root->IsWidgetActivated())
1389       Объявляет — int32 CurrentRootLayer = Root->GetLastPaintLayer();
1390       Если (CurrentRootLayer > HighestPaintLayer)
1392         Записывает в HighestPaintLayer значение CurrentRootLayer
1393         Записывает в NewActiveRoot значение Root
1398   Если (NewActiveRoot != ActiveRootNode)
1400     Вызывает SetActiveRoot(NewActiveRoot)
1406   Объявляет — TSet<TWeakPtr<FActivatableTreeRoot>> ActiveActionDomainRootsPendingPaintCopy = MoveTemp(ActiveActionDomainRootsPendingPaint);
1407   Цикл — for (auto It = ActiveActionDomainRootsPendingPaintCopy.CreateIterator(); It; ++It)
1409     Если (FActivatableTreeRootPtr ActiveRoot = It->Pin())
1411       Если (ActiveRoot->GetLastPaintLayer() > 0)
1413         Вызывает It.RemoveCurrent()
1415         Если (!ActiveRootNode.IsValid() && ActiveRoot == FindActiveActionDomainRootNode())
1417           Вызывает ActiveRoot->UpdateLeafNode()
1418           Вызывает OnBoundActionsUpdated().Broadcast()
1422     Иначе
1424       Вызывает It.RemoveCurrent()
1428   Вызывает ActiveActionDomainRootsPendingPaint.Append(ActiveActionDomainRootsPendingPaintCopy)
1431 Объявляет — const ECommonInputMode ActiveMode = GetActiveInputMode();
1432 Объявляет — const int32 OwningUserIndex = GetLocalPlayerIndex();
1433 Объявляет — const auto TickInputOnActionRouter = [ActiveMode, OwningUserIndex](const UCommonUIActionRouterBase& ActionRouter, const FKey& HeldKey) { EProcessHoldActionResult ProcessHoldResult = ActionRouter.PersistentActions->ProcessHoldInput(ActiveMode, HeldKey, IE_Repeat, OwningUserIndex); if (ActionRouter.bIsActivatableTreeEnabled && ProcessHoldResult == EProcessHoldActionResult::Unhandled) { if (ActionRouter.ActiveRootNode) { ProcessHoldResult = ActionRouter.ActiveRootNode->ProcessHoldInput(ActiveMode, HeldKey, IE_Repeat, OwningUserIndex); } if (ProcessHoldResult == EProcessHoldActionResult::Unhandled) { ProcessHoldResult = ActionRouter.ProcessHoldInputOnActionDomains(ActiveMode, HeldKey, IE_Repeat, OwningUserIndex); } } return ProcessHoldResult; };
1451 Перебор — for (const FKey& HeldKey : HeldKeys)
1453   Объявляет — EProcessHoldActionResult ProcessHoldResult = TickInputOnActionRouter(*this, HeldKey);
1454   Если (bSupportMultiUserInput && ProcessHoldResult == EProcessHoldActionResult::Unhandled)
1456     Объявляет — ULocalPlayer* LocalPlayer = GetLocalPlayerChecked();
1457     Если (UGameInstance* GameInstance = LocalPlayer->GetGameInstance())
1459       Перебор — for (ULocalPlayer* OtherPlayer : GameInstance->GetLocalPlayers())
1461         Если (OtherPlayer == LocalPlayer)
1463           Переходит к следующей итерации — continue;
1467         Если (const UCommonUIActionRouterBase* OtherActionRouter = ULocalPlayer::GetSubsystem<UCommonUIActionRouterBase>(OtherPlayer))
1469           Записывает в ProcessHoldResult значение TickInputOnActionRouter(*OtherActionRouter, HeldKey)
1470           Если (ProcessHoldResult != EProcessHoldActionResult::Unhandled)
1472             Выходит из ближайшего цикла или switch — break;
1480 Возвращает true
```

<a id="sym-599578"></a>

## UCommonUIActionRouterBase::Tick::__anonf277be300602

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1434 · function

```
UCommonUIActionRouterBase::Tick::__anonf277be300602(const UCommonUIActionRouterBase& ActionRouter, const FKey& HeldKey)
```

Лямбда AST · строки 1434–1449

```
1433 Захват лямбды — [ActiveMode, OwningUserIndex]
1435 Объявляет — EProcessHoldActionResult ProcessHoldResult = ActionRouter.PersistentActions->ProcessHoldInput(ActiveMode, HeldKey, IE_Repeat, OwningUserIndex);
1436 Если (ActionRouter.bIsActivatableTreeEnabled && ProcessHoldResult == EProcessHoldActionResult::Unhandled)
1438   Если (ActionRouter.ActiveRootNode)
1440     Записывает в ProcessHoldResult значение ActionRouter.ActiveRootNode->ProcessHoldInput(ActiveMode, HeldKey, IE_Repeat, OwningUserIndex)
1443   Если (ProcessHoldResult == EProcessHoldActionResult::Unhandled)
1445     Записывает в ProcessHoldResult значение ActionRouter.ProcessHoldInputOnActionDomains(ActiveMode, HeldKey, IE_Repeat, OwningUserIndex)
1448 Возвращает ProcessHoldResult
```

<a id="sym-599579"></a>

## UCommonUIActionRouterBase::OnShowDebugInfo

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1483 · function

```
void UCommonUIActionRouterBase::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

AST · строки 1483–1525

```
1485 Объявляет — static const FName NAME_ActionRouter("ActionRouter");
1486 Если (!Canvas || !HUD->ShouldDisplayDebug(NAME_ActionRouter))
1488   Завершает вызов без значения
1490 Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
1491 Вызывает DisplayDebugManager.SetFont(GEngine->GetSmallFont())
1494 Объявляет — static UEnum* InputModeEnum = StaticEnum<ECommonInputMode>();
1495 Объявляет — static UEnum* MouseCaptureModeEnum = StaticEnum<EMouseCaptureMode>();
1496 Объявляет — static UEnum* InputTypeEnum = StaticEnum<ECommonInputType>();
1498 Вызывает check(InputModeEnum)
1499 Вызывает check(MouseCaptureModeEnum)
1500 Вызывает check(InputTypeEnum)
1502 Объявляет — const UCommonInputSubsystem& InputSystem = GetInputSubsystem();
1503 Объявляет — ECommonInputType CurrentInputType = InputSystem.GetCurrentInputType();
1505 Объявляет — ULocalPlayer* LocalPlayer = GetLocalPlayerChecked();
1506 Объявляет — int32 ControllerId = LocalPlayer->GetControllerId();
1508 Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
1509 Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Action Router - Player [%d]: Input Type[%s]"), ControllerId, *InputTypeEnum->GetNameStringByValue((int64)CurrentInputType)))
1510 Если (ActiveInputConfig.IsSet())
1512   Объявляет — FString InputModeStr = InputModeEnum->GetNameStringByValue((int64)ActiveInputConfig->GetInputMode());
1513   Объявляет — FString MouseCaptureStr = MouseCaptureModeEnum->GetNameStringByValue((int64)ActiveInputConfig->GetMouseCaptureMode());
1515   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("    Input Mode [%s] Mouse Capture [%s]"), *InputModeStr, *MouseCaptureStr))
1517 Иначе
1519   Вызывает DisplayDebugManager.SetDrawColor(FColor::Red)
1520   Вызывает DisplayDebugManager.DrawString(FString(TEXT("    No Input Config")))
1523 Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
1524 Вызывает DisplayDebugManager.DrawString(PersistentActions->DumpActionBindings())
```

<a id="sym-599580"></a>

## UCommonUIActionRouterBase::PopulateAutoCompleteEntries

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1527 · function

```
void UCommonUIActionRouterBase::PopulateAutoCompleteEntries(TArray<FAutoCompleteCommand> & AutoCompleteList)
```

AST · строки 1527–1538

```
1529 Объявляет — const UConsoleSettings* ConsoleSettings = GetDefault<UConsoleSettings>();
1531 Вызывает AutoCompleteList.AddDefaulted()
1533 Объявляет — FAutoCompleteCommand& AutoCompleteCommand = AutoCompleteList.Last();
1535 Записывает в AutoCompleteCommand.Command значение TEXT("showdebug ActionRouter")
1536 Записывает в AutoCompleteCommand.Desc значение TEXT("Toggles display of Action Router")
1537 Записывает в AutoCompleteCommand.Color значение ConsoleSettings->AutoCompleteCommandColor
```

<a id="sym-599581"></a>

## UCommonUIActionRouterBase::CanProcessNormalGameInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1540 · function

```
bool UCommonUIActionRouterBase::CanProcessNormalGameInput() const
```

AST · строки 1540–1554

```
1542 Если (GetActiveInputMode() == ECommonInputMode::Menu)
1547   Объявляет — const ULocalPlayer& LocalPlayer = *GetLocalPlayerChecked();
1548   Если (TSharedPtr<FSlateUser> SlateUser = FSlateApplication::Get().GetUser(GetLocalPlayerIndex()))
1550     Возвращает LocalPlayer.ViewportClient && SlateUser->DoesWidgetHaveCursorCapture(LocalPlayer.ViewportClient->GetGameViewportWidget())
1553 Возвращает true
```

<a id="sym-599582"></a>

## UCommonUIActionRouterBase::IsPendingTreeChange

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1556 · function

```
bool UCommonUIActionRouterBase::IsPendingTreeChange() const
```

AST · строки 1556–1559

```
1558 Возвращает RebuiltWidgetsPendingNodeAssignment.Num() > 0
```

<a id="sym-599583"></a>

## UCommonUIActionRouterBase::RegisterWidgetBindings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1561 · function

```
void UCommonUIActionRouterBase::RegisterWidgetBindings(const FActivatableTreeNodePtr & TreeNode,const TArray<FUIActionBindingHandle> & BindingHandles)
```

AST · строки 1561–1580

```
1563 Перебор — for (FUIActionBindingHandle Handle : BindingHandles)
1565   Если (TSharedPtr<FUIActionBinding> Binding = FUIActionBinding::FindBinding(Handle))
1567     Если (Binding->bIsPersistent)
1569       Вызывает PersistentActions->AddBinding(*Binding)
1571     Иначе
1571       Если (ensureMsgf(TreeNode, TEXT("Widget [%s] does not have a parent activatable widget at any level - cannot register standard binding to action [%s]. UserWidget parent(s): %s"), *Binding->BoundWidget->GetName(), *Binding->ActionName.ToString(), *CommonUIUtils::PrintAllOwningUserWidgets(Binding->BoundWidget.Get())))
1576         Вызывает TreeNode->AddBinding(*Binding)
```

<a id="sym-599584"></a>

## UCommonUIActionRouterBase::RefreshActiveRootFocusRestorationTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1582 · function

```
void UCommonUIActionRouterBase::RefreshActiveRootFocusRestorationTarget() const
```

AST · строки 1582–1589

```
1584 Объявляет — FActivatableTreeRootPtr RootNode = ActiveRootNode ? ActiveRootNode : FindActiveActionDomainRootNode();
1585 Если (RootNode)
1587   Вызывает RootNode->RefreshCachedRestorationTarget()
```

<a id="sym-599585"></a>

## UCommonUIActionRouterBase::RefreshActiveRootFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1591 · function

```
void UCommonUIActionRouterBase::RefreshActiveRootFocus()
```

AST · строки 1591–1598

```
1593 Объявляет — FActivatableTreeRootPtr RootNode = ActiveRootNode ? ActiveRootNode : FindActiveActionDomainRootNode();
1594 Если (RootNode)
1596   Вызывает RootNode->FocusLeafmostNode()
```

<a id="sym-599586"></a>

## UCommonUIActionRouterBase::RefreshUIInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1600 · function

```
void UCommonUIActionRouterBase::RefreshUIInputConfig()
```

AST · строки 1600–1606

```
1602 Если (ActiveInputConfig.IsSet())
1604   Вызывает ApplyUIInputConfig(ActiveInputConfig.GetValue(), /*bForceRefresh*/ true)
```

<a id="sym-599587"></a>

## UCommonUIActionRouterBase::GetActiveRoot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1608 · function

```
TWeakPtr<FActivatableTreeRoot> UCommonUIActionRouterBase::GetActiveRoot() const
```

AST · строки 1608–1611

```
1610 Возвращает ActiveRootNode
```

<a id="sym-599588"></a>

## UCommonUIActionRouterBase::SetActiveRoot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1613 · function

```
void UCommonUIActionRouterBase::SetActiveRoot(FActivatableTreeRootPtr NewActiveRoot)
```

AST · строки 1613–1646

```
1615 Если (ActiveRootNode)
1617   Вызывает ActiveRootNode->OnLeafmostActiveNodeChanged.Unbind()
1618   Вызывает ActiveRootNode->SetCanReceiveInput(false)
1619   Вызывает ActiveRootNode->UpdateLeafNode()
1622 Если (bForceResetActiveRoot || !bIsActivatableTreeEnabled)
1625   Записывает в bForceResetActiveRoot значение false
1626   Вызывает ActiveRootNode.Reset()
1628   Если (bForceResetActiveRoot || bResetUIInputConfigOnActivatableTreeDeactivation)
1631     Вызывает SetActiveUIInputConfig(FUIInputConfig(ECommonInputMode::All, EMouseCaptureMode::NoCapture))
1634 Иначе
1636   Записывает в ActiveRootNode значение NewActiveRoot
1637   Если (NewActiveRoot)
1639     Вызывает NewActiveRoot->SetCanReceiveInput(true)
1640     Вызывает NewActiveRoot->UpdateLeafNode()
1641     Вызывает NewActiveRoot->OnLeafmostActiveNodeChanged.BindUObject(this, &UCommonUIActionRouterBase::HandleLeafmostActiveNodeChanged)
1645 Вызывает OnBoundActionsUpdated().Broadcast()
```

<a id="sym-599589"></a>

## UCommonUIActionRouterBase::SetForceResetActiveRoot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1648 · function

```
void UCommonUIActionRouterBase::SetForceResetActiveRoot(bool bInForceResetActiveRoot)
```

Выполняет присваивание bForceResetActiveRoot из bInForceResetActiveRoot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1648–1651

```
1650 Записывает в bForceResetActiveRoot значение bInForceResetActiveRoot
```

<a id="sym-599590"></a>

## UCommonUIActionRouterBase::UpdateLeafNodeAndConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1653 · function

```
void UCommonUIActionRouterBase::UpdateLeafNodeAndConfig(FActivatableTreeRootPtr DesiredRoot,FActivatableTreeNodePtr DesiredLeafNode)
```

AST · строки 1653–1670

```
1655 Если (DesiredRoot.IsValid())
1657   Если (DesiredRoot == ActiveRootNode)
1660     Если (!DesiredRoot->UpdateLeafmostActiveNode(DesiredLeafNode))
1662       Вызывает UE_LOGF(LogUIActionRouter, Warning, "LeafmostActiveNode not updated.")
1665   Иначе
1667     Вызывает RefreshActionDomainLeafNodeConfig()
```

<a id="sym-599591"></a>

## UCommonUIActionRouterBase::FlushPressedKeys

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1672 · function

```
void UCommonUIActionRouterBase::FlushPressedKeys() const
```

AST · строки 1672–1679

```
1674 Объявляет — ULocalPlayer& LocalPlayer = *GetLocalPlayerChecked();
1675 Если (APlayerController* PC = LocalPlayer.GetPlayerController(GetWorld()))
1677   Вызывает PC->FlushPressedKeys()
```

<a id="sym-599592"></a>

## UCommonUIActionRouterBase::GetOrCreatePendingRegistration

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1681 · function

```
UCommonUIActionRouterBase::FPendingWidgetRegistration & UCommonUIActionRouterBase::GetOrCreatePendingRegistration(const UWidget & Widget)
```

Границы Ctags · строки 1681–1691

```
1683 Если (FPendingWidgetRegistration* ExistingEntry = PendingWidgetRegistrations.FindByKey(Widget))
1685   Возвращает *ExistingEntry
1688 Объявляет — FPendingWidgetRegistration NewEntry;
1689 Записывает в NewEntry.Widget значение &Widget
1690 Возвращает PendingWidgetRegistrations[PendingWidgetRegistrations.Add(NewEntry)]
1690 Операция — ;
```

<a id="sym-599593"></a>

## UCommonUIActionRouterBase::FindNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1693 · function

```
FActivatableTreeNodePtr UCommonUIActionRouterBase::FindNode(const UCommonActivatableWidget * Widget) const
```

AST · строки 1693–1731

```
1695 Если (Widget)
1697   Объявляет — const bool bIsModal = Widget->IsModal();
1698   Перебор — for (const FActivatableTreeRootPtr RootNode : RootNodes)
1700     Объявляет — FActivatableTreeNodePtr FoundNode;
1701     Если (!bIsModal)
1703       Записывает в FoundNode значение FindNodeRecursive(RootNode, *Widget)
1705     Иначе
1705       Если (Widget == RootNode->GetWidget())
1708         Записывает в FoundNode значение RootNode
1711     Если (FoundNode.IsValid())
1713       Возвращает FoundNode
1717   Перебор — for (const TPair<TObjectPtr<UCommonInputActionDomain>, FActionDomainSortedRootList>& Pair : ActionDomainRootNodes)
1719     Перебор — for (const FActivatableTreeRootRef& RootNode : Pair.Value.GetRootList())
1721       Объявляет — FActivatableTreeNodePtr FoundNode = FindNodeRecursive(RootNode, *Widget);
1722       Если (FoundNode.IsValid())
1724         Возвращает FoundNode
1730 Возвращает nullptr
```

<a id="sym-599594"></a>

## UCommonUIActionRouterBase::FindOwningNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1733 · function

```
FActivatableTreeNodePtr UCommonUIActionRouterBase::FindOwningNode(const UWidget & Widget) const
```

AST · строки 1733–1747

```
1735 Объявляет — const UCommonActivatableWidget* ActivatableWidget = Cast<UCommonActivatableWidget>(&Widget);
1736 Объявляет — FActivatableTreeNodePtr FoundNode = FindNode(ActivatableWidget);
1739 Если (!FoundNode && (!ActivatableWidget || !ActivatableWidget->IsModal()))
1741   Если (UCommonActivatableWidget* OwningActivatable = ::FindOwningActivatable(Widget))
1743     Записывает в FoundNode значение FindNode(OwningActivatable)
1746 Возвращает FoundNode
```

<a id="sym-599595"></a>

## UCommonUIActionRouterBase::FindNodeRecursive

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1749 · function

```
FActivatableTreeNodePtr UCommonUIActionRouterBase::FindNodeRecursive(const FActivatableTreeNodePtr & CurrentNode,const UCommonActivatableWidget & Widget) const
```

AST · строки 1749–1771

```
1751 Объявляет — FActivatableTreeNodePtr FoundNode;
1752 Если (CurrentNode)
1754   Если (CurrentNode->GetWidget() == &Widget)
1756     Записывает в FoundNode значение CurrentNode
1758   Иначе
1760     Перебор — for (const FActivatableTreeNodePtr Child : CurrentNode->GetChildren())
1762       Записывает в FoundNode значение FindNodeRecursive(Child, Widget)
1763       Если (FoundNode)
1765         Выходит из ближайшего цикла или switch — break;
1770 Возвращает FoundNode
```

<a id="sym-599596"></a>

## UCommonUIActionRouterBase::FindNodeRecursive

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1773 · function

```
FActivatableTreeNodePtr UCommonUIActionRouterBase::FindNodeRecursive(const FActivatableTreeNodePtr & CurrentNode,const TSharedPtr<SWidget> & Widget) const
```

AST · строки 1773–1801

```
1775 Объявляет — FActivatableTreeNodePtr FoundNode;
1776 Если (CurrentNode)
1778   Объявляет — TSharedPtr<SWidget> CachedWidget = CurrentNode->GetWidget() ? CurrentNode->GetWidget()->GetCachedWidget() : nullptr;
1781   Если (CurrentNode->GetChildren().Num() == 0)
1783     Если (CurrentNode->IsExclusiveParentOfWidget(Widget))
1785       Записывает в FoundNode значение CurrentNode
1788   Иначе
1790     Перебор — for (const FActivatableTreeNodePtr Child : CurrentNode->GetChildren())
1792       Записывает в FoundNode значение FindNodeRecursive(Child, Widget)
1793       Если (FoundNode)
1795         Выходит из ближайшего цикла или switch — break;
1800 Возвращает FoundNode
```

<a id="sym-599597"></a>

## UCommonUIActionRouterBase::SetActiveUIInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1803 · function

```
void UCommonUIActionRouterBase::SetActiveUIInputConfig(const FUIInputConfig & NewConfig,const UObject * InConfigSource)
```

AST · строки 1803–1832

```
1805 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1806   Если (bTraceInputConfig && InConfigSource && (!ActiveInputConfig.IsSet() || NewConfig != ActiveInputConfig.GetValue()))
1808     Записывает в InputConfigSources[InputConfigSourceIndex] значение InConfigSource->GetName()
1810     Объявляет — TStringBuilder<1024> Builder;
1811     Вызывает Builder.Appendf(TEXT("Input Config Change:\n%s\n"), *NewConfig.ToString())
1812     Вызывает Builder.Appendf(TEXT("--- Input Config Source History (Newest Last) ---\n"))
1813     Цикл — for (uint32 Index = 0; Index < InputConfigSources.Capacity(); Index++)
1815       Объявляет — uint32 CircularIndex = InputConfigSources.GetNextIndex(Index + InputConfigSourceIndex);
1816       Вызывает Builder.Appendf(TEXT("%s\n"), *InputConfigSources[CircularIndex])
1818     Объявляет — FString InputConfigTrace = Builder.ToString();
1820     Вызывает UE_LOGF(LogUIActionRouter, Log, "%ls", *InputConfigTrace)
1821     Если (bTraceConfigOnScreen)
1823       Объявляет — uint64 OnScreenTraceKey = 202013;
1824       Вызывает GEngine->AddOnScreenDebugMessage(OnScreenTraceKey, 15.f, FColor::Cyan, InputConfigTrace)
1827     Записывает в InputConfigSourceIndex значение InputConfigSources.GetNextIndex(InputConfigSourceIndex)
1831 Вызывает ApplyUIInputConfig(NewConfig, !ActiveInputConfig.IsSet())
```

<a id="sym-599598"></a>

## UCommonUIActionRouterBase::RefreshActionDomainLeafNodeConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1834 · function

```
void UCommonUIActionRouterBase::RefreshActionDomainLeafNodeConfig()
```

AST · строки 1834–1864

```
1837 Перебор — for (const FActivatableTreeRootRef& Root : RootNodes)
1839   Если (Root->IsWidgetActivated())
1841     Завершает вызов без значения
1845 Если (const UCommonInputActionDomainTable* ActionDomainTable = GetActionDomainTable())
1847   Если (RebuiltWidgetsPendingNodeAssignment.Num() > 0)
1849     Вызывает RefreshRootNodes()
1852   Если (FActivatableTreeRootPtr RootNode = FindActiveActionDomainRootNode())
1854     Если (!RootNode->UpdateLeafmostActiveNode(RootNode))
1856       Вызывает RootNode->ApplyLeafmostNodeConfig()
1859   Иначе
1861     Вызывает SetActiveUIInputConfig(FUIInputConfig(ActionDomainTable->InputMode, ActionDomainTable->MouseCaptureMode, ActionDomainTable->bHideCursorDuringViewportCapture), ActionDomainTable)
```

<a id="sym-599599"></a>

## UCommonUIActionRouterBase::ApplyUIInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 1866 · function

```
void UCommonUIActionRouterBase::ApplyUIInputConfig(const FUIInputConfig & NewConfig,bool bForceRefresh)
```

AST · строки 1866–2017

```
1868 Если (bForceRefresh || NewConfig != ActiveInputConfig.GetValue())
1870   Вызывает UE_LOGF(LogUIActionRouter, Display, "UIInputConfig being changed. bForceRefresh: %d, UserIndex: %d", bForceRefresh ? 1 : 0, GetLocalPlayerIndex())
1871   Вызывает UE_LOGF(LogUIActionRouter, Display, "\tInputMode: Previous (%ls), New (%ls)", ActiveInputConfig.IsSet() ? *StaticEnum<ECommonInputMode>()->GetValueAsString(ActiveInputConfig->GetInputMode()) : TEXT("None"), *StaticEnum<ECommonInputMode>()->GetValueAsString(NewConfig.GetInputMode()))
1874   Объявляет — const ECommonInputMode PreviousInputMode = GetActiveInputMode();
1876   Объявляет — TOptional<FUIInputConfig> OldConfig = ActiveInputConfig;
1877   Записывает в ActiveInputConfig значение NewConfig
1879   Объявляет — ULocalPlayer& LocalPlayer = *GetLocalPlayerChecked();
1882   Если (UGameViewportClient* GameViewportClient = LocalPlayer.ViewportClient)
1884     Если (TSharedPtr<SViewport> ViewportWidget = GameViewportClient->GetGameViewportWidget())
1886       Если (APlayerController* PC = LocalPlayer.GetPlayerController(GetWorld()))
1889         Объявляет — const bool bOldIgnoreMoveValue = OldConfig.IsSet() && OldConfig.GetValue().bIgnoreMoveInput;
1890         Если (bOldIgnoreMoveValue != NewConfig.bIgnoreMoveInput)
1892           Вызывает PC->SetIgnoreMoveInput(NewConfig.bIgnoreMoveInput)
1895         Объявляет — const bool bOldIgnoreLookValue = OldConfig.IsSet() && OldConfig.GetValue().bIgnoreLookInput;
1896         Если (bOldIgnoreLookValue != NewConfig.bIgnoreLookInput)
1898           Вызывает PC->SetIgnoreLookInput(NewConfig.bIgnoreLookInput)
1901         Если (bAutoFlushPressedKeys && NewConfig.GetInputMode() == ECommonInputMode::Menu && PreviousInputMode != NewConfig.GetInputMode())
1905           Вызывает GetWorld()->GetTimerManager().SetTimerForNextTick(this, &ThisClass::FlushPressedKeys)
1908         Объявляет — const bool bWasCursorHidden = !PC->ShouldShowMouseCursor();
1910         Вызывает GameViewportClient->SetMouseCaptureMode(GetActiveMouseCaptureMode())
1911         Вызывает GameViewportClient->SetHideCursorDuringCapture(NewConfig.HideCursorDuringViewportCapture() && !ShouldAlwaysShowCursor())
1912         Вызывает GameViewportClient->SetMouseLockMode(NewConfig.GetMouseLockMode())
1914         Объявляет — FReply& SlateOperations = LocalPlayer.GetSlateOperations();
1915         Объявляет — const EMouseCaptureMode CaptureMode = NewConfig.GetMouseCaptureMode();
1916         Выбор ветви — switch (CaptureMode)
1918           Ветка EMouseCaptureMode::CapturePermanently
1919           Ветка EMouseCaptureMode::CapturePermanently_IncludingInitialMouseDown
1921             Вызывает PC->SetShowMouseCursor(ShouldAlwaysShowCursor() || !NewConfig.HideCursorDuringViewportCapture())
1923             Объявляет — TSharedRef<SViewport> ViewportWidgetRef = ViewportWidget.ToSharedRef();
1924             Вызывает SlateOperations.UseHighPrecisionMouseMovement(ViewportWidgetRef)
1925             Вызывает SlateOperations.SetUserFocus(ViewportWidgetRef)
1926             Вызывает SlateOperations.CaptureMouse(ViewportWidgetRef)
1928             Если (GameViewportClient->ShouldAlwaysLockMouse() || GameViewportClient->LockDuringCapture() || !PC->ShouldShowMouseCursor())
1930               Вызывает SlateOperations.LockMouseToWidget(ViewportWidget.ToSharedRef())
1932             Иначе
1934               Вызывает SlateOperations.ReleaseMouseLock()
1937             Выходит из ближайшего цикла или switch — break;
1938           Ветка EMouseCaptureMode::NoCapture
1939           Ветка EMouseCaptureMode::CaptureDuringMouseDown
1940           Ветка EMouseCaptureMode::CaptureDuringRightMouseDown
1942             Вызывает PC->SetShowMouseCursor(true)
1944             Вызывает SlateOperations.ReleaseMouseCapture()
1946             Если (GameViewportClient->ShouldAlwaysLockMouse())
1948               Вызывает SlateOperations.LockMouseToWidget(ViewportWidget.ToSharedRef())
1950             Иначе
1952               Вызывает SlateOperations.ReleaseMouseLock()
1955             Выходит из ближайшего цикла или switch — break;
1959         Если (!bForceRefresh && bWasCursorHidden && PC->ShouldShowMouseCursor())
1961           Объявляет — const ECommonInputType CurrentInputType = GetInputSubsystem().GetCurrentInputType();
1963           Объявляет — bool bCenterCursor = true;
1964           Выбор ветви — switch (CurrentInputType)
1967             Ветка ECommonInputType::Touch
1968               Записывает в bCenterCursor значение false
1969               Выходит из ближайшего цикла или switch — break;
1971             Ветка ECommonInputType::Gamepad
1972               Выходит из ближайшего цикла или switch — break;
1975           Если (bCenterCursor)
1977             Объявляет — TSharedPtr<FSlateUser> SlateUser = LocalPlayer.GetSlateUser();
1978             Объявляет — TSharedPtr<IGameLayerManager> GameLayerManager = GameViewportClient->GetGameLayerManager();
1979             Если (ensure(SlateUser) && ensure(GameLayerManager))
1981               Объявляет — FGeometry PlayerViewGeometry = GameLayerManager->GetPlayerWidgetHostGeometry(&LocalPlayer);
1982               Объявляет — const FVector2D AbsoluteViewCenter = PlayerViewGeometry.GetAbsolutePositionAtCoordinates(FVector2D(0.5f, 0.5f));
1983               Вызывает SlateUser->SetCursorPosition(AbsoluteViewCenter)
1985               Вызывает UE_LOGF(LogUIActionRouter, Verbose, "Moving the cursor to the viewport center.")
1990       Иначе
1992         Вызывает UE_LOGF(LogUIActionRouter, Warning, "\tFailed to commit change! Local player controller was null.")
1995     Иначе
1997       Вызывает UE_LOGF(LogUIActionRouter, Warning, "\tFailed to commit change! ViewportWidget was null.")
2000   Иначе
2002     Вызывает UE_LOGF(LogUIActionRouter, Warning, "\tFailed to commit change! GameViewportClient was null.")
2005   Если (PreviousInputMode != NewConfig.GetInputMode())
2007     Если (UEnhancedInputLocalPlayerSubsystem* IE = LocalPlayer.GetSubsystem<UEnhancedInputLocalPlayerSubsystem>())
2009       Вызывает IE->RemoveTagsFromInputMode(GetGameplayTagsForInputMode(PreviousInputMode))
2010       Вызывает IE->AppendTagsToInputMode(GetGameplayTagsForInputMode(NewConfig.GetInputMode()))
2012     Вызывает OnActiveInputModeChanged().Broadcast(NewConfig.GetInputMode())
2015   Вызывает OnActiveInputConfigChanged().Broadcast(NewConfig)
```

<a id="sym-599600"></a>

## UCommonUIActionRouterBase::SetActiveActivationMetadata

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 2019 · function

```
void UCommonUIActionRouterBase::SetActiveActivationMetadata(const FActivationMetadata & NewConfig)
```

AST · строки 2019–2022

```
2021 Вызывает OnActivationMetadataChanged().Broadcast(NewConfig)
```

<a id="sym-599601"></a>

## UCommonUIActionRouterBase::FindActiveActionDomainRootNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 2024 · function

```
FActivatableTreeRootPtr UCommonUIActionRouterBase::FindActiveActionDomainRootNode() const
```

AST · строки 2024–2044

```
2026 Если (const UCommonInputActionDomainTable* ActionDomainTable = GetActionDomainTable())
2028   Перебор — for (const UCommonInputActionDomain* ActionDomain : ActionDomainTable->ActionDomains)
2030     Если (const FActionDomainSortedRootList* SortedRootList = ActionDomainRootNodes.Find(ActionDomain))
2032       Перебор — for (const FActivatableTreeRootRef& RootNode : SortedRootList->GetRootList())
2034         Если (RootNode->IsReceivingInput() && RootNode->DoesWidgetSupportActivationFocus())
2036           Возвращает RootNode
2043 Возвращает nullptr
```

<a id="sym-599602"></a>

## UCommonUIActionRouterBase::HandleActivatableWidgetRebuilding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 2046 · function

```
void UCommonUIActionRouterBase::HandleActivatableWidgetRebuilding(UCommonActivatableWidget & RebuildingWidget)
```

AST · строки 2046–2052

```
2048 Если (RebuildingWidget.GetOwningLocalPlayer() == GetLocalPlayerChecked())
2050   Вызывает RebuiltWidgetsPendingNodeAssignment.AddUnique(&RebuildingWidget)
```

<a id="sym-599603"></a>

## InputEventToString

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 2058 · prototype

```
const TCHAR * InputEventToString(EInputEvent InputEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-599604"></a>

## FActionRouterDebugUtils::HandleDebugDumpTree

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 2062 · function

```
void FActionRouterDebugUtils::HandleDebugDumpTree(const TArray<FString> & Args,UWorld * World)
```

AST · строки 2062–2119

```
2064 Если (World == nullptr)
2066   Вызывает UE_LOGF(LogUIActionRouter, Error, "No World, unable to run CommonUI.DumpActivatableTree")
2067   Завершает вызов без значения
2070 Объявляет — const bool bIncludeActions = !Args.IsValidIndex(0) || Args[0].ToBool();
2071 Объявляет — const bool bIncludeChildren = !Args.IsValidIndex(1) || Args[1].ToBool();
2072 Объявляет — const bool bIncludeInactive = !Args.IsValidIndex(2) || Args[2].ToBool();
2073 Объявляет — const int LocalPlayerIndex = Args.IsValidIndex(3) ? FCString::Atoi(*Args[3]) : -1;
2075 Объявляет — UGameInstance* GameInstance = World->GetGameInstance();
2076 Если (GameInstance == nullptr)
2078   Вызывает UE_LOGF(LogUIActionRouter, Error, "No GameInstance, unable to run CommonUI.DumpActivatableTree")
2079   Завершает вызов без значения
2082 Объявляет — const TArray<ULocalPlayer*>& LocalPlayers = GameInstance->GetLocalPlayers();
2083 Цикл — for (int32 CurrIdx = 0; CurrIdx < LocalPlayers.Num(); ++CurrIdx)
2085   Если (LocalPlayerIndex != -1 && LocalPlayerIndex != CurrIdx)
2087     Переходит к следующей итерации — continue;
2089   Объявляет — ULocalPlayer* LocalPlayer = LocalPlayers[CurrIdx];
2090   Если (UCommonUIActionRouterBase* ActionRouter = LocalPlayer->GetSubsystem<UCommonUIActionRouterBase>())
2092     Объявляет — FString TreeOutputStr;
2094     Если (ActionRouter->ActiveRootNode)
2096       Вызывает TreeOutputStr.Append(TEXT("** Active Root **"))
2097       Вызывает ActionRouter->ActiveRootNode->DebugDump(TreeOutputStr, bIncludeActions, bIncludeChildren, bIncludeInactive)
2098       Вызывает TreeOutputStr.Append(TEXT("\n*****************\n"))
2101     Перебор — for (const FActivatableTreeRootRef& RootNode : ActionRouter->RootNodes)
2103       Если (RootNode != ActionRouter->ActiveRootNode)
2105         Вызывает RootNode->DebugDump(TreeOutputStr, bIncludeActions, bIncludeChildren, bIncludeInactive)
2109     Если (bIncludeActions)
2111       Вызывает ActionRouter->PersistentActions->DumpActionBindings(TreeOutputStr)
2114     Вызывает UE_LOGF(LogUIActionRouter, Display, "Dumping ActivatableWidgetTree for LocalPlayer [User %d, ControllerId %d]:\n\n%ls\n\n", CurrIdx, LocalPlayer->GetControllerId(), *TreeOutputStr)
2116     Вызывает ActionRouter->DebugDumpActionDomainRootNodes(CurrIdx, LocalPlayer->GetControllerId(), bIncludeActions, bIncludeChildren, bIncludeInactive)
```

<a id="sym-599605"></a>

## FActionRouterDebugUtils::HandleDumpCurrentInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 2121 · function

```
void FActionRouterDebugUtils::HandleDumpCurrentInputConfig(UWorld * World)
```

AST · строки 2121–2171

```
2123 Если (World == nullptr)
2125   Вызывает UE_LOGF(LogUIActionRouter, Error, "No World, unable to run CommonUI.DumpInputConfig")
2126   Завершает вызов без значения
2129 Объявляет — static UEnum* InputModeEnum = StaticEnum<ECommonInputMode>();
2130 Объявляет — static UEnum* MouseCaptureModeEnum = StaticEnum<EMouseCaptureMode>();
2132 Вызывает check(InputModeEnum)
2133 Вызывает check(MouseCaptureModeEnum)
2135 Объявляет — UGameInstance* GameInstance = World->GetGameInstance();
2136 Если (!GameInstance)
2138   Вызывает UE_LOGF(LogUIActionRouter, Error, "No GameInstance, unable to run CommonUI.DumpInputConfig")
2139   Завершает вызов без значения
2142 Объявляет — FString OutStr;
2143 Объявляет — const TArray<ULocalPlayer*> LocalPlayers = GameInstance->GetLocalPlayers();
2144 Цикл — for (int32 i = 0; i < LocalPlayers.Num(); ++i)
2146   Если (ULocalPlayer* LocalPlayer = LocalPlayers[i])
2148     Объявляет — const int32 ControllerId = LocalPlayer->GetControllerId();
2149     Если (UCommonUIActionRouterBase* ActionRouter = LocalPlayer->GetSubsystem<UCommonUIActionRouterBase>())
2151       Если (ActionRouter->ActiveInputConfig.IsSet())
2153         Объявляет — FString InputModeStr = InputModeEnum->GetNameStringByValue((int64)ActionRouter->ActiveInputConfig->GetInputMode());
2154         Объявляет — FString MouseCaptureStr = MouseCaptureModeEnum->GetNameStringByValue((int64)ActionRouter->ActiveInputConfig->GetMouseCaptureMode());
2155         Объявляет — FString HideStr = ActionRouter->ActiveInputConfig->HideCursorDuringViewportCapture() ? TEXT("Yes") : TEXT("No");
2156         Обновляет OutStr операцией += с FString::Printf(TEXT("\tLocalPlayer[User %d, ControllerId %d] ActiveInputConfig: Input Mode [%s] Mouse Capture [%s] Hide Cursor During Capture [%s]\n"), i, ControllerId, *InputModeStr, *MouseCaptureStr, *HideStr)
2158       Иначе
2160         Обновляет OutStr операцией += с FString::Printf(TEXT("LocalPlayer [User %d, ControllerId %d] no ActiveInputConfig\n"), i, ControllerId)
2164     Иначе
2166       Обновляет OutStr операцией += с FString::Printf(TEXT("LocalPlayer [User %d, Controller %d] has no ActionRouter\n"), i, ControllerId)
2170 Вызывает UE_LOGF(LogUIActionRouter, Display, "Dumping all Input configs:\n%ls", *OutStr)
```

<a id="sym-599606"></a>

## UCommonUIActionRouterBase::FActionDomainSortedRootList::Add

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 2186 · function

```
void UCommonUIActionRouterBase::FActionDomainSortedRootList::Add(FActivatableTreeRootRef RootNode)
```

Границы Ctags · строки 2186–2190

```
2188 Вызывает RootList.Add(RootNode)
2189 Вызывает Sort()
```

<a id="sym-599607"></a>

## UCommonUIActionRouterBase::FActionDomainSortedRootList::Remove

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 2192 · function

```
int32 UCommonUIActionRouterBase::FActionDomainSortedRootList::Remove(FActivatableTreeRootRef RootNode)
```

Возвращает результат RootList.Remove с аргументами RootNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2192–2195

```
2194 Возвращает RootList.Remove(RootNode)
```

<a id="sym-599608"></a>

## UCommonUIActionRouterBase::FActionDomainSortedRootList::Contains

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 2197 · function

```
bool UCommonUIActionRouterBase::FActionDomainSortedRootList::Contains(FActivatableTreeRootRef RootNode) const
```

Возвращает результат RootList.Contains с аргументами RootNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2197–2200

```
2199 Возвращает RootList.Contains(RootNode)
```

<a id="sym-599609"></a>

## UCommonUIActionRouterBase::FActionDomainSortedRootList::Sort

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 2202 · function

```
void UCommonUIActionRouterBase::FActionDomainSortedRootList::Sort()
```

Границы Ctags · строки 2202–2210

```
2204 Объявляет — auto SortFunc = [](const FActivatableTreeRootRef& A, const FActivatableTreeRootRef& B) { return A->GetLastPaintLayer() > B->GetLastPaintLayer(); };
2209 Вызывает RootList.Sort(SortFunc)
```

<a id="sym-599610"></a>

## UCommonUIActionRouterBase::FActionDomainSortedRootList::Sort::__anonf277be300702

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 2205 · function

```
UCommonUIActionRouterBase::FActionDomainSortedRootList::Sort::__anonf277be300702(const FActivatableTreeRootRef& A, const FActivatableTreeRootRef& B)
```

Лямбда AST · строки 2205–2207

```
2204 Захват лямбды — []
2206 Возвращает A->GetLastPaintLayer() > B->GetLastPaintLayer()
```

<a id="sym-599611"></a>

## UCommonUIActionRouterBase::FActionDomainSortedRootList::DebugDumpRootList

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIActionRouterBase.cpp, строка 2212 · function

```
void UCommonUIActionRouterBase::FActionDomainSortedRootList::DebugDumpRootList(FString & OutputStr,bool bIncludeActions,bool bIncludeChildren,bool bIncludeInactive) const
```

Границы Ctags · строки 2212–2218

```
2214 Перебор — for (const FActivatableTreeRootRef& Root : RootList)
2216   Вызывает Root->DebugDump(OutputStr, bIncludeActions, bIncludeChildren, bIncludeInactive)
```

<a id="sym-599612"></a>

## UCommonUIInputSettings::Get

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIInputSettings.cpp, строка 8 · function

```
const UCommonUIInputSettings & UCommonUIInputSettings::Get()
```

Границы Ctags · строки 8–11

```
10 Возвращает *GetDefault<UCommonUIInputSettings>()
```

<a id="sym-599613"></a>

## UCommonUIInputSettings::PostInitProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIInputSettings.cpp, строка 13 · function

```
void UCommonUIInputSettings::PostInitProperties()
```

Передаёт управление Super::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Super::PostInitProperties()
```

<a id="sym-599614"></a>

## UCommonUIInputSettings::FindAction

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIInputSettings.cpp, строка 18 · function

```
const FUIInputAction * UCommonUIInputSettings::FindAction(FUIActionTag ActionTag) const
```

AST · строки 18–21

```
20 Возвращает InputActions.FindByPredicate([ActionTag](const FUIInputAction& Action) { return Action.ActionTag == ActionTag; })
```

<a id="sym-599615"></a>

## UCommonUIInputSettings::FindAction::__anonc3e602770102

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/CommonUIInputSettings.cpp, строка 20 · function

```
UCommonUIInputSettings::FindAction::__anonc3e602770102(const FUIInputAction& Action)
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — [ActionTag]
20 Возвращает Action.ActionTag == ActionTag
```

<a id="sym-599616"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogUIActionRouter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-599617"></a>

## InputEventToString

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 65 · function

```
const TCHAR * InputEventToString(EInputEvent InputEvent)
```

AST · строки 65–76

```
67 Выбор ветви — switch (InputEvent)
69   Ветка IE_Pressed
69     Возвращает TEXT("Pressed")
70   Ветка IE_Released
70     Возвращает TEXT("Released")
71   Ветка IE_Repeat
71     Возвращает TEXT("Repeat")
72   Ветка IE_DoubleClick
72     Возвращает TEXT("DoubleClick")
73   Ветка IE_Axis
73     Возвращает TEXT("Axis")
75 Возвращает TEXT("Invalid")
```

<a id="sym-599618"></a>

## IsWidgetInNodeHierarchy

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 78 · function

```
bool IsWidgetInNodeHierarchy(UCommonActivatableWidget * TargetWidget,const FActivatableTreeNode & TargetNode)
```

AST · строки 78–94

```
80 Если (TargetNode.GetWidget() == TargetWidget)
81   Возвращает true
82 Иначе
84   Объявляет — bool bFound = false;
85   Перебор — for (const FActivatableTreeNodeRef& ChildNode : TargetNode.GetChildren())
87     Объявляет — const FActivatableTreeNode& ChildNodeRef = ChildNode.Get();
88     Обновляет bFound операцией |= с IsWidgetInNodeHierarchy(TargetWidget, ChildNodeRef)
89     Если (bFound)
90       Выходит из ближайшего цикла или switch — break;
92   Возвращает bFound
```

<a id="sym-599619"></a>

## IsViewportWindowInFocusPath

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 97 · function

```
bool IsViewportWindowInFocusPath(const UCommonUIActionRouterBase & ActionRouter)
```

AST · строки 97–108

```
99 Объявляет — ULocalPlayer& LocalPlayer = *ActionRouter.GetLocalPlayerChecked();
100 Если (const TSharedPtr<FSlateUser> SlateUser = FSlateApplication::Get().GetUser(ActionRouter.GetLocalPlayerIndex()))
102   Если (TSharedPtr<SWindow> Window = LocalPlayer.ViewportClient ? LocalPlayer.ViewportClient->GetWindow() : nullptr)
104     Возвращает SlateUser->HasFocus(Window) || SlateUser->HasFocusedDescendants(Window.ToSharedRef())
107 Возвращает true
```

<a id="sym-599620"></a>

## CanWidgetReceiveInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 111 · function

```
bool CanWidgetReceiveInput(SWidget & SlateWidget)
```

AST · строки 111–138

```
113 Если (!SlateWidget.IsEnabled())
115   Возвращает false
118 Объявляет — const EVisibility WidgetVisibility = SlateWidget.GetVisibility();
119 Если (!WidgetVisibility.IsVisible() || !WidgetVisibility.AreChildrenHitTestVisible())
121   Возвращает false
124 Объявляет — TSharedPtr<SWidget> ParentWidget = SlateWidget.GetParentWidget();
125 Если (ParentWidget && !ParentWidget->ValidatePathToChild(&SlateWidget))
128   Возвращает false
131 Объявляет — TSharedPtr<FCommonButtonMetaData> CommonButtonMetaData = SlateWidget.GetMetaData<FCommonButtonMetaData>();
132 Если (CommonButtonMetaData && !(CommonButtonMetaData->OwningCommonButton->IsInteractionEnabled()))
134   Возвращает false
137 Возвращает true
```

<a id="sym-599621"></a>

## FUIActionBinding::FUIActionBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 147 · function

```
FUIActionBinding::FUIActionBinding(const UWidget & InBoundWidget,const FBindUIActionArgs & BindArgs)
```

AST · строки 147–281

```
148 Инициализирует — : ActionName(BindArgs.GetActionName()) , InputEvent(BindArgs.KeyEvent) , bConsumesInput(BindArgs.bConsumeInput) , bIsPersistent(BindArgs.bIsPersistent) , PriorityWithinCollection(BindArgs.PriorityWithinCollection) , BoundWidget(&InBoundWidget) , InputMode(BindArgs.InputMode) , bDisplayInActionBar(BindArgs.bDisplayInActionBar) , InputTypesExemptFromValidKeyCheck(BindArgs.InputTypesExemptFromValidKeyCheck) , ActionDisplayName(BindArgs.OverrideDisplayName) , OnExecuteAction(BindArgs.OnExecuteAction) , Handle(IdCounter++) , LegacyActionTableRow(BindArgs.LegacyActionTableRow) , InputAction(BindArgs.InputAction)
163 Вызывает OnHoldActionProgressed.Add(BindArgs.OnHoldActionProgressed)
164 Вызывает OnHoldActionPressed.Add(BindArgs.OnHoldActionPressed)
165 Вызывает OnHoldActionReleased.Add(BindArgs.OnHoldActionReleased)
167 Объявляет — const auto RegisterKeyMappingFunc = [this](const FUIActionKeyMapping& KeyMapping) { if (KeyMapping.Key.IsValid()) { if (KeyMapping.HoldTime > 0.f) { HoldMappings.Add(KeyMapping); } else { NormalMappings.Add(KeyMapping); } } };
183 Если (BindArgs.ActionTag.IsValid())
185   Объявляет — const FUIInputAction* ActionMapping = UCommonUIInputSettings::Get().FindAction(BindArgs.ActionTag);
186   Вызывает check(ActionMapping)
188   Если (ActionDisplayName.IsEmpty())
190     Записывает в ActionDisplayName значение ActionMapping->DefaultDisplayName
193   Перебор — for (const FUIActionKeyMapping& KeyMapping : ActionMapping->KeyMappings)
195     Вызывает RegisterKeyMappingFunc(KeyMapping)
198 Иначе
198   Если (CommonUI::IsEnhancedInputSupportEnabled() && BindArgs.InputAction.IsValid())
200     Если (ActionDisplayName.IsEmpty())
202       Записывает в ActionDisplayName значение BindArgs.InputAction->ActionDescription
208   Иначе
210     Объявляет — const FCommonInputActionDataBase* LegacyActionData = GetLegacyInputActionData();
211     Вызывает check(LegacyActionData)
213     Если (ActionDisplayName.IsEmpty())
215       Записывает в ActionDisplayName значение LegacyActionData->DisplayName
218     Объявляет — FName CurrentGamepadName = UCommonUIActionRouterBase::Get(InBoundWidget)->GetInputSubsystem().GetCurrentGamepadName();
221     Объявляет — const FCommonInputTypeInfo& LegacyMapping_KBM = LegacyActionData->GetInputTypeInfo(ECommonInputType::MouseAndKeyboard, FCommonInputDefaults::GamepadGeneric);
222     Объявляет — FUIActionKeyMapping KeyMapping_KBM(LegacyMapping_KBM.GetKey(), LegacyMapping_KBM.bActionRequiresHold ? LegacyMapping_KBM.HoldTime : 0.f, LegacyMapping_KBM.bActionRequiresHold ? LegacyMapping_KBM.HoldRollbackTime : 0.f);
225     Объявляет — const FCommonInputTypeInfo& LegacyMapping_Touch = LegacyActionData->GetInputTypeInfo(ECommonInputType::Touch, FCommonInputDefaults::GamepadGeneric);
226     Объявляет — FUIActionKeyMapping KeyMapping_Touch(LegacyMapping_Touch.GetKey(), LegacyMapping_Touch.bActionRequiresHold ? LegacyMapping_Touch.HoldTime : 0.f, LegacyMapping_Touch.bActionRequiresHold ? LegacyMapping_Touch.HoldRollbackTime : 0.f);
230     Объявляет — UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(InBoundWidget);
231     Вызывает check(ActionRouter)
232     Объявляет — const FCommonInputTypeInfo& LegacyMapping_Gamepad = LegacyActionData->GetInputTypeInfo(ECommonInputType::Gamepad, ActionRouter->GetInputSubsystem().GetCurrentGamepadName());
233     Объявляет — FUIActionKeyMapping KeyMapping_Gamepad(LegacyMapping_Gamepad.GetKey(), LegacyMapping_Gamepad.bActionRequiresHold ? LegacyMapping_Gamepad.HoldTime : 0.f, LegacyMapping_Gamepad.bActionRequiresHold ? LegacyMapping_Gamepad.HoldRollbackTime : 0.f);
235     Если (BindArgs.bForceHold && ICommonInputModule::GetSettings().GetDefaultHoldData())
237       Объявляет — UCommonUIHoldData* CommonUIHoldBehaviorValues = ICommonInputModule::GetSettings().GetDefaultHoldData().GetDefaultObject();
239       Записывает в KeyMapping_KBM.HoldTime значение KeyMapping_KBM.HoldTime > 0.f ? KeyMapping_KBM.HoldTime : CommonUIHoldBehaviorValues->KeyboardAndMouse.HoldTime
240       Записывает в KeyMapping_Touch.HoldTime значение KeyMapping_Touch.HoldTime > 0.f ? KeyMapping_Touch.HoldTime : CommonUIHoldBehaviorValues->Touch.HoldTime
241       Записывает в KeyMapping_Gamepad.HoldTime значение KeyMapping_Gamepad.HoldTime > 0.f ? KeyMapping_Gamepad.HoldTime : CommonUIHoldBehaviorValues->Gamepad.HoldTime
244     Вызывает RegisterKeyMappingFunc(KeyMapping_KBM)
245     Вызывает RegisterKeyMappingFunc(KeyMapping_Touch)
246     Вызывает RegisterKeyMappingFunc(KeyMapping_Gamepad)
249     Объявляет — auto RegisterAdditionalKeysForTypeInfo = [&](const FCommonInputTypeInfo& TypeInfo, float ForceHoldTime) { const float HoldTime = TypeInfo.bActionRequiresHold ? TypeInfo.HoldTime : ForceHoldTime; const float RollbackTime = TypeInfo.bActionRequiresHold ? TypeInfo.HoldRollbackTime : 0.f; for (const FKey& AdditionalKey : TypeInfo.GetAllKeys()) { if (AdditionalKey != TypeInfo.GetKey()) { RegisterKeyMappingFunc(FUIActionKeyMapping(AdditionalKey, HoldTime, RollbackTime)); } } };
262     Объявляет — float ForceHoldTime_KBM = 0.f;
263     Объявляет — float ForceHoldTime_Touch = 0.f;
264     Объявляет — float ForceHoldTime_Gamepad = 0.f;
265     Если (BindArgs.bForceHold && ICommonInputModule::GetSettings().GetDefaultHoldData())
267       Объявляет — UCommonUIHoldData* CommonUIHoldBehaviorValues = ICommonInputModule::GetSettings().GetDefaultHoldData().GetDefaultObject();
268       Записывает в ForceHoldTime_KBM значение CommonUIHoldBehaviorValues->KeyboardAndMouse.HoldTime
269       Записывает в ForceHoldTime_Touch значение CommonUIHoldBehaviorValues->Touch.HoldTime
270       Записывает в ForceHoldTime_Gamepad значение CommonUIHoldBehaviorValues->Gamepad.HoldTime
273     Вызывает RegisterAdditionalKeysForTypeInfo(LegacyMapping_KBM, ForceHoldTime_KBM)
274     Вызывает RegisterAdditionalKeysForTypeInfo(LegacyMapping_Touch, ForceHoldTime_Touch)
275     Вызывает RegisterAdditionalKeysForTypeInfo(LegacyMapping_Gamepad, ForceHoldTime_Gamepad)
278 Ветка препроцессора — #if !UE_BUILD_SHIPPING
279   Записывает в Handle.CachedDebugActionName значение BindArgs.GetActionName().ToString()
```

<a id="sym-599622"></a>

## FUIActionBinding::FUIActionBinding::__anon3d7106c10102

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 169 · function

```
FUIActionBinding::FUIActionBinding::__anon3d7106c10102(const FUIActionKeyMapping& KeyMapping)
```

Лямбда AST · строки 169–181

```
168 Захват лямбды — [this]
170 Если (KeyMapping.Key.IsValid())
172   Если (KeyMapping.HoldTime > 0.f)
174     Вызывает HoldMappings.Add(KeyMapping)
176   Иначе
178     Вызывает NormalMappings.Add(KeyMapping)
```

<a id="sym-599623"></a>

## FUIActionBinding::FUIActionBinding::__anon3d7106c10202

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 250 · function

```
FUIActionBinding::FUIActionBinding::__anon3d7106c10202(const FCommonInputTypeInfo& TypeInfo, float ForceHoldTime)
```

Лямбда AST · строки 250–260

```
249 Захват лямбды — [&]
251 Объявляет — const float HoldTime = TypeInfo.bActionRequiresHold ? TypeInfo.HoldTime : ForceHoldTime;
252 Объявляет — const float RollbackTime = TypeInfo.bActionRequiresHold ? TypeInfo.HoldRollbackTime : 0.f;
253 Перебор — for (const FKey& AdditionalKey : TypeInfo.GetAllKeys())
255   Если (AdditionalKey != TypeInfo.GetKey())
257     Вызывает RegisterKeyMappingFunc(FUIActionKeyMapping(AdditionalKey, HoldTime, RollbackTime))
```

<a id="sym-599624"></a>

## FUIActionBinding::TryCreate

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 283 · function

```
FUIActionBindingHandle FUIActionBinding::TryCreate(const UWidget & InBoundWidget,const FBindUIActionArgs & BindArgs)
```

AST · строки 283–288

```
285 Объявляет — const ULocalPlayer* OwningPlayer = InBoundWidget.GetOwningLocalPlayer();
286 Объявляет — const int32 UserIndex = OwningPlayer ? OwningPlayer->GetLocalPlayerIndex() : INDEX_NONE;
287 Возвращает TryCreate(InBoundWidget, BindArgs, UserIndex)
```

<a id="sym-599625"></a>

## FUIActionBinding::TryCreate

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 290 · function

```
FUIActionBindingHandle FUIActionBinding::TryCreate(const UWidget & InBoundWidget,const FBindUIActionArgs & BindArgs,int32 UserIndex)
```

AST · строки 290–345

```
292 Объявляет — bool bIsEnhancedInputSupportEnabled = CommonUI::IsEnhancedInputSupportEnabled();
293 Объявляет — const FName BindActionName = BindArgs.GetActionName();
294 Если (BindActionName.IsNone() && (!bIsEnhancedInputSupportEnabled || !BindArgs.InputAction.IsValid()))
296   Вызывает UE_LOGF(LogUIActionRouter, Error, "Cannot create action binding for widget [%ls] - no action provided.", *InBoundWidget.GetName())
297   Возвращает FUIActionBindingHandle()
299 Иначе
299   Если (!BindArgs.OnExecuteAction.IsBound())
301     Вызывает UE_LOGF(LogUIActionRouter, Error, "Cannot bind widget [%ls] to action [%ls] - empty handler delegate.", *InBoundWidget.GetName(), *BindActionName.ToString())
302     Возвращает FUIActionBindingHandle()
304   Иначе
304     Если (BindArgs.ActionTag.IsValid() && !UCommonUIInputSettings::Get().FindAction(BindArgs.ActionTag))
306       Вызывает UE_LOGF(LogUIActionRouter, Error, "Cannot bind widget [%ls] to action [%ls] - provided tag does not map to an existing UI input action. It can be added under Project Settings->UI Input.", *InBoundWidget.GetName(), *BindArgs.GetActionName().ToString())
307       Возвращает FUIActionBindingHandle()
309     Иначе
309       Если (!BindArgs.LegacyActionTableRow.IsNull() && !BindArgs.LegacyActionTableRow.GetRow<FCommonInputActionDataBase>(TEXT("")))
311         Вызывает UE_LOGF(LogUIActionRouter, Error, "Cannot bind widget [%ls] to action [%ls] - provided legacy data table row does not resolve to valid data.", *InBoundWidget.GetName(), *BindActionName.ToString())
312         Возвращает FUIActionBindingHandle()
314       Иначе
314         Если (!BindArgs.ActionTag.IsValid() && BindArgs.LegacyActionTableRow.IsNull() && bIsEnhancedInputSupportEnabled && !BindArgs.InputAction.IsValid())
316           Вызывает UE_LOGF(LogUIActionRouter, Error, "Cannot bind widget [%ls] to action [%ls] - provided input action is invalid.", *InBoundWidget.GetName(), *BindActionName.ToString())
317           Возвращает FUIActionBindingHandle()
319         Иначе
319           Если (UserIndex == INDEX_NONE)
321             Вызывает UE_LOGF(LogUIActionRouter, Error, "Cannot bind widget [%ls] to action [%ls] [%ls] - invalid UserIndex.", *BindActionName.ToString(), InputEventToString(BindArgs.KeyEvent), *InBoundWidget.GetName())
322             Возвращает FUIActionBindingHandle()
326 Перебор — for (const TPair<FUIActionBindingHandle, TSharedPtr<FUIActionBinding>>& HandleBindingPair : AllRegistrationsByHandle)
328   Если (HandleBindingPair.Value->ActionName == BindActionName && HandleBindingPair.Value->InputEvent == BindArgs.KeyEvent && HandleBindingPair.Value->BoundWidget.Get() == &InBoundWidget && HandleBindingPair.Value->UserIndex == UserIndex)
333     Вызывает UE_LOGF(LogUIActionRouter, Error, "Widget [%ls] is already bound to action [%ls] [%ls] for user [%d]! A given widget can only bind the same action once per user. Unregister existing binding first if you wish to change any aspect of the binding", *InBoundWidget.GetName(), *HandleBindingPair.Value->ActionName.ToString(), InputEventToString(BindArgs.KeyEvent), UserIndex)
335     Возвращает FUIActionBindingHandle()
339 Объявляет — TSharedPtr<FUIActionBinding> NewRegistration = MakeShareable(new FUIActionBinding(InBoundWidget, BindArgs));
340 Записывает в NewRegistration->UserIndex значение UserIndex
341 Объявляет — FUIActionBindingHandle Handle = NewRegistration->Handle;
342 Вызывает AllRegistrationsByHandle.Add(Handle, MoveTemp(NewRegistration))
344 Возвращает Handle
```

<a id="sym-599626"></a>

## FUIActionBinding::FindBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 347 · function

```
TSharedPtr<FUIActionBinding> FUIActionBinding::FindBinding(FUIActionBindingHandle Handle)
```

AST · строки 347–355

```
349 Если (TSharedPtr<FUIActionBinding>* Ptr = AllRegistrationsByHandle.Find(Handle))
351   Возвращает *Ptr
354 Возвращает nullptr
```

<a id="sym-599627"></a>

## FUIActionBinding::CleanRegistrations

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 357 · function

```
void FUIActionBinding::CleanRegistrations()
```

AST · строки 357–378

```
359 Объявляет — int32 NumRemoved = 0;
360 Цикл — for (auto Iter = AllRegistrationsByHandle.CreateIterator(); Iter; ++Iter)
362   Если (!Iter->Value->BoundWidget.IsValid() || !ensureMsgf(Iter->Value->OnExecuteAction.IsBound(), TEXT("Unbound Action: %s"), *Iter->Value->ActionName.ToString()))
364     Если (Iter->Value->OwningCollection.IsValid())
366       Вызывает Iter->Value->OwningCollection.Pin()->RemoveBinding(Iter->Key)
369     Вызывает Iter.RemoveCurrent()
370     Операция — ++NumRemoved
374 Если (NumRemoved > 0)
376   Вызывает UE_LOGF(LogUIActionRouter, Log, "Cleaned out [%d] inactive UI action bindings", NumRemoved)
```

<a id="sym-599628"></a>

## FUIActionBinding::GetLegacyInputActionData

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 380 · function

```
FCommonInputActionDataBase * FUIActionBinding::GetLegacyInputActionData() const
```

AST · строки 380–383

```
382 Возвращает LegacyActionTableRow.GetRow<FCommonInputActionDataBase>(TEXT(""))
```

<a id="sym-599629"></a>

## FUIActionBinding::ToDebugString

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 385 · function

```
FString FUIActionBinding::ToDebugString() const
```

AST · строки 385–393

```
387 Возвращает FString::Printf(TEXT("%s: Owner [%s], Mode [%s], Displayed? [%s], UserIndex [%d]"), *ActionName.ToString(), BoundWidget.IsValid() ? *BoundWidget->GetName() : TEXT("Invalid"), LexToString(InputMode), *LexToString(bDisplayInActionBar), UserIndex)
```

<a id="sym-599630"></a>

## FUIActionBinding::BeginHold

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 395 · function

```
void FUIActionBinding::BeginHold()
```

AST · строки 395–409

```
397 Если (HoldProgressRollbackTickerHandle.IsValid())
399   Вызывает FTSTicker::RemoveTicker(HoldProgressRollbackTickerHandle)
400   Записывает в HoldProgressRollbackTickerHandle значение nullptr
403 Вызывает UE_LOGF(LogUIActionRouter, VeryVerbose, "Hold pressed: %ls", *ActionName.ToString())
405 Записывает в HoldStartTime значение FPlatformTime::Seconds()
407 Объявляет — const float HoldStartPercent = HoldTime > 0.f ? HoldStartSecond / HoldTime : 0.f;
408 Вызывает OnHoldActionProgressed.Broadcast(HoldStartPercent)
```

<a id="sym-599631"></a>

## FUIActionBinding::UpdateHold

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 411 · function

```
bool FUIActionBinding::UpdateHold(float TargetHoldTime)
```

AST · строки 411–432

```
413 Записывает в CurrentHoldSecond значение FMath::Clamp(GetSecondsHeld() + HoldStartSecond, 0.f, TargetHoldTime)
414 Вызывает UE_LOGF(LogUIActionRouter, VeryVerbose, "Hold repeating: %ls for %f", *ActionName.ToString(), CurrentHoldSecond)
416 Объявляет — const float HeldPercent = FMath::Clamp(CurrentHoldSecond / TargetHoldTime, 0.f, 1.f);
418 Вызывает OnHoldActionProgressed.Broadcast(HeldPercent)
420 Если (HeldPercent >= 1.f)
422   Вызывает CancelHold()
423   Вызывает OnExecuteAction.ExecuteIfBound()
424   Вызывает OnHoldActionProgressed.Broadcast(0.0f)
425   Записывает в HoldStartSecond значение 0.0f
426   Записывает в CurrentHoldSecond значение 0.0f
428   Вызывает UE_LOGF(LogUIActionRouter, VeryVerbose, "Hold repeating: Fired completed action! %ls after %f", *ActionName.ToString(), CurrentHoldSecond)
429   Возвращает true
431 Возвращает false
```

<a id="sym-599632"></a>

## FUIActionBinding::GetSecondsHeld

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 434 · function

```
double FUIActionBinding::GetSecondsHeld() const
```

AST · строки 434–442

```
436 Объявляет — double Duration = 0.0;
437 Если (IsHoldActive())
439   Записывает в Duration значение FPlatformTime::Seconds() - HoldStartTime
441 Возвращает Duration
```

<a id="sym-599633"></a>

## FUIActionBinding::CancelHold

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 444 · function

```
void FUIActionBinding::CancelHold()
```

Выполняет присваивание HoldStartTime из -1.0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 444–447

```
446 Записывает в HoldStartTime значение -1.0
```

<a id="sym-599634"></a>

## FUIActionBinding::BeginRollback

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 449 · function

```
void FUIActionBinding::BeginRollback(float TargetHoldRollbackTime,float InHoldTime,FUIActionBindingHandle BindingHandle)
```

AST · строки 449–479

```
451 Записывает в HoldRollbackMultiplier значение InHoldTime / TargetHoldRollbackTime
452 Записывает в HoldTime значение InHoldTime
454 Записывает в HoldProgressRollbackTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([BindingHandle](float DeltaTime) { if (TSharedPtr<FUIActionBinding> InBinding = FindBinding(BindingHandle)) { const float HoldRollbackTime = InBinding->HoldTime / InBinding->HoldRollbackMultiplier; InBinding->CurrentHoldSecond = FMath::Clamp(InBinding->CurrentHoldSecond - (DeltaTime * InBinding->HoldRollbackMultiplier), 0.f, HoldRollbackTime); const float HoldRollbackPercent = FMath::Clamp(InBinding->CurrentHoldSecond / InBinding->HoldTime, 0.f, 1.f); InBinding->OnHoldActionProgressed.Broadcast(HoldRollbackPercent); InBinding->HoldStartSecond = InBinding->CurrentHoldSecond; if (HoldRollbackPercent <= 0.f) { FTSTicker::RemoveTicker(InBinding->HoldProgressRollbackTickerHandle); InBinding->HoldProgressRollbackTickerHandle = nullptr; InBinding->HoldStartSecond = 0.f; InBinding->CurrentHoldSecond = 0.f; return false; } return true; } return false; }))
```

<a id="sym-599635"></a>

## FUIActionBinding::BeginRollback::__anon3d7106c10302

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 455 · function

```
FUIActionBinding::BeginRollback::__anon3d7106c10302(float DeltaTime)
```

Лямбда AST · строки 455–478

```
454 Захват лямбды — [BindingHandle]
456 Если (TSharedPtr<FUIActionBinding> InBinding = FindBinding(BindingHandle))
458   Объявляет — const float HoldRollbackTime = InBinding->HoldTime / InBinding->HoldRollbackMultiplier;
459   Записывает в InBinding->CurrentHoldSecond значение FMath::Clamp(InBinding->CurrentHoldSecond - (DeltaTime * InBinding->HoldRollbackMultiplier), 0.f, HoldRollbackTime)
460   Объявляет — const float HoldRollbackPercent = FMath::Clamp(InBinding->CurrentHoldSecond / InBinding->HoldTime, 0.f, 1.f);
461   Вызывает InBinding->OnHoldActionProgressed.Broadcast(HoldRollbackPercent)
462   Записывает в InBinding->HoldStartSecond значение InBinding->CurrentHoldSecond
464   Если (HoldRollbackPercent <= 0.f)
466     Вызывает FTSTicker::RemoveTicker(InBinding->HoldProgressRollbackTickerHandle)
467     Записывает в InBinding->HoldProgressRollbackTickerHandle значение nullptr
468     Записывает в InBinding->HoldStartSecond значение 0.f
469     Записывает в InBinding->CurrentHoldSecond значение 0.f
471     Возвращает false
474   Возвращает true
477 Возвращает false
```

<a id="sym-599636"></a>

## FUIActionBinding::IsHoldActive

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 481 · function

```
bool FUIActionBinding::IsHoldActive() const
```

Результат определяет оператор >= для левого операнда HoldStartTime и правого операнда 0.0.

AST · строки 481–484

```
483 Возвращает HoldStartTime >= 0.0
```

<a id="sym-599637"></a>

## FUIActionBinding::ResetHold

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 486 · function

```
void FUIActionBinding::ResetHold()
```

AST · строки 486–495

```
488 Если (HoldProgressRollbackTickerHandle.IsValid())
490   Вызывает FTSTicker::RemoveTicker(HoldProgressRollbackTickerHandle)
491   Записывает в HoldProgressRollbackTickerHandle значение nullptr
493 Записывает в HoldStartSecond значение 0.0f
494 Записывает в CurrentHoldSecond значение 0.0f
```

<a id="sym-599638"></a>

## GetActionNameFromLegacyRow

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 501 · function

```
FName GetActionNameFromLegacyRow(const FDataTableRowHandle & LegacyRow)
```

AST · строки 501–508

```
503 Если (LegacyRow.DataTable)
505   Возвращает *FString::Printf(TEXT("Legacy_%s_%s"), *LegacyRow.DataTable->GetName(), *LegacyRow.RowName.ToString())
507 Возвращает FName()
```

<a id="sym-599639"></a>

## FBindUIActionArgs::GetActionName

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 510 · function

```
FName FBindUIActionArgs::GetActionName() const
```

AST · строки 510–518

```
512 Если (InputAction.IsValid())
514   Возвращает InputAction->GetFName()
517 Возвращает LegacyActionTableRow.IsNull() ? ActionTag.GetTagName() : GetActionNameFromLegacyRow(LegacyActionTableRow)
```

<a id="sym-599640"></a>

## FBindUIActionArgs::ActionHasHoldMappings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 520 · function

```
bool FBindUIActionArgs::ActionHasHoldMappings() const
```

AST · строки 520–533

```
522 Объявляет — bool bHasHolds = false;
524 Если (!LegacyActionTableRow.IsNull())
526   Если (FCommonInputActionDataBase* InputActionData = LegacyActionTableRow.GetRow<FCommonInputActionDataBase>(TEXT("")))
528     Записывает в bHasHolds значение InputActionData->HasHoldBindings()
532 Возвращает bHasHolds
```

<a id="sym-599641"></a>

## FUIActionBindingHandle::IsValid

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 539 · function

```
bool FUIActionBindingHandle::IsValid() const
```

AST · строки 539–542

```
541 Возвращает RegistrationId >= 0 && FUIActionBinding::FindBinding(*this) != nullptr
```

<a id="sym-599642"></a>

## FUIActionBindingHandle::Unregister

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 544 · function

```
void FUIActionBindingHandle::Unregister()
```

AST · строки 544–556

```
546 Если (TSharedPtr<FUIActionBinding> Binding = FUIActionBinding::FindBinding(*this))
548   Если (Binding->OwningCollection.IsValid())
550     Вызывает Binding->OwningCollection.Pin()->RemoveBinding(*this)
554 Вызывает FUIActionBinding::AllRegistrationsByHandle.Remove(*this)
555 Записывает в RegistrationId значение INDEX_NONE
```

<a id="sym-599643"></a>

## FUIActionBindingHandle::ResetHold

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 558 · function

```
void FUIActionBindingHandle::ResetHold()
```

AST · строки 558–564

```
560 Если (TSharedPtr<FUIActionBinding> Binding = FUIActionBinding::FindBinding(*this))
562   Вызывает Binding->ResetHold()
```

<a id="sym-599644"></a>

## FUIActionBindingHandle::GetActionName

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 566 · function

```
FName FUIActionBindingHandle::GetActionName() const
```

AST · строки 566–573

```
568 Если (TSharedPtr<const FUIActionBinding> Binding = FUIActionBinding::FindBinding(*this))
570   Возвращает Binding->ActionName
572 Возвращает NAME_None
```

<a id="sym-599645"></a>

## FUIActionBindingHandle::GetDisplayName

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 575 · function

```
FText FUIActionBindingHandle::GetDisplayName() const
```

AST · строки 575–600

```
577 Если (TSharedPtr<const FUIActionBinding> Binding = FUIActionBinding::FindBinding(*this))
579   Если (const UCommonInputSubsystem* CommonInputSubsystem = Binding->BoundWidget.IsValid() ? UCommonInputSubsystem::Get(Binding->BoundWidget->GetOwningLocalPlayer()) : nullptr)
581     Объявляет — const ECommonInputType CurrentInputType = CommonInputSubsystem->GetCurrentInputType();
583     Перебор — for (const FUIActionKeyMapping& HoldMapping : Binding->HoldMappings)
585       Объявляет — const bool bIsGamepadKey = HoldMapping.Key.IsGamepadKey();
586       Объявляет — const bool bIsTouch = HoldMapping.Key.IsTouch();
588       Если ((bIsGamepadKey && CurrentInputType == ECommonInputType::Gamepad) || (bIsTouch && CurrentInputType == ECommonInputType::Touch) || (!bIsGamepadKey && !bIsTouch && CurrentInputType == ECommonInputType::MouseAndKeyboard))
593         Возвращает FText::Format(NSLOCTEXT("UIActionRouter", "HoldActionNameFormat", "{0} (Hold)"), Binding->ActionDisplayName)
597   Возвращает Binding->ActionDisplayName
599 Возвращает FText()
```

<a id="sym-599646"></a>

## FUIActionBindingHandle::SetDisplayName

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 602 · function

```
void FUIActionBindingHandle::SetDisplayName(const FText & DisplayName)
```

AST · строки 602–618

```
604 Объявляет — FUIActionBinding* Binding = FUIActionBinding::FindBinding(*this).Get();
606 Если (Binding && !Binding->ActionDisplayName.EqualTo(DisplayName))
608   Записывает в Binding->ActionDisplayName значение DisplayName
610   Если (const UWidget* BoundWidget = Binding->BoundWidget.Get())
612     Если (const UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(*BoundWidget))
614       Вызывает ActionRouter->OnBoundActionsUpdated().Broadcast()
```

<a id="sym-599647"></a>

## FUIActionBindingHandle::GetDisplayInActionBar

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 620 · function

```
bool FUIActionBindingHandle::GetDisplayInActionBar() const
```

AST · строки 620–630

```
622 Объявляет — bool bDisplayInActionBar = false;
624 Если (const FUIActionBinding* Binding = FUIActionBinding::FindBinding(*this).Get())
626   Записывает в bDisplayInActionBar значение Binding->bDisplayInActionBar
629 Возвращает bDisplayInActionBar
```

<a id="sym-599648"></a>

## FUIActionBindingHandle::SetDisplayInActionBar

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 632 · function

```
void FUIActionBindingHandle::SetDisplayInActionBar(const bool bDisplayInActionBar)
```

AST · строки 632–648

```
634 Объявляет — FUIActionBinding* Binding = FUIActionBinding::FindBinding(*this).Get();
636 Если (Binding && Binding->bDisplayInActionBar != bDisplayInActionBar)
638   Записывает в Binding->bDisplayInActionBar значение bDisplayInActionBar
640   Если (const UWidget* BoundWidget = Binding->BoundWidget.Get())
642     Если (const UCommonUIActionRouterBase* ActionRouter = UCommonUIActionRouterBase::Get(*BoundWidget))
644       Вызывает ActionRouter->OnBoundActionsUpdated().Broadcast()
```

<a id="sym-599649"></a>

## FUIActionBindingHandle::GetBoundWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 650 · function

```
const UWidget * FUIActionBindingHandle::GetBoundWidget() const
```

AST · строки 650–657

```
652 Если (TSharedPtr<const FUIActionBinding> Binding = FUIActionBinding::FindBinding(*this))
654   Возвращает Binding->BoundWidget.Get()
656 Возвращает nullptr
```

<a id="sym-599650"></a>

## FUIActionBindingHandle::GetBoundLocalPlayer

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 659 · function

```
ULocalPlayer * FUIActionBindingHandle::GetBoundLocalPlayer() const
```

AST · строки 659–677

```
661 Если (TSharedPtr<const FUIActionBinding> Binding = FUIActionBinding::FindBinding(*this))
663   Если (const UWidget* BoundWidget = Binding->BoundWidget.Get())
665     Объявляет — const UGameInstance* GameInstance = BoundWidget->GetGameInstance();
666     Если (GameInstance && Binding->UserIndex != INDEX_NONE)
668       Возвращает GameInstance->GetLocalPlayerByIndex(Binding->UserIndex)
670     Иначе
672       Возвращает BoundWidget->GetOwningLocalPlayer()
676 Возвращает nullptr
```

<a id="sym-599651"></a>

## FUIInputConfig::FUIInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 684 · function

```
FUIInputConfig::FUIInputConfig()
```

AST · строки 684–688

```
685 Инициализирует — : InputMode(ECommonInputMode::Menu) , MouseCaptureMode(EMouseCaptureMode::NoCapture) , MouseLockMode(EMouseLockMode::DoNotLock)
688 Пустое тело функции.
```

<a id="sym-599652"></a>

## FUIInputConfig::FUIInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 690 · function

```
FUIInputConfig::FUIInputConfig(ECommonInputMode InInputMode,EMouseCaptureMode InMouseCaptureMode,bool bInHideCursorDuringViewportCapture)
```

AST · строки 690–705

```
691 Инициализирует — : InputMode(InInputMode) , MouseCaptureMode(InMouseCaptureMode) , bHideCursorDuringViewportCapture(bInHideCursorDuringViewportCapture)
695 Выбор ветви — switch (MouseCaptureMode)
697   Ветка EMouseCaptureMode::CapturePermanently
698   Ветка EMouseCaptureMode::CapturePermanently_IncludingInitialMouseDown
699     Записывает в MouseLockMode значение EMouseLockMode::LockOnCapture
700     Выходит из ближайшего цикла или switch — break;
701   Ветка default
702     Записывает в MouseLockMode значение EMouseLockMode::DoNotLock
703     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-599653"></a>

## FUIInputConfig::FUIInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 707 · function

```
FUIInputConfig::FUIInputConfig(ECommonInputMode InInputMode,EMouseCaptureMode InMouseCaptureMode,EMouseLockMode InMouseLockMode,bool bInHideCursorDuringViewportCapture)
```

AST · строки 707–712

```
708 Инициализирует — : InputMode(InInputMode) , MouseCaptureMode(InMouseCaptureMode) , MouseLockMode(InMouseLockMode) , bHideCursorDuringViewportCapture(bInHideCursorDuringViewportCapture)
712 Пустое тело функции.
```

<a id="sym-599654"></a>

## FUIInputConfig::ToString

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 714 · function

```
FString FUIInputConfig::ToString() const
```

AST · строки 714–725

```
716 Объявляет — TStringBuilder<1024> Builder;
718 Вызывает Builder.Appendf(TEXT("bIgnoreMoveInput: %u\n"), bIgnoreMoveInput)
719 Вызывает Builder.Appendf(TEXT("bIgnoreLookInput: %u\n"), bIgnoreLookInput)
720 Вызывает Builder.Appendf(TEXT("InputMode: %s\n"), *UEnum::GetValueAsString(InputMode))
721 Вызывает Builder.Appendf(TEXT("MouseCaptureMode: %s\n"), *UEnum::GetValueAsString(MouseCaptureMode))
722 Вызывает Builder.Appendf(TEXT("bHideCursorDuringViewportCapture: %u\n"), bHideCursorDuringViewportCapture)
724 Возвращает Builder.ToString()
```

<a id="sym-599655"></a>

## FActionRouterBindingCollection::FActionRouterBindingCollection

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 731 · function

```
FActionRouterBindingCollection::FActionRouterBindingCollection(UCommonUIActionRouterBase & OwningRouter)
```

AST · строки 731–733

```
732 Инициализирует — : ActionRouterPtr(&OwningRouter)
733 Пустое тело функции.
```

<a id="sym-599656"></a>

## FActionRouterBindingCollection::ProcessHoldInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 735 · function

```
EProcessHoldActionResult FActionRouterBindingCollection::ProcessHoldInput(ECommonInputMode ActiveInputMode,FKey Key,EInputEvent InputEvent,int32 UserIndex) const
```

AST · строки 735–844

```
737 Перебор — for (FUIActionBindingHandle BindingHandle : ActionBindings)
739   Если (TSharedPtr<FUIActionBinding> Binding = FUIActionBinding::FindBinding(BindingHandle))
741     Если (Binding->UserIndex == UserIndex && (ActiveInputMode == ECommonInputMode::All || ActiveInputMode == Binding->InputMode))
744       Если (CommonUI::IsEnhancedInputSupportEnabled() && bEnhancedInputDynamicallyResolveHoldKeysForInputAction && Binding->InputAction.IsValid())
746         Вызывает Binding->HoldMappings.Empty()
748         Если (const UInputAction* InputAction = Binding->InputAction.Get())
751           Перебор — for (const TObjectPtr<UInputTrigger>& Trigger : InputAction->Triggers)
753             Если (const UInputTriggerHold* HoldTrigger = Cast<UInputTriggerHold>(Trigger))
755               Если (HoldTrigger->HoldTimeThreshold <= 0.0f)
757                 Переходит к следующей итерации — continue;
760               Объявляет — TArray<FKey> InputActionKeys;
761               Вызывает CommonUI::GetEnhancedInputActionKeys(BindingHandle.GetBoundLocalPlayer(), InputAction, InputActionKeys)
763               Перебор — for (const FKey& InputActionKey : InputActionKeys)
765                 Если (InputActionKey.IsSameResolvedKey(Key))
767                   Вызывает Binding->HoldMappings.Emplace(FUIActionKeyMapping(InputActionKey, HoldTrigger->HoldTimeThreshold, 0.f))
768                   Выходит из ближайшего цикла или switch — break;
772               Выходит из ближайшего цикла или switch — break;
778       Перебор — for (const FUIActionKeyMapping& HoldMapping : Binding->HoldMappings)
780         Объявляет — EProcessHoldActionResult ProcessResult = EProcessHoldActionResult::Unhandled;
782         Вызывает check(HoldMapping.HoldTime > 0.f)
785         Объявляет — const bool bIsDisplayedPersistentAction = Binding->bIsPersistent && Binding->bDisplayInActionBar;
786         Если (HoldMapping.Key.IsSameResolvedKey(Key) && (bIsDisplayedPersistentAction || IsWidgetReachableForInput(Binding->BoundWidget.Get())))
788           Если (InputEvent == IE_Pressed)
790             Вызывает Binding->BeginHold()
791             Записывает в ProcessResult значение EProcessHoldActionResult::Handled
792             Вызывает Binding->OnHoldActionPressed.Broadcast()
794           Иначе
794             Если (Binding->IsHoldActive())
796               Если (InputEvent == IE_Repeat)
798                 Если (Binding->UpdateHold(HoldMapping.HoldTime))
800                   Записывает в ProcessResult значение EProcessHoldActionResult::Handled
803               Иначе
803                 Если (InputEvent == IE_Released)
805                   Объявляет — const float SecondsHeld = Binding->GetSecondsHeld();
807                   Вызывает Binding->OnHoldActionReleased.Broadcast()
809                   Вызывает UE_LOGF(LogUIActionRouter, VeryVerbose, "Hold released: %ls after %f", *Binding->ActionName.ToString(), SecondsHeld)
811                   Если (HoldMapping.HoldRollbackTime <= UE_SMALL_NUMBER)
813                     Вызывает Binding->OnHoldActionProgressed.Broadcast(0.f)
814                     Вызывает Binding->CancelHold()
816                   Иначе
818                     Вызывает Binding->CancelHold()
819                     Вызывает Binding->BeginRollback(HoldMapping.HoldRollbackTime, HoldMapping.HoldTime, Binding->Handle)
822                   Если (!bAlwaysWaitForHoldActionToComplete)
824                     Объявляет — static const float PressToHoldThreshold = 0.25f;
825                     Если (SecondsHeld <= PressToHoldThreshold && SecondsHeld < HoldMapping.HoldTime)
827                       Записывает в ProcessResult значение EProcessHoldActionResult::GeneratePress
833           Если (Binding->bConsumesInput)
835             Возвращает ProcessResult
843 Возвращает EProcessHoldActionResult::Unhandled
```

<a id="sym-599657"></a>

## FActionRouterBindingCollection::ProcessNormalInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 846 · function

```
bool FActionRouterBindingCollection::ProcessNormalInput(ECommonInputMode ActiveInputMode,FKey Key,EInputEvent InputEvent,int32 UserIndex) const
```

AST · строки 846–923

```
848 Перебор — for (FUIActionBindingHandle BindingHandle : ActionBindings)
850   Если (TSharedPtr<FUIActionBinding> Binding = FUIActionBinding::FindBinding(BindingHandle))
852     Если (Binding->UserIndex == UserIndex && (ActiveInputMode == ECommonInputMode::All || ActiveInputMode == Binding->InputMode))
854       Объявляет — auto TryConsumeInput = [&](const FKey& InKey, const UInputAction* InInputAction) { // A persistent displayed action skips the normal rules for reachability, since it'll always appear in a bound action bar
					const bool bIsDisplayedPersistentAction = Binding->bIsPersistent && Binding->bDisplayInActionBar;
					if (InKey.IsSameResolvedKey(Key) && Binding->InputEvent == InputEvent && (bIsDisplayedPersistentAction || IsWidgetReachableForInput(Binding->BoundWidget.Get())))
					{
						UE_LOGF(LogUIActionRouter, VeryVerbose, "Process normal input: %ls (key: %ls)", *Binding->ActionName.ToString(), *Key.ToString());
						
						// Just in case this was in the middle of a hold process with a different key, reset now
						Binding->CancelHold();

						// If injecting enhanced input. don't fire 'OnExecuteAction' since that can be manually done if desired in BP bool bEnhancedInputInjected = false; if (InInputAction) { if (TObjectPtr<const UCommonInputMetadata> CommonInputMetadata = CommonUI::GetEnhancedInputActionMetadata(InInputAction)) { // Non generic actions should inject enhanced input so users can bind to enhanced input events if (!CommonInputMetadata->bIsGenericInputAction) { FInputActionValue RawValue = FInputActionValue(true); CommonUI::InjectEnhancedInputForAction(GetActionRouter().GetLocalPlayerChecked(), InInputAction, RawValue); bEnhancedInputInjected = true; } } } if (!bEnhancedInputInjected) { Binding->OnExecuteAction.ExecuteIfBound(); } if (Binding->bConsumesInput) { return true; } } return false; };
896       Если (CommonUI::IsEnhancedInputSupportEnabled() && Binding->InputAction.IsValid())
898         Если (const UInputAction* InputAction = Binding->InputAction.Get())
900           Объявляет — TArray<FKey> InputActionKeys;
901           Вызывает CommonUI::GetEnhancedInputActionKeys(BindingHandle.GetBoundLocalPlayer(), InputAction, InputActionKeys)
902           Перебор — for (const FKey& InputActionKey : InputActionKeys)
904             Если (TryConsumeInput(InputActionKey, InputAction))
906               Возвращает true
912       Перебор — for (const FUIActionKeyMapping& KeyMapping : Binding->NormalMappings)
914         Если (TryConsumeInput(KeyMapping.Key, nullptr))
916           Возвращает true
922 Возвращает false
```

<a id="sym-599658"></a>

## FActionRouterBindingCollection::ProcessNormalInput::__anon3d7106c10402

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 855 · function

```
FActionRouterBindingCollection::ProcessNormalInput::__anon3d7106c10402(const FKey& InKey, const UInputAction* InInputAction)
```

Лямбда AST · строки 855–893

```
854 Захват лямбды — [&]
857 Объявляет — const bool bIsDisplayedPersistentAction = Binding->bIsPersistent && Binding->bDisplayInActionBar;
858 Если (InKey.IsSameResolvedKey(Key) && Binding->InputEvent == InputEvent && (bIsDisplayedPersistentAction || IsWidgetReachableForInput(Binding->BoundWidget.Get())))
860   Вызывает UE_LOGF(LogUIActionRouter, VeryVerbose, "Process normal input: %ls (key: %ls)", *Binding->ActionName.ToString(), *Key.ToString())
863   Вызывает Binding->CancelHold()
866   Объявляет — bool bEnhancedInputInjected = false;
867   Если (InInputAction)
869     Если (TObjectPtr<const UCommonInputMetadata> CommonInputMetadata = CommonUI::GetEnhancedInputActionMetadata(InInputAction))
872       Если (!CommonInputMetadata->bIsGenericInputAction)
874         Объявляет — FInputActionValue RawValue = FInputActionValue(true);
875         Вызывает CommonUI::InjectEnhancedInputForAction(GetActionRouter().GetLocalPlayerChecked(), InInputAction, RawValue)
876         Записывает в bEnhancedInputInjected значение true
881   Если (!bEnhancedInputInjected)
883     Вызывает Binding->OnExecuteAction.ExecuteIfBound()
886   Если (Binding->bConsumesInput)
888     Возвращает true
892 Возвращает false
```

<a id="sym-599659"></a>

## FActionRouterBindingCollection::IsWidgetReachableForInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 925 · function

```
bool FActionRouterBindingCollection::IsWidgetReachableForInput(const UWidget * Widget) const
```

AST · строки 925–942

```
927 Если (TSharedPtr<SWidget> SlateWidget = Widget ? Widget->GetCachedWidget() : nullptr)
930   Цикл с условием — while (SlateWidget)
932     Если (!CanWidgetReceiveInput(*SlateWidget))
934       Возвращает false
936     Записывает в SlateWidget значение SlateWidget->GetParentWidget()
938   Возвращает true
941 Возвращает false
```

<a id="sym-599660"></a>

## FActionRouterBindingCollection::RemoveBindings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 944 · function

```
void FActionRouterBindingCollection::RemoveBindings(const TArray<FUIActionBindingHandle> & WidgetBindings)
```

AST · строки 944–950

```
946 Перебор — for (FUIActionBindingHandle BindingToRemove : WidgetBindings)
948   Вызывает RemoveBinding(BindingToRemove)
```

<a id="sym-599661"></a>

## FActionRouterBindingCollection::AddBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 952 · function

```
void FActionRouterBindingCollection::AddBinding(FUIActionBinding & Binding)
```

AST · строки 952–983

```
954 Если (ensure(!ActionBindings.Contains(Binding.Handle)))
956   Объявляет — int32 IndexToInsertBinding = ActionBindings.Num();
957   Цикл — for (int32 Index = ActionBindings.Num() - 1; Index >= 0; Index--)
959     Если (TSharedPtr<const FUIActionBinding> UIActionBinding = FUIActionBinding::FindBinding(ActionBindings[Index]))
961       Если (UIActionBinding->PriorityWithinCollection < Binding.PriorityWithinCollection)
963         Записывает в IndexToInsertBinding значение Index
964         Переходит к следующей итерации — continue;
967     Выходит из ближайшего цикла или switch — break;
969   Вызывает ActionBindings.Insert(Binding.Handle, IndexToInsertBinding)
971   Записывает в Binding.OwningCollection значение AsShared()
973   Если (Binding.HoldMappings.Num() > 0)
975     Операция — ++HoldBindingsCount
978   Если (IsReceivingInput())
980     Вызывает GetActionRouter().OnBoundActionsUpdated().Broadcast()
```

<a id="sym-599662"></a>

## FActionRouterBindingCollection::RemoveBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 985 · function

```
void FActionRouterBindingCollection::RemoveBinding(FUIActionBindingHandle BindingHandle)
```

AST · строки 985–1005

```
987 Если (ActionBindings.Remove(BindingHandle) > 0)
989   Если (TSharedPtr<FUIActionBinding> UIBinding = FUIActionBinding::FindBinding(BindingHandle))
991     Вызывает UIBinding->OwningCollection.Reset()
993     Если (UIBinding->HoldMappings.Num() > 0)
995       Операция — --HoldBindingsCount
996       Вызывает ensure(HoldBindingsCount >= 0)
1000   Если (IsReceivingInput())
1002     Вызывает GetActionRouter().OnBoundActionsUpdated().Broadcast()
```

<a id="sym-599663"></a>

## FActionRouterBindingCollection::GetOwnerControllerId

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1007 · function

```
int32 FActionRouterBindingCollection::GetOwnerControllerId() const
```

AST · строки 1007–1010

```
1009 Возвращает GetActionRouter().GetLocalPlayerChecked()->GetControllerId()
```

<a id="sym-599664"></a>

## FActionRouterBindingCollection::GetOwnerUserIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1012 · function

```
int32 FActionRouterBindingCollection::GetOwnerUserIndex() const
```

AST · строки 1012–1015

```
1014 Возвращает GetActionRouter().GetLocalPlayerIndex()
```

<a id="sym-599665"></a>

## FActionRouterBindingCollection::DebugDumpActionBindings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1017 · function

```
void FActionRouterBindingCollection::DebugDumpActionBindings(FString & OutputStr,int32 IndentSpaces) const
```

AST · строки 1017–1026

```
1019 Перебор — for (FUIActionBindingHandle Handle : ActionBindings)
1021   Если (TSharedPtr<const FUIActionBinding> UIActionBinding = FUIActionBinding::FindBinding(Handle))
1023     Вызывает OutputStr.Appendf(TEXT("\n%s-%s"), FCString::Spc(IndentSpaces), *UIActionBinding->ToDebugString())
```

<a id="sym-599666"></a>

## FActivatableTreeNode::FActivatableTreeNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1032 · function

```
FActivatableTreeNode::FActivatableTreeNode(UCommonUIActionRouterBase & OwningRouter,UCommonActivatableWidget & ActivatableWidget)
```

AST · строки 1032–1039

```
1033 Инициализирует — : FActionRouterBindingCollection(OwningRouter) , RepresentedWidget(&ActivatableWidget)
1036 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1037   Записывает в DebugWidgetName значение ActivatableWidget.GetName()
```

<a id="sym-599667"></a>

## FActivatableTreeNode::FActivatableTreeNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1041 · function

```
FActivatableTreeNode::FActivatableTreeNode(UCommonUIActionRouterBase & OwningRouter,UCommonActivatableWidget & ActivatableWidget,const FActivatableTreeNodeRef & InParent)
```

AST · строки 1041–1045

```
1042 Инициализирует — : FActivatableTreeNode(OwningRouter, ActivatableWidget)
1044 Записывает в Parent значение InParent
```

<a id="sym-599668"></a>

## FActivatableTreeNode::IsWidgetReachableForInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1047 · function

```
bool FActivatableTreeNode::IsWidgetReachableForInput(const UWidget * Widget) const
```

AST · строки 1047–1076

```
1057 Если (TSharedPtr<SWidget> SlateWidget = Widget ? Widget->GetCachedWidget() : nullptr)
1059   Вызывает check(RepresentedWidget.IsValid())
1060   Объявляет — TSharedPtr<SWidget> RepresentedSlateWidget = RepresentedWidget->GetCachedWidget();
1061   Если (ensure(RepresentedSlateWidget))
1063     Цикл с условием — while (SlateWidget && SlateWidget != RepresentedSlateWidget)
1065       Если (!CanWidgetReceiveInput(*SlateWidget))
1067         Возвращает false
1069       Записывает в SlateWidget значение SlateWidget->GetParentWidget()
1071     Возвращает true
1075 Возвращает false
```

<a id="sym-599669"></a>

## FActivatableTreeNode::~FActivatableTreeNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1078 · function

```
FActivatableTreeNode::~FActivatableTreeNode()
```

AST · строки 1078–1088

```
1080 Если (bCanReceiveInput && ActionRouterPtr.IsValid())
1086   Вызывает HandleWidgetDeactivated()
```

<a id="sym-599670"></a>

## FActivatableTreeNode::ProcessHoldInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1090 · function

```
EProcessHoldActionResult FActivatableTreeNode::ProcessHoldInput(ECommonInputMode ActiveInputMode,FKey Key,EInputEvent InputEvent,int32 UserIndex) const
```

AST · строки 1090–1105

```
1092 Если (IsReceivingInput())
1094   Перебор — for (const FActivatableTreeNodeRef& ChildNode : Children)
1096     Объявляет — EProcessHoldActionResult ChildResult = ChildNode->ProcessHoldInput(ActiveInputMode, Key, InputEvent, UserIndex);
1097     Если (ChildResult != EProcessHoldActionResult::Unhandled)
1099       Возвращает ChildResult
1102   Возвращает FActionRouterBindingCollection::ProcessHoldInput(ActiveInputMode, Key, InputEvent, UserIndex)
1104 Возвращает EProcessHoldActionResult::Unhandled
```

<a id="sym-599671"></a>

## FActivatableTreeNode::ProcessNormalInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1107 · function

```
bool FActivatableTreeNode::ProcessNormalInput(ECommonInputMode ActiveInputMode,FKey Key,EInputEvent InputEvent,int32 UserIndex) const
```

AST · строки 1107–1121

```
1109 Если (IsReceivingInput())
1111   Перебор — for (const FActivatableTreeNodeRef& ChildNode : Children)
1113     Если (ChildNode->ProcessNormalInput(ActiveInputMode, Key, InputEvent, UserIndex))
1115       Возвращает true
1118   Возвращает FActionRouterBindingCollection::ProcessNormalInput(ActiveInputMode, Key, InputEvent, UserIndex)
1120 Возвращает false
```

<a id="sym-599672"></a>

## FActivatableTreeNode::IsWidgetValid

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1123 · function

```
bool FActivatableTreeNode::IsWidgetValid() const
```

Возвращает результат RepresentedWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1123–1126

```
1125 Возвращает RepresentedWidget.IsValid()
```

<a id="sym-599673"></a>

## FActivatableTreeNode::IsWidgetActivated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1128 · function

```
bool FActivatableTreeNode::IsWidgetActivated() const
```

AST · строки 1128–1137

```
1130 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1131   Вызывает UE_CLOGF(!RepresentedWidget.IsValid(), LogUIActionRouter, Warning, "Represented Widget not Valid: %ls - %ls", *DebugWidgetName, Parent.IsValid() ? *Parent.Pin()->DebugWidgetName : TEXT("No Parent"))
1136 Возвращает ensure(RepresentedWidget.IsValid()) && RepresentedWidget->IsActivated()
```

<a id="sym-599674"></a>

## FActivatableTreeNode::DoesWidgetSupportActivationFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1139 · function

```
bool FActivatableTreeNode::DoesWidgetSupportActivationFocus() const
```

AST · строки 1139–1142

```
1141 Возвращает ensure(RepresentedWidget.IsValid()) && RepresentedWidget->SupportsActivationFocus()
```

<a id="sym-599675"></a>

## FActivatableTreeNode::AddChildNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1144 · function

```
FActivatableTreeNodeRef FActivatableTreeNode::AddChildNode(UCommonActivatableWidget & InActivatableWidget)
```

AST · строки 1144–1153

```
1146 Вызывает InActivatableWidget.OnSlateReleased().AddSP(this, &FActivatableTreeNode::HandleChildSlateReleased, &InActivatableWidget)
1148 Объявляет — FActivatableTreeNodeRef NewNode = MakeShareable(new FActivatableTreeNode(GetActionRouter(), InActivatableWidget, SharedThis(this)));
1149 Вызывает NewNode->Init()
1150 Вызывает Children.Add(NewNode)
1152 Возвращает NewNode
```

<a id="sym-599676"></a>

## FActivatableTreeNode::CacheFocusRestorationTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1155 · function

```
void FActivatableTreeNode::CacheFocusRestorationTarget()
```

AST · строки 1155–1165

```
1157 Объявляет — TSharedPtr<SWidget> FocusedWidget = FSlateApplication::Get().GetUserFocusedWidget(GetOwnerUserIndex());
1158 Объявляет — UCommonActivatableWidget* FocusedActivatableWidget = FocusedWidget ? UCommonUIActionRouterBase::FindActivatable(FocusedWidget, GetActionRouter().GetLocalPlayerChecked()) : nullptr;
1160 Если (FocusedWidget != FocusRestorationTarget.Pin() && (!FocusedWidget || (FocusedActivatableWidget && IsWidgetInNodeHierarchy(FocusedActivatableWidget, *this))))
1162   Вызывает UE_LOGF(LogUIActionRouter, VeryVerbose, "FocusRestorationTarget for [%ls] changed from [%ls] to [%ls]", *GetNameSafe(GetWidget()), *FReflectionMetaData::GetWidgetDebugInfo(FocusRestorationTarget.Pin().Get()), *FReflectionMetaData::GetWidgetDebugInfo(FocusedWidget.Get()))
1163   Записывает в FocusRestorationTarget значение FocusedWidget
```

<a id="sym-599677"></a>

## FActivatableTreeNode::GetFocusFallbackTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1167 · function

```
TSharedPtr<SWidget> FActivatableTreeNode::GetFocusFallbackTarget() const
```

Возвращает результат FocusRestorationTarget.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1167–1170

```
1169 Возвращает FocusRestorationTarget.Pin()
```

<a id="sym-599678"></a>

## FActivatableTreeNode::GetLastPaintLayer

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1172 · function

```
int32 FActivatableTreeNode::GetLastPaintLayer() const
```

AST · строки 1172–1183

```
1174 Если (TSharedPtr<SWidget> CachedSlate = RepresentedWidget.IsValid() ? RepresentedWidget->GetCachedWidget() : nullptr)
1176   Если (!CachedSlate->GetVisibility().IsVisible())
1178     Возвращает INDEX_NONE
1180   Возвращает CachedSlate->GetPersistentState().LayerId
1182 Возвращает INDEX_NONE
```

<a id="sym-599679"></a>

## FActivatableTreeNode::FindDesiredInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1185 · function

```
TOptional<FUIInputConfig> FActivatableTreeNode::FindDesiredInputConfig() const
```

AST · строки 1185–1201

```
1187 Объявляет — TOptional<FUIInputConfig> DesiredConfig = ensure(RepresentedWidget.IsValid()) ? RepresentedWidget->GetDesiredInputConfig() : TOptional<FUIInputConfig>();
1188 Объявляет — TOptional<FUIInputConfig> ActionDomainDesiredConfig = FindDesiredActionDomainInputConfig();
1190 Если (ActionDomainDesiredConfig.IsSet() && !DesiredConfig.IsSet())
1192   Возвращает ActionDomainDesiredConfig
1195 Если (!DesiredConfig.IsSet() && Parent.IsValid())
1197   Записывает в DesiredConfig значение Parent.Pin()->FindDesiredInputConfig()
1200 Возвращает DesiredConfig
```

<a id="sym-599680"></a>

## FActivatableTreeNode::FindDesiredActionDomainInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1203 · function

```
TOptional<FUIInputConfig> FActivatableTreeNode::FindDesiredActionDomainInputConfig() const
```

AST · строки 1203–1208

```
1205 Объявляет — UCommonInputActionDomain* ActionDomain = ensure(RepresentedWidget.IsValid()) ? RepresentedWidget->GetCalculatedActionDomain().Get() : nullptr;
1206 Объявляет — const bool bHasActionDomainConfig = ActionDomain && ActionDomain->bUseActionDomainDesiredInputConfig;
1207 Возвращает bHasActionDomainConfig ? FUIInputConfig(ActionDomain->InputMode, ActionDomain->MouseCaptureMode) : TOptional<FUIInputConfig>()
```

<a id="sym-599681"></a>

## FActivatableTreeNode::FindActivationMetadata

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1210 · function

```
FActivationMetadata FActivatableTreeNode::FindActivationMetadata() const
```

AST · строки 1210–1224

```
1212 Объявляет — TOptional<FActivationMetadata> DesiredConfig = ensure(RepresentedWidget.IsValid()) ? RepresentedWidget->GetActivationMetadata() : TOptional<FActivationMetadata>();
1213 Если (!DesiredConfig.IsSet() && Parent.IsValid())
1215   Записывает в DesiredConfig значение Parent.Pin()->FindActivationMetadata()
1218 Если (DesiredConfig.IsSet())
1220   Возвращает DesiredConfig.GetValue()
1223 Возвращает FActivationMetadata()
```

<a id="sym-599682"></a>

## FActivatableTreeNode::AddScrollRecipient

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1226 · function

```
void FActivatableTreeNode::AddScrollRecipient(const UWidget & ScrollRecipient)
```

Передаёт управление ScrollRecipients.AddUnique с аргументами &ScrollRecipient. Сам вызов записан как отдельная инструкция.

AST · строки 1226–1229

```
1228 Вызывает ScrollRecipients.AddUnique(&ScrollRecipient)
```

<a id="sym-599683"></a>

## FActivatableTreeNode::RemoveScrollRecipient

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1231 · function

```
void FActivatableTreeNode::RemoveScrollRecipient(const UWidget & ScrollRecipient)
```

Передаёт управление ScrollRecipients.Remove с аргументами &ScrollRecipient. Сам вызов записан как отдельная инструкция.

AST · строки 1231–1234

```
1233 Вызывает ScrollRecipients.Remove(&ScrollRecipient)
```

<a id="sym-599684"></a>

## FActivatableTreeNode::AddInputPreprocessor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1236 · function

```
void FActivatableTreeNode::AddInputPreprocessor(const TSharedRef<IInputProcessor> & InputPreprocessor,const FInputPreprocessorRegistrationKey & RegistrationInfo)
```

AST · строки 1236–1243

```
1238 Вызывает RegisteredPreprocessors.Emplace(FInputPreprocessorRegistration{ RegistrationInfo, InputPreprocessor })
1239 Если (IsReceivingInput())
1241   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(InputPreprocessor, RegistrationInfo)
```

<a id="sym-599685"></a>

## FActivatableTreeNode::GetRoot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1245 · function

```
FActivatableTreeRootRef FActivatableTreeNode::GetRoot() const
```

AST · строки 1245–1253

```
1247 Если (Parent.IsValid())
1249   Возвращает Parent.Pin()->GetRoot()
1252 Возвращает StaticCastSharedRef<FActivatableTreeRoot>(SharedThis(const_cast<FActivatableTreeNode*>(this)))
```

<a id="sym-599686"></a>

## FActivatableTreeNode::AppendAllActiveActions

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1255 · function

```
void FActivatableTreeNode::AppendAllActiveActions(TArray<FUIActionBindingHandle> & BoundActions) const
```

AST · строки 1255–1266

```
1257 Если (IsReceivingInput())
1259   Вызывает BoundActions.Append(ActionBindings)
1261   Перебор — for (const FActivatableTreeNodeRef& ChildNode : Children)
1263     Вызывает ChildNode->AppendAllActiveActions(BoundActions)
```

<a id="sym-599687"></a>

## FActivatableTreeNode::AppendValidScrollRecipients

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1268 · function

```
void FActivatableTreeNode::AppendValidScrollRecipients(TArray<const UWidget * > & AllScrollRecipients) const
```

AST · строки 1268–1290

```
1270 Если (IsReceivingInput())
1272   Цикл — for (int32 RecipientIdx = 0; RecipientIdx < ScrollRecipients.Num(); ++RecipientIdx)
1274     Если (const UWidget* ScrollRecipient = ScrollRecipients[RecipientIdx].Get())
1276       Вызывает AllScrollRecipients.Add(ScrollRecipient)
1278     Иначе
1280       Вызывает ScrollRecipients.RemoveAt(RecipientIdx)
1281       Операция — --RecipientIdx
1285   Перебор — for (const FActivatableTreeNodeRef& ChildNode : Children)
1287     Вызывает ChildNode->AppendValidScrollRecipients(AllScrollRecipients)
```

<a id="sym-599688"></a>

## FActivatableTreeNode::DebugDumpRecursive

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1292 · function

```
void FActivatableTreeNode::DebugDumpRecursive(FString & OutputStr,int32 Depth,bool bIncludeActions,bool bIncludeChildren,bool bIncludeInactive) const
```

AST · строки 1292–1337

```
1294 Если (!bIncludeInactive && !IsWidgetActivated())
1296   Завершает вызов без значения
1299 Объявляет — static int32 SpacesPerDepthLevel = 4;
1300 Объявляет — const int32 DepthSpacing = FMath::Min(TCStringSpcHelper<TCHAR>::MAX_SPACES - 1, Depth * SpacesPerDepthLevel);
1302 Если (RepresentedWidget.IsValid())
1304   Объявляет — TSharedPtr<SWidget> CachedWidget = RepresentedWidget->GetCachedWidget();
1306   Объявляет — const int32 LayerId = CachedWidget.IsValid() ? CachedWidget->GetPersistentState().LayerId : INDEX_NONE;
1310   Вызывает OutputStr.Appendf( TEXT("\n%s%s: IsActivated? [%s]. LayerId=[%d]. [%d] Normal Bindings. SupportsActivationFocus [%s]"), FCString::Spc(DepthSpacing), *RepresentedWidget->GetName(), *LexToString(RepresentedWidget->IsActivated()), LayerId, ActionBindings.Num(), *LexToString(RepresentedWidget->SupportsActivationFocus()) )
1320 Иначе
1322   Вызывает OutputStr.Appendf(TEXT("\n%s!!INVALID NODE!! [%d] Action Bindings."), FCString::Spc(DepthSpacing), ActionBindings.Num())
1325 Если (bIncludeActions)
1327   Вызывает DebugDumpActionBindings(OutputStr, DepthSpacing)
1330 Если (bIncludeChildren)
1332   Перебор — for (const FActivatableTreeNodeRef& ChildNode : Children)
1334     Вызывает ChildNode->DebugDumpRecursive(OutputStr, Depth + 1, bIncludeActions, true, bIncludeInactive)
```

<a id="sym-599689"></a>

## FActivatableTreeNode::IsParentOfWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1339 · function

```
bool FActivatableTreeNode::IsParentOfWidget(const TSharedPtr<SWidget> & SlateWidget,EIsParentSearchType ParentSearchType) const
```

AST · строки 1339–1352

```
1341 Если (SlateWidget && ensure(RepresentedWidget.IsValid()))
1343   Объявляет — TSharedPtr<SWidget> CachedWidget = RepresentedWidget->GetCachedWidget();
1344   Объявляет — TSharedPtr<SWidget> ParentWidget = (ParentSearchType == ExcludeSelf) ? SlateWidget->GetParentWidget() : SlateWidget;
1345   Цикл с условием — while (ParentWidget && ParentWidget != CachedWidget)
1347     Записывает в ParentWidget значение ParentWidget->GetParentWidget()
1349   Возвращает ParentWidget != nullptr
1351 Возвращает false
```

<a id="sym-599690"></a>

## FActivatableTreeNode::IsExclusiveParentOfWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1354 · function

```
bool FActivatableTreeNode::IsExclusiveParentOfWidget(const TSharedPtr<SWidget> & SlateWidget) const
```

AST · строки 1354–1368

```
1356 Если (IsParentOfWidget(SlateWidget, ExcludeSelf))
1358   Перебор — for (const FActivatableTreeNodeRef& ChildNode : GetChildren())
1360     Если (ChildNode->DoesWidgetSupportActivationFocus() && ChildNode->IsParentOfWidget(SlateWidget, ExcludeSelf))
1362       Возвращает false
1365   Возвращает true
1367 Возвращает false
```

<a id="sym-599691"></a>

## FActivatableTreeNode::Init

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1370 · function

```
void FActivatableTreeNode::Init()
```

AST · строки 1370–1378

```
1372 Вызывает RepresentedWidget->OnActivated().AddSP(this, &FActivatableTreeNode::HandleWidgetActivated)
1373 Вызывает RepresentedWidget->OnDeactivated().AddSP(this, &FActivatableTreeNode::HandleWidgetDeactivated)
1374 Если (RepresentedWidget->IsActivated())
1376   Вызывает HandleWidgetActivated()
```

<a id="sym-599692"></a>

## FActivatableTreeNode::SetCanReceiveInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1380 · function

```
void FActivatableTreeNode::SetCanReceiveInput(bool bInCanReceiveInput)
```

AST · строки 1380–1400

```
1382 Если (bInCanReceiveInput != bCanReceiveInput && (!bInCanReceiveInput || IsWidgetActivated()))
1385   Записывает в bCanReceiveInput значение bInCanReceiveInput
1386   Если (bCanReceiveInput)
1388     Вызывает RegisterPreprocessors()
1390   Иначе
1392     Вызывает UnregisterPreprocessors()
1395   Перебор — for (const FActivatableTreeNodePtr ChildNode : Children)
1397     Вызывает ChildNode->SetCanReceiveInput(bInCanReceiveInput)
```

<a id="sym-599693"></a>

## FActivatableTreeNode::HandleWidgetActivated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1402 · function

```
void FActivatableTreeNode::HandleWidgetActivated()
```

AST · строки 1402–1420

```
1404 Вызывает OnActivated.ExecuteIfBound()
1406 Объявляет — FActivatableTreeNodePtr ParentNode = GetParentNode();
1407 Если (ParentNode && ParentNode->IsReceivingInput())
1409   Вызывает SetCanReceiveInput(true)
1411   Если (DoesPathSupportActivationFocus())
1413     Вызывает GetRoot()->UpdateLeafmostActiveNode(SharedThis(this))
1415   Иначе
1415     Если (RepresentedWidget.IsValid())
1417       Вызывает UCommonUIActionRouterBase::Get(*RepresentedWidget.Get())->OnBoundActionsUpdated().Broadcast()
```

<a id="sym-599694"></a>

## FActivatableTreeNode::HandleWidgetDeactivated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1422 · function

```
void FActivatableTreeNode::HandleWidgetDeactivated()
```

AST · строки 1422–1451

```
1424 Вызывает OnDeactivated.ExecuteIfBound()
1426 Если (bCanReceiveInput)
1428   Вызывает SetCanReceiveInput(false)
1430   Если (Parent.IsValid())
1432     Если (DoesPathSupportActivationFocus())
1435       Если (FActivatableTreeNodePtr NearestActiveParent = GetParentNode())
1437         Цикл с условием — while (NearestActiveParent && !NearestActiveParent->IsReceivingInput())
1439           Записывает в NearestActiveParent значение NearestActiveParent->GetParentNode()
1442         Вызывает GetActionRouter().UpdateLeafNodeAndConfig(GetRoot(), NearestActiveParent)
1445     Иначе
1447       Вызывает GetActionRouter().OnBoundActionsUpdated().Broadcast()
```

<a id="sym-599695"></a>

## FActivatableTreeNode::HandleChildSlateReleased

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1453 · function

```
void FActivatableTreeNode::HandleChildSlateReleased(UCommonActivatableWidget * ChildWidget)
```

AST · строки 1453–1462

```
1455 Вызывает ChildWidget->OnSlateReleased().RemoveAll(this)
1457 Объявляет — const int32 ChildToRemoveIdx = Children.IndexOfByPredicate([ChildWidget](const FActivatableTreeNodeRef& Node) { return Node->GetWidget() == ChildWidget; });
1458 Если (ensure(ChildToRemoveIdx != INDEX_NONE))
1460   Вызывает Children.RemoveAtSwap(ChildToRemoveIdx)
```

<a id="sym-599696"></a>

## FActivatableTreeNode::HandleChildSlateReleased::__anon3d7106c10502

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1457 · function

```
FActivatableTreeNode::HandleChildSlateReleased::__anon3d7106c10502(const FActivatableTreeNodeRef& Node)
```

Лямбда AST · строки 1457–1457

```
1457 Захват лямбды — [ChildWidget]
1457 Возвращает Node->GetWidget() == ChildWidget
```

<a id="sym-599697"></a>

## FActivatableTreeNode::RegisterPreprocessors

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1464 · function

```
void FActivatableTreeNode::RegisterPreprocessors()
```

AST · строки 1464–1471

```
1466 Вызывает check(IsReceivingInput())
1467 Перебор — for (const FInputPreprocessorRegistration& Registration : RegisteredPreprocessors)
1469   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(Registration.InputProcessor, Registration.Info)
```

<a id="sym-599698"></a>

## FActivatableTreeNode::UnregisterPreprocessors

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1473 · function

```
void FActivatableTreeNode::UnregisterPreprocessors()
```

AST · строки 1473–1480

```
1475 Вызывает check(!IsReceivingInput())
1476 Перебор — for (const FInputPreprocessorRegistration& Registration : RegisteredPreprocessors)
1478   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(Registration.InputProcessor)
```

<a id="sym-599699"></a>

## FActivatableTreeNode::DoesPathSupportActivationFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1482 · function

```
bool FActivatableTreeNode::DoesPathSupportActivationFocus() const
```

AST · строки 1482–1494

```
1485 Объявляет — bool bPathSupportsActivationFocus = DoesWidgetSupportActivationFocus();
1487 Объявляет — FActivatableTreeNodePtr ParentNode = Parent.Pin();
1488 Цикл с условием — while (ParentNode && bPathSupportsActivationFocus)
1490   Записывает в bPathSupportsActivationFocus значение ParentNode->DoesWidgetSupportActivationFocus()
1491   Записывает в ParentNode значение ParentNode->GetParentNode()
1493 Возвращает bPathSupportsActivationFocus
```

<a id="sym-599700"></a>

## FindLeafmostActiveChild

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1500 · function

```
FActivatableTreeNodePtr FindLeafmostActiveChild(const FActivatableTreeNodeRef & CurNode)
```

AST · строки 1500–1522

```
1502 Если (!CurNode->IsWidgetActivated() || !CurNode->DoesWidgetSupportActivationFocus())
1504   Возвращает nullptr
1507 Объявляет — FActivatableTreeNodePtr LeafmostActiveChild;
1508 Перебор — for (const FActivatableTreeNodeRef& ChildNode : CurNode->GetChildren())
1510   Объявляет — FActivatableTreeNodePtr Candidate = FindLeafmostActiveChild(ChildNode);
1511   Если (Candidate && (!LeafmostActiveChild || Candidate->GetLastPaintLayer() > LeafmostActiveChild->GetLastPaintLayer()))
1513     Записывает в LeafmostActiveChild значение Candidate
1517 Если (LeafmostActiveChild)
1519   Возвращает LeafmostActiveChild
1521 Возвращает CurNode
```

<a id="sym-599701"></a>

## FActivatableTreeRoot::Create

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1524 · function

```
FActivatableTreeRootRef FActivatableTreeRoot::Create(UCommonUIActionRouterBase & OwningRouter,UCommonActivatableWidget & ActivatableWidget)
```

AST · строки 1524–1529

```
1526 Объявляет — FActivatableTreeRootRef NewRoot = MakeShareable(new FActivatableTreeRoot(OwningRouter, ActivatableWidget));
1527 Вызывает NewRoot->Init()
1528 Возвращает NewRoot
```

<a id="sym-599702"></a>

## FActivatableTreeRoot::UpdateLeafNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1531 · function

```
void FActivatableTreeRoot::UpdateLeafNode()
```

AST · строки 1531–1550

```
1533 Если (!CanReceiveInput())
1535   Если (LeafmostActiveNode.IsValid())
1537     Вызывает LeafmostActiveNode.Pin()->CacheFocusRestorationTarget()
1538     Вызывает UpdateLeafmostActiveNode(nullptr)
1541 Иначе
1541   Если (ensure(IsWidgetActivated()))
1543     Если (!UpdateLeafmostActiveNode(SharedThis(this)))
1547       Вызывает ApplyLeafmostNodeConfig()
```

<a id="sym-599703"></a>

## FActivatableTreeRoot::GatherScrollRecipients

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1552 · function

```
TArray<const UWidget * > FActivatableTreeRoot::GatherScrollRecipients() const
```

AST · строки 1552–1557

```
1554 Объявляет — TArray<const UWidget*> AllScrollRecipients;
1555 Вызывает AppendValidScrollRecipients(AllScrollRecipients)
1556 Возвращает AllScrollRecipients
```

<a id="sym-599704"></a>

## FActivatableTreeRoot::UpdateLeafmostActiveNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1559 · function

```
bool FActivatableTreeRoot::UpdateLeafmostActiveNode(FActivatableTreeNodePtr BaseCandidateNode,bool bInApplyConfig)
```

AST · строки 1559–1627

```
1561 Объявляет — bool bValidBaseCandidate = !BaseCandidateNode || BaseCandidateNode->IsReceivingInput();
1562 Если (!bValidBaseCandidate)
1564   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1565     Объявляет — UWidget* CandidateWidget = BaseCandidateNode->GetWidget();
1567     Вызывает UE_LOGF(LogUIActionRouter, Log, "[FActivatableTreeRoot::UpdateLeafmostActiveNode] Node for %ls is our base candidate, but isn't receiving input. This probably means its widget was Deactivated in response to the events in its NativeOnActivated: harmless if intentional.", CandidateWidget ? *CandidateWidget->GetName() : TEXT(""))
1571   Возвращает false
1575 Объявляет — FActivatableTreeNodePtr NewLeafmostNode = BaseCandidateNode ? FindLeafmostActiveChild(BaseCandidateNode.ToSharedRef()) : nullptr;
1578 Вызывает OnLeafmostActiveNodeChanged.ExecuteIfBound()
1580 Если (NewLeafmostNode != LeafmostActiveNode)
1582   Объявляет — TSharedPtr<SWidget> OldLeafmostSlateWidget;
1584   Если (LeafmostActiveNode.IsValid())
1586     Объявляет — TSharedPtr<FActivatableTreeNode> PinnedLeafmostActiveNode = LeafmostActiveNode.Pin();
1587     Вызывает PinnedLeafmostActiveNode->CacheFocusRestorationTarget()
1589     Если (UCommonActivatableWidget* LeafmostActivatableWidget = PinnedLeafmostActiveNode->GetWidget())
1591       Записывает в OldLeafmostSlateWidget значение LeafmostActivatableWidget->GetCachedWidget()
1592       Вызывает LeafmostActivatableWidget->OnRequestRefreshFocus().RemoveAll(this)
1596   Записывает в LeafmostActiveNode значение NewLeafmostNode
1597   Если (bInApplyConfig)
1599     Вызывает ApplyLeafmostNodeConfig()
1602   Если (LeafmostActiveNode.IsValid())
1604     Если (UCommonActivatableWidget* NewLeafmostWidget = LeafmostActiveNode.Pin()->GetWidget())
1606       Объявляет — const TSharedPtr<SWidget> NewLeafmostSlateWidget = NewLeafmostWidget->GetCachedWidget();
1608       Вызывает NewLeafmostWidget->OnRequestRefreshFocus().AddSP(this, &FActivatableTreeRoot::HandleRequestRefreshLeafmostFocus)
1610       Вызывает UE_LOGF( LogUIActionRouter, VeryVerbose, "Leafmost activatable widget has changed from [%ls] to [%ls]", OldLeafmostSlateWidget.IsValid() ? *FReflectionMetaData::GetWidgetDebugInfo(OldLeafmostSlateWidget.Get()) : TEXT("None"), NewLeafmostSlateWidget.IsValid() ? *FReflectionMetaData::GetWidgetDebugInfo(NewLeafmostSlateWidget.Get()) : TEXT("None") )
1624   Возвращает true
1626 Возвращает false
```

<a id="sym-599705"></a>

## FActivatableTreeRoot::RefreshCachedRestorationTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1629 · function

```
void FActivatableTreeRoot::RefreshCachedRestorationTarget()
```

AST · строки 1629–1635

```
1631 Если (TSharedPtr<FActivatableTreeNode> LeafmostPtr = LeafmostActiveNode.Pin())
1633   Вызывает LeafmostPtr->CacheFocusRestorationTarget()
```

<a id="sym-599706"></a>

## FActivatableTreeRoot::Init

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1637 · function

```
void FActivatableTreeRoot::Init()
```

AST · строки 1637–1643

```
1639 Вызывает FActivatableTreeNode::Init()
1641 Объявляет — UCommonInputSubsystem& InputSubsystem = GetActionRouter().GetInputSubsystem();
1642 Вызывает InputSubsystem.OnInputMethodChangedNative.AddSP(this, &FActivatableTreeRoot::HandleInputMethodChanged)
```

<a id="sym-599707"></a>

## FActivatableTreeRoot::HandleInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1645 · function

```
void FActivatableTreeRoot::HandleInputMethodChanged(ECommonInputType InputMethod)
```

AST · строки 1645–1683

```
1647 Если (IsReceivingInput() && LeafmostActiveNode.IsValid() && ensure(LeafmostActiveNode.Pin()->IsReceivingInput()))
1649   Объявляет — const bool bRetainFocus = (InputMethod == ECommonInputType::Gamepad) && CVarGamepadFocusHoveredWidget.GetValueOnAnyThread();
1652   Вызывает ApplyLeafmostNodeConfig(bRetainFocus)
1654   Если (InputMethod != ECommonInputType::Gamepad)
1656     Вызывает LeafmostActiveNode.Pin()->CacheFocusRestorationTarget()
1659   Если (InputMethod == ECommonInputType::Gamepad && CVarSyncCursorToFocusedWidgetOnInputMethodChange.GetValueOnAnyThread())
1661     Объявляет — const int32 OwnerSlateId = GetOwnerUserIndex();
1663     Объявляет — TSharedPtr<FSlateUser> SlateUser = FSlateApplication::Get().GetUser(OwnerSlateId);
1665     Если (SlateUser)
1667       Объявляет — TSharedPtr<SWidget> FocusedWidget = FSlateApplication::Get().GetUserFocusedWidget(OwnerSlateId);
1673       Если (FocusedWidget)
1675         Объявляет — const FGeometry& Geometry = FocusedWidget->GetCachedGeometry();
1676         Объявляет — const FVector2D AbsoluteWidgetCenter = Geometry.GetAbsolutePositionAtCoordinates(FVector2D(0.5f, 0.5f));
1678         Вызывает SlateUser->SetCursorPosition(AbsoluteWidgetCenter)
```

<a id="sym-599708"></a>

## FActivatableTreeRoot::ApplyLeafmostNodeConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1685 · function

```
void FActivatableTreeRoot::ApplyLeafmostNodeConfig(bool bAttemptRetainFocus)
```

AST · строки 1685–1736

```
1687 Ветка препроцессора — #if WITH_EDITOR
1688   Если (!IsViewportWindowInFocusPath(GetActionRouter()))
1690     Завершает вызов без значения
1693 Если (!CanSetInputConfigAndFocus())
1695   Вызывает UE_LOGF(LogUIActionRouter, Log, "Didn't apply input config for leaf-most node of root node [%ls] because it's not the active action domain node", *GetNameSafe(GetWidget()))
1696   Завершает вызов без значения
1700 Если (FActivatableTreeNodePtr PinnedLeafmostNode = LeafmostActiveNode.Pin())
1702   Вызывает GetActionRouter().SetActiveActivationMetadata(PinnedLeafmostNode->FindActivationMetadata())
1704   Если (ensure(PinnedLeafmostNode->IsReceivingInput()))
1706     Вызывает UE_LOGF(LogUIActionRouter, Display, "Applying input config for leaf-most node [%ls]", *PinnedLeafmostNode->GetWidget()->GetName())
1708     Объявляет — TOptional<FUIInputConfig> DesiredConfig = PinnedLeafmostNode->FindDesiredInputConfig();
1709     Если (DesiredConfig.IsSet())
1711       Вызывает GetActionRouter().SetActiveUIInputConfig(DesiredConfig.GetValue(), PinnedLeafmostNode->GetWidget())
1713     Иначе
1713       Если (ICommonInputModule::GetSettings().GetEnableDefaultInputConfig())
1716         Вызывает GetActionRouter().SetActiveUIInputConfig(FUIInputConfig())
1719     Объявляет — bool bFocusLeafMost = true;
1720     Если (bAttemptRetainFocus)
1723       Записывает в bFocusLeafMost значение !GamepadFocusHoveredWidget()
1726     Если (bFocusLeafMost)
1728       Вызывает FocusLeafmostNode()
1731   Иначе
1733     Вызывает UE_LOGF(LogUIActionRouter, Log, "Didn't apply input config for leaf-most node [%ls] because it's not receiving input right now", *PinnedLeafmostNode->GetWidget()->GetName())
```

<a id="sym-599709"></a>

## FActivatableTreeRoot::IsAnActionDomainRoot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1738 · function

```
bool FActivatableTreeRoot::IsAnActionDomainRoot() const
```

AST · строки 1738–1749

```
1740 Перебор — for (const TPair<TObjectPtr<UCommonInputActionDomain>, UCommonUIActionRouterBase::FActionDomainSortedRootList>& Pair : GetActionRouter().ActionDomainRootNodes)
1742   Если (Pair.Value.Contains(SharedThis(const_cast<FActivatableTreeRoot*>(this))))
1744     Возвращает true
1748 Возвращает false
```

<a id="sym-599710"></a>

## FActivatableTreeRoot::IsActiveActionDomainRoot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1751 · function

```
bool FActivatableTreeRoot::IsActiveActionDomainRoot() const
```

AST · строки 1751–1754

```
1753 Возвращает GetActionRouter().FindActiveActionDomainRootNode().Get() == this
```

<a id="sym-599711"></a>

## FActivatableTreeRoot::CanSetInputConfigAndFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1756 · function

```
bool FActivatableTreeRoot::CanSetInputConfigAndFocus() const
```

AST · строки 1756–1759

```
1758 Возвращает !IsAnActionDomainRoot() || IsActiveActionDomainRoot()
```

<a id="sym-599712"></a>

## FActivatableTreeRoot::IsWidgetInLeafmostNodeHierarchy

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1761 · function

```
bool FActivatableTreeRoot::IsWidgetInLeafmostNodeHierarchy(const UWidget & Widget) const
```

AST · строки 1761–1773

```
1763 Если (FActivatableTreeNodePtr PinnedLeaf = LeafmostActiveNode.Pin())
1766   Объявляет — TSharedPtr<SWidget> Cached = Widget.GetCachedWidget();
1767   Если (Cached.IsValid())
1769     Возвращает PinnedLeaf->IsExclusiveParentOfWidget(Cached)
1772 Возвращает false
```

<a id="sym-599713"></a>

## FActivatableTreeRoot::GetLeafmostActivatableWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1775 · function

```
UCommonActivatableWidget * FActivatableTreeRoot::GetLeafmostActivatableWidget() const
```

AST · строки 1775–1783

```
1777 Если (FActivatableTreeNodePtr PinnedLeaf = LeafmostActiveNode.Pin())
1779   Возвращает PinnedLeaf->GetWidget()
1782 Возвращает nullptr
```

<a id="sym-599714"></a>

## FActivatableTreeRoot::FocusLeafmostNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1785 · function

```
void FActivatableTreeRoot::FocusLeafmostNode()
```

AST · строки 1785–1923

```
1787 Если (!CanSetInputConfigAndFocus())
1789   Вызывает UE_LOGF(LogUIActionRouter, Log, "%ls cannot focus its leaf most node because another node has priority", *GetNameSafe(GetWidget()))
1790   Завершает вызов без значения
1793 Если (!ensure(LeafmostActiveNode.IsValid()))
1795   Вызывает UE_LOGF(LogUIActionRouter, Error, "Cannot focus leaf most node - invalid LeafmostActiveNode")
1796   Завершает вызов без значения
1798 Объявляет — FActivatableTreeNodePtr PinnedLeafmostNode = LeafmostActiveNode.Pin();
1800 Если (!ensure(PinnedLeafmostNode))
1802   Вызывает UE_LOGF(LogUIActionRouter, Error, "Cannot focus leaf most node - invalid PinnedLeafmostNode")
1803   Завершает вызов без значения
1806 Объявляет — UCommonActivatableWidget* LeafWidget = PinnedLeafmostNode->GetWidget();
1807 Если (!ensure(LeafWidget))
1809   Вызывает UE_LOGF(LogUIActionRouter, Error, "Cannot focus leaf most node - invalid LeafWidget")
1810   Завершает вызов без значения
1813 Объявляет — const int32 OwnerSlateId = GetOwnerUserIndex();
1814 Объявляет — ULocalPlayer& LocalPlayer = *GetActionRouter().GetLocalPlayerChecked();
1816 Ветка препроцессора — #if WITH_EDITOR
1819   Если (LocalPlayer.ViewportClient)
1821     Объявляет — TSharedPtr<FSlateUser> SlateUser = FSlateApplication::Get().GetUser(OwnerSlateId);
1822     Если (!ensure(SlateUser) || !SlateUser->IsWidgetInFocusPath(LocalPlayer.ViewportClient->GetGameViewportWidget()))
1824       Завершает вызов без значения
1829 Объявляет — TSharedPtr<SWidget> AutoRestoreTarget = LeafWidget->AutoRestoresFocus() ? PinnedLeafmostNode->GetFocusFallbackTarget() : nullptr;
1830 Объявляет — UWidget* DesiredTarget = LeafWidget->GetDesiredFocusTarget();
1832 Объявляет — const bool bCheckForKeyboardAndParentage = CVarCheckKeyboardFocusAndParentage.GetValueOnAnyThread();
1833 Если (bCheckForKeyboardAndParentage)
1835   Если (AutoRestoreTarget.IsValid())
1837     Объявляет — const bool bSupportsKeyboard = AutoRestoreTarget->SupportsKeyboardFocus();
1838     Объявляет — const bool bParentOfLeaf = PinnedLeafmostNode->IsExclusiveParentOfWidget(AutoRestoreTarget);
1839     Если (!bSupportsKeyboard || !bParentOfLeaf)
1841       Вызывает AutoRestoreTarget.Reset()
1845   Если (DesiredTarget)
1847     Объявляет — const bool bSupportsKeyboard = DesiredTarget->SupportsKeyboardFocus();
1848     Объявляет — const bool bParentOfLeaf = PinnedLeafmostNode->IsExclusiveParentOfWidget(DesiredTarget->GetCachedWidget());
1849     Если (!bSupportsKeyboard || !bParentOfLeaf)
1851       Записывает в DesiredTarget значение nullptr
1856 Объявляет — const bool bSuccessfullyAutoRestoreTarget = AutoRestoreTarget.IsValid() && FSlateApplication::Get().SetUserFocus(OwnerSlateId, AutoRestoreTarget);
1857 Объявляет — bool bShouldCancelDelayedFocusOperation = bSuccessfullyAutoRestoreTarget;
1858 Если (bSuccessfullyAutoRestoreTarget)
1860   Вызывает UE_LOGF(LogUIActionRouter, Display, "[User %d] Focused AutoRestoreTarget %ls", OwnerSlateId, *FReflectionMetaData::GetWidgetDebugInfo(AutoRestoreTarget.Get()))
1863 Объявляет — const bool bFallbackToDesiredOnAutoRestoreFailure = CVarFallbackToDesiredOnAutoRestoreFailure.GetValueOnAnyThread();
1864 Объявляет — const bool bAttemptToFocusDesiredTarget = DesiredTarget && ( (!bFallbackToDesiredOnAutoRestoreFailure && !AutoRestoreTarget.IsValid()) || // Legacy Behavior (bFallbackToDesiredOnAutoRestoreFailure && !bSuccessfullyAutoRestoreTarget) // New Behavior );
1869 Если (bAttemptToFocusDesiredTarget)
1871   Вызывает UE_LOGF(LogUIActionRouter, Display, "[User %d] Focused desired target %ls", OwnerSlateId, *DesiredTarget->GetName())
1872   Вызывает DesiredTarget->SetFocus()
1875 Если (!bSuccessfullyAutoRestoreTarget && !bAttemptToFocusDesiredTarget)
1877   Вызывает UE_LOGF(LogUIActionRouter, Display, "[User %d] Failed to Auto Restore or Focus Desired Target for %ls", GetActionRouter().GetLocalPlayerIndex(), *LeafWidget->GetName())
1882   Объявляет — TSharedPtr<SWidget> FocusedWidget = FSlateApplication::Get().GetUserFocusedWidget(OwnerSlateId);
1883   Объявляет — TSharedPtr<SWidget> PendingFocusRecipient = GetActionRouter().GetLocalPlayerChecked()->GetSlateOperations().GetUserFocusRecepient();
1885   Объявляет — const bool bIgnoreFocusedWidget = CVarDisallowUserFocusedWidgetForPendingFocusRecipient.GetValueOnAnyThread();
1886   Объявляет — const bool bCheckParentOfFocusedWidget = !PendingFocusRecipient.IsValid() || !bIgnoreFocusedWidget;
1888   Объявляет — const bool bIsParentOfPendingFocusRecipient = PinnedLeafmostNode->IsExclusiveParentOfWidget(PendingFocusRecipient);
1889   Объявляет — const bool bIsParentOfFocusedWidget = PinnedLeafmostNode->IsExclusiveParentOfWidget(FocusedWidget);
1891   Если (bIsParentOfPendingFocusRecipient || (bCheckParentOfFocusedWidget && bIsParentOfFocusedWidget))
1893     Если (bIgnoreFocusedWidget)
1895       Вызывает UE_LOGF(LogUIActionRouter, Display, "[User %d] Leaf-most node [%ls] did not set focus through `GetDesiredFocusTarget`. Doing nothing. this widget should be updated.", GetActionRouter().GetLocalPlayerIndex(), *LeafWidget->GetName())
1897     Иначе
1899       Вызывает UE_LOGF(LogUIActionRouter, Display, "[User %d] Leaf-most node [%ls] did not set focus through desired methods, but the currently focused widget is acceptable. Doing nothing, but this widget should be updated.", GetActionRouter().GetLocalPlayerIndex(), *LeafWidget->GetName())
1902   Иначе
1904     Если (LeafWidget->IsFocusable())
1906       Вызывает UE_LOGF(LogUIActionRouter, Display, "[User %d] No focus target for leaf-most node [%ls] - setting focus directly to the widget as a last resort.", OwnerSlateId, *LeafWidget->GetName())
1907       Вызывает LeafWidget->SetFocus()
1909     Иначе
1909       Если (UGameViewportClient* ViewportClient = GetActionRouter().GetLocalPlayerChecked()->ViewportClient)
1911         Вызывает UE_LOGF(LogUIActionRouter, Display, "[User %d] No focus target for leaf-most node [%ls], and the widget isn't focusable - focusing the game viewport.", OwnerSlateId, *LeafWidget->GetName())
1913         Записывает в bShouldCancelDelayedFocusOperation значение FSlateApplication::Get().SetUserFocus(OwnerSlateId, ViewportClient->GetGameViewportWidget())
1918 Если (bShouldCancelDelayedFocusOperation)
1920   Вызывает LocalPlayer.GetSlateOperations().CancelFocusRequest()
```

<a id="sym-599715"></a>

## FActivatableTreeRoot::HandleRequestRefreshLeafmostFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1925 · function

```
void FActivatableTreeRoot::HandleRequestRefreshLeafmostFocus()
```

AST · строки 1925–1933

```
1929 Если (CanReceiveInput())
1931   Вызывает FocusLeafmostNode()
```

<a id="sym-599716"></a>

## FActivatableTreeRoot::GamepadFocusHoveredWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1935 · function

```
bool FActivatableTreeRoot::GamepadFocusHoveredWidget()
```

AST · строки 1935–1959

```
1938 Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
1939 Объявляет — TSharedPtr<FActivatableTreeNode> PinnedLeafmostActiveNode = LeafmostActiveNode.Pin();
1942 Объявляет — FWidgetPath WidgetPath = SlateApplication.LocateWindowUnderMouse(SlateApplication.GetLastCursorPos(), SlateApplication.GetTopLevelWindows());
1943 Цикл — for (int Index = WidgetPath.Widgets.Num() - 1; Index >= 0; --Index)
1945   Объявляет — TSharedRef<SWidget> WidgetUnderCursor = WidgetPath.Widgets[Index].Widget;
1946   Объявляет — UCommonActivatableWidget* ActivatableWidgetUnderCursor = UCommonUIActionRouterBase::FindActivatable(WidgetUnderCursor , GetActionRouter().GetLocalPlayerChecked());
1947   Если (ActivatableWidgetUnderCursor != nullptr && IsWidgetInNodeHierarchy(ActivatableWidgetUnderCursor, *PinnedLeafmostActiveNode))
1949     Если (FSlateApplication::Get().SetUserFocus(GetOwnerUserIndex(), WidgetUnderCursor))
1951       Объявляет — ULocalPlayer& LocalPlayer = *GetActionRouter().GetLocalPlayerChecked();
1952       Вызывает LocalPlayer.GetSlateOperations().CancelFocusRequest()
1954     Возвращает true
1958 Возвращает false
```

<a id="sym-599717"></a>

## FActivatableTreeRoot::DebugDump

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.cpp, строка 1961 · function

```
void FActivatableTreeRoot::DebugDump(FString & OutputStr,bool bIncludeActions,bool bIncludeChildren,bool bIncludeInactive) const
```

Передаёт управление DebugDumpRecursive с аргументами OutputStr, 0, bIncludeActions, bIncludeChildren, bIncludeInactive. Сам вызов записан как отдельная инструкция.

AST · строки 1961–1964

```
1963 Вызывает DebugDumpRecursive(OutputStr, 0, bIncludeActions, bIncludeChildren, bIncludeInactive)
```

<a id="sym-599718"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 42 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUIActionRouter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-599719"></a>

## FActionRouterBindingCollection::~FActionRouterBindingCollection

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 51 · prototype

```
FActionRouterBindingCollection::~FActionRouterBindingCollection()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-599720"></a>

## FActionRouterBindingCollection::ProcessHoldInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 53 · prototype

```
UE_API EProcessHoldActionResult FActionRouterBindingCollection::ProcessHoldInput(ECommonInputMode ActiveInputMode,FKey Key,EInputEvent InputEvent,int32 UserIndex) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599656)

<a id="sym-599721"></a>

## FActionRouterBindingCollection::ProcessNormalInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 54 · prototype

```
UE_API bool FActionRouterBindingCollection::ProcessNormalInput(ECommonInputMode ActiveInputMode,FKey Key,EInputEvent InputEvent,int32 UserIndex) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599657)

<a id="sym-599722"></a>

## FActionRouterBindingCollection::IsReceivingInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 55 · function

```
bool FActionRouterBindingCollection::IsReceivingInput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-599723"></a>

## FActionRouterBindingCollection::AddBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 57 · prototype

```
UE_API void FActionRouterBindingCollection::AddBinding(FUIActionBinding & Binding)
```

[Разбор связанной реализации](symbols-0600.md#sym-599661)

<a id="sym-599724"></a>

## FActionRouterBindingCollection::RemoveBindings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 59 · prototype

```
UE_API void FActionRouterBindingCollection::RemoveBindings(const TArray<FUIActionBindingHandle> & WidgetBindings)
```

[Разбор связанной реализации](symbols-0600.md#sym-599660)

<a id="sym-599725"></a>

## FActionRouterBindingCollection::RemoveBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 60 · prototype

```
UE_API void FActionRouterBindingCollection::RemoveBinding(FUIActionBindingHandle ActionHandle)
```

[Разбор связанной реализации](symbols-0600.md#sym-599662)

<a id="sym-599726"></a>

## FActionRouterBindingCollection::HasHoldBindings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 62 · function

```
bool FActionRouterBindingCollection::HasHoldBindings() const
```

Результат определяет оператор > для левого операнда HoldBindingsCount и правого операнда 0.

AST · строки 62–62

```
62 Возвращает HoldBindingsCount > 0
```

<a id="sym-599727"></a>

## FActionRouterBindingCollection::GetActionBindings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 64 · function

```
const TArray<FUIActionBindingHandle> & FActionRouterBindingCollection::GetActionBindings() const
```

Границы Ctags · строки 64–64

```
64 Возвращает ActionBindings
```

<a id="sym-599728"></a>

## FActionRouterBindingCollection::FActionRouterBindingCollection

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 67 · prototype

```
UE_API FActionRouterBindingCollection::FActionRouterBindingCollection(UCommonUIActionRouterBase & OwningRouter)
```

[Разбор связанной реализации](symbols-0600.md#sym-599655)

<a id="sym-599729"></a>

## FActionRouterBindingCollection::IsWidgetReachableForInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 68 · prototype

```
UE_API bool FActionRouterBindingCollection::IsWidgetReachableForInput(const UWidget * Widget) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599659)

<a id="sym-599730"></a>

## FActionRouterBindingCollection::GetOwnerUserIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 70 · prototype

```
UE_API int32 FActionRouterBindingCollection::GetOwnerUserIndex() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599664)

<a id="sym-599731"></a>

## FActionRouterBindingCollection::GetOwnerControllerId

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 71 · prototype

```
UE_API int32 FActionRouterBindingCollection::GetOwnerControllerId() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599663)

<a id="sym-599732"></a>

## FActionRouterBindingCollection::GetActionRouter

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 72 · function

```
UCommonUIActionRouterBase & FActionRouterBindingCollection::GetActionRouter() const
```

Границы Ctags · строки 72–72

```
72 Вызывает check(ActionRouterPtr.IsValid())
72 Возвращает *ActionRouterPtr
```

<a id="sym-599733"></a>

## FActionRouterBindingCollection::DebugDumpActionBindings

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 74 · prototype

```
UE_API void FActionRouterBindingCollection::DebugDumpActionBindings(FString & OutputStr,int32 IndentSpaces) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599665)

<a id="sym-599734"></a>

## FActivatableTreeNode::~FActivatableTreeNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 99 · prototype

```
UE_API FActivatableTreeNode::~FActivatableTreeNode()
```

[Разбор связанной реализации](symbols-0600.md#sym-599669)

<a id="sym-599735"></a>

## FActivatableTreeNode::ProcessHoldInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 101 · prototype

```
UE_API EProcessHoldActionResult FActivatableTreeNode::ProcessHoldInput(ECommonInputMode ActiveInputMode,FKey Key,EInputEvent InputEvent,int32 UserIndex) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599670)

<a id="sym-599736"></a>

## FActivatableTreeNode::ProcessNormalInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 102 · prototype

```
UE_API bool FActivatableTreeNode::ProcessNormalInput(ECommonInputMode ActiveInputMode,FKey Key,EInputEvent InputEvent,int32 UserIndex) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599671)

<a id="sym-599737"></a>

## FActivatableTreeNode::IsReceivingInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 103 · function

```
bool FActivatableTreeNode::IsReceivingInput() const
```

AST · строки 103–103

```
103 Возвращает bCanReceiveInput && IsWidgetActivated()
```

<a id="sym-599738"></a>

## FActivatableTreeNode::IsWidgetValid

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 105 · prototype

```
UE_API bool FActivatableTreeNode::IsWidgetValid() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599672)

<a id="sym-599739"></a>

## FActivatableTreeNode::IsWidgetActivated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 106 · prototype

```
UE_API bool FActivatableTreeNode::IsWidgetActivated() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599673)

<a id="sym-599740"></a>

## FActivatableTreeNode::DoesWidgetSupportActivationFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 107 · prototype

```
UE_API bool FActivatableTreeNode::DoesWidgetSupportActivationFocus() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599674)

<a id="sym-599741"></a>

## FActivatableTreeNode::AppendAllActiveActions

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 108 · prototype

```
UE_API void FActivatableTreeNode::AppendAllActiveActions(TArray<FUIActionBindingHandle> & BoundActions) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599686)

<a id="sym-599742"></a>

## FActivatableTreeNode::GetWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 110 · function

```
UCommonActivatableWidget * FActivatableTreeNode::GetWidget()
```

Возвращает результат RepresentedWidget.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает RepresentedWidget.Get()
```

<a id="sym-599743"></a>

## FActivatableTreeNode::GetWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 111 · function

```
const UCommonActivatableWidget * FActivatableTreeNode::GetWidget() const
```

Возвращает результат RepresentedWidget.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает RepresentedWidget.Get()
```

<a id="sym-599744"></a>

## FActivatableTreeNode::GetChildren

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 113 · function

```
TArray<FActivatableTreeNodeRef> & FActivatableTreeNode::GetChildren()
```

Границы Ctags · строки 113–113

```
113 Возвращает Children
```

<a id="sym-599745"></a>

## FActivatableTreeNode::GetChildren

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 114 · function

```
const TArray<FActivatableTreeNodeRef> & FActivatableTreeNode::GetChildren() const
```

Границы Ctags · строки 114–114

```
114 Возвращает Children
```

<a id="sym-599746"></a>

## FActivatableTreeNode::GetParentNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 116 · function

```
FActivatableTreeNodePtr FActivatableTreeNode::GetParentNode() const
```

Возвращает результат Parent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает Parent.Pin()
```

<a id="sym-599747"></a>

## FActivatableTreeNode::AddChildNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 118 · prototype

```
UE_API FActivatableTreeNodeRef FActivatableTreeNode::AddChildNode(UCommonActivatableWidget & InActivatableWidget)
```

[Разбор связанной реализации](symbols-0600.md#sym-599675)

<a id="sym-599748"></a>

## FActivatableTreeNode::CacheFocusRestorationTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 119 · prototype

```
UE_API void FActivatableTreeNode::CacheFocusRestorationTarget()
```

[Разбор связанной реализации](symbols-0600.md#sym-599676)

<a id="sym-599749"></a>

## FActivatableTreeNode::ClearFocusRestorationTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 120 · function

```
void FActivatableTreeNode::ClearFocusRestorationTarget()
```

Передаёт управление FocusRestorationTarget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–120

```
120 Вызывает FocusRestorationTarget.Reset()
```

<a id="sym-599750"></a>

## FActivatableTreeNode::GetFocusFallbackTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 121 · prototype

```
UE_API TSharedPtr<SWidget> FActivatableTreeNode::GetFocusFallbackTarget() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599677)

<a id="sym-599751"></a>

## FActivatableTreeNode::IsExclusiveParentOfWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 123 · prototype

```
UE_API bool FActivatableTreeNode::IsExclusiveParentOfWidget(const TSharedPtr<SWidget> & SlateWidget) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599690)

<a id="sym-599752"></a>

## FActivatableTreeNode::IsParentOfWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 129 · prototype

```
UE_API bool FActivatableTreeNode::IsParentOfWidget(const TSharedPtr<SWidget> & SlateWidget,EIsParentSearchType ParentSearchType) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599689)

<a id="sym-599753"></a>

## FActivatableTreeNode::GetLastPaintLayer

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 131 · prototype

```
UE_API int32 FActivatableTreeNode::GetLastPaintLayer() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599678)

<a id="sym-599754"></a>

## FActivatableTreeNode::FindDesiredInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 132 · prototype

```
UE_API TOptional<FUIInputConfig> FActivatableTreeNode::FindDesiredInputConfig() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599679)

<a id="sym-599755"></a>

## FActivatableTreeNode::FindDesiredActionDomainInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 133 · prototype

```
UE_API TOptional<FUIInputConfig> FActivatableTreeNode::FindDesiredActionDomainInputConfig() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599680)

<a id="sym-599756"></a>

## FActivatableTreeNode::FindActivationMetadata

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 134 · prototype

```
UE_API FActivationMetadata FActivatableTreeNode::FindActivationMetadata() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599681)

<a id="sym-599757"></a>

## FActivatableTreeNode::SetCanReceiveInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 136 · prototype

```
UE_API void FActivatableTreeNode::SetCanReceiveInput(bool bInCanReceiveInput)
```

[Разбор связанной реализации](symbols-0600.md#sym-599692)

<a id="sym-599758"></a>

## FActivatableTreeNode::AddScrollRecipient

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 138 · prototype

```
UE_API void FActivatableTreeNode::AddScrollRecipient(const UWidget & ScrollRecipient)
```

[Разбор связанной реализации](symbols-0600.md#sym-599682)

<a id="sym-599759"></a>

## FActivatableTreeNode::RemoveScrollRecipient

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 139 · prototype

```
UE_API void FActivatableTreeNode::RemoveScrollRecipient(const UWidget & ScrollRecipient)
```

[Разбор связанной реализации](symbols-0600.md#sym-599683)

<a id="sym-599760"></a>

## FActivatableTreeNode::AddInputPreprocessor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 140 · prototype

```
UE_API void FActivatableTreeNode::AddInputPreprocessor(const TSharedRef<IInputProcessor> & InputPreprocessor,const FInputPreprocessorRegistrationKey & RegistrationInfo)
```

[Разбор связанной реализации](symbols-0600.md#sym-599684)

<a id="sym-599761"></a>

## FActivatableTreeNode::FActivatableTreeNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 146 · prototype

```
UE_API FActivatableTreeNode::FActivatableTreeNode(UCommonUIActionRouterBase & OwningRouter,UCommonActivatableWidget & ActivatableWidget)
```

[Разбор связанной реализации](symbols-0600.md#sym-599666)

<a id="sym-599762"></a>

## FActivatableTreeNode::FActivatableTreeNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 147 · prototype

```
UE_API FActivatableTreeNode::FActivatableTreeNode(UCommonUIActionRouterBase & OwningRouter,UCommonActivatableWidget & ActivatableWidget,const FActivatableTreeNodeRef & InParent)
```

[Разбор связанной реализации](symbols-0600.md#sym-599667)

<a id="sym-599763"></a>

## FActivatableTreeNode::IsWidgetReachableForInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 149 · prototype

```
UE_API bool FActivatableTreeNode::IsWidgetReachableForInput(const UWidget * Widget) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599668)

<a id="sym-599764"></a>

## FActivatableTreeNode::CanReceiveInput

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 151 · function

```
bool FActivatableTreeNode::CanReceiveInput() const
```

AST · строки 151–151

```
151 Возвращает bCanReceiveInput
```

<a id="sym-599765"></a>

## FActivatableTreeNode::Init

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 152 · prototype

```
UE_API void FActivatableTreeNode::Init()
```

[Разбор связанной реализации](symbols-0600.md#sym-599691)

<a id="sym-599766"></a>

## FActivatableTreeNode::GetRoot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 153 · prototype

```
UE_API FActivatableTreeRootRef FActivatableTreeNode::GetRoot() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599685)

<a id="sym-599767"></a>

## FActivatableTreeNode::AppendValidScrollRecipients

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 155 · prototype

```
UE_API void FActivatableTreeNode::AppendValidScrollRecipients(TArray<const UWidget * > & AllScrollRecipients) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599687)

<a id="sym-599768"></a>

## FActivatableTreeNode::DebugDumpRecursive

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 156 · prototype

```
UE_API void FActivatableTreeNode::DebugDumpRecursive(FString & OutputStr,int32 Depth,bool bIncludeActions,bool bIncludeChildren,bool bIncludeInactive) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599688)

<a id="sym-599769"></a>

## FActivatableTreeNode::HandleWidgetActivated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 159 · prototype

```
UE_API void FActivatableTreeNode::HandleWidgetActivated()
```

[Разбор связанной реализации](symbols-0600.md#sym-599693)

<a id="sym-599770"></a>

## FActivatableTreeNode::HandleWidgetDeactivated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 160 · prototype

```
UE_API void FActivatableTreeNode::HandleWidgetDeactivated()
```

[Разбор связанной реализации](symbols-0600.md#sym-599694)

<a id="sym-599771"></a>

## FActivatableTreeNode::HandleChildSlateReleased

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 161 · prototype

```
UE_API void FActivatableTreeNode::HandleChildSlateReleased(UCommonActivatableWidget * ChildWidget)
```

[Разбор связанной реализации](symbols-0600.md#sym-599695)

<a id="sym-599772"></a>

## FActivatableTreeNode::RegisterPreprocessors

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 163 · prototype

```
UE_API void FActivatableTreeNode::RegisterPreprocessors()
```

[Разбор связанной реализации](symbols-0600.md#sym-599697)

<a id="sym-599773"></a>

## FActivatableTreeNode::UnregisterPreprocessors

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 164 · prototype

```
UE_API void FActivatableTreeNode::UnregisterPreprocessors()
```

[Разбор связанной реализации](symbols-0600.md#sym-599698)

<a id="sym-599774"></a>

## FActivatableTreeNode::DoesPathSupportActivationFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 166 · prototype

```
UE_API bool FActivatableTreeNode::DoesPathSupportActivationFocus() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599699)

<a id="sym-599775"></a>

## FActivatableTreeRoot::Create

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 192 · prototype

```
UE_API FActivatableTreeRootRef FActivatableTreeRoot::Create(UCommonUIActionRouterBase & OwningRouter,UCommonActivatableWidget & ActivatableWidget)
```

[Разбор связанной реализации](symbols-0600.md#sym-599701)

<a id="sym-599776"></a>

## FActivatableTreeRoot::UpdateLeafNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 194 · prototype

```
UE_API void FActivatableTreeRoot::UpdateLeafNode()
```

[Разбор связанной реализации](symbols-0600.md#sym-599702)

<a id="sym-599777"></a>

## FActivatableTreeRoot::GatherScrollRecipients

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 196 · prototype

```
UE_API TArray<const UWidget * > FActivatableTreeRoot::GatherScrollRecipients() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599703)

<a id="sym-599778"></a>

## FActivatableTreeRoot::UpdateLeafmostActiveNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 198 · prototype

```
UE_API bool FActivatableTreeRoot::UpdateLeafmostActiveNode(FActivatableTreeNodePtr BaseCandidateNode,bool bInApplyConfig=true)
```

[Разбор связанной реализации](symbols-0600.md#sym-599704)

<a id="sym-599779"></a>

## FActivatableTreeRoot::DebugDump

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 200 · prototype

```
UE_API void FActivatableTreeRoot::DebugDump(FString & OutputStr,bool bIncludeActions,bool bIncludeChildren,bool bIncludeInactive) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599717)

<a id="sym-599780"></a>

## FActivatableTreeRoot::FocusLeafmostNode

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 204 · prototype

```
UE_API void FActivatableTreeRoot::FocusLeafmostNode()
```

[Разбор связанной реализации](symbols-0600.md#sym-599714)

<a id="sym-599781"></a>

## FActivatableTreeRoot::RefreshCachedRestorationTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 206 · prototype

```
UE_API void FActivatableTreeRoot::RefreshCachedRestorationTarget()
```

[Разбор связанной реализации](symbols-0600.md#sym-599705)

<a id="sym-599782"></a>

## FActivatableTreeRoot::ApplyLeafmostNodeConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 208 · prototype

```
UE_API void FActivatableTreeRoot::ApplyLeafmostNodeConfig(bool bAttemptRetainFocus=false)
```

[Разбор связанной реализации](symbols-0600.md#sym-599708)

<a id="sym-599783"></a>

## FActivatableTreeRoot::IsAnActionDomainRoot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 210 · prototype

```
UE_API bool FActivatableTreeRoot::IsAnActionDomainRoot() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599709)

<a id="sym-599784"></a>

## FActivatableTreeRoot::IsActiveActionDomainRoot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 211 · prototype

```
UE_API bool FActivatableTreeRoot::IsActiveActionDomainRoot() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599710)

<a id="sym-599785"></a>

## FActivatableTreeRoot::CanSetInputConfigAndFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 212 · prototype

```
UE_API bool FActivatableTreeRoot::CanSetInputConfigAndFocus() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599711)

<a id="sym-599786"></a>

## FActivatableTreeRoot::IsWidgetInLeafmostNodeHierarchy

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 213 · prototype

```
UE_API bool FActivatableTreeRoot::IsWidgetInLeafmostNodeHierarchy(const UWidget & Widget) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599712)

<a id="sym-599787"></a>

## FActivatableTreeRoot::GetLeafmostActivatableWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 215 · prototype

```
UE_API UCommonActivatableWidget * FActivatableTreeRoot::GetLeafmostActivatableWidget() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599713)

<a id="sym-599788"></a>

## FActivatableTreeRoot::Init

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 218 · prototype

```
UE_API void FActivatableTreeRoot::Init()
```

[Разбор связанной реализации](symbols-0600.md#sym-599706)

<a id="sym-599789"></a>

## FActivatableTreeRoot::FActivatableTreeRoot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 221 · function

```
FActivatableTreeRoot::FActivatableTreeRoot(UCommonUIActionRouterBase & OwningRouter,UCommonActivatableWidget & ActivatableWidget)
```

AST · строки 221–223

```
222 Инициализирует — : FActivatableTreeNode(OwningRouter, ActivatableWidget)
223 Пустое тело функции.
```

<a id="sym-599790"></a>

## FActivatableTreeRoot::HandleInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 225 · prototype

```
void FActivatableTreeRoot::HandleInputMethodChanged(ECommonInputType InputMethod)
```

[Разбор связанной реализации](symbols-0600.md#sym-599707)

<a id="sym-599791"></a>

## FActivatableTreeRoot::HandleRequestRefreshLeafmostFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 227 · prototype

```
void FActivatableTreeRoot::HandleRequestRefreshLeafmostFocus()
```

[Разбор связанной реализации](symbols-0600.md#sym-599715)

<a id="sym-599792"></a>

## FActivatableTreeRoot::GamepadFocusHoveredWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Input/UIActionRouterTypes.h, строка 229 · prototype

```
bool FActivatableTreeRoot::GamepadFocusHoveredWidget()
```

[Разбор связанной реализации](symbols-0600.md#sym-599716)

<a id="sym-599793"></a>

## SAnalogSlider::Construct

Plugins/Runtime/CommonUI/Source/CommonUI/Private/SAnalogSlider.cpp, строка 8 · function

```
void SAnalogSlider::Construct(const SAnalogSlider::FArguments & InDeclaration)
```

AST · строки 8–22

```
10 Вызывает SetCanTick(false)
12 Вызывает SSlider::Construct(SSlider::FArguments() .Style(InDeclaration._Style) .IsFocusable(InDeclaration._IsFocusable) .OnMouseCaptureBegin(InDeclaration._OnMouseCaptureBegin) .OnMouseCaptureEnd(InDeclaration._OnMouseCaptureEnd) .OnControllerCaptureBegin(InDeclaration._OnControllerCaptureBegin) .OnControllerCaptureEnd(InDeclaration._OnControllerCaptureEnd) .OnValueChanged(InDeclaration._OnValueChanged))
21 Записывает в OnAnalogCapture значение InDeclaration._OnAnalogCapture
```

<a id="sym-599794"></a>

## SAnalogSlider::OnMouseButtonDown

Plugins/Runtime/CommonUI/Source/CommonUI/Private/SAnalogSlider.cpp, строка 24 · function

```
FReply SAnalogSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 24–32

```
26 Если (bIsUsingGamepad)
28   Возвращает FReply::Handled()
31 Возвращает SSlider::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-599795"></a>

## SAnalogSlider::OnMouseButtonUp

Plugins/Runtime/CommonUI/Source/CommonUI/Private/SAnalogSlider.cpp, строка 34 · function

```
FReply SAnalogSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 34–42

```
36 Если (!bIsUsingGamepad)
38   Возвращает SSlider::OnMouseButtonUp(MyGeometry, MouseEvent)
41 Возвращает FReply::Unhandled()
```

<a id="sym-599796"></a>

## SAnalogSlider::OnAnalogValueChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/SAnalogSlider.cpp, строка 44 · function

```
FReply SAnalogSlider::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 44–128

```
46 Объявляет — FReply Reply = FReply::Unhandled();
47 Объявляет — const FKey KeyPressed = InAnalogInputEvent.GetKey();
48 Объявляет — const float AnalogValue = InAnalogInputEvent.GetAnalogValue();
49 Объявляет — const float StepSizeValue = StepSize.Get();
50 Объявляет — const float AnalogStepThreshold = 0.5f;
51 Объявляет — const float SlowestStepTime = 1.0f;
52 Объявляет — const float TimeToSlideFromZeroToOneAtFullSpeed = 3;
53 Объявляет — const float FastestStepTime = TimeToSlideFromZeroToOneAtFullSpeed * StepSizeValue;
55 Объявляет — float NewValue = GetValue();
56 Объявляет — bool bCommitNewValue = false;
58 Если (Orientation == EOrientation::Orient_Horizontal && KeyPressed == EKeys::Gamepad_LeftX)
60   Записывает в Reply значение FReply::Handled()
62 Иначе
62   Если (Orientation == EOrientation::Orient_Vertical && KeyPressed == EKeys::Gamepad_LeftY)
64     Записывает в Reply значение FReply::Handled()
66   Иначе
68     Записывает в Reply значение SSlider::OnAnalogValueChanged(MyGeometry, InAnalogInputEvent)
71 Если (bIsUsingGamepad)
73   Объявляет — const float AbsAnalogValue = FMath::Abs(AnalogValue);
74   Если (AbsAnalogValue > AnalogStepThreshold)
76     Объявляет — const float NormalizedStepSpeed = FMath::GetMappedRangeValueClamped(FVector2f(AnalogStepThreshold, 1), FVector2f(0, 1), AbsAnalogValue);
77     Объявляет — const float NormalizedEase = FMath::CubicInterp<float>(0.0f, 1.0f, 1.0f, .0f, NormalizedStepSpeed);
78     Объявляет — const float EasedStepSpeed = FMath::Lerp(SlowestStepTime, FastestStepTime, NormalizedEase);
79     Объявляет — const float RepeatTime = EasedStepSpeed;
81     Объявляет — const double TimeSinceLastStep = FPlatformTime::Seconds() - LastAnalogStepTime;
82     Если (TimeSinceLastStep > RepeatTime)
84       Объявляет — int32 StepMultiplier = 1;
85       Если (RepeatTime < FApp::GetDeltaTime())
87         Записывает в StepMultiplier значение FMath::Max(1, (int32)(FApp::GetDeltaTime() / RepeatTime))
90       Если (Orientation == EOrientation::Orient_Horizontal && KeyPressed == EKeys::Gamepad_LeftX)
92         Если (AnalogValue < -AnalogStepThreshold)
94           Обновляет NewValue операцией -= с StepSizeValue * StepMultiplier
95           Записывает в bCommitNewValue значение true
97         Иначе
97           Если (AnalogValue > AnalogStepThreshold)
99             Обновляет NewValue операцией += с StepSizeValue * StepMultiplier
100             Записывает в bCommitNewValue значение true
103       Иначе
103         Если (Orientation == EOrientation::Orient_Vertical && KeyPressed == EKeys::Gamepad_LeftY)
105           Если (AnalogValue < -AnalogStepThreshold)
107             Обновляет NewValue операцией -= с StepSizeValue * StepMultiplier
108             Записывает в bCommitNewValue значение true
110           Иначе
110             Если (AnalogValue > AnalogStepThreshold)
112               Обновляет NewValue операцией += с StepSizeValue * StepMultiplier
113               Записывает в bCommitNewValue значение true
120 Если (bCommitNewValue)
122   Вызывает CommitValue(FMath::Clamp(NewValue, MinValue, MaxValue))
123   Вызывает OnAnalogCapture.ExecuteIfBound(GetValue())
124   Записывает в LastAnalogStepTime значение FPlatformTime::Seconds()
127 Возвращает Reply
```

<a id="sym-599797"></a>

## SAnalogSlider::OnNavigation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/SAnalogSlider.cpp, строка 130 · function

```
FNavigationReply SAnalogSlider::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 130–152

```
133 Если (Orientation == EOrientation::Orient_Horizontal)
135   Если (InNavigationEvent.GetNavigationType() == EUINavigation::Left)
137     Вызывает CommitValue(FMath::Clamp(GetValue() - GetStepSize(), MinValue, MaxValue))
138     Вызывает OnAnalogCapture.ExecuteIfBound(GetValue())
140     Возвращает FNavigationReply::Explicit(nullptr)
142   Иначе
142     Если (InNavigationEvent.GetNavigationType() == EUINavigation::Right)
144       Вызывает CommitValue(FMath::Clamp(GetValue() + GetStepSize(), MinValue, MaxValue))
145       Вызывает OnAnalogCapture.ExecuteIfBound(GetValue())
147       Возвращает FNavigationReply::Explicit(nullptr)
151 Возвращает SSlider::OnNavigation(MyGeometry, InNavigationEvent)
```

<a id="sym-599798"></a>

## SAnalogSlider::SetUsingGamepad

Plugins/Runtime/CommonUI/Source/CommonUI/Private/SAnalogSlider.cpp, строка 154 · function

```
void SAnalogSlider::SetUsingGamepad(bool InUsingGamepad)
```

Выполняет присваивание bIsUsingGamepad из InUsingGamepad. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в bIsUsingGamepad значение InUsingGamepad
```

<a id="sym-599799"></a>

## SCommonHierarchicalScrollBox::AppendFocusableChildren

Plugins/Runtime/CommonUI/Source/CommonUI/Private/SCommonHierarchicalScrollBox.cpp, строка 6 · function

```
void SCommonHierarchicalScrollBox::AppendFocusableChildren(TArray<TSharedRef<SWidget>> & OutChildren,TSharedRef<SWidget> Owner)
```

AST · строки 6–24

```
8 Объявляет — FChildren* Children = Owner->GetChildren();
9 Цикл — for (int32 SlotIndex = 0; SlotIndex < Children->Num(); ++SlotIndex)
11   Объявляет — TSharedRef<SWidget> Child = Children->GetChildAt(SlotIndex);
12   Если (Child->GetVisibility().IsVisible())
14     Если (Child->SupportsKeyboardFocus())
16       Вызывает OutChildren.Add(Child)
18     Иначе
20       Вызывает AppendFocusableChildren(OutChildren, Child)
```

<a id="sym-599800"></a>

## SCommonHierarchicalScrollBox::OnNavigation

Plugins/Runtime/CommonUI/Source/CommonUI/Private/SCommonHierarchicalScrollBox.cpp, строка 29 · function

```
FNavigationReply SCommonHierarchicalScrollBox::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 29–155

```
31 Объявляет — TSharedPtr<SWidget> FocusedChild;
32 Объявляет — int32 FocusedChildIndex = -1;
34 Объявляет — TArray<TSharedRef<SWidget>> Children;
35 Вызывает AppendFocusableChildren(Children, ScrollPanel.ToSharedRef())
37 Цикл — for (int32 SlotIndex = 0; SlotIndex < Children.Num(); ++SlotIndex)
39   Если (Children[SlotIndex]->HasUserFocus(InNavigationEvent.GetUserIndex()).IsSet() || Children[SlotIndex]->HasUserFocusedDescendants(InNavigationEvent.GetUserIndex()))
42     Записывает в FocusedChild значение Children[SlotIndex]
43     Записывает в FocusedChildIndex значение SlotIndex
44     Выходит из ближайшего цикла или switch — break;
48 Если (FocusedChild.IsValid())
50   Объявляет — int32 FocusedChildDirection = 0;
51   Если (Orientation == Orient_Vertical)
53     Выбор ветви — switch (InNavigationEvent.GetNavigationType())
55       Ветка EUINavigation::Up
56         Записывает в FocusedChildDirection значение -1
57         Выходит из ближайшего цикла или switch — break;
58       Ветка EUINavigation::Down
59         Записывает в FocusedChildDirection значение 1
60         Выходит из ближайшего цикла или switch — break;
63   Иначе
65     Выбор ветви — switch (InNavigationEvent.GetNavigationType())
67       Ветка EUINavigation::Left
68         Записывает в FocusedChildDirection значение -1
69         Выходит из ближайшего цикла или switch — break;
70       Ветка EUINavigation::Right
71         Записывает в FocusedChildDirection значение 1
72         Выходит из ближайшего цикла или switch — break;
78   Если (FocusedChildDirection != 0)
80     Объявляет — TSharedPtr<SWidget> NextFocusableChild;
84     Объявляет — bool bWrapped = false;
85     Объявляет — int32 ChildIndex = FocusedChildIndex + FocusedChildDirection;
86     Объявляет — EUINavigation Type = InNavigationEvent.GetNavigationType();
87     Если (ChildIndex >= Children.Num() || ChildIndex < 0)
89       Объявляет — TSharedPtr<FNavigationMetaData> NavigationMetaData = GetMetaData<FNavigationMetaData>();
90       Если (NavigationMetaData.IsValid() && NavigationMetaData->GetBoundaryRule(Type) == EUINavigationRule::Wrap)
92         Записывает в ChildIndex значение (ChildIndex + Children.Num()) % Children.Num()
93         Записывает в bWrapped значение true
99     Цикл — for (; ChildIndex >= 0 && ChildIndex < Children.Num(); ChildIndex += FocusedChildDirection)
101       Объявляет — TSharedRef<SWidget> PossiblyFocusableChild = Children[ChildIndex];
102       Если (PossiblyFocusableChild->SupportsKeyboardFocus())
104         Объявляет — bool bIsValidScrollDirection = bWrapped;
106         Если (!bIsValidScrollDirection)
109           Объявляет — const FVector2D FocusedChildPos = FocusedChild->GetCachedGeometry().GetAbsolutePosition();
110           Объявляет — const FVector2D NextChildPos = PossiblyFocusableChild->GetCachedGeometry().GetAbsolutePosition();
111           Если (Orientation == Orient_Vertical)
113             Выбор ветви — switch (InNavigationEvent.GetNavigationType())
115               Ветка EUINavigation::Up
116                 Записывает в bIsValidScrollDirection значение NextChildPos.Y < FocusedChildPos.Y
117                 Выходит из ближайшего цикла или switch — break;
118               Ветка EUINavigation::Down
119                 Записывает в bIsValidScrollDirection значение NextChildPos.Y > FocusedChildPos.Y
119                 Операция — ;
120                 Выходит из ближайшего цикла или switch — break;
123           Иначе
125             Выбор ветви — switch (InNavigationEvent.GetNavigationType())
127               Ветка EUINavigation::Left
128                 Записывает в bIsValidScrollDirection значение NextChildPos.X < FocusedChildPos.X
129                 Выходит из ближайшего цикла или switch — break;
130               Ветка EUINavigation::Right
131                 Записывает в bIsValidScrollDirection значение NextChildPos.X > FocusedChildPos.X
132                 Выходит из ближайшего цикла или switch — break;
137         Если (bIsValidScrollDirection)
139           Записывает в NextFocusableChild значение PossiblyFocusableChild
140           Выходит из ближайшего цикла или switch — break;
146     Если (NextFocusableChild.IsValid())
148       Вызывает ScrollDescendantIntoView(NextFocusableChild, true, NavigationDestination, NavigationScrollPadding)
149       Возвращает FNavigationReply::Explicit(NextFocusableChild)
154 Возвращает SCompoundWidget::OnNavigation(MyGeometry, InNavigationEvent)
```

<a id="sym-599801"></a>

## SVisualAttachmentBox::Construct

Plugins/Runtime/CommonUI/Source/CommonUI/Private/SVisualAttachementBox.cpp, строка 5 · function

```
void SVisualAttachmentBox::Construct(const FArguments & InArgs)
```

Передаёт управление SBox::Construct с аргументами InArgs. Сам вызов записан как отдельная инструкция.

AST · строки 5–8

```
7 Вызывает SBox::Construct(InArgs)
```

<a id="sym-599802"></a>

## SVisualAttachmentBox::SetContentAnchor

Plugins/Runtime/CommonUI/Source/CommonUI/Private/SVisualAttachementBox.cpp, строка 10 · function

```
void SVisualAttachmentBox::SetContentAnchor(FVector2D InContentAnchor)
```

AST · строки 10–17

```
12 Если (InContentAnchor != ContentAnchor)
14   Записывает в ContentAnchor значение InContentAnchor
15   Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-599803"></a>

## SVisualAttachmentBox::OnArrangeChildren

Plugins/Runtime/CommonUI/Source/CommonUI/Private/SVisualAttachementBox.cpp, строка 19 · function

```
void SVisualAttachmentBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 19–23

```
21 Объявляет — const FGeometry NewGeometry = AllottedGeometry.MakeChild(InnerDesiredSize, FSlateLayoutTransform(-(ContentAnchor * InnerDesiredSize)));
22 Вызывает SBox::OnArrangeChildren(NewGeometry, ArrangedChildren)
```

<a id="sym-599804"></a>

## SVisualAttachmentBox::ComputeDesiredSize

Plugins/Runtime/CommonUI/Source/CommonUI/Private/SVisualAttachementBox.cpp, строка 25 · function

```
FVector2D SVisualAttachmentBox::ComputeDesiredSize(float InScale) const
```

AST · строки 25–30

```
28 Записывает в InnerDesiredSize значение SBox::ComputeDesiredSize(InScale)
29 Возвращает FVector2D(0, 0)
```

<a id="sym-599805"></a>

## SVisualAttachmentBox::OnPaint

Plugins/Runtime/CommonUI/Source/CommonUI/Private/SVisualAttachementBox.cpp, строка 32 · function

```
int32 SVisualAttachmentBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 32–37

```
34 Записывает в LayerId значение SBox::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
36 Возвращает LayerId
```

<a id="sym-599806"></a>

## SCommonAnimatedSwitcher::Construct

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 7 · function

```
void SCommonAnimatedSwitcher::Construct(const FArguments & InArgs)
```

AST · строки 7–23

```
9 Вызывает SWidgetSwitcher::Construct(SWidgetSwitcher::FArguments().WidgetIndex(InArgs._InitialIndex))
11 Вызывает SetCanTick(false)
12 Записывает в bTransitioningOut значение false
13 Записывает в PendingActiveWidget значение nullptr
14 Записывает в PendingActiveWidgetIndex значение INDEX_NONE
16 Записывает в TransitionType значение InArgs._TransitionType
17 Записывает в TransitionFallbackStrategy значение InArgs._TransitionFallbackStrategy
19 Вызывает SetTransition(InArgs._TransitionDuration, InArgs._TransitionCurveType)
21 Записывает в OnActiveIndexChanged значение InArgs._OnActiveIndexChanged
22 Записывает в OnIsTransitioningChanged значение InArgs._OnIsTransitioningChanged
```

<a id="sym-599807"></a>

## SCommonAnimatedSwitcher::OnPaint

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 25 · function

```
int32 SCommonAnimatedSwitcher::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 25–44

```
27 Объявляет — FWidgetStyle CompoundedWidgetStyle = FWidgetStyle(InWidgetStyle);
30 Если (TransitionSequence.IsPlaying())
32   Объявляет — float Alpha = TransitionSequence.GetLerp();
34   Если ((bTransitioningOut && !TransitionSequence.IsInReverse()) || (!bTransitioningOut && TransitionSequence.IsInReverse()))
37     Записывает в Alpha значение 1 - Alpha
40   Вызывает CompoundedWidgetStyle.BlendColorAndOpacityTint(FLinearColor(1.f, 1.f, 1.f, Alpha))
43 Возвращает SWidgetSwitcher::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, CompoundedWidgetStyle, bParentEnabled)
```

<a id="sym-599808"></a>

## SCommonAnimatedSwitcher::TransitionToIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 46 · function

```
void SCommonAnimatedSwitcher::TransitionToIndex(int32 NewWidgetIndex,bool bInstantTransition)
```

AST · строки 46–132

```
49 Записывает в PendingActiveWidget значение GetWidget(NewWidgetIndex)
50 Если (PendingActiveWidget.IsValid())
52   Записывает в PendingActiveWidgetIndex значение NewWidgetIndex
54 Иначе
56   Записывает в PendingActiveWidgetIndex значение INDEX_NONE
57   Вызывает UE_LOGF(LogSlate, Verbose, "Called SCommonAnimatedSwitcher::TransitionToIndex('%d') to an invalid Index", NewWidgetIndex)
58   Завершает вызов без значения
61 Объявляет — const int32 CurrentIndex = GetActiveWidgetIndex();
62 Объявляет — const bool bNewGoalHigher = NewWidgetIndex > CurrentIndex;
63 Объявляет — const bool bNewGoalLower = NewWidgetIndex < CurrentIndex;
65 Если (bInstantTransition || TransitionSequence.GetCurve(0).DurationSeconds <= 0.f)
68   Если (TransitionSequence.IsPlaying() || bNewGoalHigher || bNewGoalLower)
71     Вызывает TransitionSequence.JumpToEnd()
72     Вызывает SetActiveWidgetIndex(NewWidgetIndex)
76     Вызывает OnActiveIndexChanged.ExecuteIfBound(NewWidgetIndex)
79 Иначе
79   Если (TransitionSequence.IsPlaying())
82     Объявляет — const bool bNeedsReverse = (TransitionSequence.IsInReverse() && bNewGoalHigher) || // Currently headed to a lower index, now need to go to a higher one (!TransitionSequence.IsInReverse() && bNewGoalLower) || // Currently headed to a higher index, now need to go to a lower one (bTransitioningOut && NewWidgetIndex == CurrentIndex);
85     Если (bNeedsReverse)
87       Записывает в bTransitioningOut значение !bTransitioningOut
88       Вызывает TransitionSequence.Reverse()
90       Если (NewWidgetIndex == CurrentIndex)
95         Вызывает OnActiveIndexChanged.ExecuteIfBound(NewWidgetIndex)
99   Иначе
99     Если (bNewGoalHigher || bNewGoalLower)
101       Вызывает SetVisibility(EVisibility::HitTestInvisible)
102       Вызывает OnIsTransitioningChanged.ExecuteIfBound(true)
104       Если (bNewGoalHigher)
106         Вызывает TransitionSequence.Play(AsShared())
108       Иначе
110         Вызывает TransitionSequence.PlayReverse(AsShared())
115       Объявляет — TSharedPtr<SWidget> CurrentWidget = GetActiveWidget();
116       Записывает в bTransitioningOut значение CurrentWidget && CurrentWidget != SNullWidget::NullWidget
118       Если (!bTransitioningOut)
121         Вызывает SetActiveWidgetIndex(NewWidgetIndex)
122         Вызывает OnActiveIndexChanged.ExecuteIfBound(NewWidgetIndex)
126       Если (!bIsTransitionTimerRegistered)
128         Записывает в bIsTransitionTimerRegistered значение true
129         Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SCommonAnimatedSwitcher::UpdateTransition))
```

<a id="sym-599809"></a>

## SCommonAnimatedSwitcher::GetChildSlot

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 134 · function

```
SWidgetSwitcher::FSlot * SCommonAnimatedSwitcher::GetChildSlot(int32 SlotIndex)
```

AST · строки 134–137

```
136 Возвращает GetTypedChildren().IsValidIndex(SlotIndex) ? &GetTypedChildren()[SlotIndex] : nullptr
```

<a id="sym-599810"></a>

## SCommonAnimatedSwitcher::SetTransition

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 139 · function

```
void SCommonAnimatedSwitcher::SetTransition(float Duration,ETransitionCurve Curve)
```

AST · строки 139–142

```
141 Записывает в TransitionSequence значение FCurveSequence(0.f, Duration * 0.5f, TransitionCurveToCurveEaseFunction(Curve))
```

<a id="sym-599811"></a>

## SCommonAnimatedSwitcher::SetTransition

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 144 · function

```
void SCommonAnimatedSwitcher::SetTransition(float Duration,ETransitionCurve Curve,ECommonSwitcherTransition NewTransitionType)
```

AST · строки 144–148

```
146 Вызывает SetTransition(Duration, Curve)
147 Вызывает SetTransitionType(NewTransitionType)
```

<a id="sym-599812"></a>

## SCommonAnimatedSwitcher::SetTransitionType

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 150 · function

```
void SCommonAnimatedSwitcher::SetTransitionType(ECommonSwitcherTransition NewTransitionType)
```

Выполняет присваивание TransitionType из NewTransitionType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в TransitionType значение NewTransitionType
```

<a id="sym-599813"></a>

## SCommonAnimatedSwitcher::OnSlotAdded

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 155 · function

```
void SCommonAnimatedSwitcher::OnSlotAdded(int32 AddedIndex)
```

AST · строки 155–164

```
157 Вызывает SWidgetSwitcher::OnSlotAdded(AddedIndex)
159 Если (PendingActiveWidgetIndex >= 0 && PendingActiveWidgetIndex >= AddedIndex)
162   Операция — ++PendingActiveWidgetIndex
```

<a id="sym-599814"></a>

## SCommonAnimatedSwitcher::OnSlotRemoved

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 166 · function

```
void SCommonAnimatedSwitcher::OnSlotRemoved(int32 RemovedIndex,TSharedRef<SWidget> RemovedWidget,bool bWasActiveSlot)
```

AST · строки 166–202

```
168 Вызывает SWidgetSwitcher::OnSlotRemoved(RemovedIndex, RemovedWidget, bWasActiveSlot)
170 Если (PendingActiveWidgetIndex >= 0)
172   Если (PendingActiveWidgetIndex == RemovedIndex)
175     Вызывает TryTransitionFallbackOfPendingWidget()
177   Иначе
177     Если (PendingActiveWidgetIndex < RemovedIndex)
180       Операция — --PendingActiveWidgetIndex
184 Если (bWasActiveSlot && TransitionSequence.IsPlaying())
187   Если (TransitionSequence.IsForward())
189     Вызывает TransitionSequence.JumpToEnd()
191   Иначе
193     Вызывает TransitionSequence.JumpToStart()
196   Если (!bTransitioningOut)
199     Вызывает TryTransitionFallbackOfActiveWidget(RemovedIndex)
```

<a id="sym-599815"></a>

## SCommonAnimatedSwitcher::UpdateTransition

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 204 · function

```
EActiveTimerReturnType SCommonAnimatedSwitcher::UpdateTransition(double InCurrentTime,float InDeltaTime)
```

AST · строки 204–308

```
206 Если (TransitionType == ECommonSwitcherTransition::Zoom)
208   Объявляет — static const float MaxScaleModifier = 0.25f;
210   Вызывает SetRenderTransform(FSlateRenderTransform(1 + (MaxScaleModifier * GetTransitionProgress())))
212 Иначе
212   Если (TransitionType != ECommonSwitcherTransition::FadeOnly)
214     Объявляет — static const float MaxTranslation = 200.f;
216     Объявляет — const float Offset = MaxTranslation * GetTransitionProgress();
218     Объявляет — FVector2D Translation = FVector2D::ZeroVector;
219     Если (TransitionType == ECommonSwitcherTransition::Horizontal)
221       Записывает в Translation.X значение -Offset
223     Иначе
225       Записывает в Translation.Y значение Offset
228     Вызывает SetRenderTransform(Translation)
231 Если (!TransitionSequence.IsPlaying())
234   Объявляет — TSharedPtr<SWidget> PinnedPendingActiveWidget = PendingActiveWidget.Pin();
235   Если (bTransitioningOut && (!PinnedPendingActiveWidget.IsValid() || GetWidgetIndex(PinnedPendingActiveWidget.ToSharedRef()) == INDEX_NONE))
238     Вызывает UE_LOGF(LogSlate, Verbose, "SCommonAnimatedSwitcher Pending Widget was removed or became invalid while a transition was happening")
239     Если (TryTransitionFallbackOfPendingWidget())
242       Записывает в PinnedPendingActiveWidget значение PendingActiveWidget.Pin()
246   Если (PinnedPendingActiveWidget.IsValid() && GetActiveWidget().Get() != PinnedPendingActiveWidget.Get())
248     Объявляет — const bool bWasTransitioningOut = bTransitioningOut;
249     Записывает в bTransitioningOut значение !bTransitioningOut
251     Если (bWasTransitioningOut)
254       Вызывает SetActiveWidget(PinnedPendingActiveWidget.ToSharedRef())
255       Записывает в PendingActiveWidget значение nullptr
256       Записывает в PendingActiveWidgetIndex значение INDEX_NONE
260       Вызывает OnActiveIndexChanged.ExecuteIfBound(GetActiveWidgetIndex())
264     Объявляет — TSharedPtr<SWidget> CurrentWidget = GetActiveWidget();
265     Если (CurrentWidget && CurrentWidget != SNullWidget::NullWidget)
267       Если (TransitionSequence.IsInReverse())
269         Вызывает TransitionSequence.PlayReverse(AsShared())
271       Иначе
273         Вызывает TransitionSequence.Play(AsShared())
277   Иначе
279     Записывает в PendingActiveWidget значение nullptr
280     Записывает в PendingActiveWidgetIndex значение INDEX_NONE
285 Если (!TransitionSequence.IsPlaying())
287   Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
288   Вызывает OnIsTransitioningChanged.ExecuteIfBound(false)
289   Записывает в bIsTransitionTimerRegistered значение false
292   Вызывает ForceVolatile(true)
293   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [this](float DeltaTime) { ForceVolatile(false); return false; }))
299   Возвращает EActiveTimerReturnType::Stop
301 Иначе
304   Вызывает Invalidate(EInvalidateWidget::Paint)
307 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-599816"></a>

## SCommonAnimatedSwitcher::UpdateTransition::__anon87d6c3400102

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 294 · function

```
SCommonAnimatedSwitcher::UpdateTransition::__anon87d6c3400102(float DeltaTime)
```

Лямбда AST · строки 294–297

```
293 Захват лямбды — [this]
295 Вызывает ForceVolatile(false)
296 Возвращает false
```

<a id="sym-599817"></a>

## SCommonAnimatedSwitcher::GetTransitionProgress

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 310 · function

```
float SCommonAnimatedSwitcher::GetTransitionProgress() const
```

AST · строки 310–321

```
312 Объявляет — float Progress = TransitionSequence.GetLerp();
314 Если ((bTransitioningOut && TransitionSequence.IsInReverse()) || (!bTransitioningOut && TransitionSequence.IsForward()))
317   Обновляет Progress операцией += с -1.f
320 Возвращает Progress
```

<a id="sym-599818"></a>

## SCommonAnimatedSwitcher::GetTransitionFallbackForIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 323 · function

```
int32 SCommonAnimatedSwitcher::GetTransitionFallbackForIndex(int32 RemovedWidgetIndex) const
```

AST · строки 323–349

```
325 Объявляет — int32 DesiredIndex;
326 Выбор ветви — switch (TransitionFallbackStrategy)
328   Ветка ECommonSwitcherTransitionFallbackStrategy::First
330     Записывает в DesiredIndex значение 0
331     Выходит из ближайшего цикла или switch — break;
332   Ветка ECommonSwitcherTransitionFallbackStrategy::Last
334     Записывает в DesiredIndex значение GetNumWidgets() - 1
335     Выходит из ближайшего цикла или switch — break;
336   Ветка ECommonSwitcherTransitionFallbackStrategy::Next
338     Записывает в DesiredIndex значение RemovedWidgetIndex
339     Выходит из ближайшего цикла или switch — break;
340   Ветка ECommonSwitcherTransitionFallbackStrategy::Previous
341   Ветка default
343     Записывает в DesiredIndex значение RemovedWidgetIndex - 1
344     Выходит из ближайшего цикла или switch — break;
348 Возвращает FMath::Clamp(DesiredIndex, 0, GetNumWidgets() - 1)
```

<a id="sym-599819"></a>

## SCommonAnimatedSwitcher::TryTransitionFallbackOfPendingWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 351 · function

```
bool SCommonAnimatedSwitcher::TryTransitionFallbackOfPendingWidget()
```

AST · строки 351–371

```
353 Если (IsTransitionFallbackEnabled() && GetNumWidgets() > 0)
356   Объявляет — const int32 NewPendingWidgetIndex = GetTransitionFallbackForIndex(PendingActiveWidgetIndex);
357   Записывает в PendingActiveWidget значение GetWidget(NewPendingWidgetIndex)
358   Если (PendingActiveWidget.IsValid())
360     Записывает в PendingActiveWidgetIndex значение NewPendingWidgetIndex
361     Возвращает true
363   Иначе
365     Записывает в PendingActiveWidgetIndex значение INDEX_NONE
366     Вызывает UE_LOGF(LogSlate, Verbose, "SCommonAnimatedSwitcher failed to fall back to another Pending Widget for the transition")
370 Возвращает false
```

<a id="sym-599820"></a>

## SCommonAnimatedSwitcher::TryTransitionFallbackOfActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 373 · function

```
bool SCommonAnimatedSwitcher::TryTransitionFallbackOfActiveWidget(int32 RemovedWidgetIndex)
```

AST · строки 373–388

```
375 Если (IsTransitionFallbackEnabled() && GetNumWidgets() > 0)
378   Объявляет — const int32 NewActiveWidgetIndex = GetTransitionFallbackForIndex(RemovedWidgetIndex);
379   Вызывает SetActiveWidgetIndex(NewActiveWidgetIndex)
383   Вызывает OnActiveIndexChanged.ExecuteIfBound(GetActiveWidgetIndex())
384   Возвращает true
387 Возвращает false
```

<a id="sym-599821"></a>

## SCommonAnimatedSwitcher::IsTransitionPlaying

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Slate/SCommonAnimatedSwitcher.cpp, строка 390 · function

```
bool SCommonAnimatedSwitcher::IsTransitionPlaying() const
```

Возвращает результат TransitionSequence.IsPlaying без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает TransitionSequence.IsPlaying()
```

<a id="sym-599822"></a>

## ActivatableWidgetFromSlate

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 14 · function

```
UCommonActivatableWidget * ActivatableWidgetFromSlate(const TSharedPtr<SWidget> & SlateWidget)
```

AST · строки 14–25

```
16 Если (SlateWidget && SlateWidget != SNullWidget::NullWidget && SlateWidget->GetMetaData<FCommonActivatableSlateMetaData>().IsValid())
18   Объявляет — UCommonActivatableWidget* ActivatableWidget = Cast<UCommonActivatableWidget>(StaticCastSharedPtr<SObjectWidget>(SlateWidget)->GetWidgetObject());
19   Если (ensure(ActivatableWidget))
21     Возвращает ActivatableWidget
24 Возвращает nullptr
```

<a id="sym-599823"></a>

## UCommonActivatableWidgetContainerBase::UCommonActivatableWidgetContainerBase

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 31 · function

```
UCommonActivatableWidgetContainerBase::UCommonActivatableWidgetContainerBase(const FObjectInitializer & Initializer)
```

AST · строки 31–36

```
32 Инициализирует — : Super(Initializer) , GeneratedWidgetsPool(*this)
35 Вызывает SetVisibilityInternal(ESlateVisibility::Collapsed)
```

<a id="sym-599824"></a>

## UCommonActivatableWidgetContainerBase::AddWidgetInstance

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 38 · function

```
void UCommonActivatableWidgetContainerBase::AddWidgetInstance(UCommonActivatableWidget & ActivatableWidget)
```

Передаёт управление RegisterInstanceInternal с аргументами ActivatableWidget. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает RegisterInstanceInternal(ActivatableWidget)
```

<a id="sym-599825"></a>

## UCommonActivatableWidgetContainerBase::GetActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 43 · function

```
UCommonActivatableWidget * UCommonActivatableWidgetContainerBase::GetActiveWidget() const
```

AST · строки 43–46

```
45 Возвращает MySwitcher ? ActivatableWidgetFromSlate(MySwitcher->GetActiveWidget()) : nullptr
```

<a id="sym-599826"></a>

## UCommonActivatableWidgetContainerBase::GetNumWidgets

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 48 · function

```
int32 UCommonActivatableWidgetContainerBase::GetNumWidgets() const
```

Возвращает результат WidgetList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает WidgetList.Num()
```

<a id="sym-599827"></a>

## UCommonActivatableWidgetContainerBase::RemoveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 53 · function

```
void UCommonActivatableWidgetContainerBase::RemoveWidget(UCommonActivatableWidget * WidgetToRemove)
```

AST · строки 53–59

```
55 Если (WidgetToRemove)
57   Вызывает RemoveWidget(*WidgetToRemove)
```

<a id="sym-599828"></a>

## UCommonActivatableWidgetContainerBase::RemoveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 61 · function

```
void UCommonActivatableWidgetContainerBase::RemoveWidget(UCommonActivatableWidget & WidgetToRemove)
```

AST · строки 61–91

```
63 Вызывает UE_LOGF(LogCommonUI, VeryVerbose, "UCommonActivatableWidgetContainerBase::RemoveWidget() WidgetToRemove: %ls", *WidgetToRemove.GetName())
65 Если (&WidgetToRemove == GetActiveWidget())
68   Если (WidgetToRemove.IsActivated())
70     Вызывает WidgetToRemove.DeactivateWidget()
72   Иначе
74     Записывает в bRemoveDisplayedWidgetPostTransition значение true
77 Иначе
80   Объявляет — TSharedPtr<SWidget> CachedWidget = WidgetToRemove.GetCachedWidget();
81   Если (CachedWidget && MySwitcher)
83     Вызывает ReleaseWidget(CachedWidget.ToSharedRef())
85   Иначе
87     Вызывает GeneratedWidgetsPool.Release(&WidgetToRemove, true)
88     Вызывает WidgetList.Remove(&WidgetToRemove)
```

<a id="sym-599829"></a>

## UCommonActivatableWidgetContainerBase::ClearWidgets

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 93 · function

```
void UCommonActivatableWidgetContainerBase::ClearWidgets()
```

Передаёт управление SetSwitcherIndex с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает SetSwitcherIndex(0)
```

<a id="sym-599830"></a>

## UCommonActivatableWidgetContainerBase::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 98 · function

```
TSharedRef<SWidget> UCommonActivatableWidgetContainerBase::RebuildWidget()
```

AST · строки 98–121

```
100 Записывает в MyOverlay значение SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(MySwitcher, SCommonAnimatedSwitcher) .TransitionCurveType(TransitionCurveType) .TransitionDuration(TransitionDuration) .TransitionType(TransitionType) .TransitionFallbackStrategy(TransitionFallbackStrategy) .OnActiveIndexChanged_UObject(this, &UCommonActivatableWidgetContainerBase::HandleActiveIndexChanged) .OnIsTransitioningChanged_UObject(this, &UCommonActivatableWidgetContainerBase::HandleSwitcherIsTransitioningChanged) ] + SOverlay::Slot() [ SAssignNew(MyInputGuard, SSpacer) .Visibility(EVisibility::Collapsed) ]
118 Операция — MySwitcher->AddSlot() [SNullWidget::NullWidget]
120 Возвращает MyOverlay.ToSharedRef()
```

<a id="sym-599831"></a>

## UCommonActivatableWidgetContainerBase::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 123 · function

```
void UCommonActivatableWidgetContainerBase::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 123–141

```
125 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
127 Вызывает MyOverlay.Reset()
128 Вызывает MyInputGuard.Reset()
129 Вызывает MySwitcher.Reset()
130 Вызывает ReleasedWidgets.Empty()
131 Вызывает WidgetList.Reset()
133 Если (bResetPoolWhenReleasingSlateResources)
135   Вызывает GeneratedWidgetsPool.ResetPool()
137 Иначе
139   Вызывает GeneratedWidgetsPool.ReleaseAll(true)
```

<a id="sym-599832"></a>

## UCommonActivatableWidgetContainerBase::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 143 · function

```
void UCommonActivatableWidgetContainerBase::OnWidgetRebuilt()
```

AST · строки 143–152

```
145 Вызывает Super::OnWidgetRebuilt()
147 Если (!IsDesignTime())
150   Вызывает HandleActiveIndexChanged(0)
```

<a id="sym-599833"></a>

## UCommonActivatableWidgetContainerBase::SetSwitcherIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 154 · function

```
void UCommonActivatableWidgetContainerBase::SetSwitcherIndex(int32 TargetIndex,bool bInstantTransition)
```

AST · строки 154–177

```
156 Вызывает UE_LOGF(LogCommonUI, VeryVerbose, "UCommonActivatableWidgetContainerBase::SetSwitcherIndex() TargetIndex: %d, bInstantTransition: %d", TargetIndex, bInstantTransition)
158 Если (MySwitcher && MySwitcher->GetActiveWidgetIndex() != TargetIndex)
160   Если (DisplayedWidget)
162     Вызывает DisplayedWidget->OnDeactivated().RemoveAll(this)
163     Если (DisplayedWidget->IsActivated())
165       Вызывает DisplayedWidget->DeactivateWidget()
167     Иначе
167       Если (MySwitcher->GetActiveWidgetIndex() != 0)
171         Записывает в bRemoveDisplayedWidgetPostTransition значение true
175   Вызывает MySwitcher->TransitionToIndex(TargetIndex, bInstantTransition)
```

<a id="sym-599834"></a>

## UCommonActivatableWidgetContainerBase::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 180 · function

```
const FText UCommonActivatableWidgetContainerBase::GetPaletteCategory()
```

AST · строки 180–183

```
182 Возвращает CommonWidgetPaletteCategories::Default
```

<a id="sym-599835"></a>

## UCommonActivatableWidgetContainerBase::BP_AddWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 186 · function

```
UCommonActivatableWidget * UCommonActivatableWidgetContainerBase::BP_AddWidget(TSubclassOf<UCommonActivatableWidget> ActivatableWidgetClass)
```

AST · строки 186–189

```
188 Возвращает AddWidgetInternal(ActivatableWidgetClass, [](UCommonActivatableWidget&) {})
```

<a id="sym-599836"></a>

## UCommonActivatableWidgetContainerBase::BP_AddWidget::__anon87078e460102

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 188 · function

```
UCommonActivatableWidgetContainerBase::BP_AddWidget::__anon87078e460102(UCommonActivatableWidget&)
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — []
188 Пустое тело функции.
```

<a id="sym-599837"></a>

## UCommonActivatableWidgetContainerBase::AddWidgetInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 191 · function

```
UCommonActivatableWidget * UCommonActivatableWidgetContainerBase::AddWidgetInternal(TSubclassOf<UCommonActivatableWidget> ActivatableWidgetClass,TFunctionRef<void (UCommonActivatableWidget &)> InitFunc)
```

AST · строки 191–200

```
193 Если (UCommonActivatableWidget* WidgetInstance = GeneratedWidgetsPool.GetOrCreateInstance(ActivatableWidgetClass))
195   Вызывает InitFunc(*WidgetInstance)
196   Вызывает RegisterInstanceInternal(*WidgetInstance)
197   Возвращает WidgetInstance
199 Возвращает nullptr
```

<a id="sym-599838"></a>

## UCommonActivatableWidgetContainerBase::RegisterInstanceInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 202 · function

```
void UCommonActivatableWidgetContainerBase::RegisterInstanceInternal(UCommonActivatableWidget & NewWidget)
```

AST · строки 202–212

```
204 Вызывает UE_LOGF(LogCommonUI, VeryVerbose, "UCommonActivatableWidgetContainerBase::RegisterInstanceInternal() NewWidget: %ls", *NewWidget.GetName())
207 Если (ensure(!WidgetList.Contains(&NewWidget)))
209   Вызывает WidgetList.Add(&NewWidget)
210   Вызывает OnWidgetAddedToList(NewWidget)
```

<a id="sym-599839"></a>

## UCommonActivatableWidgetContainerBase::HandleSwitcherIsTransitioningChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 214 · function

```
void UCommonActivatableWidgetContainerBase::HandleSwitcherIsTransitioningChanged(bool bIsTransitioning)
```

AST · строки 214–221

```
216 Вызывает UE_LOGF(LogCommonUI, VeryVerbose, "UCommonActivatableWidgetContainerBase::HandleSwitcherIsTransitioningChanged() bIsTransitioning: %d", bIsTransitioning)
219 Вызывает MyInputGuard->SetVisibility(bIsTransitioning ? EVisibility::Visible : EVisibility::Collapsed)
220 Вызывает OnTransitioningChanged.Broadcast(this, bIsTransitioning)
```

<a id="sym-599840"></a>

## UCommonActivatableWidgetContainerBase::HandleActiveWidgetDeactivated

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 223 · function

```
void UCommonActivatableWidgetContainerBase::HandleActiveWidgetDeactivated(UCommonActivatableWidget * DeactivatedWidget)
```

AST · строки 223–234

```
225 Вызывает UE_LOGF(LogCommonUI, VeryVerbose, "UCommonActivatableWidgetContainerBase::HandleActiveWidgetDeactivated() DeactivatedWidget: %ls", *DeactivatedWidget->GetName())
229 Если (ensure(DeactivatedWidget == DisplayedWidget) && MySwitcher && MySwitcher->GetActiveWidgetIndex() > 0)
231   Вызывает DisplayedWidget->OnDeactivated().RemoveAll(this)
232   Вызывает MySwitcher->TransitionToIndex(MySwitcher->GetActiveWidgetIndex() - 1)
```

<a id="sym-599841"></a>

## UCommonActivatableWidgetContainerBase::ReleaseWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 236 · function

```
void UCommonActivatableWidgetContainerBase::ReleaseWidget(const TSharedRef<SWidget> & WidgetToRelease)
```

AST · строки 236–269

```
238 Вызывает UE_LOGF(LogCommonUI, VeryVerbose, "UCommonActivatableWidgetContainerBase::ReleaseWidget()")
240 Если (UCommonActivatableWidget* ActivatableWidget = ActivatableWidgetFromSlate(WidgetToRelease))
242   Вызывает UE_LOGF(LogCommonUI, VeryVerbose, "UCommonActivatableWidgetContainerBase WidgetToRelease: %ls", *ActivatableWidget->GetName())
244   Вызывает GeneratedWidgetsPool.Release(ActivatableWidget, true)
245   Вызывает WidgetList.Remove(ActivatableWidget)
247 Иначе
249   Вызывает UE_LOGF(LogCommonUI, Warning, "UCommonActivatableWidgetContainerBase::ReleaseWidget() No matching Activatable Widget found.")
252 Объявляет — const int32 RemovedIndex = MySwitcher->RemoveSlot(WidgetToRelease);
253 Если (RemovedIndex != INDEX_NONE)
255   Вызывает UE_LOGF(LogCommonUI, VeryVerbose, "UCommonActivatableWidgetContainerBase Widget removed from slot %d", RemovedIndex)
257   Вызывает ReleasedWidgets.Add(WidgetToRelease)
258   Если (ReleasedWidgets.Num() == 1)
260     Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [this](float) { QUICK_SCOPE_CYCLE_COUNTER(STAT_UCommonActivatableWidgetContainerBase_ReleaseWidget); ReleasedWidgets.Reset(); return false; }))
```

<a id="sym-599842"></a>

## UCommonActivatableWidgetContainerBase::ReleaseWidget::__anon87078e460202

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 262 · function

```
UCommonActivatableWidgetContainerBase::ReleaseWidget::__anon87078e460202(float)
```

Лямбда AST · строки 262–266

```
261 Захват лямбды — [this]
263 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UCommonActivatableWidgetContainerBase_ReleaseWidget)
264 Вызывает ReleasedWidgets.Reset()
265 Возвращает false
```

<a id="sym-599843"></a>

## UCommonActivatableWidgetContainerBase::HandleActiveIndexChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 271 · function

```
void UCommonActivatableWidgetContainerBase::HandleActiveIndexChanged(int32 ActiveWidgetIndex)
```

AST · строки 271–316

```
273 Вызывает UE_LOGF(LogCommonUI, VeryVerbose, "UCommonActivatableWidgetContainerBase::HandleActiveIndexChanged() ActiveWidgetIndex: %d", ActiveWidgetIndex)
276 Цикл с условием — while (MySwitcher->GetNumWidgets() - 1 > ActiveWidgetIndex)
278   Объявляет — TSharedPtr<SWidget> WidgetToRelease = MySwitcher->GetWidget(MySwitcher->GetNumWidgets() - 1);
279   Если (ensure(WidgetToRelease))
281     Вызывает ReleaseWidget(WidgetToRelease.ToSharedRef())
286 Если (DisplayedWidget && bRemoveDisplayedWidgetPostTransition)
288   Если (TSharedPtr<SWidget> DisplayedSlateWidget = DisplayedWidget->GetCachedWidget())
290     Вызывает ReleaseWidget(DisplayedSlateWidget.ToSharedRef())
293 Записывает в bRemoveDisplayedWidgetPostTransition значение false
296 Записывает в DisplayedWidget значение ActivatableWidgetFromSlate(MySwitcher->GetActiveWidget())
297 Если (DisplayedWidget)
299   Вызывает SetVisibility(ESlateVisibility::SelfHitTestInvisible)
301   Вызывает DisplayedWidget->OnDeactivated().AddUObject(this, &UCommonActivatableWidgetContainerBase::HandleActiveWidgetDeactivated, ToRawPtr(DisplayedWidget))
302   Вызывает DisplayedWidget->ActivateWidget()
304   Если (UWorld* MyWorld = GetWorld())
306     Объявляет — FTimerManager& TimerManager = MyWorld->GetTimerManager();
307     Вызывает TimerManager.SetTimerForNextTick(FTimerDelegate::CreateWeakLambda(this, [this]() { InvalidateLayoutAndVolatility(); }))
310 Иначе
312   Вызывает SetVisibility(ESlateVisibility::Collapsed)
315 Вызывает OnDisplayedWidgetChanged().Broadcast(DisplayedWidget)
```

<a id="sym-599844"></a>

## UCommonActivatableWidgetContainerBase::HandleActiveIndexChanged::__anon87078e460302

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 307 · function

```
UCommonActivatableWidgetContainerBase::HandleActiveIndexChanged::__anon87078e460302()
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — [this]
307 Вызывает InvalidateLayoutAndVolatility()
```

<a id="sym-599845"></a>

## UCommonActivatableWidgetContainerBase::SetTransitionDuration

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 318 · function

```
void UCommonActivatableWidgetContainerBase::SetTransitionDuration(float Duration)
```

AST · строки 318–325

```
320 Записывает в TransitionDuration значение Duration
321 Если (MySwitcher.IsValid())
323   Вызывает MySwitcher->SetTransition(TransitionDuration, TransitionCurveType)
```

<a id="sym-599846"></a>

## UCommonActivatableWidgetContainerBase::GetTransitionDuration

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 327 · function

```
float UCommonActivatableWidgetContainerBase::GetTransitionDuration() const
```

AST · строки 327–330

```
329 Возвращает TransitionDuration
```

<a id="sym-599847"></a>

## UCommonActivatableWidgetStack::GetRootContent

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 336 · function

```
UCommonActivatableWidget * UCommonActivatableWidgetStack::GetRootContent() const
```

AST · строки 336–339

```
338 Возвращает RootContentWidget
```

<a id="sym-599848"></a>

## UCommonActivatableWidgetStack::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 341 · function

```
void UCommonActivatableWidgetStack::SynchronizeProperties()
```

AST · строки 341–365

```
343 Вызывает Super::SynchronizeProperties()
345 Ветка препроцессора — #if WITH_EDITOR
346   Если (IsDesignTime() && RootContentWidget && RootContentWidget->GetClass() != RootContentWidgetClass)
349     Если (RootContentWidget->GetCachedWidget())
351       Вызывает MySwitcher->GetChildSlot(0)->DetachWidget()
354     Записывает в RootContentWidget значение nullptr
358 Если (!RootContentWidget && RootContentWidgetClass)
361   Записывает в RootContentWidget значение CreateWidget<UCommonActivatableWidget>(this, RootContentWidgetClass)
362   Вызывает MySwitcher->GetChildSlot(0)->AttachWidget(RootContentWidget->TakeWidget())
363   Вызывает SetVisibility(ESlateVisibility::SelfHitTestInvisible)
```

<a id="sym-599849"></a>

## UCommonActivatableWidgetStack::OnWidgetAddedToList

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 367 · function

```
void UCommonActivatableWidgetStack::OnWidgetAddedToList(UCommonActivatableWidget & AddedWidget)
```

AST · строки 367–376

```
369 Если (MySwitcher)
372   Операция — MySwitcher->AddSlot() [AddedWidget.TakeWidget()]
374   Вызывает SetSwitcherIndex(MySwitcher->GetNumWidgets() - 1)
```

<a id="sym-599850"></a>

## UCommonActivatableWidgetQueue::OnWidgetAddedToList

Plugins/Runtime/CommonUI/Source/CommonUI/Private/Widgets/CommonActivatableWidgetContainer.cpp, строка 382 · function

```
void UCommonActivatableWidgetQueue::OnWidgetAddedToList(UCommonActivatableWidget & AddedWidget)
```

AST · строки 382–403

```
384 Если (MySwitcher)
386   Вызывает UE_LOGF(LogCommonUI, VeryVerbose, "UCommonActivatableWidgetQueue::OnWidgetAddedToList() PriorNumWidgets: %d", MySwitcher->GetNumWidgets() - 1)
389   Операция — MySwitcher->AddSlot(1) [AddedWidget.TakeWidget()]
391   Если (MySwitcher->GetNumWidgets() == 2)
394     Вызывает SetSwitcherIndex(1)
396   Иначе
396     Если (DisplayedWidget && !DisplayedWidget->IsActivated() && MySwitcher->GetNumWidgets() == 3)
399       Вызывает SetSwitcherIndex(1, true)
```

<a id="sym-599851"></a>

## UAnalogSlider::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Public/AnalogSlider.h, строка 32 · prototype

```
UE_API void UAnalogSlider::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0599.md#sym-598582)

Комментарий исходника

```
UWidget interface
```

<a id="sym-599852"></a>

## UAnalogSlider::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/AnalogSlider.h, строка 35 · prototype

```
UE_API TSharedRef<SWidget> UAnalogSlider::RebuildWidget()
```

[Разбор связанной реализации](symbols-0599.md#sym-598581)

<a id="sym-599853"></a>

## UAnalogSlider::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Public/AnalogSlider.h, строка 36 · prototype

```
UE_API void UAnalogSlider::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0599.md#sym-598583)

<a id="sym-599854"></a>

## UAnalogSlider::HandleOnAnalogCapture

Plugins/Runtime/CommonUI/Source/CommonUI/Public/AnalogSlider.h, строка 38 · prototype

```
UE_API void UAnalogSlider::HandleOnAnalogCapture(float InValue)
```

[Разбор связанной реализации](symbols-0599.md#sym-598584)

<a id="sym-599855"></a>

## UAnalogSlider::HandleInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/AnalogSlider.h, строка 40 · prototype

```
UE_API void UAnalogSlider::HandleInputMethodChanged(ECommonInputType CurrentInputType)
```

[Разбор связанной реализации](symbols-0599.md#sym-598585)

<a id="sym-599856"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 25 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FCommonActionCommited,bool &,bPassThrough)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FCommonActionCommited,bool &,bPassThrough). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-599857"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 26 · prototype

```
DECLARE_DELEGATE_OneParam(FCommonActionCommittedNative,bool &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FCommonActionCommittedNative,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-599858"></a>

## DECLARE_DYNAMIC_DELEGATE

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 32 · prototype

```
DECLARE_DYNAMIC_DELEGATE(FCommonActionCompleteSingle)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FCommonActionCompleteSingle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-599859"></a>

## DECLARE_DELEGATE

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 33 · prototype

```
DECLARE_DELEGATE(FCommonActionCompleteSingleNative)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FCommonActionCompleteSingleNative). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-599860"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 34 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FCommonActionComplete)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FCommonActionComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-599861"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 35 · prototype

```
DECLARE_MULTICAST_DELEGATE(FCommonActionCompleteNative)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FCommonActionCompleteNative). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-599862"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 41 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FCommonActionProgressSingle,float,HeldPercent)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FCommonActionProgressSingle,float,HeldPercent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-599863"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 42 · prototype

```
DECLARE_DELEGATE_OneParam(FCommonActionProgressSingleNative,float)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FCommonActionProgressSingleNative,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-599864"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 43 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FCommonActionProgress,float,HeldPercent)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FCommonActionProgress,float,HeldPercent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-599865"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 44 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FCommonActionProgressNative,float)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FCommonActionProgressNative,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-599866"></a>

## FCommonInputActionHandlerData::FCommonInputActionHandlerData

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 52 · function

```
FCommonInputActionHandlerData::FCommonInputActionHandlerData()
```

AST · строки 52–55

```
53 Инициализирует — : State(EInputActionState::Enabled)
54 Пустое тело функции.
```

<a id="sym-599867"></a>

## FCommonInputActionHandlerData::FCommonInputActionHandlerData

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 57 · function

```
FCommonInputActionHandlerData::FCommonInputActionHandlerData(const FDataTableRowHandle & InInputActionRow)
```

AST · строки 57–61

```
58 Инициализирует — : InputActionRow(InInputActionRow) , State(EInputActionState::Enabled)
60 Пустое тело функции.
```

<a id="sym-599868"></a>

## FCommonInputActionHandlerData::FCommonInputActionHandlerData

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 63 · function

```
FCommonInputActionHandlerData::FCommonInputActionHandlerData(const FDataTableRowHandle & InInputActionRow,UWidget * InPopupMenu)
```

AST · строки 63–68

```
64 Инициализирует — : InputActionRow(InInputActionRow) , State(EInputActionState::Enabled) , PopupMenu(InPopupMenu)
67 Пустое тело функции.
```

<a id="sym-599869"></a>

## FCommonInputActionHandlerData::GetState

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 73 · prototype

```
UE_API EInputActionState FCommonInputActionHandlerData::GetState(ECommonInputType InputType,const FName & GamepadName) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598586)

<a id="sym-599870"></a>

## FCommonInputActionHandlerData::SetState

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 74 · function

```
void FCommonInputActionHandlerData::SetState(EInputActionState InState)
```

Выполняет присваивание State из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в State значение InState
```

<a id="sym-599871"></a>

## FCommonInputActionHandlerData::GetPopupMenu

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 79 · function

```
TWeakObjectPtr<UWidget> FCommonInputActionHandlerData::GetPopupMenu() const
```

AST · строки 79–79

```
79 Возвращает PopupMenu
```

<a id="sym-599872"></a>

## FCommonInputActionHandlerDelegateData::FCommonInputActionHandlerDelegateData

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 102 · function

```
FCommonInputActionHandlerDelegateData::FCommonInputActionHandlerDelegateData()
```

AST · строки 102–104

```
103 Пустое тело функции.
```

<a id="sym-599873"></a>

## FCommonInputActionHandlerDelegateData::FCommonInputActionHandlerDelegateData

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 106 · function

```
FCommonInputActionHandlerDelegateData::FCommonInputActionHandlerDelegateData(const FDataTableRowHandle & InInputActionRow,const FCommonActionProgressSingleNative & ActivationProgressDelegate,const FCommonActionCommittedNative & ActivationCommittedDelegate,UWidget * PopupMenu)
```

AST · строки 106–111

```
107 Инициализирует — : OnActionCommitted(ActivationCommittedDelegate) , Data(InInputActionRow, PopupMenu)
110 Вызывает OnActionProgress.Add(ActivationProgressDelegate)
```

<a id="sym-599874"></a>

## ICommonActionHandlerInterface::HandleHoldInput

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 135 · prototype

```
bool ICommonActionHandlerInterface::HandleHoldInput(int32 ControllerId,FKey KeyPressed,EInputEvent EventType,bool & bPassThrough)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-599875"></a>

## ICommonActionHandlerInterface::HandlePressInput

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 136 · prototype

```
bool ICommonActionHandlerInterface::HandlePressInput(FKey KeyPressed,EInputEvent EventType,bool & bPassThrough)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-599876"></a>

## ICommonActionHandlerInterface::HandleTouchInput

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 137 · prototype

```
bool ICommonActionHandlerInterface::HandleTouchInput(uint32 TouchId,ETouchType::Type TouchType,const FVector2D & TouchLocation,bool & bPassThrough)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-599877"></a>

## ICommonActionHandlerInterface::UpdateCurrentlyHeldAction

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 140 · prototype

```
void ICommonActionHandlerInterface::UpdateCurrentlyHeldAction(float InDeltaTime)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-599878"></a>

## ICommonActionHandlerInterface::TriggerFirstMatchingInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionHandlerInterface.h, строка 147 · prototype

```
void ICommonActionHandlerInterface::TriggerFirstMatchingInputAction(int32 ControllerId,const FCommonInputActionDataBase & InInputActionData,bool bHoldAction)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-599879"></a>

## UCommonActionWidget::Serialize

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 32 · prototype

```
UE_API void UCommonActionWidget::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0599.md#sym-598589)

Комментарий исходника

```
UObject interface
```

<a id="sym-599880"></a>

## UCommonActionWidget::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 36 · prototype

```
UE_API TSharedRef<SWidget> UCommonActionWidget::RebuildWidget()
```

[Разбор связанной реализации](symbols-0599.md#sym-598590)

Комментарий исходника

```
Begin UWidget
```

<a id="sym-599881"></a>

## UCommonActionWidget::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 37 · prototype

```
UE_API void UCommonActionWidget::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0599.md#sym-598591)

<a id="sym-599882"></a>

## UCommonActionWidget::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 38 · prototype

```
UE_API void UCommonActionWidget::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0599.md#sym-598592)

<a id="sym-599883"></a>

## UCommonActionWidget::GetIcon

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 42 · prototype

```
UE_API FSlateBrush UCommonActionWidget::GetIcon() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598593)

<a id="sym-599884"></a>

## UCommonActionWidget::GetDisplayText

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 45 · prototype

```
UE_API FText UCommonActionWidget::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598596)

<a id="sym-599885"></a>

## UCommonActionWidget::GetIconDynamicMaterial

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 48 · prototype

```
UE_API UMaterialInstanceDynamic * UCommonActionWidget::GetIconDynamicMaterial()
```

[Разбор связанной реализации](symbols-0599.md#sym-598597)

<a id="sym-599886"></a>

## UCommonActionWidget::SetEnhancedInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 51 · prototype

```
UE_API void UCommonActionWidget::SetEnhancedInputAction(UInputAction * InInputAction)
```

[Разбор связанной реализации](symbols-0599.md#sym-598599)

<a id="sym-599887"></a>

## UCommonActionWidget::GetEnhancedInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 54 · prototype

```
UE_API const UInputAction * UCommonActionWidget::GetEnhancedInputAction() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598600)

<a id="sym-599888"></a>

## UCommonActionWidget::SetInputAction

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 57 · prototype

```
UE_API void UCommonActionWidget::SetInputAction(FDataTableRowHandle InputActionRow)
```

[Разбор связанной реализации](symbols-0599.md#sym-598601)

<a id="sym-599889"></a>

## UCommonActionWidget::SetInputActionBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 60 · prototype

```
UE_API void UCommonActionWidget::SetInputActionBinding(FUIActionBindingHandle BindingHandle)
```

[Разбор связанной реализации](symbols-0599.md#sym-598602)

<a id="sym-599890"></a>

## UCommonActionWidget::SetInputActions

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 63 · prototype

```
UE_API void UCommonActionWidget::SetInputActions(TArray<FDataTableRowHandle> NewInputActions)
```

[Разбор связанной реализации](symbols-0599.md#sym-598603)

<a id="sym-599891"></a>

## UCommonActionWidget::SetIconRimBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 66 · prototype

```
UE_API void UCommonActionWidget::SetIconRimBrush(FSlateBrush InIconRimBrush)
```

[Разбор связанной реализации](symbols-0599.md#sym-598604)

<a id="sym-599892"></a>

## UCommonActionWidget::IsHeldAction

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 69 · prototype

```
UE_API bool UCommonActionWidget::IsHeldAction() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598598)

<a id="sym-599893"></a>

## UCommonActionWidget::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 71 · prototype

```
UCommonActionWidget::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnInputMethodChanged,bool,bUsingGamepad)
```

Явное объявление · строки 71–71

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInputMethodChanged,bool,bUsingGamepad). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-599894"></a>

## UCommonActionWidget::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 75 · prototype

```
UCommonActionWidget::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnInputIconUpdated)
```

Явное объявление · строки 75–75

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInputIconUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-599895"></a>

## UCommonActionWidget::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 94 · prototype

```
UE_API const FText UCommonActionWidget::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0599.md#sym-598612)

<a id="sym-599896"></a>

## UCommonActionWidget::OnActionProgress

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 97 · prototype

```
UE_API void UCommonActionWidget::OnActionProgress(float HeldPercent)
```

[Разбор связанной реализации](symbols-0599.md#sym-598613)

<a id="sym-599897"></a>

## UCommonActionWidget::OnActionComplete

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 98 · prototype

```
UE_API void UCommonActionWidget::OnActionComplete()
```

[Разбор связанной реализации](symbols-0599.md#sym-598614)

<a id="sym-599898"></a>

## UCommonActionWidget::SetProgressMaterial

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 99 · prototype

```
UE_API void UCommonActionWidget::SetProgressMaterial(const FSlateBrush & InProgressMaterialBrush,const FName & InProgressMaterialParam)
```

[Разбор связанной реализации](symbols-0599.md#sym-598615)

<a id="sym-599899"></a>

## UCommonActionWidget::SetHidden

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 100 · prototype

```
UE_API void UCommonActionWidget::SetHidden(bool bAlwaysHidden)
```

[Разбор связанной реализации](symbols-0599.md#sym-598616)

<a id="sym-599900"></a>

## UCommonActionWidget::GetInputSubsystem

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 128 · prototype

```
UE_API UCommonInputSubsystem * UCommonActionWidget::GetInputSubsystem() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598594)

<a id="sym-599901"></a>

## UCommonActionWidget::GetInputActionData

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 129 · prototype

```
UE_API const FCommonInputActionDataBase * UCommonActionWidget::GetInputActionData() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598595)

<a id="sym-599902"></a>

## UCommonActionWidget::UpdateActionWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 131 · prototype

```
UE_API void UCommonActionWidget::UpdateActionWidget()
```

[Разбор связанной реализации](symbols-0599.md#sym-598607)

<a id="sym-599903"></a>

## UCommonActionWidget::ShouldUpdateActionWidgetIcon

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 133 · prototype

```
UE_API bool UCommonActionWidget::ShouldUpdateActionWidgetIcon() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598608)

<a id="sym-599904"></a>

## UCommonActionWidget::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 135 · prototype

```
UE_API void UCommonActionWidget::OnWidgetRebuilt()
```

[Разбор связанной реализации](symbols-0599.md#sym-598605)

<a id="sym-599905"></a>

## UCommonActionWidget::UpdateBindingHandleInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 137 · prototype

```
UE_API void UCommonActionWidget::UpdateBindingHandleInternal(FUIActionBindingHandle BindingHandle)
```

[Разбор связанной реализации](symbols-0599.md#sym-598606)

<a id="sym-599906"></a>

## UCommonActionWidget::ListenToInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 139 · prototype

```
UE_API void UCommonActionWidget::ListenToInputMethodChanged(bool bListen=true)
```

[Разбор связанной реализации](symbols-0599.md#sym-598609)

<a id="sym-599907"></a>

## UCommonActionWidget::HandleInputMethodChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 140 · prototype

```
UE_API void UCommonActionWidget::HandleInputMethodChanged(ECommonInputType InInputType)
```

[Разбор связанной реализации](symbols-0599.md#sym-598610)

<a id="sym-599908"></a>

## UCommonActionWidget::OnEnhancedInputMappingsRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActionWidget.h, строка 143 · prototype

```
UE_API void UCommonActionWidget::OnEnhancedInputMappingsRebuilt()
```

[Разбор связанной реализации](symbols-0599.md#sym-598611)

<a id="sym-599909"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnWidgetActivationChanged)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWidgetActivationChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-599910"></a>

## FCommonActivatableSlateMetaData::SLATE_METADATA_TYPE

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 23 · prototype

```
FCommonActivatableSlateMetaData::SLATE_METADATA_TYPE(FCommonActivatableSlateMetaData,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-599911"></a>

## UCommonActivatableWidget::IsActivated

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 49 · function

```
bool UCommonActivatableWidget::IsActivated() const
```

AST · строки 49–49

```
49 Возвращает bIsActive
```

<a id="sym-599912"></a>

## UCommonActivatableWidget::ActivateWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 52 · prototype

```
UE_API void UCommonActivatableWidget::ActivateWidget()
```

[Разбор связанной реализации](symbols-0599.md#sym-598625)

<a id="sym-599913"></a>

## UCommonActivatableWidget::DeactivateWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 55 · prototype

```
UE_API void UCommonActivatableWidget::DeactivateWidget()
```

[Разбор связанной реализации](symbols-0599.md#sym-598627)

<a id="sym-599914"></a>

## UCommonActivatableWidget::SetBindVisibilities

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 65 · prototype

```
UE_API void UCommonActivatableWidget::SetBindVisibilities(ESlateVisibility OnActivatedVisibility,ESlateVisibility OnDeactivatedVisibility,bool bInAllActive)
```

[Разбор связанной реализации](symbols-0599.md#sym-598628)

Комментарий исходника

```
Visibilities to use for when bound widgets in BindVisibilityToActivation are activated.

@param	OnActivatedVisibility	- Visibility for when bound widgets are active
@param	OnDeactivatedVisibility - Visibility for when bound widgets are not active, not used if this widget has activation / deactivation visibilities
@param	bInAllActive			- True if we should switch to activated visibility only when all bound widgets are active
```

<a id="sym-599915"></a>

## UCommonActivatableWidget::BindVisibilityToActivation

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 74 · prototype

```
UE_API void UCommonActivatableWidget::BindVisibilityToActivation(UCommonActivatableWidget * ActivatableWidget)
```

[Разбор связанной реализации](symbols-0599.md#sym-598629)

Комментарий исходника

```
Bind our visibility to the activation of another widget, useful for making mouse collisions behave similiar to console navigation w.r.t activation
Will immediately update visibility based on the bound widget activation & visibilites set by SetBindVisibilities.

@param	ActivatableWidget		- The widget whose activation / deactivation will modify our visibility
```

<a id="sym-599916"></a>

## UCommonActivatableWidget::GetDesiredFocusTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 78 · prototype

```
UE_API UWidget * UCommonActivatableWidget::GetDesiredFocusTarget() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598619)

Комментарий исходника

```
Returns the desired widget to focus when this Widget Activates.
```

<a id="sym-599917"></a>

## UCommonActivatableWidget::ClearFocusRestorationTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 82 · prototype

```
UE_API void UCommonActivatableWidget::ClearFocusRestorationTarget()
```

[Разбор связанной реализации](symbols-0599.md#sym-598620)

Комментарий исходника

```
Clears the cached focus target that's set when bAutoRestoreFocus is true
```

<a id="sym-599918"></a>

## UCommonActivatableWidget::RequestRefreshFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 92 · prototype

```
UE_API void UCommonActivatableWidget::RequestRefreshFocus()
```

[Разбор связанной реализации](symbols-0599.md#sym-598624)

Комментарий исходника

```
Ask for focus to be re-set to our current DesiredFocusTarget,
but only if our node is currently the leaf-most active node (no stealing!).
This is useful for complex cases like: the buttons animate in from off-screen,
or the buttons are deeply nested in a multi-switcher hierarchy and it would be burdensome
to wrap each element in a CommonActivatableWidget.
```

<a id="sym-599919"></a>

## UCommonActivatableWidget::OnActivated

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 94 · function

```
FSimpleMulticastDelegate & UCommonActivatableWidget::OnActivated() const
```

Границы Ctags · строки 94–94

```
94 Возвращает OnActivatedEvent
```

<a id="sym-599920"></a>

## UCommonActivatableWidget::OnDeactivated

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 95 · function

```
FSimpleMulticastDelegate & UCommonActivatableWidget::OnDeactivated() const
```

Границы Ctags · строки 95–95

```
95 Возвращает OnDeactivatedEvent
```

<a id="sym-599921"></a>

## UCommonActivatableWidget::GetActivationMetadata

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 102 · prototype

```
UE_API TOptional<FActivationMetadata> UCommonActivatableWidget::GetActivationMetadata() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598621)

Комментарий исходника

```
Gets custom game-specific activation metadata for this widget. By default does nothing & used for nothing.
```

<a id="sym-599922"></a>

## UCommonActivatableWidget::GetDesiredInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 108 · prototype

```
UE_API TOptional<FUIInputConfig> UCommonActivatableWidget::GetDesiredInputConfig() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598623)

Комментарий исходника

```
Gets the desired input configuration to establish when this widget activates and can receive input (i.e. all parents are also active).
This configuration will override the existing one established by any previous activatable widget and restore it (if valid) upon deactivation.
```

<a id="sym-599923"></a>

## UCommonActivatableWidget::IsModal

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 110 · function

```
bool UCommonActivatableWidget::IsModal() const
```

AST · строки 110–110

```
110 Возвращает bIsModal
```

<a id="sym-599924"></a>

## UCommonActivatableWidget::SupportsActivationFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 111 · function

```
bool UCommonActivatableWidget::SupportsActivationFocus() const
```

AST · строки 111–111

```
111 Возвращает bSupportsActivationFocus
```

<a id="sym-599925"></a>

## UCommonActivatableWidget::AutoRestoresFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 112 · function

```
bool UCommonActivatableWidget::AutoRestoresFocus() const
```

AST · строки 112–112

```
112 Возвращает bSupportsActivationFocus && bAutoRestoreFocus
```

<a id="sym-599926"></a>

## UCommonActivatableWidget::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 114 · prototype

```
UCommonActivatableWidget::DECLARE_MULTICAST_DELEGATE_OneParam(FActivatableWidgetRebuildEvent,UCommonActivatableWidget &)
```

Явное объявление · строки 114–114

```
Объявляет многоадресный делегат. Аргументы объявления — (FActivatableWidgetRebuildEvent,UCommonActivatableWidget &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-599927"></a>

## UCommonActivatableWidget::OnSlateReleased

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 117 · function

```
FSimpleMulticastDelegate & UCommonActivatableWidget::OnSlateReleased() const
```

Границы Ctags · строки 117–117

```
117 Возвращает OnSlateReleasedEvent
```

<a id="sym-599928"></a>

## UCommonActivatableWidget::OnRequestRefreshFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 119 · function

```
FSimpleMulticastDelegate & UCommonActivatableWidget::OnRequestRefreshFocus() const
```

Границы Ctags · строки 119–119

```
119 Возвращает OnRequestRefreshFocusEvent
```

<a id="sym-599929"></a>

## UCommonActivatableWidget::SetsVisibilityOnActivated

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 121 · function

```
bool UCommonActivatableWidget::SetsVisibilityOnActivated() const
```

AST · строки 121–121

```
121 Возвращает bSetVisibilityOnActivated
```

<a id="sym-599930"></a>

## UCommonActivatableWidget::SetsVisibilityOnDeactivated

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 122 · function

```
bool UCommonActivatableWidget::SetsVisibilityOnDeactivated() const
```

AST · строки 122–122

```
122 Возвращает bSetVisibilityOnDeactivated
```

<a id="sym-599931"></a>

## UCommonActivatableWidget::GetInputTreeNode

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 124 · prototype

```
UE_API TWeakPtr<FActivatableTreeNode> UCommonActivatableWidget::GetInputTreeNode() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598631)

<a id="sym-599932"></a>

## UCommonActivatableWidget::RegisterInputTreeNode

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 125 · prototype

```
UE_API void UCommonActivatableWidget::RegisterInputTreeNode(const TSharedPtr<FActivatableTreeNode> & OwnerNode)
```

[Разбор связанной реализации](symbols-0599.md#sym-598632)

<a id="sym-599933"></a>

## UCommonActivatableWidget::ClearActiveHoldInputs

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 126 · prototype

```
UE_API void UCommonActivatableWidget::ClearActiveHoldInputs()
```

[Разбор связанной реализации](symbols-0599.md#sym-598633)

<a id="sym-599934"></a>

## UCommonActivatableWidget::GetCalculatedActionDomain

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 131 · prototype

```
UE_API TObjectPtr<UCommonInputActionDomain> UCommonActivatableWidget::GetCalculatedActionDomain()
```

[Разбор связанной реализации](symbols-0599.md#sym-598634)

Комментарий исходника

```
Returns the widget's ActionDomain, respecting any inheritance requirements.
```

<a id="sym-599935"></a>

## UCommonActivatableWidget::ResetCalculatedActionDomainCache

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 137 · prototype

```
UE_API void UCommonActivatableWidget::ResetCalculatedActionDomainCache()
```

[Разбор связанной реализации](symbols-0599.md#sym-598635)

Комментарий исходника

```
Reset the Action Domain cached by GetCalculatedActionDomain()
Call this when updating this widget or a parent widget's action domain
```

<a id="sym-599936"></a>

## UCommonActivatableWidget::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 140 · prototype

```
UE_API TSharedRef<SWidget> UCommonActivatableWidget::RebuildWidget()
```

[Разбор связанной реализации](symbols-0599.md#sym-598636)

<a id="sym-599937"></a>

## UCommonActivatableWidget::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 141 · prototype

```
UE_API void UCommonActivatableWidget::OnWidgetRebuilt()
```

[Разбор связанной реализации](symbols-0599.md#sym-598637)

<a id="sym-599938"></a>

## UCommonActivatableWidget::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 142 · prototype

```
UE_API void UCommonActivatableWidget::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0599.md#sym-598638)

<a id="sym-599939"></a>

## UCommonActivatableWidget::NativeConstruct

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 143 · prototype

```
UE_API void UCommonActivatableWidget::NativeConstruct()
```

[Разбор связанной реализации](symbols-0599.md#sym-598617)

<a id="sym-599940"></a>

## UCommonActivatableWidget::NativeDestruct

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 144 · prototype

```
UE_API void UCommonActivatableWidget::NativeDestruct()
```

[Разбор связанной реализации](symbols-0599.md#sym-598618)

<a id="sym-599941"></a>

## UCommonActivatableWidget::NativeGetDesiredFocusTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 150 · prototype

```
UE_API UWidget * UCommonActivatableWidget::NativeGetDesiredFocusTarget() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598622)

Комментарий исходника

```
Override to provide the desired widget that should receive focus when this becomes the primary active widget.
If bAutoRestoreFocus is true, is only called when there is no valid cached restoration target (to provide the default/fallback)
```

<a id="sym-599942"></a>

## UCommonActivatableWidget::BP_GetDesiredFocusTarget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 157 · prototype

```
UE_API UWidget * UCommonActivatableWidget::BP_GetDesiredFocusTarget() const
```

Явное объявление · строки 157–157

```
157 Объявляет событие UCommonActivatableWidget::BP_GetDesiredFocusTarget для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-599943"></a>

## UCommonActivatableWidget::BP_GetDesiredInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 165 · prototype

```
UE_API FUIInputConfig UCommonActivatableWidget::BP_GetDesiredInputConfig() const
```

Явное объявление · строки 165–165

```
165 Объявляет событие UCommonActivatableWidget::BP_GetDesiredInputConfig для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-599944"></a>

## UCommonActivatableWidget::BP_OnActivated

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 168 · prototype

```
UE_API void UCommonActivatableWidget::BP_OnActivated()
```

Явное объявление · строки 168–168

```
168 Объявляет событие UCommonActivatableWidget::BP_OnActivated для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-599945"></a>

## UCommonActivatableWidget::NativeOnActivated

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 169 · prototype

```
UE_API void UCommonActivatableWidget::NativeOnActivated()
```

[Разбор связанной реализации](symbols-0599.md#sym-598639)

<a id="sym-599946"></a>

## UCommonActivatableWidget::ActivateMappingContext

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 170 · prototype

```
UE_API void UCommonActivatableWidget::ActivateMappingContext()
```

[Разбор связанной реализации](symbols-0599.md#sym-598641)

<a id="sym-599947"></a>

## UCommonActivatableWidget::BP_OnDeactivated

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 173 · prototype

```
UE_API void UCommonActivatableWidget::BP_OnDeactivated()
```

Явное объявление · строки 173–173

```
173 Объявляет событие UCommonActivatableWidget::BP_OnDeactivated для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-599948"></a>

## UCommonActivatableWidget::NativeOnDeactivated

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 174 · prototype

```
UE_API void UCommonActivatableWidget::NativeOnDeactivated()
```

[Разбор связанной реализации](symbols-0599.md#sym-598640)

<a id="sym-599949"></a>

## UCommonActivatableWidget::DeactivateMappingContext

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 175 · prototype

```
UE_API void UCommonActivatableWidget::DeactivateMappingContext()
```

[Разбор связанной реализации](symbols-0599.md#sym-598642)

<a id="sym-599950"></a>

## UCommonActivatableWidget::BP_OnHandleBackAction

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 182 · prototype

```
UE_API bool UCommonActivatableWidget::BP_OnHandleBackAction()
```

Явное объявление · строки 182–182

```
182 Объявляет событие UCommonActivatableWidget::BP_OnHandleBackAction для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-599951"></a>

## UCommonActivatableWidget::NativeOnHandleBackAction

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 183 · prototype

```
UE_API bool UCommonActivatableWidget::NativeOnHandleBackAction()
```

[Разбор связанной реализации](symbols-0599.md#sym-598643)

<a id="sym-599952"></a>

## UCommonActivatableWidget::HandleBackAction

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 185 · prototype

```
UE_API void UCommonActivatableWidget::HandleBackAction()
```

[Разбор связанной реализации](symbols-0599.md#sym-598644)

<a id="sym-599953"></a>

## UCommonActivatableWidget::HandleVisibilityBoundWidgetActivations

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 245 · prototype

```
UE_API void UCommonActivatableWidget::HandleVisibilityBoundWidgetActivations()
```

[Разбор связанной реализации](symbols-0599.md#sym-598645)

Комментарий исходника

```
See BindVisibilityToMultipleActivations
```

<a id="sym-599954"></a>

## UCommonActivatableWidget::InternalProcessActivation

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 298 · prototype

```
UE_API void UCommonActivatableWidget::InternalProcessActivation()
```

[Разбор связанной реализации](symbols-0599.md#sym-598626)

<a id="sym-599955"></a>

## UCommonActivatableWidget::InternalProcessDeactivation

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 299 · prototype

```
UE_API void UCommonActivatableWidget::InternalProcessDeactivation()
```

[Разбор связанной реализации](symbols-0599.md#sym-598630)

<a id="sym-599956"></a>

## UCommonActivatableWidget::Reset

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidget.h, строка 300 · prototype

```
UE_API void UCommonActivatableWidget::Reset()
```

[Разбор связанной реализации](symbols-0599.md#sym-598646)

<a id="sym-599957"></a>

## UCommonActivatableWidgetSwitcher::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidgetSwitcher.h, строка 23 · prototype

```
UE_API void UCommonActivatableWidgetSwitcher::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0599.md#sym-598647)

<a id="sym-599958"></a>

## UCommonActivatableWidgetSwitcher::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidgetSwitcher.h, строка 26 · prototype

```
UE_API void UCommonActivatableWidgetSwitcher::OnWidgetRebuilt()
```

[Разбор связанной реализации](symbols-0599.md#sym-598648)

<a id="sym-599959"></a>

## UCommonActivatableWidgetSwitcher::HandleOutgoingWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidgetSwitcher.h, строка 28 · prototype

```
UE_API void UCommonActivatableWidgetSwitcher::HandleOutgoingWidget()
```

[Разбор связанной реализации](symbols-0599.md#sym-598649)

<a id="sym-599960"></a>

## UCommonActivatableWidgetSwitcher::HandleSlateActiveIndexChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidgetSwitcher.h, строка 29 · prototype

```
UE_API void UCommonActivatableWidgetSwitcher::HandleSlateActiveIndexChanged(int32 ActiveIndex)
```

[Разбор связанной реализации](symbols-0599.md#sym-598650)

<a id="sym-599961"></a>

## UCommonActivatableWidgetSwitcher::HandleOwningWidgetActivationChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidgetSwitcher.h, строка 36 · prototype

```
void UCommonActivatableWidgetSwitcher::HandleOwningWidgetActivationChanged(const bool bIsActivated)
```

[Разбор связанной реализации](symbols-0599.md#sym-598651)

<a id="sym-599962"></a>

## UCommonActivatableWidgetSwitcher::AttemptToActivateActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidgetSwitcher.h, строка 38 · prototype

```
void UCommonActivatableWidgetSwitcher::AttemptToActivateActiveWidget()
```

[Разбор связанной реализации](symbols-0599.md#sym-598652)

<a id="sym-599963"></a>

## UCommonActivatableWidgetSwitcher::DeactivateActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidgetSwitcher.h, строка 39 · prototype

```
void UCommonActivatableWidgetSwitcher::DeactivateActiveWidget()
```

[Разбор связанной реализации](symbols-0599.md#sym-598653)

<a id="sym-599964"></a>

## UCommonActivatableWidgetSwitcher::BindOwningActivatableWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidgetSwitcher.h, строка 41 · prototype

```
void UCommonActivatableWidgetSwitcher::BindOwningActivatableWidget()
```

[Разбор связанной реализации](symbols-0599.md#sym-598654)

<a id="sym-599965"></a>

## UCommonActivatableWidgetSwitcher::UnbindOwningActivatableWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidgetSwitcher.h, строка 42 · prototype

```
void UCommonActivatableWidgetSwitcher::UnbindOwningActivatableWidget()
```

[Разбор связанной реализации](symbols-0599.md#sym-598655)

<a id="sym-599966"></a>

## UCommonActivatableWidgetSwitcher::GetOwningActivatableWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonActivatableWidgetSwitcher.h, строка 44 · prototype

```
UCommonActivatableWidget * UCommonActivatableWidgetSwitcher::GetOwningActivatableWidget() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598656)

<a id="sym-599967"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnActiveIndexChangedDelegate,UWidget *,ActiveWidget,int32,ActiveIndex)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActiveIndexChangedDelegate,UWidget *,ActiveWidget,int32,ActiveIndex). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-599968"></a>

## UCommonAnimatedSwitcher::UCommonAnimatedSwitcher

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 27 · prototype

```
UE_API UCommonAnimatedSwitcher::UCommonAnimatedSwitcher(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0599.md#sym-598657)

<a id="sym-599969"></a>

## UCommonAnimatedSwitcher::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 29 · prototype

```
UE_API void UCommonAnimatedSwitcher::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0599.md#sym-598658)

<a id="sym-599970"></a>

## UCommonAnimatedSwitcher::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 32 · prototype

```
UE_API const FText UCommonAnimatedSwitcher::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0599.md#sym-598659)

<a id="sym-599971"></a>

## UCommonAnimatedSwitcher::SetActiveWidgetIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 35 · prototype

```
UE_API void UCommonAnimatedSwitcher::SetActiveWidgetIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0599.md#sym-598660)

<a id="sym-599972"></a>

## UCommonAnimatedSwitcher::SetActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 36 · prototype

```
UE_API void UCommonAnimatedSwitcher::SetActiveWidget(UWidget * Widget)
```

[Разбор связанной реализации](symbols-0599.md#sym-598661)

<a id="sym-599973"></a>

## UCommonAnimatedSwitcher::ActivateNextWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 39 · prototype

```
UE_API void UCommonAnimatedSwitcher::ActivateNextWidget(bool bCanWrap)
```

[Разбор связанной реализации](symbols-0599.md#sym-598662)

<a id="sym-599974"></a>

## UCommonAnimatedSwitcher::ActivatePreviousWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 42 · prototype

```
UE_API void UCommonAnimatedSwitcher::ActivatePreviousWidget(bool bCanWrap)
```

[Разбор связанной реализации](symbols-0599.md#sym-598663)

<a id="sym-599975"></a>

## UCommonAnimatedSwitcher::HasWidgets

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 45 · prototype

```
UE_API bool UCommonAnimatedSwitcher::HasWidgets() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598664)

<a id="sym-599976"></a>

## UCommonAnimatedSwitcher::SetDisableTransitionAnimation

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 48 · prototype

```
UE_API void UCommonAnimatedSwitcher::SetDisableTransitionAnimation(bool bDisableAnimation)
```

[Разбор связанной реализации](symbols-0599.md#sym-598665)

<a id="sym-599977"></a>

## UCommonAnimatedSwitcher::IsCurrentlySwitching

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 51 · prototype

```
UE_API bool UCommonAnimatedSwitcher::IsCurrentlySwitching() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598666)

<a id="sym-599978"></a>

## UCommonAnimatedSwitcher::IsTransitionPlaying

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 55 · prototype

```
UE_API bool UCommonAnimatedSwitcher::IsTransitionPlaying() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598671)

Комментарий исходника

```
Is the switcher playing a transition animation?
```

<a id="sym-599979"></a>

## UCommonAnimatedSwitcher::GetPendingActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 57 · prototype

```
UE_API UWidget * UCommonAnimatedSwitcher::GetPendingActiveWidget() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598672)

<a id="sym-599980"></a>

## UCommonAnimatedSwitcher::GetPendingActiveWidgetIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 58 · prototype

```
UE_API int32 UCommonAnimatedSwitcher::GetPendingActiveWidgetIndex() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598673)

<a id="sym-599981"></a>

## UCommonAnimatedSwitcher::HandleSlateActiveIndexChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 61 · prototype

```
UE_API void UCommonAnimatedSwitcher::HandleSlateActiveIndexChanged(int32 ActiveIndex)
```

[Разбор связанной реализации](symbols-0599.md#sym-598667)

<a id="sym-599982"></a>

## UCommonAnimatedSwitcher::HandleSlateIsTransitioningChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 63 · prototype

```
UE_API void UCommonAnimatedSwitcher::HandleSlateIsTransitioningChanged(bool bIsTransitioning)
```

[Разбор связанной реализации](symbols-0599.md#sym-598669)

<a id="sym-599983"></a>

## UCommonAnimatedSwitcher::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 65 · prototype

```
UE_API TSharedRef<SWidget> UCommonAnimatedSwitcher::RebuildWidget()
```

[Разбор связанной реализации](symbols-0599.md#sym-598668)

<a id="sym-599984"></a>

## UCommonAnimatedSwitcher::HandleOutgoingWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 67 · function

```
void UCommonAnimatedSwitcher::HandleOutgoingWidget()
```

Границы Ctags · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-599985"></a>

## UCommonAnimatedSwitcher::DECLARE_EVENT_TwoParams

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 71 · prototype

```
UCommonAnimatedSwitcher::DECLARE_EVENT_TwoParams(UCommonAnimatedSwitcher,FOnActiveIndexChanged,UWidget *,int32)
```

Явное объявление · строки 71–71

```
Объявляет событие. Аргументы объявления — (UCommonAnimatedSwitcher,FOnActiveIndexChanged,UWidget *,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-599986"></a>

## UCommonAnimatedSwitcher::DECLARE_EVENT_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 75 · prototype

```
UCommonAnimatedSwitcher::DECLARE_EVENT_OneParam(UCommonAnimatedSwitcher,FOnTransitioningChanged,bool)
```

Явное объявление · строки 75–75

```
Объявляет событие. Аргументы объявления — (UCommonAnimatedSwitcher,FOnTransitioningChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-599987"></a>

## UCommonAnimatedSwitcher::SetActiveWidgetIndex_Internal

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonAnimatedSwitcher.h, строка 110 · prototype

```
UE_API void UCommonAnimatedSwitcher::SetActiveWidgetIndex_Internal(int32 Index)
```

[Разбор связанной реализации](symbols-0599.md#sym-598670)

<a id="sym-599988"></a>

## UCommonBorderStyle::UCommonBorderStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonBorder.h, строка 22 · prototype

```
UE_API UCommonBorderStyle::UCommonBorderStyle()
```

[Разбор связанной реализации](symbols-0599.md#sym-598674)

<a id="sym-599989"></a>

## UCommonBorderStyle::GetBackgroundBrush

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonBorder.h, строка 29 · prototype

```
UE_API void UCommonBorderStyle::GetBackgroundBrush(FSlateBrush & Brush) const
```

[Разбор связанной реализации](symbols-0599.md#sym-598675)

<a id="sym-599990"></a>

## UCommonBorder::SetStyle

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonBorder.h, строка 42 · prototype

```
UE_API void UCommonBorder::SetStyle(TSubclassOf<UCommonBorderStyle> InStyle)
```

[Разбор связанной реализации](symbols-0599.md#sym-598678)

<a id="sym-599991"></a>

## UCommonBorder::PostLoad

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonBorder.h, строка 63 · prototype

```
UE_API void UCommonBorder::PostLoad()
```

[Разбор связанной реализации](symbols-0599.md#sym-598677)

<a id="sym-599992"></a>

## UCommonBorder::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonBorder.h, строка 66 · prototype

```
UE_API TSharedRef<SWidget> UCommonBorder::RebuildWidget()
```

[Разбор связанной реализации](symbols-0599.md#sym-598680)

Комментарий исходника

```
UWidget interface
```

<a id="sym-599993"></a>

## UCommonBorder::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonBorder.h, строка 67 · prototype

```
UE_API void UCommonBorder::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0599.md#sym-598679)

<a id="sym-599994"></a>

## UCommonBorder::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonBorder.h, строка 68 · prototype

```
UE_API void UCommonBorder::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0599.md#sym-598681)

<a id="sym-599995"></a>

## UCommonBorder::SafeAreaUpdated

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonBorder.h, строка 71 · prototype

```
UE_API void UCommonBorder::SafeAreaUpdated()
```

[Разбор связанной реализации](symbols-0599.md#sym-598682)

<a id="sym-599996"></a>

## UCommonBorder::DebugSafeAreaUpdated

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonBorder.h, строка 72 · function

```
void UCommonBorder::DebugSafeAreaUpdated(const FMargin & NewSafeZone,bool bShouldRecacheMetrics)
```

Передаёт управление SafeAreaUpdated без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–72

```
72 Вызывает SafeAreaUpdated()
```

<a id="sym-599997"></a>

## UCommonBorder::OnCreationFromPalette

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonBorder.h, строка 74 · prototype

```
UE_API void UCommonBorder::OnCreationFromPalette()
```

[Разбор связанной реализации](symbols-0599.md#sym-598683)

<a id="sym-599998"></a>

## UCommonBorder::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonBorder.h, строка 75 · prototype

```
UE_API const FText UCommonBorder::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0599.md#sym-598684)

<a id="sym-599999"></a>

## UCommonBorder::OnDesignerChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonBorder.h, строка 76 · prototype

```
UE_API void UCommonBorder::OnDesignerChanged(const FDesignerChangedEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0599.md#sym-598685)

<a id="sym-600000"></a>

## UCommonBorder::GetStyleCDO

Plugins/Runtime/CommonUI/Source/CommonUI/Public/CommonBorder.h, строка 86 · prototype

```
UE_API const UCommonBorderStyle * UCommonBorder::GetStyleCDO() const
```

[Разбор связанной реализации](symbols-0599.md#sym-598686)

