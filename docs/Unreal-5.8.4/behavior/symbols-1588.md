# Записи 1587001–1588000

[По модулям](README.md) · [Предыдущий том](symbols-1587.md) · [Следующий том](symbols-1589.md)

<a id="sym-1587001"></a>

## UUserWidget::StopListeningForPlayerControllerChanges

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2081 · function

```
void UUserWidget::StopListeningForPlayerControllerChanges()
```

AST · строки 2081–2087

```
2083 Если (ULocalPlayer* LP = GetOwningLocalPlayer())
2085   Вызывает LP->OnPlayerControllerChanged().RemoveAll(this)
```

<a id="sym-1587002"></a>

## UUserWidget::HandleOwningLocalPlayerControllerChanged

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2089 · function

```
void UUserWidget::HandleOwningLocalPlayerControllerChanged(APlayerController * NewPlayerController)
```

AST · строки 2089–2099

```
2092 Если (NewPlayerController == GetOwningPlayer())
2094   Завершает вызов без значения
2098 Вызывает SetOwningPlayer(NewPlayerController)
```

<a id="sym-1587003"></a>

## UUserWidget::NativeTick

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2101 · function

```
void UUserWidget::NativeTick(const FGeometry & MyGeometry,float InDeltaTime)
```

AST · строки 2101–2141

```
2104 Если (ensureMsgf(TickFrequency != EWidgetTickFrequency::Never, TEXT("SObjectWidget and UUserWidget have mismatching tick states or UUserWidget::NativeTick was called manually (Never do this)")))
2106   Вызывает GInitRunaway()
2110   Цикл — for (int32 Index = 0; Index < Extensions.Num(); ++Index)
2112     Вызывает Extensions[Index]->Tick(MyGeometry, InDeltaTime)
2115   Ветка препроцессора — #if WITH_EDITOR
2116     Объявляет — const bool bTickAnimations = !IsDesignTime();
2117     Ветка препроцессора — #else
2118       Объявляет — const bool bTickAnimations = true;
2120   Если (bTickAnimations)
2123     Если (AnimationTickManager)
2125       Вызывает AnimationTickManager->OnWidgetTicked(this)
2128     Объявляет — UWorld* World = GetWorld();
2129     Если (World)
2132       Вызывает World->GetLatentActionManager().ProcessLatentActions(this, InDeltaTime)
2136   Если (bHasScriptImplementedTick)
2138     Вызывает Tick(MyGeometry, InDeltaTime)
```

<a id="sym-1587004"></a>

## UUserWidget::TickActionsAndAnimation

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2143 · function

```
void UUserWidget::TickActionsAndAnimation(float InDeltaTime)
```

AST · строки 2143–2169

```
2146 Если (FUObjectThreadContext::Get().IsRoutingPostLoad)
2148   Завершает вызов без значения
2151 Если (!ensureMsgf(!bIsTickingAnimations, TEXT("Re-entrant animation ticking detected!")))
2153   Завершает вызов без значения
2156 Объявляет — TGuardValue TickingGuard(bIsTickingAnimations, true);
2158 Вызывает ExecuteQueuedAnimationTransitions()
2164 Цикл — for (int32 Index = 0; Index < ActiveAnimations.Num(); ++Index)
2166   Объявляет — TSharedRef<FWidgetAnimationState> State = ActiveAnimations[Index];
2167   Вызывает State->Tick(InDeltaTime)
```

<a id="sym-1587005"></a>

## UUserWidget::FlushAnimations

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2171 · function

```
void UUserWidget::FlushAnimations()
```

AST · строки 2171–2174

```
2173 Вызывает UUMGSequenceTickManager::Get(this)->ForceFlush()
```

<a id="sym-1587006"></a>

## UUserWidget::CancelLatentActions

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2176 · function

```
void UUserWidget::CancelLatentActions()
```

AST · строки 2176–2185

```
2178 Объявляет — UWorld* World = GetWorld();
2179 Если (World)
2181   Вызывает World->GetLatentActionManager().RemoveActionsForObject(this)
2182   Вызывает World->GetTimerManager().ClearAllTimersForObject(this)
2183   Вызывает UpdateCanTick()
```

<a id="sym-1587007"></a>

## UUserWidget::StopAnimationsAndLatentActions

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2187 · function

```
void UUserWidget::StopAnimationsAndLatentActions()
```

AST · строки 2187–2191

```
2189 Вызывает StopAllAnimations()
2190 Вызывает CancelLatentActions()
```

<a id="sym-1587008"></a>

## UUserWidget::ListenForInputAction

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2193 · function

```
void UUserWidget::ListenForInputAction(FName ActionName,TEnumAsByte<EInputEvent> EventType,bool bConsume,FOnInputAction Callback)
```

AST с фрагментами · строки 2193–2210

```
2195 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if ( !InputComponent )
2198 Вызывает InitializeInputComponent()
2200 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1587009"></a>

## UUserWidget::StopListeningForInputAction

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2212 · function

```
void UUserWidget::StopListeningForInputAction(FName ActionName,TEnumAsByte<EInputEvent> EventType)
```

AST · строки 2212–2225

```
2214 Если ( InputComponent )
2216   Цикл — for ( int32 ExistingIndex = InputComponent->GetNumActionBindings() - 1; ExistingIndex >= 0; --ExistingIndex )
2218     Объявляет — const FInputActionBinding& ExistingBind = InputComponent->GetActionBinding( ExistingIndex );
2219     Если ( ExistingBind.GetActionName() == ActionName && ExistingBind.KeyEvent == EventType )
2221       Вызывает InputComponent->RemoveActionBinding( ExistingIndex )
```

<a id="sym-1587010"></a>

## UUserWidget::StopListeningForAllInputActions

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2227 · function

```
void UUserWidget::StopListeningForAllInputActions()
```

AST · строки 2227–2242

```
2229 Если ( InputComponent )
2231   Цикл — for ( int32 ExistingIndex = InputComponent->GetNumActionBindings() - 1; ExistingIndex >= 0; --ExistingIndex )
2233     Вызывает InputComponent->RemoveActionBinding( ExistingIndex )
2236   Вызывает UnregisterInputComponent()
2238   Вызывает InputComponent->ClearActionBindings()
2239   Вызывает InputComponent->MarkAsGarbage()
2240   Записывает в InputComponent значение nullptr
```

<a id="sym-1587011"></a>

## UUserWidget::IsListeningForInputAction

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2244 · function

```
bool UUserWidget::IsListeningForInputAction(FName ActionName) const
```

AST · строки 2244–2261

```
2246 Объявляет — bool bResult = false;
2247 Если ( InputComponent )
2249   Цикл — for ( int32 ExistingIndex = InputComponent->GetNumActionBindings() - 1; ExistingIndex >= 0; --ExistingIndex )
2251     Объявляет — const FInputActionBinding& ExistingBind = InputComponent->GetActionBinding( ExistingIndex );
2252     Если ( ExistingBind.GetActionName() == ActionName )
2254       Записывает в bResult значение true
2255       Выходит из ближайшего цикла или switch — break;
2260 Возвращает bResult
```

<a id="sym-1587012"></a>

## UUserWidget::RegisterInputComponent

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2263 · function

```
void UUserWidget::RegisterInputComponent()
```

AST · строки 2263–2272

```
2265 Если ( InputComponent )
2267   Если ( APlayerController* Controller = GetOwningPlayer() )
2269     Вызывает Controller->PushInputComponent(InputComponent)
```

<a id="sym-1587013"></a>

## UUserWidget::UnregisterInputComponent

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2274 · function

```
void UUserWidget::UnregisterInputComponent()
```

AST · строки 2274–2283

```
2276 Если ( InputComponent )
2278   Если ( APlayerController* Controller = GetOwningPlayer() )
2280     Вызывает Controller->PopInputComponent(InputComponent)
```

<a id="sym-1587014"></a>

## UUserWidget::SetInputActionPriority

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2286 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UUserWidget::SetInputActionPriority(int32 NewPriority)
```

AST · строки 2286–2293

```
2288 Если ( InputComponent )
2290   Записывает в Priority значение NewPriority
2291   Записывает в InputComponent->Priority значение Priority
```

<a id="sym-1587015"></a>

## UUserWidget::GetInputActionPriority

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2295 · function

```
int32 UUserWidget::GetInputActionPriority() const
```

AST · строки 2295–2298

```
2297 Возвращает Priority
```

<a id="sym-1587016"></a>

## UUserWidget::SetInputActionBlocking

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2300 · function

```
void UUserWidget::SetInputActionBlocking(bool bShouldBlock)
```

AST · строки 2300–2307

```
2302 Если ( InputComponent )
2304   Записывает в bStopAction значение bShouldBlock
2305   Записывает в InputComponent->bBlockInput значение bStopAction
```

<a id="sym-1587017"></a>

## UUserWidget::IsInputActionBlocking

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2309 · function

```
bool UUserWidget::IsInputActionBlocking() const
```

AST · строки 2309–2312

```
2311 Возвращает bStopAction
```

<a id="sym-1587018"></a>

## UUserWidget::OnInputAction

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2316 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UUserWidget::OnInputAction(FOnInputAction Callback)
```

AST · строки 2316–2322

```
2318 Если ( GetIsEnabled() )
2320   Вызывает Callback.ExecuteIfBound()
```

<a id="sym-1587019"></a>

## UUserWidget::InitializeInputComponent

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2325 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UUserWidget::InitializeInputComponent()
```

AST · строки 2325–2344

```
2327 Если ( APlayerController* Controller = GetOwningPlayer() )
2332   Объявляет — UClass* InputClass = Controller->InputComponent ? Controller->InputComponent->GetClass() : UInputSettings::GetDefaultInputComponentClass();
2333   Записывает в InputComponent значение NewObject< UInputComponent >( this, InputClass, NAME_None, RF_Transient )
2335   Записывает в InputComponent->bBlockInput значение bStopAction
2336   Записывает в InputComponent->Priority значение Priority
2338   Вызывает Controller->PushInputComponent( InputComponent )
2340 Иначе
2342   Вызывает FMessageLog("PIE").Info(FText::Format(LOCTEXT("NoInputListeningWithoutPlayerController", "Unable to listen to input actions without a player controller in {0}."), FText::FromName(GetClass()->GetFName())))
```

<a id="sym-1587020"></a>

## UUserWidget::UpdateCanTick

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2347 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UUserWidget::UpdateCanTick()
```

AST · строки 2347–2381

```
2349 Объявляет — TSharedPtr<SObjectWidget> SafeGCWidget = MyGCWidget.Pin();
2350 Объявляет — UWorld* World = GetWorld();
2352 Если (SafeGCWidget.IsValid() && World)
2355   Объявляет — bool bCanTick = false;
2356   Если (TickFrequency == EWidgetTickFrequency::Auto)
2359     Объявляет — UWidgetBlueprintGeneratedClass* WidgetBPClass = Cast<UWidgetBlueprintGeneratedClass>(GetClass());
2360     Обновляет bCanTick операцией |= с !WidgetBPClass || WidgetBPClass->ClassRequiresNativeTick()
2361     Обновляет bCanTick операцией |= с bHasScriptImplementedTick
2362     Обновляет bCanTick операцией |= с World->GetLatentActionManager().GetNumActionsForObject(this) != 0
2363     Обновляет bCanTick операцией |= с ActiveAnimations.Num() > 0
2364     Обновляет bCanTick операцией |= с QueuedWidgetAnimationTransitions.Num() > 0
2366     Если (!bCanTick && bAreExtensionsConstructed)
2368       Перебор — for(UUserWidgetExtension* Extension : Extensions)
2370         Если (Extension->RequiresTick())
2372           Записывает в bCanTick значение true
2373           Выходит из ближайшего цикла или switch — break;
2379   Вызывает SafeGCWidget->SetCanTick(bCanTick)
```

<a id="sym-1587021"></a>

## UUserWidget::NativePaint

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2383 · function

```
int32 UUserWidget::NativePaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 2383–2394

```
2385 Если ( bHasScriptImplementedPaint )
2387   Объявляет — FPaintContext Context(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
2388   Вызывает OnPaint( Context )
2390   Возвращает FMath::Max(LayerId, Context.MaxLayer)
2393 Возвращает LayerId
```

<a id="sym-1587022"></a>

## UUserWidget::SetMinimumDesiredSize

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2396 · function

```
void UUserWidget::SetMinimumDesiredSize(FVector2D InMinimumDesiredSize)
```

AST · строки 2396–2403

```
2398 Если (MinimumDesiredSize != InMinimumDesiredSize)
2400   Записывает в MinimumDesiredSize значение InMinimumDesiredSize
2401   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1587023"></a>

## UUserWidget::NativeIsInteractable

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2405 · function

```
bool UUserWidget::NativeIsInteractable() const
```

Возвращает результат IsInteractable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2405–2408

```
2407 Возвращает IsInteractable()
```

<a id="sym-1587024"></a>

## UUserWidget::NativeSupportsKeyboardFocus

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2411 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UUserWidget::NativeSupportsKeyboardFocus() const
```

AST · строки 2411–2414

```
2413 Возвращает bIsFocusable
```

<a id="sym-1587025"></a>

## UUserWidget::IsFocusable

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2416 · function

```
bool UUserWidget::IsFocusable() const
```

AST · строки 2416–2419

```
2418 Возвращает bIsFocusable
```

<a id="sym-1587026"></a>

## UUserWidget::SetIsFocusable

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2421 · function

```
void UUserWidget::SetIsFocusable(bool InIsFocusable)
```

AST · строки 2421–2425

```
2423 Записывает в bIsFocusable значение InIsFocusable
2424 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1587027"></a>

## UUserWidget::NativeOnFocusReceived

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2429 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FReply UUserWidget::NativeOnFocusReceived(const FGeometry & InGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 2429–2450

```
2431 Объявляет — FReply Reply = OnFocusReceived( InGeometry, InFocusEvent ).NativeReply;
2434 Если (UWidget* WidgetToFocus = GetDesiredFocusWidget())
2436   Если (TSharedPtr<SWidget> SlateWidget = WidgetToFocus->GetCachedWidget())
2438     Объявляет — FWidgetPath Path;
2440     Если (FSlateApplication::Get().GeneratePathToWidgetUnchecked(SlateWidget.ToSharedRef(), Path) && Path.IsValid() && Path.ContainsWidget(GetCachedWidget().Get()))
2443       Вызывает FSlateApplication::Get().SetUserFocus(InFocusEvent.GetUser(), Path, InFocusEvent.GetCause())
2444       Возвращает FReply::Handled()
2449 Возвращает Reply
```

<a id="sym-1587028"></a>

## UUserWidget::NativeOnFocusLost

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2452 · function

```
void UUserWidget::NativeOnFocusLost(const FFocusEvent & InFocusEvent)
```

Передаёт управление OnFocusLost с аргументами  InFocusEvent . Сам вызов записан как отдельная инструкция.

AST · строки 2452–2455

```
2454 Вызывает OnFocusLost( InFocusEvent )
```

<a id="sym-1587029"></a>

## UUserWidget::NativeOnFocusChanging

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2457 · function

```
void UUserWidget::NativeOnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 2457–2476

```
2459 Объявляет — TSharedPtr<SObjectWidget> SafeGCWidget = MyGCWidget.Pin();
2460 Если ( SafeGCWidget.IsValid() )
2462   Объявляет — const bool bDecendantNewlyFocused = NewWidgetPath.ContainsWidget(SafeGCWidget.Get());
2463   Если ( bDecendantNewlyFocused )
2465     Объявляет — const bool bDecendantPreviouslyFocused = PreviousFocusPath.ContainsWidget(SafeGCWidget.Get());
2466     Если ( !bDecendantPreviouslyFocused )
2468       Вызывает NativeOnAddedToFocusPath( InFocusEvent )
2471   Иначе
2473     Вызывает NativeOnRemovedFromFocusPath( InFocusEvent )
```

<a id="sym-1587030"></a>

## UUserWidget::NativeOnAddedToFocusPath

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2478 · function

```
void UUserWidget::NativeOnAddedToFocusPath(const FFocusEvent & InFocusEvent)
```

Передаёт управление OnAddedToFocusPath с аргументами InFocusEvent. Сам вызов записан как отдельная инструкция.

AST · строки 2478–2481

```
2480 Вызывает OnAddedToFocusPath(InFocusEvent)
```

<a id="sym-1587031"></a>

## UUserWidget::NativeOnRemovedFromFocusPath

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2483 · function

```
void UUserWidget::NativeOnRemovedFromFocusPath(const FFocusEvent & InFocusEvent)
```

Передаёт управление OnRemovedFromFocusPath с аргументами InFocusEvent. Сам вызов записан как отдельная инструкция.

AST · строки 2483–2486

```
2485 Вызывает OnRemovedFromFocusPath(InFocusEvent)
```

<a id="sym-1587032"></a>

## UUserWidget::NativeOnNavigation

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2488 · function

```
FNavigationReply UUserWidget::NativeOnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent,const FNavigationReply & InDefaultReply)
```

AST · строки 2488–2493

```
2492 Возвращает InDefaultReply
```

<a id="sym-1587033"></a>

## UUserWidget::NativeOnKeyChar

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2495 · function

```
FReply UUserWidget::NativeOnKeyChar(const FGeometry & InGeometry,const FCharacterEvent & InCharEvent)
```

AST · строки 2495–2498

```
2497 Возвращает OnKeyChar( InGeometry, InCharEvent ).NativeReply
```

<a id="sym-1587034"></a>

## UUserWidget::NativeOnPreviewKeyDown

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2500 · function

```
FReply UUserWidget::NativeOnPreviewKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 2500–2503

```
2502 Возвращает OnPreviewKeyDown( InGeometry, InKeyEvent ).NativeReply
```

<a id="sym-1587035"></a>

## UUserWidget::NativeOnKeyDown

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2505 · function

```
FReply UUserWidget::NativeOnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 2505–2508

```
2507 Возвращает OnKeyDown( InGeometry, InKeyEvent ).NativeReply
```

<a id="sym-1587036"></a>

## UUserWidget::NativeOnKeyUp

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2510 · function

```
FReply UUserWidget::NativeOnKeyUp(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 2510–2513

```
2512 Возвращает OnKeyUp( InGeometry, InKeyEvent ).NativeReply
```

<a id="sym-1587037"></a>

## UUserWidget::NativeOnAnalogValueChanged

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2515 · function

```
FReply UUserWidget::NativeOnAnalogValueChanged(const FGeometry & InGeometry,const FAnalogInputEvent & InAnalogEvent)
```

AST · строки 2515–2518

```
2517 Возвращает OnAnalogValueChanged( InGeometry, InAnalogEvent ).NativeReply
```

<a id="sym-1587038"></a>

## UUserWidget::NativeOnMouseButtonDown

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2520 · function

```
FReply UUserWidget::NativeOnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 2520–2523

```
2522 Возвращает OnMouseButtonDown( InGeometry, InMouseEvent ).NativeReply
```

<a id="sym-1587039"></a>

## UUserWidget::NativeOnPreviewMouseButtonDown

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2525 · function

```
FReply UUserWidget::NativeOnPreviewMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 2525–2528

```
2527 Возвращает OnPreviewMouseButtonDown( InGeometry, InMouseEvent ).NativeReply
```

<a id="sym-1587040"></a>

## UUserWidget::NativeOnMouseButtonUp

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2530 · function

```
FReply UUserWidget::NativeOnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 2530–2533

```
2532 Возвращает OnMouseButtonUp(InGeometry, InMouseEvent).NativeReply
```

<a id="sym-1587041"></a>

## UUserWidget::NativeOnMouseMove

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2535 · function

```
FReply UUserWidget::NativeOnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 2535–2538

```
2537 Возвращает OnMouseMove( InGeometry, InMouseEvent ).NativeReply
```

<a id="sym-1587042"></a>

## UUserWidget::NativeOnMouseEnter

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2540 · function

```
void UUserWidget::NativeOnMouseEnter(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

Передаёт управление OnMouseEnter с аргументами  InGeometry, InMouseEvent . Сам вызов записан как отдельная инструкция.

AST · строки 2540–2543

```
2542 Вызывает OnMouseEnter( InGeometry, InMouseEvent )
```

<a id="sym-1587043"></a>

## UUserWidget::NativeOnMouseLeave

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2545 · function

```
void UUserWidget::NativeOnMouseLeave(const FPointerEvent & InMouseEvent)
```

Передаёт управление OnMouseLeave с аргументами  InMouseEvent . Сам вызов записан как отдельная инструкция.

AST · строки 2545–2548

```
2547 Вызывает OnMouseLeave( InMouseEvent )
```

<a id="sym-1587044"></a>

## UUserWidget::NativeOnMouseWheel

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2550 · function

```
FReply UUserWidget::NativeOnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 2550–2553

```
2552 Возвращает OnMouseWheel( InGeometry, InMouseEvent ).NativeReply
```

<a id="sym-1587045"></a>

## UUserWidget::NativeOnMouseButtonDoubleClick

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2555 · function

```
FReply UUserWidget::NativeOnMouseButtonDoubleClick(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 2555–2558

```
2557 Возвращает OnMouseButtonDoubleClick( InGeometry, InMouseEvent ).NativeReply
```

<a id="sym-1587046"></a>

## UUserWidget::NativeOnDragDetected

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2560 · function

```
void UUserWidget::NativeOnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent,UDragDropOperation * & OutOperation)
```

Передаёт управление OnDragDetected с аргументами  InGeometry, InMouseEvent, OutOperation. Сам вызов записан как отдельная инструкция.

AST · строки 2560–2563

```
2562 Вызывает OnDragDetected( InGeometry, InMouseEvent, OutOperation)
```

<a id="sym-1587047"></a>

## UUserWidget::NativeOnDragEnter

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2565 · function

```
void UUserWidget::NativeOnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent,UDragDropOperation * InOperation)
```

Передаёт управление OnDragEnter с аргументами  InGeometry, InDragDropEvent, InOperation . Сам вызов записан как отдельная инструкция.

AST · строки 2565–2568

```
2567 Вызывает OnDragEnter( InGeometry, InDragDropEvent, InOperation )
```

<a id="sym-1587048"></a>

## UUserWidget::NativeOnDragLeave

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2570 · function

```
void UUserWidget::NativeOnDragLeave(const FDragDropEvent & InDragDropEvent,UDragDropOperation * InOperation)
```

Передаёт управление OnDragLeave с аргументами  InDragDropEvent, InOperation . Сам вызов записан как отдельная инструкция.

AST · строки 2570–2573

```
2572 Вызывает OnDragLeave( InDragDropEvent, InOperation )
```

<a id="sym-1587049"></a>

## UUserWidget::NativeOnDragOver

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2575 · function

```
bool UUserWidget::NativeOnDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent,UDragDropOperation * InOperation)
```

Возвращает результат OnDragOver с аргументами  InGeometry, InDragDropEvent, InOperation . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2575–2578

```
2577 Возвращает OnDragOver( InGeometry, InDragDropEvent, InOperation )
```

<a id="sym-1587050"></a>

## UUserWidget::NativeOnDrop

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2580 · function

```
bool UUserWidget::NativeOnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent,UDragDropOperation * InOperation)
```

Возвращает результат OnDrop с аргументами  InGeometry, InDragDropEvent, InOperation . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2580–2583

```
2582 Возвращает OnDrop( InGeometry, InDragDropEvent, InOperation )
```

<a id="sym-1587051"></a>

## UUserWidget::NativeOnDragCancelled

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2585 · function

```
void UUserWidget::NativeOnDragCancelled(const FDragDropEvent & InDragDropEvent,UDragDropOperation * InOperation)
```

Передаёт управление OnDragCancelled с аргументами  InDragDropEvent, InOperation . Сам вызов записан как отдельная инструкция.

AST · строки 2585–2588

```
2587 Вызывает OnDragCancelled( InDragDropEvent, InOperation )
```

<a id="sym-1587052"></a>

## UUserWidget::NativeOnTouchGesture

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2590 · function

```
FReply UUserWidget::NativeOnTouchGesture(const FGeometry & InGeometry,const FPointerEvent & InGestureEvent)
```

AST · строки 2590–2593

```
2592 Возвращает OnTouchGesture( InGeometry, InGestureEvent ).NativeReply
```

<a id="sym-1587053"></a>

## UUserWidget::NativeOnTouchStarted

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2595 · function

```
FReply UUserWidget::NativeOnTouchStarted(const FGeometry & InGeometry,const FPointerEvent & InGestureEvent)
```

AST · строки 2595–2598

```
2597 Возвращает OnTouchStarted( InGeometry, InGestureEvent ).NativeReply
```

<a id="sym-1587054"></a>

## UUserWidget::NativeOnTouchMoved

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2600 · function

```
FReply UUserWidget::NativeOnTouchMoved(const FGeometry & InGeometry,const FPointerEvent & InGestureEvent)
```

AST · строки 2600–2603

```
2602 Возвращает OnTouchMoved( InGeometry, InGestureEvent ).NativeReply
```

<a id="sym-1587055"></a>

## UUserWidget::NativeOnTouchEnded

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2605 · function

```
FReply UUserWidget::NativeOnTouchEnded(const FGeometry & InGeometry,const FPointerEvent & InGestureEvent)
```

AST · строки 2605–2608

```
2607 Возвращает OnTouchEnded( InGeometry, InGestureEvent ).NativeReply
```

<a id="sym-1587056"></a>

## UUserWidget::NativeOnMotionDetected

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2610 · function

```
FReply UUserWidget::NativeOnMotionDetected(const FGeometry & InGeometry,const FMotionEvent & InMotionEvent)
```

AST · строки 2610–2613

```
2612 Возвращает OnMotionDetected( InGeometry, InMotionEvent ).NativeReply
```

<a id="sym-1587057"></a>

## UUserWidget::NativeOnTouchForceChanged

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2615 · function

```
FReply UUserWidget::NativeOnTouchForceChanged(const FGeometry & InGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 2615–2618

```
2617 Возвращает OnTouchForceChanged(InGeometry, InTouchEvent).NativeReply
```

<a id="sym-1587058"></a>

## UUserWidget::NativeOnTouchFirstMove

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2620 · function

```
FReply UUserWidget::NativeOnTouchFirstMove(const FGeometry & InGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 2620–2623

```
2622 Возвращает OnTouchFirstMove(InGeometry, InTouchEvent).NativeReply
```

<a id="sym-1587059"></a>

## UUserWidget::NativeOnCursorQuery

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2625 · function

```
FCursorReply UUserWidget::NativeOnCursorQuery(const FGeometry & InGeometry,const FPointerEvent & InCursorEvent)
```

AST · строки 2625–2630

```
2627 Возвращает (bOverride_Cursor) ? FCursorReply::Cursor(GetCursor()) : FCursorReply::Unhandled()
```

<a id="sym-1587060"></a>

## UUserWidget::NativeOnNavigation

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2632 · function

```
FNavigationReply UUserWidget::NativeOnNavigation(const FGeometry & InGeometry,const FNavigationEvent & InNavigationEvent)
```

Возвращает результат FNavigationReply::Escape без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2632–2635

```
2634 Возвращает FNavigationReply::Escape()
```

<a id="sym-1587061"></a>

## UUserWidget::NativeOnMouseCaptureLost

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2637 · function

```
void UUserWidget::NativeOnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

Передаёт управление OnMouseCaptureLost без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2637–2640

```
2639 Вызывает OnMouseCaptureLost()
```

<a id="sym-1587062"></a>

## UUserWidget::IsAsset

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2642 · function

```
bool UUserWidget::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2642–2646

```
2645 Возвращает false
```

<a id="sym-1587063"></a>

## UUserWidget::PreSave

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2648 · function

```
void UUserWidget::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 2648–2671

```
2650 Если (WidgetTree)
2652   Вызывает WidgetTree->SetFlags(RF_Transient)
2656 Если ( UWidgetBlueprintGeneratedClass* BGClass = Cast<UWidgetBlueprintGeneratedClass>(GetClass()))
2658   Вызывает RemoveObsoleteBindings(BGClass->NamedSlots)
2662 Цикл — for (auto It = Extensions.CreateIterator(); It; ++It)
2664   Если (*It == nullptr)
2666     Вызывает It.RemoveCurrent()
2670 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-1587064"></a>

## UUserWidget::PostLoad

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2673 · function

```
void UUserWidget::PostLoad()
```

AST · строки 2673–2695

```
2675 Вызывает Super::PostLoad()
2678 Цикл — for (auto It = Extensions.CreateIterator(); It; ++It)
2680   Если (*It == nullptr)
2682     Вызывает It.RemoveCurrent()
2686 Ветка препроцессора — #if WITH_EDITOR
2687   Если (!HasAnyFlags(RF_ClassDefaultObject))
2689     Объявляет — UUserWidget* DefaultWidget = Cast<UUserWidget>(GetClass()->GetDefaultObject());
2690     Записывает в bHasScriptImplementedTick значение DefaultWidget->bHasScriptImplementedTick
2691     Записывает в bHasScriptImplementedPaint значение DefaultWidget->bHasScriptImplementedPaint
2692     Записывает в bAutomaticallyRegisterInputOnConstruction значение DefaultWidget->bAutomaticallyRegisterInputOnConstruction
```

<a id="sym-1587065"></a>

## UUserWidget::CreateWidgetInstance

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2699 · function

```
UUserWidget * UUserWidget::CreateWidgetInstance(UWidget & OwningWidget,TSubclassOf<UUserWidget> UserWidgetClass,FName WidgetName)
```

AST · строки 2699–2721

```
2701 Объявляет — UUserWidget* ParentUserWidget = Cast<UUserWidget>(&OwningWidget);
2702 Если (!ParentUserWidget && OwningWidget.GetOuter())
2705   Записывает в ParentUserWidget значение Cast<UUserWidget>(OwningWidget.GetOuter()->GetOuter())
2708 Если (ensure(ParentUserWidget && ParentUserWidget->WidgetTree))
2710   Объявляет — UUserWidget* NewWidget = CreateInstanceInternal(ParentUserWidget->WidgetTree, UserWidgetClass, WidgetName, ParentUserWidget->GetWorld(), ParentUserWidget->GetOwningLocalPlayer());
2711   Ветка препроцессора — #if WITH_EDITOR
2712     Если (NewWidget)
2714       Вызывает NewWidget->SetDesignerFlags(OwningWidget.GetDesignerFlags())
2717   Возвращает NewWidget
2720 Возвращает nullptr
```

<a id="sym-1587066"></a>

## UUserWidget::CreateWidgetInstance

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2723 · function

```
UUserWidget * UUserWidget::CreateWidgetInstance(UWidgetTree & OwningWidgetTree,TSubclassOf<UUserWidget> UserWidgetClass,FName WidgetName)
```

AST · строки 2723–2732

```
2726 Если (UUserWidget* OwningUserWidget = Cast<UUserWidget>(OwningWidgetTree.GetOuter()))
2728   Возвращает CreateWidgetInstance(*OwningUserWidget, UserWidgetClass, WidgetName)
2731 Возвращает CreateInstanceInternal(&OwningWidgetTree, UserWidgetClass, WidgetName, nullptr, nullptr)
```

<a id="sym-1587067"></a>

## UUserWidget::CreateWidgetInstance

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2734 · function

```
UUserWidget * UUserWidget::CreateWidgetInstance(APlayerController & OwnerPC,TSubclassOf<UUserWidget> UserWidgetClass,FName WidgetName)
```

AST · строки 2734–2757

```
2736 Если (!OwnerPC.IsLocalPlayerController())
2738   Объявляет — const FText FormatPattern = LOCTEXT("NotLocalPlayer", "Only Local Player Controllers can be assigned to widgets. {PlayerController} is not a Local Player Controller.");
2739   Объявляет — FFormatNamedArguments FormatPatternArgs;
2740   Вызывает FormatPatternArgs.Add(TEXT("PlayerController"), FText::FromName(OwnerPC.GetFName()))
2741   Вызывает FMessageLog("PIE").Error(FText::Format(FormatPattern, FormatPatternArgs))
2743 Иначе
2743   Если (!OwnerPC.Player)
2745     Объявляет — const FText FormatPattern = LOCTEXT("NoPlayer", "CreateWidget cannot be used on Player Controller with no attached player. {PlayerController} has no Player attached.");
2746     Объявляет — FFormatNamedArguments FormatPatternArgs;
2747     Вызывает FormatPatternArgs.Add(TEXT("PlayerController"), FText::FromName(OwnerPC.GetFName()))
2748     Вызывает FMessageLog("PIE").Error(FText::Format(FormatPattern, FormatPatternArgs))
2750   Иначе
2750     Если (UWorld* World = OwnerPC.GetWorld())
2752       Объявляет — UGameInstance* GameInstance = World->GetGameInstance();
2753       Объявляет — UObject* Outer = GameInstance ? StaticCast<UObject*>(GameInstance) : StaticCast<UObject*>(World);
2754       Возвращает CreateInstanceInternal(Outer, UserWidgetClass, WidgetName, World, CastChecked<ULocalPlayer>(OwnerPC.Player))
2756 Возвращает nullptr
```

<a id="sym-1587068"></a>

## UUserWidget::CreateWidgetInstance

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2759 · function

```
UUserWidget * UUserWidget::CreateWidgetInstance(UGameInstance & GameInstance,TSubclassOf<UUserWidget> UserWidgetClass,FName WidgetName)
```

AST · строки 2759–2762

```
2761 Возвращает CreateInstanceInternal(&GameInstance, UserWidgetClass, WidgetName, GameInstance.GetWorld(), GameInstance.GetFirstGamePlayer())
```

<a id="sym-1587069"></a>

## UUserWidget::CreateWidgetInstance

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2764 · function

```
UUserWidget * UUserWidget::CreateWidgetInstance(UWorld & World,TSubclassOf<UUserWidget> UserWidgetClass,FName WidgetName)
```

AST · строки 2764–2771

```
2766 Если (UGameInstance* GameInstance = World.GetGameInstance())
2768   Возвращает CreateWidgetInstance(*GameInstance, UserWidgetClass, WidgetName)
2770 Возвращает CreateInstanceInternal(&World, UserWidgetClass, WidgetName, &World, World.GetFirstLocalPlayerFromController())
```

<a id="sym-1587070"></a>

## UUserWidget::CreateInstanceInternal

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2773 · function

```
UUserWidget * UUserWidget::CreateInstanceInternal(UObject * Outer,TSubclassOf<UUserWidget> UserWidgetClass,FName InstanceName,UWorld * World,ULocalPlayer * LocalPlayer)
```

AST · строки 2773–2819

```
2775 Вызывает LLM_SCOPE_BYTAG(UI_UMG)
2777 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2779   Если (!CreateWidgetHelpers::ValidateUserWidgetClass(UserWidgetClass))
2781     Возвращает nullptr
2783   Ветка препроцессора — #else
2784     Если (!UserWidgetClass)
2786       Вызывает UE_LOGF(LogUMG, Error, "CreateWidget called with a null class.")
2787       Возвращает nullptr
2791 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2793   Если (World)
2796     Вызывает ensureMsgf(!World->bIsTearingDown, TEXT("Widget Class %s - Attempting to be created while tearing down the world '%s'"), *UserWidgetClass->GetName(), *World->GetName())
2800 Если (!Outer)
2802   Вызывает FMessageLog("PIE").Error(FText::Format(LOCTEXT("OuterNull", "Unable to create the widget {0}, no outer provided."), FText::FromName(UserWidgetClass->GetFName())))
2803   Возвращает nullptr
2805 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(Outer->GetPackage(), ELLMTagSet::Assets)
2806 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(UserWidgetClass, ELLMTagSet::AssetClasses)
2807 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(InstanceName, UserWidgetClass->GetFName(), Outer->GetPackage()->GetFName())
2809 Объявляет — UUserWidget* NewWidget = NewObject<UUserWidget>(Outer, UserWidgetClass, InstanceName, RF_Transactional);
2811 Если (LocalPlayer)
2813   Вызывает NewWidget->SetPlayerContext(FLocalPlayerContext(LocalPlayer, World))
2816 Вызывает NewWidget->Initialize()
2818 Возвращает NewWidget
```

<a id="sym-1587071"></a>

## UUserWidget::AddReferencedObjects

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2821 · function

```
void UUserWidget::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 2821–2832

```
2823 Вызывает Super::AddReferencedObjects(InThis, Collector)
2825 Объявляет — UUserWidget* TypedThis = CastChecked<UUserWidget>(InThis);
2827 Цикл — for (auto It = TypedThis->ActiveAnimations.CreateIterator(); It; ++It)
2829   Объявляет — TSharedRef<FWidgetAnimationState> State(*It);
2830   Вызывает State->AddReferencedObjects(Collector)
```

<a id="sym-1587072"></a>

## UUserWidget::ClearStoppedAnimationStates

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2834 · function

```
void UUserWidget::ClearStoppedAnimationStates()
```

AST · строки 2834–2851

```
2836 Вызывает ensureMsgf(!bIsTickingAnimations, TEXT("When active animations are ticked, animations can only be added, not removed"))
2838 Цикл — for (auto It = ActiveAnimations.CreateIterator(); It; ++It)
2840   Объявляет — TSharedRef<FWidgetAnimationState> State(*It);
2841   Если (!State->IsValid())
2843     Вызывает It.RemoveCurrent()
2845   Иначе
2845     Если ((State->GetPlaybackStatus() == EMovieScenePlayerStatus::Stopped) && !State->IsStopping())
2847       Вызывает State->TearDown()
2848       Вызывает It.RemoveCurrent()
```

<a id="sym-1587073"></a>

## UUserWidget::UpdatePlayerContextIfInvalid

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2853 · function

```
void UUserWidget::UpdatePlayerContextIfInvalid(const FLocalPlayerContext & ParentPlayerContext)
```

AST · строки 2853–2873

```
2855 Если (PlayerContext.IsValid())
2857   Если (WidgetTree)
2859     Вызывает WidgetTree->ForEachWidget( [this] (UWidget* Widget) { if (UUserWidget* UserWidget = Cast<UUserWidget>(Widget)) { UserWidget->UpdatePlayerContextIfInvalid(PlayerContext); } })
2869 Иначе
2871   Вызывает SetPlayerContext(ParentPlayerContext)
```

<a id="sym-1587074"></a>

## UUserWidget::UpdatePlayerContextIfInvalid::__anonf14e6dce1a02

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2861 · function

```
UUserWidget::UpdatePlayerContextIfInvalid::__anonf14e6dce1a02(UWidget* Widget)
```

Лямбда AST · строки 2861–2866

```
2860 Захват лямбды — [this]
2862 Если (UUserWidget* UserWidget = Cast<UUserWidget>(Widget))
2864   Вызывает UserWidget->UpdatePlayerContextIfInvalid(PlayerContext)
```

<a id="sym-1587075"></a>

## UUserWidget::OnLatentActionsChanged

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2875 · function

```
void UUserWidget::OnLatentActionsChanged(UObject * ObjectWhichChanged,ELatentActionChangeType ChangeType)
```

AST · строки 2875–2893

```
2877 Если (UUserWidget* WidgetThatChanged = Cast<UUserWidget>(ObjectWhichChanged))
2879   Объявляет — TSharedPtr<SObjectWidget> SafeGCWidget = WidgetThatChanged->MyGCWidget.Pin();
2880   Если (SafeGCWidget.IsValid())
2882     Объявляет — bool bCanTick = SafeGCWidget->GetCanTick();
2884     Вызывает WidgetThatChanged->UpdateCanTick()
2886     Если (SafeGCWidget->GetCanTick() && !bCanTick)
2889       Вызывает WidgetThatChanged->Invalidate(EInvalidateWidgetReason::LayoutAndVolatility)
```

<a id="sym-1587076"></a>

## UUserWidget::GetExtension

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2895 · function

```
UUserWidgetExtension * UUserWidget::GetExtension(TSubclassOf<UUserWidgetExtension> InExtensionType) const
```

AST · строки 2895–2908

```
2897 Перебор — for (UUserWidgetExtension* Extension : Extensions)
2899   Если (ensure(Extension))
2901     Если (Extension->IsA(InExtensionType))
2903       Возвращает Extension
2907 Возвращает nullptr
```

<a id="sym-1587077"></a>

## UUserWidget::GetExtensions

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2910 · function

```
TArray<UUserWidgetExtension * > UUserWidget::GetExtensions(TSubclassOf<UUserWidgetExtension> InExtensionType) const
```

AST · строки 2910–2921

```
2912 Объявляет — TArray<UUserWidgetExtension*> Result;
2913 Перебор — for (UUserWidgetExtension* Extension : Extensions)
2915   Если (Extension->IsA(InExtensionType))
2917     Вызывает Result.Add(Extension)
2920 Возвращает Result
```

<a id="sym-1587078"></a>

## UUserWidget::AddExtension

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2923 · function

```
UUserWidgetExtension * UUserWidget::AddExtension(TSubclassOf<UUserWidgetExtension> InExtensionType)
```

AST · строки 2923–2947

```
2925 Объявляет — UUserWidgetExtension* Extension = NewObject<UUserWidgetExtension>(this, InExtensionType);
2926 Вызывает Extensions.Add(Extension)
2927 Если (bInitialized)
2929   Вызывает Extension->Initialize()
2932 Если (bAreExtensionsPreConstructed)
2934   Объявляет — const bool bIsDesignTime = IsDesignTime();
2935   Вызывает Extension->PreConstruct(bIsDesignTime)
2938 Если (bAreExtensionsConstructed)
2940   Вызывает Extension->Construct()
2941   Если (Extension->RequiresTick())
2943     Вызывает UpdateCanTick()
2946 Возвращает Extension
```

<a id="sym-1587079"></a>

## UUserWidget::GetOrAddExtension

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2949 · function

```
UUserWidgetExtension * UUserWidget::GetOrAddExtension(TSubclassOf<UUserWidgetExtension> InExtensionType)
```

AST · строки 2949–2956

```
2951 Если (UUserWidgetExtension* ExistingExtension = GetExtension(InExtensionType))
2953   Возвращает ExistingExtension
2955 Возвращает AddExtension(InExtensionType)
```

<a id="sym-1587080"></a>

## UUserWidget::RemoveExtension

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2958 · function

```
void UUserWidget::RemoveExtension(UUserWidgetExtension * InExtension)
```

AST · строки 2958–2975

```
2960 Если (InExtension)
2962   Если (Extensions.RemoveSingleSwap(InExtension))
2964     Если (bAreExtensionsConstructed)
2966       Объявляет — bool bUpdateTick = InExtension->RequiresTick();
2967       Вызывает InExtension->Destruct()
2968       Если (bUpdateTick)
2970         Вызывает UpdateCanTick()
```

<a id="sym-1587081"></a>

## UUserWidget::RemoveExtensions

Source/Runtime/UMG/Private/UserWidget.cpp, строка 2977 · function

```
void UUserWidget::RemoveExtensions(TSubclassOf<UUserWidgetExtension> InExtensionType)
```

AST · строки 2977–3005

```
2980 Объявляет — TArray<UUserWidgetExtension*, TInlineAllocator<32>> LocalExtensions;
2981 Цикл — for (int32 Index = Extensions.Num() - 1; Index >= 0; --Index)
2983   Объявляет — UUserWidgetExtension* Extension = Extensions[Index];
2984   Если (Extension->IsA(InExtensionType))
2986     Вызывает LocalExtensions.Add(Extension)
2987     Вызывает Extensions.RemoveAtSwap(Index)
2992 Если (bAreExtensionsConstructed)
2994   Объявляет — bool bUpdateTick = false;
2995   Перебор — for (UUserWidgetExtension* Extension : LocalExtensions)
2997     Записывает в bUpdateTick значение bUpdateTick || Extension->RequiresTick()
2998     Вызывает Extension->Destruct()
3000   Если (bUpdateTick)
3002     Вызывает UpdateCanTick()
```

<a id="sym-1587082"></a>

## CreateWidgetHelpers::ValidateUserWidgetClass

Source/Runtime/UMG/Private/UserWidget.cpp, строка 3010 · function

```
bool CreateWidgetHelpers::ValidateUserWidgetClass(const UClass * UserWidgetClass)
```

AST · строки 3010–3037

```
3012 Если (UserWidgetClass == nullptr)
3014   Вызывает FMessageLog("PIE").Error(LOCTEXT("WidgetClassNull", "CreateWidget called with a null class."))
3015   Возвращает false
3018 Если (!UserWidgetClass->IsChildOf(UUserWidget::StaticClass()))
3020   Объявляет — const FText FormatPattern = LOCTEXT("NotUserWidget", "CreateWidget can only be used on UUserWidget children. {UserWidgetClass} is not a UUserWidget.");
3021   Объявляет — FFormatNamedArguments FormatPatternArgs;
3022   Вызывает FormatPatternArgs.Add(TEXT("UserWidgetClass"), FText::FromName(UserWidgetClass->GetFName()))
3023   Вызывает FMessageLog("PIE").Error(FText::Format(FormatPattern, FormatPatternArgs))
3024   Возвращает false
3027 Если (UserWidgetClass->HasAnyClassFlags(CLASS_Abstract | CLASS_NewerVersionExists | CLASS_Deprecated))
3029   Объявляет — const FText FormatPattern = LOCTEXT("NotValidClass", "Abstract, Deprecated or Replaced classes are not allowed to be used to construct a user widget. {UserWidgetClass} is one of these.");
3030   Объявляет — FFormatNamedArguments FormatPatternArgs;
3031   Вызывает FormatPatternArgs.Add(TEXT("UserWidgetClass"), FText::FromName(UserWidgetClass->GetFName()))
3032   Вызывает FMessageLog("PIE").Error(FText::Format(FormatPattern, FormatPatternArgs))
3033   Возвращает false
3036 Возвращает true
```

<a id="sym-1587083"></a>

## __anon017214890102

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 36 · function

```
__anon017214890102()
```

Лямбда AST · строки 36–100

```
35 Захват лямбды — []
37 Операция — struct FClassAndSize { FString ClassName; int32 TemplateSize = 0; }
43 Объявляет — TArray<FClassAndSize> TemplateSizes;
45 Цикл — for (TObjectIterator<UWidgetBlueprintGeneratedClass> WidgetClassIt; WidgetClassIt; ++WidgetClassIt)
47   Объявляет — UWidgetBlueprintGeneratedClass* WidgetClass = *WidgetClassIt;
49   Если (WidgetClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
51     Переходит к следующей итерации — continue;
54   Ветка препроцессора — #if WITH_EDITOR
55     Если (Cast<UBlueprint>(WidgetClass->ClassGeneratedBy)->SkeletonGeneratedClass == WidgetClass)
57       Переходит к следующей итерации — continue;
61   Объявляет — FClassAndSize Entry;
62   Записывает в Entry.ClassName значение WidgetClass->GetName()
64   Если (UUserWidget* TemplateWidget = WidgetClass->GetDefaultObject<UUserWidget>())
66     Объявляет — int32 TemplateSize = WidgetClass->GetStructureSize();
67     Если (const UWidgetTree* TemplateWidgetTree = WidgetClass->GetWidgetTreeArchetype())
69       Вызывает TemplateWidgetTree->ForEachWidget([&TemplateSize](UWidget* Widget) { TemplateSize += Widget->GetClass()->GetStructureSize(); })
74     Записывает в Entry.TemplateSize значение TemplateSize
77   Вызывает TemplateSizes.Add(Entry)
80 Вызывает TemplateSizes.StableSort([](const FClassAndSize& A, const FClassAndSize& B) { return A.TemplateSize > B.TemplateSize; })
84 Объявляет — uint32 TotalSizeBytes = 0;
85 Вызывает UE_LOGF(LogUMG, Display, "%-60ls %-15ls", TEXT("Template Class"), TEXT("Size (bytes)"))
86 Перебор — for (const FClassAndSize& Entry : TemplateSizes)
88   Обновляет TotalSizeBytes операцией += с Entry.TemplateSize
89   Если (Entry.TemplateSize > 0)
91     Вызывает UE_LOGF(LogUMG, Display, "%-60ls %-15d", *Entry.ClassName, Entry.TemplateSize)
93   Иначе
95     Вызывает UE_LOGF(LogUMG, Display, "%-60ls %-15ls", *Entry.ClassName, TEXT("0 - (No Template)"))
99 Вызывает UE_LOGF(LogUMG, Display, "Total size of templates %.3f MB", TotalSizeBytes/(1024.f*1024.f))
```

<a id="sym-1587084"></a>

## __anon017214890102::__anon017214890202

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 69 · function

```
__anon017214890102::__anon017214890202(UWidget* Widget)
```

Лямбда AST · строки 69–71

```
69 Захват лямбды — [&TemplateSize]
70 Обновляет TemplateSize операцией += с Widget->GetClass()->GetStructureSize()
```

<a id="sym-1587085"></a>

## __anon017214890102::__anon017214890302

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 80 · function

```
__anon017214890102::__anon017214890302(const FClassAndSize& A, const FClassAndSize& B)
```

Лямбда AST · строки 80–82

```
80 Захват лямбды — []
81 Возвращает A.TemplateSize > B.TemplateSize
```

<a id="sym-1587086"></a>

## __anon017214890411::CollectWidgetBlueprintGeneratedClassTextReferences

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 118 · function

```
void __anon017214890411::CollectWidgetBlueprintGeneratedClassTextReferences(UObject * Object,FArchive & Ar)
```

AST · строки 118–122

```
119 Пустое тело функции.
```

<a id="sym-1587087"></a>

## UWidgetBlueprintGeneratedClass::UWidgetBlueprintGeneratedClass

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 129 · function

```
UWidgetBlueprintGeneratedClass::UWidgetBlueprintGeneratedClass()
```

AST · строки 129–138

```
131 Записывает в bCanCallInitializedWithoutPlayerContext значение false
132 Ветка препроцессора — #if WITH_EDITORONLY_DATA
134   Объявляет — static const FAutoRegisterTextReferenceCollectorCallback AutomaticRegistrationOfTextReferenceCollector(UWidgetBlueprintGeneratedClass::StaticClass(), &CollectWidgetBlueprintGeneratedClassTextReferences);
136   Записывает в bCanCallPreConstruct значение true
```

<a id="sym-1587088"></a>

## UWidgetBlueprintGeneratedClass::InitializeBindingsStatic

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 140 · function

```
void UWidgetBlueprintGeneratedClass::InitializeBindingsStatic(UUserWidget * UserWidget,const TArrayView<const FDelegateRuntimeBinding> InBindings,const TMap<FName,FObjectPropertyBase * > & InPropertyMap)
```

AST · строки 140–187

```
142 Вызывает check(!UserWidget->IsTemplate())
148 Перебор — for (const FDelegateRuntimeBinding& Binding : InBindings)
150   Если (FObjectPropertyBase*const* PropPtr = InPropertyMap.Find(*Binding.ObjectName))
152     Объявляет — const FObjectPropertyBase* WidgetProperty = *PropPtr;
153     Вызывает check(WidgetProperty)
155     Если (UWidget* Widget = Cast<UWidget>(WidgetProperty->GetObjectPropertyValue_InContainer(UserWidget)))
157       Объявляет — FDelegateProperty* DelegateProperty = FindFProperty<FDelegateProperty>(Widget->GetClass(), FName(*(Binding.PropertyName.ToString() + TEXT("Delegate"))));
158       Если (!DelegateProperty)
160         Записывает в DelegateProperty значение FindFProperty<FDelegateProperty>(Widget->GetClass(), Binding.PropertyName)
163       Если (DelegateProperty)
165         Объявляет — bool bSourcePathBound = false;
167         Если (Binding.SourcePath.IsValid())
169           Записывает в bSourcePathBound значение Widget->AddBinding(DelegateProperty, UserWidget, Binding.SourcePath)
175         Если (bSourcePathBound == false)
177           Объявляет — FScriptDelegate* ScriptDelegate = DelegateProperty->GetPropertyValuePtr_InContainer(Widget);
178           Если (ScriptDelegate)
180             Вызывает ScriptDelegate->BindUFunction(UserWidget, Binding.FunctionName)
```

<a id="sym-1587089"></a>

## UWidgetBlueprintGeneratedClass::InitializeWidgetStatic

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 189 · function

```
void UWidgetBlueprintGeneratedClass::InitializeWidgetStatic(UUserWidget * UserWidget,const UClass * InClass,UWidgetTree * InWidgetTree,const UClass * InWidgetTreeWidgetClass,const TArrayView<UWidgetAnimation * > InAnimations,const TArrayView<const FDelegateRuntimeBinding> InBindings)
```

AST · строки 189–299

```
196 Вызывает check(InClass)
198 Если ( UserWidget->IsTemplate() )
200   Завершает вызов без значения
203 Ветка препроцессора — #if UE_HAS_WIDGET_GENERATED_BY_CLASS
204   Объявляет — TWeakObjectPtr<UClass> WidgetGeneratedByClass = MakeWeakObjectPtr(const_cast<UClass*>(InClass));
205   Записывает в UserWidget->WidgetGeneratedByClass значение WidgetGeneratedByClass
208 Объявляет — UWidgetTree* CreatedWidgetTree = UserWidget->WidgetTree;
215 Если ( CreatedWidgetTree == nullptr )
217   Объявляет — TMap<FName, UWidget*> NamedSlotContentToMerge;
218   Если (const UWidgetBlueprintGeneratedClass* WidgetsActualClass = Cast<UWidgetBlueprintGeneratedClass>(UserWidget->GetClass()))
220     Вызывает WidgetsActualClass->GetNamedSlotArchetypeContent([&NamedSlotContentToMerge](FName SlotName, UWidget* Content) { NamedSlotContentToMerge.Add(SlotName, Content); })
226   Вызывает UserWidget->DuplicateAndInitializeFromWidgetTree(InWidgetTree, NamedSlotContentToMerge)
227   Записывает в CreatedWidgetTree значение UserWidget->WidgetTree
230 Ветка препроцессора — #if WITH_EDITOR
231   Записывает в UserWidget->WidgetGeneratedBy значение InClass->ClassGeneratedBy
234 Если (CreatedWidgetTree)
236   Объявляет — UClass* WidgetBlueprintClass = UserWidget->GetClass();
238   Объявляет — TMap<FName, FObjectPropertyBase*> ObjectPropertiesMap;
239   Цикл — for (TFieldIterator<FObjectPropertyBase>It(WidgetBlueprintClass, EFieldIterationFlags::Default); It; ++It)
241     Вызывает check(*It)
242     Вызывает ensureMsgf(!ObjectPropertiesMap.Contains(It->GetFName()), TEXT("There are properties with the same names: '%s'"), *It->GetName())
243     Вызывает ObjectPropertiesMap.Add(It->GetFName(), *It)
246   Вызывает BindAnimationsStatic(UserWidget, InAnimations, ObjectPropertiesMap)
250   Если (UserWidget->Navigation)
252     Вызывает UserWidget->Navigation->ResolveRules(UserWidget, CreatedWidgetTree)
255   Вызывает CreatedWidgetTree->ForEachWidget([&](UWidget* Widget) { // Not fatal if NULL, but shouldn't happen if (!ensure(Widget != nullptr)) { return; } #if UE_HAS_WIDGET_GENERATED_BY_CLASS Widget->WidgetGeneratedByClass = WidgetGeneratedByClass; #endif #if WITH_EDITOR Widget->WidgetGeneratedBy = InClass->ClassGeneratedBy; #endif // Find property with the same name as the template and assign the new widget to it. if (FObjectPropertyBase** PropPtr = ObjectPropertiesMap.Find(Widget->GetFName())) { FObjectPropertyBase* Prop = *PropPtr; check(Prop); Prop->SetObjectPropertyValue_InContainer(UserWidget, Widget); UObject* Value = Prop->GetObjectPropertyValue_InContainer(UserWidget); check(Value == Widget); } // Initialize Navigation Data if (Widget->Navigation) { Widget->Navigation->ResolveRules(UserWidget, CreatedWidgetTree); } #if WITH_EDITOR Widget->ConnectEditorData(); #endif })
291   Вызывает InitializeBindingsStatic(UserWidget, InBindings, ObjectPropertiesMap)
294   Если (!UserWidget->IsDesignTime())
296     Вызывает UBlueprintGeneratedClass::BindDynamicDelegates(InClass, UserWidget)
```

<a id="sym-1587090"></a>

## UWidgetBlueprintGeneratedClass::InitializeWidgetStatic::__anon017214890502

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 221 · function

```
UWidgetBlueprintGeneratedClass::InitializeWidgetStatic::__anon017214890502(FName SlotName, UWidget* Content)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — [&NamedSlotContentToMerge]
222 Вызывает NamedSlotContentToMerge.Add(SlotName, Content)
```

<a id="sym-1587091"></a>

## UWidgetBlueprintGeneratedClass::InitializeWidgetStatic::__anon017214890602

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 255 · function

```
UWidgetBlueprintGeneratedClass::InitializeWidgetStatic::__anon017214890602(UWidget* Widget)
```

Лямбда AST · строки 255–289

```
255 Захват лямбды — [&]
257 Если (!ensure(Widget != nullptr))
259   Завершает вызов без значения
262 Ветка препроцессора — #if UE_HAS_WIDGET_GENERATED_BY_CLASS
263   Записывает в Widget->WidgetGeneratedByClass значение WidgetGeneratedByClass
266 Ветка препроцессора — #if WITH_EDITOR
267   Записывает в Widget->WidgetGeneratedBy значение InClass->ClassGeneratedBy
271 Если (FObjectPropertyBase** PropPtr = ObjectPropertiesMap.Find(Widget->GetFName()))
273   Объявляет — FObjectPropertyBase* Prop = *PropPtr;
274   Вызывает check(Prop)
275   Вызывает Prop->SetObjectPropertyValue_InContainer(UserWidget, Widget)
276   Объявляет — UObject* Value = Prop->GetObjectPropertyValue_InContainer(UserWidget);
277   Вызывает check(Value == Widget)
281 Если (Widget->Navigation)
283   Вызывает Widget->Navigation->ResolveRules(UserWidget, CreatedWidgetTree)
286 Ветка препроцессора — #if WITH_EDITOR
287   Вызывает Widget->ConnectEditorData()
```

<a id="sym-1587092"></a>

## UWidgetBlueprintGeneratedClass::BindAnimationsStatic

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 301 · function

```
void UWidgetBlueprintGeneratedClass::BindAnimationsStatic(UUserWidget * Instance,const TArrayView<UWidgetAnimation * > InAnimations,const TMap<FName,FObjectPropertyBase * > & InPropertyMap)
```

AST · строки 301–318

```
306 Перебор — for (UWidgetAnimation* Animation : InAnimations)
308   Если (Animation->GetMovieScene())
311     Если (FObjectPropertyBase*const* PropPtr = InPropertyMap.Find(Animation->GetMovieScene()->GetFName()))
313       Вызывает check(*PropPtr)
314       Вызывает (*PropPtr)->SetObjectPropertyValue_InContainer(Instance, Animation)
```

<a id="sym-1587093"></a>

## UWidgetBlueprintGeneratedClass::SetClassRequiresNativeTick

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 321 · function

```
void UWidgetBlueprintGeneratedClass::SetClassRequiresNativeTick(bool InClassRequiresNativeTick)
```

Выполняет присваивание bClassRequiresNativeTick из InClassRequiresNativeTick. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 321–324

```
323 Записывает в bClassRequiresNativeTick значение InClassRequiresNativeTick
```

<a id="sym-1587094"></a>

## UWidgetBlueprintGeneratedClass::InitializeWidget

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 327 · function

```
void UWidgetBlueprintGeneratedClass::InitializeWidget(UUserWidget * UserWidget) const
```

AST · строки 327–351

```
329 Объявляет — TArray<UWidgetAnimation*, FConcurrentLinearArrayAllocator> AllAnims;
330 Объявляет — TArray<FDelegateRuntimeBinding, FConcurrentLinearArrayAllocator> AllBindings;
334 Объявляет — UClass* SuperClass = UserWidget->GetClass();
335 Цикл с условием — while (UWidgetBlueprintGeneratedClass* WBPGC = Cast<UWidgetBlueprintGeneratedClass>(SuperClass))
337   Вызывает AllAnims.Append(WBPGC->Animations)
338   Вызывает AllBindings.Append(WBPGC->Bindings)
340   Записывает в SuperClass значение SuperClass->GetSuperClass()
343 Объявляет — UWidgetTree* PrimaryWidgetTree = WidgetTree;
344 Объявляет — UWidgetBlueprintGeneratedClass* PrimaryWidgetTreeClass = FindWidgetTreeOwningClass();
345 Если (PrimaryWidgetTreeClass)
347   Записывает в PrimaryWidgetTree значение PrimaryWidgetTreeClass->WidgetTree
350 Вызывает InitializeWidgetStatic(UserWidget, this, PrimaryWidgetTree, PrimaryWidgetTreeClass, AllAnims, AllBindings)
```

<a id="sym-1587095"></a>

## UWidgetBlueprintGeneratedClass::PostLoad

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 353 · function

```
void UWidgetBlueprintGeneratedClass::PostLoad()
```

AST · строки 353–382

```
355 Вызывает Super::PostLoad()
357 Если (WidgetTree)
360   Вызывает WidgetTree->ClearFlags(RF_Public | RF_ArchetypeObject | RF_DefaultSubObject)
362   Ветка препроцессора — #if !WITH_EDITOR
363     Вызывает WidgetTree->AddToCluster(this, true)
367 Ветка препроцессора — #if WITH_EDITOR
368   Если ( GetLinkerUEVersion() < VER_UE4_RENAME_WIDGET_VISIBILITY )
370     Объявляет — static const FName Visiblity("Visiblity");
371     Объявляет — static const FName Visibility("Visibility");
373     Перебор — for ( FDelegateRuntimeBinding& Binding : Bindings )
375       Если ( Binding.PropertyName == Visiblity )
377         Записывает в Binding.PropertyName значение Visibility
```

<a id="sym-1587096"></a>

## UWidgetBlueprintGeneratedClass::PurgeClass

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 384 · function

```
void UWidgetBlueprintGeneratedClass::PurgeClass(bool bRecompilingOnLoad)
```

AST · строки 384–409

```
386 Вызывает Super::PurgeClass(bRecompilingOnLoad)
388 Объявляет — const ERenameFlags RenFlags = REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty;
391 Если ( WidgetTree )
394   Вызывает FLinkerLoad::InvalidateExport(WidgetTree)
395   Вызывает WidgetTree->Rename(nullptr, GetTransientPackage(), RenFlags)
396   Записывает в WidgetTree значение nullptr
400 Перебор — for ( UWidgetAnimation* Animation : Animations )
403   Вызывает FLinkerLoad::InvalidateExport(Animation)
404   Вызывает Animation->Rename(nullptr, GetTransientPackage(), RenFlags)
407 Вызывает Animations.Empty()
408 Вызывает Bindings.Empty()
```

<a id="sym-1587097"></a>

## UWidgetBlueprintGeneratedClass::NeedsLoadForServer

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 411 · function

```
bool UWidgetBlueprintGeneratedClass::NeedsLoadForServer() const
```

AST · строки 411–415

```
413 Объявляет — const UUserInterfaceSettings* UISettings = GetDefault<UUserInterfaceSettings>();
414 Возвращает UISettings->bLoadWidgetsOnDedicatedServer
```

<a id="sym-1587098"></a>

## UWidgetBlueprintGeneratedClass::SetWidgetTreeArchetype

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 417 · function

```
void UWidgetBlueprintGeneratedClass::SetWidgetTreeArchetype(UWidgetTree * InWidgetTree)
```

AST · строки 417–426

```
419 Записывает в WidgetTree значение InWidgetTree
421 Если (WidgetTree)
424   Вызывает WidgetTree->ClearFlags(RF_Public | RF_ArchetypeObject | RF_DefaultSubObject | RF_Transient)
```

<a id="sym-1587099"></a>

## UWidgetBlueprintGeneratedClass::GetNamedSlotArchetypeContent

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 428 · function

```
void UWidgetBlueprintGeneratedClass::GetNamedSlotArchetypeContent(TFunctionRef<void (FName,UWidget *)> Predicate) const
```

AST · строки 428–446

```
430 Перебор — for (const FName& SlotName : NamedSlots)
432   Объявляет — const UWidgetBlueprintGeneratedClass* BPGClass = this;
433   Цикл с условием — while (BPGClass)
435     Объявляет — UWidgetTree* Tree = BPGClass->GetWidgetTreeArchetype();
436     Если (UWidget* ContentInSlot = Tree->GetContentForSlot(SlotName))
439       Вызывает Predicate(SlotName, ContentInSlot)
440       Выходит из ближайшего цикла или switch — break;
443     Записывает в BPGClass значение Cast<UWidgetBlueprintGeneratedClass>(BPGClass->GetSuperClass())
```

<a id="sym-1587100"></a>

## UWidgetBlueprintGeneratedClass::Serialize

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 448 · function

```
void UWidgetBlueprintGeneratedClass::Serialize(FArchive & Ar)
```

AST · строки 448–465

```
450 Вызывает Super::Serialize(Ar)
452 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
453 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
455 Если (Ar.IsLoading())
459   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WidgetInheritedNamedSlots)
461     Записывает в AvailableNamedSlots значение NamedSlots
462     Записывает в InstanceNamedSlots значение NamedSlots
```

<a id="sym-1587101"></a>

## UWidgetBlueprintGeneratedClass::FindWidgetTreeOwningClass

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 467 · function

```
UWidgetBlueprintGeneratedClass * UWidgetBlueprintGeneratedClass::FindWidgetTreeOwningClass() const
```

AST · строки 467–499

```
469 Объявляет — UWidgetBlueprintGeneratedClass* RootBGClass = const_cast<UWidgetBlueprintGeneratedClass*>(this);
470 Объявляет — UWidgetBlueprintGeneratedClass* BGClass = RootBGClass;
472 Цикл с условием — while (BGClass)
476   Вызывает BGClass->ConditionalPostLoad()
478   Объявляет — const bool bNoRootWidget = (nullptr == BGClass->WidgetTree) || (nullptr == BGClass->WidgetTree->RootWidget);
480   Если (bNoRootWidget)
482     Объявляет — UWidgetBlueprintGeneratedClass* SuperBGClass = Cast<UWidgetBlueprintGeneratedClass>(BGClass->GetSuperClass());
483     Если (SuperBGClass)
485       Записывает в BGClass значение SuperBGClass
486       Переходит к следующей итерации — continue;
488     Иначе
491       Возвращает RootBGClass
495   Возвращает BGClass
498 Возвращает nullptr
```

<a id="sym-1587102"></a>

## UWidgetBlueprintGeneratedClass::GetExtension

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 501 · function

```
UWidgetBlueprintGeneratedClassExtension * UWidgetBlueprintGeneratedClass::GetExtension(TSubclassOf<UWidgetBlueprintGeneratedClassExtension> InExtensionType,bool bIncludeSuper)
```

AST · строки 501–518

```
503 Перебор — for (UWidgetBlueprintGeneratedClassExtension* Extension : Extensions)
505   Если (Extension->IsA(InExtensionType))
507     Возвращает Extension
510 Если (bIncludeSuper)
512   Если (UWidgetBlueprintGeneratedClass* ParentClass = Cast<UWidgetBlueprintGeneratedClass>(GetSuperClass()))
514     Возвращает ParentClass->GetExtension(InExtensionType)
517 Возвращает nullptr
```

<a id="sym-1587103"></a>

## UWidgetBlueprintGeneratedClass::GetExtensions

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 520 · function

```
TArray<UWidgetBlueprintGeneratedClassExtension * > UWidgetBlueprintGeneratedClass::GetExtensions(TSubclassOf<UWidgetBlueprintGeneratedClassExtension> InExtensionType,bool bIncludeSuper)
```

AST · строки 520–525

```
522 Объявляет — TArray<UWidgetBlueprintGeneratedClassExtension*> Result;
523 Вызывает GetExtensions(Result, InExtensionType, bIncludeSuper)
524 Возвращает Result
```

<a id="sym-1587104"></a>

## UWidgetBlueprintGeneratedClass::GetExtensions

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 527 · function

```
void UWidgetBlueprintGeneratedClass::GetExtensions(TArray<UWidgetBlueprintGeneratedClassExtension * > & OutExtensions,TSubclassOf<UWidgetBlueprintGeneratedClassExtension> InExtensionType,bool bIncludeSuper)
```

AST · строки 527–543

```
529 Перебор — for (UWidgetBlueprintGeneratedClassExtension* Extension : Extensions)
531   Если (Extension->IsA(InExtensionType))
533     Вызывает OutExtensions.Add(Extension)
536 Если (bIncludeSuper)
538   Если (UWidgetBlueprintGeneratedClass* ParentClass = Cast<UWidgetBlueprintGeneratedClass>(GetSuperClass()))
540     Вызывает ParentClass->GetExtensions(OutExtensions, InExtensionType, bIncludeSuper)
```

<a id="sym-1587105"></a>

## UWidgetBlueprintGeneratedClass::GetAssetRegistryTags

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 547 · function

```
void UWidgetBlueprintGeneratedClass::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 547–560

```
549 Вызывает Super::GetAssetRegistryTags(Context)
551 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
552 Объявляет — TArray<UObject::FAssetRegistryTag> DeprecatedFunctionTags;
553 Вызывает FWidgetBlueprintGeneratedClassDelegates::GetAssetTags.Broadcast(this, DeprecatedFunctionTags)
554 Перебор — for (UObject::FAssetRegistryTag& Tag : DeprecatedFunctionTags)
556   Вызывает Context.AddTag(MoveTemp(Tag))
558 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
559 Вызывает FWidgetBlueprintGeneratedClassDelegates::GetAssetTagsWithContext.Broadcast(this, Context)
```

<a id="sym-1587106"></a>

## UWidgetBlueprintGeneratedClass::CollectSaveOverrides

Source/Runtime/UMG/Private/WidgetBlueprintGeneratedClass.cpp, строка 562 · function

```
void UWidgetBlueprintGeneratedClass::CollectSaveOverrides(FObjectCollectSaveOverridesContext SaveContext)
```

AST · строки 562–566

```
564 Вызывает Super::CollectSaveOverrides(SaveContext)
565 Вызывает FWidgetBlueprintGeneratedClassDelegates::CollectSaveOverrides.Broadcast(this, SaveContext)
```

<a id="sym-1587107"></a>

## UWidgetBlueprintLibrary::UWidgetBlueprintLibrary

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 37 · function

```
UWidgetBlueprintLibrary::UWidgetBlueprintLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 37–40

```
38 Инициализирует — : Super(ObjectInitializer)
39 Пустое тело функции.
```

<a id="sym-1587108"></a>

## UWidgetBlueprintLibrary::Create

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 42 · function

```
UUserWidget * UWidgetBlueprintLibrary::Create(UObject * WorldContextObject,TSubclassOf<UUserWidget> WidgetType,APlayerController * OwningPlayer)
```

AST · строки 42–67

```
44 Если (WidgetType == nullptr)
46   Возвращает nullptr
49 Если (OwningPlayer)
51   Возвращает CreateWidget(OwningPlayer, WidgetType)
53 Иначе
53   Если (APlayerController* ImpliedOwningPlayer = Cast<APlayerController>(WorldContextObject))
55     Возвращает CreateWidget(ImpliedOwningPlayer, WidgetType)
57   Иначе
57     Если (UUserWidget* OwningWidget = Cast<UUserWidget>(WorldContextObject))
59       Возвращает CreateWidget(OwningWidget, WidgetType)
61     Иначе
61       Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
63         Возвращает CreateWidget(World, WidgetType)
66 Возвращает nullptr
```

<a id="sym-1587109"></a>

## UWidgetBlueprintLibrary::CreateDragDropOperation

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 69 · function

```
UDragDropOperation * UWidgetBlueprintLibrary::CreateDragDropOperation(TSubclassOf<UDragDropOperation> Operation)
```

AST · строки 69–81

```
71 Объявляет — UDragDropOperation* DragDropOperation = nullptr;
72 Если ( Operation )
74   Записывает в DragDropOperation значение NewObject<UDragDropOperation>(GetTransientPackage(), Operation)
76 Иначе
78   Записывает в DragDropOperation значение NewObject<UDragDropOperation>()
80 Возвращает DragDropOperation
```

<a id="sym-1587110"></a>

## UWidgetBlueprintLibrary::SetInputMode_UIOnlyEx

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 83 · function

```
void UWidgetBlueprintLibrary::SetInputMode_UIOnlyEx(APlayerController * PlayerController,UWidget * InWidgetToFocus,EMouseLockMode InMouseLockMode,const bool bFlushInput)
```

AST с фрагментами · строки 83–107

```
85 Если (PlayerController != nullptr)
87   Объявляет — FInputModeUIOnly InputMode;
88   Вызывает InputMode.SetLockMouseToViewportBehavior(InMouseLockMode)
90   Если (InWidgetToFocus != nullptr)
92     Вызывает InputMode.SetWidgetToFocus(InWidgetToFocus->TakeWidget())
94   Вызывает PlayerController->SetInputMode(InputMode)
96   Если (bFlushInput)
98     Вызывает PlayerController->FlushPressedKeys()
101 Ветка препроцессора — #if WITH_EDITOR
102   Операция — else { FMessageLog("PIE").Error(LOCTEXT("UMG WidgetBlueprint Library: SetInputMode_UIOnly", "SetInputMode_UIOnly expects a valid player controller as 'PlayerController' target")); }
```

<a id="sym-1587111"></a>

## UWidgetBlueprintLibrary::SetInputMode_GameAndUIEx

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 109 · function

```
void UWidgetBlueprintLibrary::SetInputMode_GameAndUIEx(APlayerController * PlayerController,UWidget * InWidgetToFocus,EMouseLockMode InMouseLockMode,bool bHideCursorDuringCapture,const bool bFlushInput)
```

AST с фрагментами · строки 109–135

```
111 Если (PlayerController != nullptr)
113   Объявляет — FInputModeGameAndUI InputMode;
114   Вызывает InputMode.SetLockMouseToViewportBehavior(InMouseLockMode)
115   Вызывает InputMode.SetHideCursorDuringCapture(bHideCursorDuringCapture)
117   Если (InWidgetToFocus != nullptr)
119     Вызывает InputMode.SetWidgetToFocus(InWidgetToFocus->TakeWidget())
121   Вызывает PlayerController->SetInputMode(InputMode)
123   Если (bFlushInput)
125     Вызывает PlayerController->FlushPressedKeys()
128 Ветка препроцессора — #if WITH_EDITOR
129   Операция — else { FMessageLog("PIE").Error(LOCTEXT("UMG WidgetBlueprint Library: SetInputMode_GameAndUI", "SetInputMode_GameAndUI expects a valid player controller as 'PlayerController' target")); }
```

<a id="sym-1587112"></a>

## UWidgetBlueprintLibrary::SetInputMode_GameOnly

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 137 · function

```
void UWidgetBlueprintLibrary::SetInputMode_GameOnly(APlayerController * PlayerController,const bool bFlushInput)
```

AST с фрагментами · строки 137–155

```
139 Если (PlayerController != nullptr)
141   Объявляет — FInputModeGameOnly InputMode;
142   Вызывает PlayerController->SetInputMode(InputMode)
144   Если (bFlushInput)
146     Вызывает PlayerController->FlushPressedKeys()
149 Ветка препроцессора — #if WITH_EDITOR
150   Операция — else { FMessageLog("PIE").Error(LOCTEXT("UMG WidgetBlueprint Library: SetInputMode_GameOnly", "SetInputMode_GameOnly expects a valid player controller as 'PlayerController' target")); }
```

<a id="sym-1587113"></a>

## UWidgetBlueprintLibrary::SetFocusToGameViewport

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 157 · function

```
void UWidgetBlueprintLibrary::SetFocusToGameViewport()
```

AST · строки 157–160

```
159 Вызывает FSlateApplication::Get().SetAllUserFocusToGameViewport()
```

<a id="sym-1587114"></a>

## UWidgetBlueprintLibrary::DrawBox

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 162 · function

```
void UWidgetBlueprintLibrary::DrawBox(FPaintContext & Context,FVector2D Position,FVector2D Size,USlateBrushAsset * Brush,FLinearColor Tint)
```

AST · строки 162–176

```
164 Операция — Context.MaxLayer++
166 Если ( Brush )
168   Вызывает FSlateDrawElement::MakeBox( Context.OutDrawElements, Context.MaxLayer, Context.AllottedGeometry.ToPaintGeometry(Size, FSlateLayoutTransform(Position)), &Brush->Brush, ESlateDrawEffect::None, Tint)
```

<a id="sym-1587115"></a>

## UWidgetBlueprintLibrary::DrawSpline

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 178 · function

```
void UWidgetBlueprintLibrary::DrawSpline(FPaintContext & Context,FVector2D Start,FVector2D StartDir,FVector2D End,FVector2D EndDir,FLinearColor Tint,float Thickness)
```

AST · строки 178–193

```
180 Операция — Context.MaxLayer++
182 Вызывает FSlateDrawElement::MakeSpline( Context.OutDrawElements, Context.MaxLayer, Context.AllottedGeometry.ToPaintGeometry(), Start, StartDir, End, EndDir, Thickness, ESlateDrawEffect::None, Tint)
```

<a id="sym-1587116"></a>

## UWidgetBlueprintLibrary::DrawLine

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 195 · function

```
void UWidgetBlueprintLibrary::DrawLine(FPaintContext & Context,FVector2D PositionA,FVector2D PositionB,FLinearColor Tint,bool bAntiAlias,float Thickness)
```

AST · строки 195–215

```
197 Операция — Context.MaxLayer++
199 Объявляет — TArray<FVector2f> Points;
200 Вызывает Points.Add(UE::Slate::CastToVector2f(PositionA))
201 Вызывает Points.Add(UE::Slate::CastToVector2f(PositionB))
203 Если ((PositionA - PositionB).SquaredLength() > KINDA_SMALL_NUMBER)
205   Вызывает FSlateDrawElement::MakeLines( Context.OutDrawElements, Context.MaxLayer, Context.AllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::None, Tint, bAntiAlias, Thickness)
```

<a id="sym-1587117"></a>

## UWidgetBlueprintLibrary::DrawLines

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 217 · function

```
void UWidgetBlueprintLibrary::DrawLines(FPaintContext & Context,const TArray<FVector2D> & Points,FLinearColor Tint,bool bAntiAlias,float Thickness)
```

AST · строки 217–255

```
219 Если (Points.Num() < 2)
221   Завершает вызов без значения
225 Объявляет — TArray<FVector2f> ValidatedPoints;
226 Вызывает ValidatedPoints.Reserve(Points.Num())
227 Вызывает ValidatedPoints.Push(UE::Slate::CastToVector2f(Points[0]))
228 Объявляет — FVector2D LastPoint = Points[0];
229 Цикл — for (int32 Index = 1; Index < Points.Num(); Index++)
231   Объявляет — FVector2D CurrentPoint = Points[Index];
233   Если ((CurrentPoint - LastPoint).SquaredLength() > KINDA_SMALL_NUMBER)
235     Вызывает ValidatedPoints.Push(UE::Slate::CastToVector2f(Points[Index]))
236     Записывает в LastPoint значение CurrentPoint
239 Если (ValidatedPoints.Num() < 2)
241   Завершает вызов без значения
244 Операция — Context.MaxLayer++
246 Вызывает FSlateDrawElement::MakeLines( Context.OutDrawElements, Context.MaxLayer, Context.AllottedGeometry.ToPaintGeometry(), MoveTemp(ValidatedPoints), ESlateDrawEffect::None, Tint, bAntiAlias, Thickness)
```

<a id="sym-1587118"></a>

## UWidgetBlueprintLibrary::DrawText

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 257 · function

```
void UWidgetBlueprintLibrary::DrawText(FPaintContext & Context,const FString & InString,FVector2D Position,FLinearColor Tint)
```

AST · строки 257–272

```
259 Операция — Context.MaxLayer++
262 Объявляет — FSlateFontInfo FontInfo = FUMGCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText").Font;
264 Вызывает FSlateDrawElement::MakeText( Context.OutDrawElements, Context.MaxLayer, Context.AllottedGeometry.ToOffsetPaintGeometry(Position), InString, FontInfo, ESlateDrawEffect::None, Tint)
```

<a id="sym-1587119"></a>

## UWidgetBlueprintLibrary::DrawTextFormatted

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 274 · function

```
void UWidgetBlueprintLibrary::DrawTextFormatted(FPaintContext & Context,const FText & Text,FVector2D Position,UFont * Font,float FontSize,FName FontTypeFace,FLinearColor Tint)
```

AST · строки 274–292

```
276 Если ( Font )
278   Операция — Context.MaxLayer++
281   Объявляет — FSlateFontInfo FontInfo(Font, FontSize, FontTypeFace);
283   Вызывает FSlateDrawElement::MakeText( Context.OutDrawElements, Context.MaxLayer, Context.AllottedGeometry.ToOffsetPaintGeometry(Position), Text, FontInfo, ESlateDrawEffect::None, Tint)
```

<a id="sym-1587120"></a>

## UWidgetBlueprintLibrary::Handled

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 294 · function

```
FEventReply UWidgetBlueprintLibrary::Handled()
```

AST · строки 294–300

```
296 Объявляет — FEventReply Reply;
297 Записывает в Reply.NativeReply значение FReply::Handled()
299 Возвращает Reply
```

<a id="sym-1587121"></a>

## UWidgetBlueprintLibrary::Unhandled

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 302 · function

```
FEventReply UWidgetBlueprintLibrary::Unhandled()
```

AST · строки 302–308

```
304 Объявляет — FEventReply Reply;
305 Записывает в Reply.NativeReply значение FReply::Unhandled()
307 Возвращает Reply
```

<a id="sym-1587122"></a>

## UWidgetBlueprintLibrary::CaptureMouse

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 310 · function

```
FEventReply UWidgetBlueprintLibrary::CaptureMouse(FEventReply & Reply,UWidget * CapturingWidget)
```

AST · строки 310–322

```
312 Если ( CapturingWidget )
314   Объявляет — TSharedPtr<SWidget> CapturingSlateWidget = CapturingWidget->GetCachedWidget();
315   Если ( CapturingSlateWidget.IsValid() )
317     Записывает в Reply.NativeReply значение Reply.NativeReply.CaptureMouse(CapturingSlateWidget.ToSharedRef())
321 Возвращает Reply
```

<a id="sym-1587123"></a>

## UWidgetBlueprintLibrary::ReleaseMouseCapture

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 324 · function

```
FEventReply UWidgetBlueprintLibrary::ReleaseMouseCapture(FEventReply & Reply)
```

AST · строки 324–329

```
326 Записывает в Reply.NativeReply значение Reply.NativeReply.ReleaseMouseCapture()
328 Возвращает Reply
```

<a id="sym-1587124"></a>

## UWidgetBlueprintLibrary::LockMouse

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 331 · function

```
FEventReply UWidgetBlueprintLibrary::LockMouse(FEventReply & Reply,UWidget * CapturingWidget)
```

AST · строки 331–343

```
333 Если ( CapturingWidget )
335   Объявляет — TSharedPtr< SWidget > SlateWidget = CapturingWidget->GetCachedWidget();
336   Если ( SlateWidget.IsValid() )
338     Записывает в Reply.NativeReply значение Reply.NativeReply.LockMouseToWidget( SlateWidget.ToSharedRef() )
342 Возвращает Reply
```

<a id="sym-1587125"></a>

## UWidgetBlueprintLibrary::UnlockMouse

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 345 · function

```
FEventReply UWidgetBlueprintLibrary::UnlockMouse(FEventReply & Reply)
```

AST · строки 345–350

```
347 Записывает в Reply.NativeReply значение Reply.NativeReply.ReleaseMouseLock()
349 Возвращает Reply
```

<a id="sym-1587126"></a>

## UWidgetBlueprintLibrary::SetUserFocus

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 352 · function

```
FEventReply UWidgetBlueprintLibrary::SetUserFocus(FEventReply & Reply,UWidget * FocusWidget,bool bInAllUsers)
```

AST · строки 352–364

```
354 Если (FocusWidget)
356   Объявляет — TSharedPtr<SWidget> CapturingSlateWidget = FocusWidget->GetCachedWidget();
357   Если (CapturingSlateWidget.IsValid())
359     Записывает в Reply.NativeReply значение Reply.NativeReply.SetUserFocus(CapturingSlateWidget.ToSharedRef(), EFocusCause::SetDirectly, bInAllUsers)
363 Возвращает Reply
```

<a id="sym-1587127"></a>

## UWidgetBlueprintLibrary::CaptureJoystick

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 366 · function

```
FEventReply UWidgetBlueprintLibrary::CaptureJoystick(FEventReply & Reply,UWidget * CapturingWidget,bool bInAllJoysticks)
```

Возвращает результат SetUserFocus с аргументами Reply, CapturingWidget, bInAllJoysticks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает SetUserFocus(Reply, CapturingWidget, bInAllJoysticks)
```

<a id="sym-1587128"></a>

## UWidgetBlueprintLibrary::ClearUserFocus

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 371 · function

```
FEventReply UWidgetBlueprintLibrary::ClearUserFocus(FEventReply & Reply,bool bInAllUsers)
```

AST · строки 371–376

```
373 Записывает в Reply.NativeReply значение Reply.NativeReply.ClearUserFocus(bInAllUsers)
375 Возвращает Reply
```

<a id="sym-1587129"></a>

## UWidgetBlueprintLibrary::ReleaseJoystickCapture

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 378 · function

```
FEventReply UWidgetBlueprintLibrary::ReleaseJoystickCapture(FEventReply & Reply,bool bInAllJoysticks)
```

Возвращает результат ClearUserFocus с аргументами Reply, bInAllJoysticks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает ClearUserFocus(Reply, bInAllJoysticks)
```

<a id="sym-1587130"></a>

## UWidgetBlueprintLibrary::SetMousePosition

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 383 · function

```
FEventReply UWidgetBlueprintLibrary::SetMousePosition(FEventReply & Reply,FVector2D NewMousePosition)
```

AST · строки 383–389

```
385 Объявляет — FIntPoint NewPoint((int32)NewMousePosition.X, (int32)NewMousePosition.Y);
386 Записывает в Reply.NativeReply значение Reply.NativeReply.SetMousePos(NewPoint)
388 Возвращает Reply
```

<a id="sym-1587131"></a>

## UWidgetBlueprintLibrary::DetectDrag

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 391 · function

```
FEventReply UWidgetBlueprintLibrary::DetectDrag(FEventReply & Reply,UWidget * WidgetDetectingDrag,FKey DragKey)
```

AST · строки 391–403

```
393 Если ( WidgetDetectingDrag )
395   Объявляет — TSharedPtr<SWidget> SlateWidgetDetectingDrag = WidgetDetectingDrag->GetCachedWidget();
396   Если ( SlateWidgetDetectingDrag.IsValid() )
398     Записывает в Reply.NativeReply значение Reply.NativeReply.DetectDrag(SlateWidgetDetectingDrag.ToSharedRef(), DragKey)
402 Возвращает Reply
```

<a id="sym-1587132"></a>

## UWidgetBlueprintLibrary::DetectDragIfPressed

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 405 · function

```
FEventReply UWidgetBlueprintLibrary::DetectDragIfPressed(const FPointerEvent & PointerEvent,UWidget * WidgetDetectingDrag,FKey DragKey)
```

AST · строки 405–414

```
407 Если ( PointerEvent.GetEffectingButton() == DragKey || PointerEvent.IsTouchEvent() )
409   Объявляет — FEventReply Reply = UWidgetBlueprintLibrary::Handled();
410   Возвращает UWidgetBlueprintLibrary::DetectDrag(Reply, WidgetDetectingDrag, DragKey)
413 Возвращает UWidgetBlueprintLibrary::Unhandled()
```

<a id="sym-1587133"></a>

## UWidgetBlueprintLibrary::EndDragDrop

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 416 · function

```
FEventReply UWidgetBlueprintLibrary::EndDragDrop(FEventReply & Reply)
```

AST · строки 416–421

```
418 Записывает в Reply.NativeReply значение Reply.NativeReply.EndDragDrop()
420 Возвращает Reply
```

<a id="sym-1587134"></a>

## UWidgetBlueprintLibrary::IsDragDropping

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 423 · function

```
bool UWidgetBlueprintLibrary::IsDragDropping()
```

AST · строки 423–435

```
425 Если ( FSlateApplication::Get().IsDragDropping() )
427   Объявляет — TSharedPtr<FDragDropOperation> SlateDragOp = FSlateApplication::Get().GetDragDroppingContent();
428   Если ( SlateDragOp.IsValid() && SlateDragOp->IsOfType<FUMGDragDropOp>() )
430     Возвращает true
434 Возвращает false
```

<a id="sym-1587135"></a>

## UWidgetBlueprintLibrary::GetDragDroppingContent

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 437 · function

```
UDragDropOperation * UWidgetBlueprintLibrary::GetDragDroppingContent()
```

AST · строки 437–447

```
439 Объявляет — TSharedPtr<FDragDropOperation> SlateDragOp = FSlateApplication::Get().GetDragDroppingContent();
440 Если ( SlateDragOp.IsValid() && SlateDragOp->IsOfType<FUMGDragDropOp>() )
442   Объявляет — TSharedPtr<FUMGDragDropOp> UMGDragDropOp = StaticCastSharedPtr<FUMGDragDropOp>(SlateDragOp);
443   Возвращает UMGDragDropOp->GetOperation()
446 Возвращает nullptr
```

<a id="sym-1587136"></a>

## UWidgetBlueprintLibrary::CancelDragDrop

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 449 · function

```
void UWidgetBlueprintLibrary::CancelDragDrop()
```

AST · строки 449–452

```
451 Вызывает FSlateApplication::Get().CancelDragDrop()
```

<a id="sym-1587137"></a>

## UWidgetBlueprintLibrary::MakeBrushFromAsset

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 454 · function

```
FSlateBrush UWidgetBlueprintLibrary::MakeBrushFromAsset(USlateBrushAsset * BrushAsset)
```

AST · строки 454–462

```
456 Если ( BrushAsset )
458   Возвращает BrushAsset->Brush
461 Возвращает FSlateNoResource()
```

<a id="sym-1587138"></a>

## UWidgetBlueprintLibrary::MakeBrushFromTexture

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 464 · function

```
FSlateBrush UWidgetBlueprintLibrary::MakeBrushFromTexture(UTexture2D * Texture,int32 Width,int32 Height)
```

AST · строки 464–477

```
466 Если ( Texture )
468   Объявляет — FSlateBrush Brush;
469   Вызывает Brush.SetResourceObject(Texture)
470   Записывает в Width значение (Width > 0) ? Width : Texture->GetSizeX()
471   Записывает в Height значение (Height > 0) ? Height : Texture->GetSizeY()
472   Записывает в Brush.ImageSize значение FVector2D(Width, Height)
473   Возвращает Brush
476 Возвращает FSlateNoResource()
```

<a id="sym-1587139"></a>

## UWidgetBlueprintLibrary::MakeBrushFromMaterial

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 479 · function

```
FSlateBrush UWidgetBlueprintLibrary::MakeBrushFromMaterial(UMaterialInterface * Material,int32 Width,int32 Height)
```

AST · строки 479–491

```
481 Если ( Material )
483   Объявляет — FSlateBrush Brush;
484   Вызывает Brush.SetResourceObject(Material)
485   Записывает в Brush.ImageSize значение FVector2D(Width, Height)
487   Возвращает Brush
490 Возвращает FSlateNoResource()
```

<a id="sym-1587140"></a>

## UWidgetBlueprintLibrary::GetBrushResource

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 493 · function

```
UObject * UWidgetBlueprintLibrary::GetBrushResource(const FSlateBrush & Brush)
```

Возвращает результат Brush.GetResourceObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–496

```
495 Возвращает Brush.GetResourceObject()
```

<a id="sym-1587141"></a>

## UWidgetBlueprintLibrary::GetBrushResourceAsTexture2D

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 498 · function

```
UTexture2D * UWidgetBlueprintLibrary::GetBrushResourceAsTexture2D(const FSlateBrush & Brush)
```

AST · строки 498–501

```
500 Возвращает Cast<UTexture2D>(Brush.GetResourceObject())
```

<a id="sym-1587142"></a>

## UWidgetBlueprintLibrary::GetBrushResourceAsMaterial

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 503 · function

```
UMaterialInterface * UWidgetBlueprintLibrary::GetBrushResourceAsMaterial(const FSlateBrush & Brush)
```

AST · строки 503–506

```
505 Возвращает Cast<UMaterialInterface>(Brush.GetResourceObject())
```

<a id="sym-1587143"></a>

## UWidgetBlueprintLibrary::SetBrushResourceToTexture

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 508 · function

```
void UWidgetBlueprintLibrary::SetBrushResourceToTexture(FSlateBrush & Brush,UTexture2D * Texture)
```

Передаёт управление Brush.SetResourceObject с аргументами Texture. Сам вызов записан как отдельная инструкция.

AST · строки 508–511

```
510 Вызывает Brush.SetResourceObject(Texture)
```

<a id="sym-1587144"></a>

## UWidgetBlueprintLibrary::SetBrushResourceToMaterial

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 513 · function

```
void UWidgetBlueprintLibrary::SetBrushResourceToMaterial(FSlateBrush & Brush,UMaterialInterface * Material)
```

Передаёт управление Brush.SetResourceObject с аргументами Material. Сам вызов записан как отдельная инструкция.

AST · строки 513–516

```
515 Вызывает Brush.SetResourceObject(Material)
```

<a id="sym-1587145"></a>

## UWidgetBlueprintLibrary::NoResourceBrush

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 518 · function

```
FSlateBrush UWidgetBlueprintLibrary::NoResourceBrush()
```

Возвращает результат FSlateNoResource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает FSlateNoResource()
```

<a id="sym-1587146"></a>

## UWidgetBlueprintLibrary::GetDynamicMaterial

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 523 · function

```
UMaterialInstanceDynamic * UWidgetBlueprintLibrary::GetDynamicMaterial(FSlateBrush & Brush)
```

AST · строки 523–544

```
525 Объявляет — UObject* Resource = Brush.GetResourceObject();
528 Если ( UMaterialInstanceDynamic* DynamicMaterial = Cast<UMaterialInstanceDynamic>(Resource) )
530   Возвращает DynamicMaterial
533 Иначе
533   Если ( UMaterialInterface* Material = Cast<UMaterialInterface>(Resource) )
535     Записывает в DynamicMaterial значение UMaterialInstanceDynamic::Create(Material, nullptr)
536     Вызывает Brush.SetResourceObject(DynamicMaterial)
538     Возвращает DynamicMaterial
543 Возвращает nullptr
```

<a id="sym-1587147"></a>

## UWidgetBlueprintLibrary::DismissAllMenus

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 546 · function

```
void UWidgetBlueprintLibrary::DismissAllMenus()
```

AST · строки 546–549

```
548 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1587148"></a>

## UWidgetBlueprintLibrary::GetAllWidgetsOfClass

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 551 · function

```
void UWidgetBlueprintLibrary::GetAllWidgetsOfClass(const UObject * WorldContextObject,TArray<UUserWidget * > & FoundWidgets,TSubclassOf<UUserWidget> WidgetClass,bool TopLevelOnly)
```

AST · строки 551–589

```
554 Вызывает FoundWidgets.Empty()
556 Если ( !WidgetClass || !WorldContextObject )
558   Завершает вызов без значения
561 Объявляет — const UWorld* const World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
562 Если ( !World )
564   Завершает вызов без значения
567 Цикл — for ( TObjectIterator<UUserWidget> Itr; Itr; ++Itr )
569   Объявляет — UUserWidget* LiveWidget = *Itr;
572   Если (LiveWidget->GetWorld() != World || !LiveWidget->GetClass()->IsChildOf(WidgetClass))
574     Переходит к следующей итерации — continue;
577   Если ( TopLevelOnly )
579     Если ( LiveWidget->IsInViewport() )
581       Вызывает FoundWidgets.Add(LiveWidget)
584   Иначе
586     Вызывает FoundWidgets.Add(LiveWidget)
```

<a id="sym-1587149"></a>

## UWidgetBlueprintLibrary::GetAllWidgetsWithInterface

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 591 · function

```
void UWidgetBlueprintLibrary::GetAllWidgetsWithInterface(const UObject * WorldContextObject,TArray<UUserWidget * > & FoundWidgets,TSubclassOf<UInterface> Interface,bool TopLevelOnly)
```

AST · строки 591–629

```
594 Вызывает FoundWidgets.Empty()
596 Если (!Interface || !WorldContextObject)
598   Завершает вызов без значения
601 Объявляет — const UWorld* const World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
602 Если (!World)
604   Завершает вызов без значения
607 Цикл — for (TObjectIterator<UUserWidget> Itr; Itr; ++Itr)
609   Объявляет — UUserWidget* LiveWidget = *Itr;
612   Если (LiveWidget->GetWorld() != World || !LiveWidget->GetClass()->ImplementsInterface(Interface))
614     Переходит к следующей итерации — continue;
617   Если (TopLevelOnly)
619     Если (LiveWidget->IsInViewport())
621       Вызывает FoundWidgets.Add(LiveWidget)
624   Иначе
626     Вызывает FoundWidgets.Add(LiveWidget)
```

<a id="sym-1587150"></a>

## UWidgetBlueprintLibrary::GetInputEventFromKeyEvent

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 631 · function

```
FInputEvent UWidgetBlueprintLibrary::GetInputEventFromKeyEvent(const FKeyEvent & Event)
```

AST · строки 631–634

```
633 Возвращает Event
```

<a id="sym-1587151"></a>

## UWidgetBlueprintLibrary::GetKeyEventFromAnalogInputEvent

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 636 · function

```
FKeyEvent UWidgetBlueprintLibrary::GetKeyEventFromAnalogInputEvent(const FAnalogInputEvent & Event)
```

AST · строки 636–639

```
638 Возвращает Event
```

<a id="sym-1587152"></a>

## UWidgetBlueprintLibrary::GetInputEventFromCharacterEvent

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 641 · function

```
FInputEvent UWidgetBlueprintLibrary::GetInputEventFromCharacterEvent(const FCharacterEvent & Event)
```

AST · строки 641–644

```
643 Возвращает Event
```

<a id="sym-1587153"></a>

## UWidgetBlueprintLibrary::GetInputEventFromPointerEvent

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 646 · function

```
FInputEvent UWidgetBlueprintLibrary::GetInputEventFromPointerEvent(const FPointerEvent & Event)
```

AST · строки 646–649

```
648 Возвращает Event
```

<a id="sym-1587154"></a>

## UWidgetBlueprintLibrary::GetInputEventFromNavigationEvent

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 651 · function

```
FInputEvent UWidgetBlueprintLibrary::GetInputEventFromNavigationEvent(const FNavigationEvent & Event)
```

AST · строки 651–654

```
653 Возвращает Event
```

<a id="sym-1587155"></a>

## UWidgetBlueprintLibrary::GetSafeZonePadding

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 656 · function

```
void UWidgetBlueprintLibrary::GetSafeZonePadding(const UObject * WorldContextObject,FVector4 & SafePadding,FVector2D & SafePaddingScale,FVector4 & SpillOverPadding)
```

AST · строки 656–669

```
658 Объявляет — FVector2D ViewportSize = UWidgetLayoutLibrary::GetViewportSize(WorldContextObject);
660 Объявляет — FMargin PaddingSize;
661 Вызывает FSlateApplication::Get().GetSafeZoneSize(PaddingSize, ViewportSize)
662 Записывает в SafePadding.X значение PaddingSize.Left
663 Записывает в SafePadding.Y значение PaddingSize.Top
664 Записывает в SafePadding.Z значение PaddingSize.Right
665 Записывает в SafePadding.W значение PaddingSize.Bottom
666 Объявляет — FVector2D padding(FMath::Max(SafePadding.Z, SafePadding.X), FMath::Max(SafePadding.W, SafePadding.Y));
667 Записывает в SafePaddingScale значение padding / ViewportSize
668 Записывает в SpillOverPadding значение SafePadding
```

<a id="sym-1587156"></a>

## UWidgetBlueprintLibrary::SetColorVisionDeficiencyType

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 671 · function

```
void UWidgetBlueprintLibrary::SetColorVisionDeficiencyType(EColorVisionDeficiency Type,float Severity,bool CorrectDeficiency,bool ShowCorrectionWithDeficiency)
```

AST · строки 671–675

```
673 Объявляет — int32 AdjustedSeverity = FMath::TruncToInt32(FMath::Clamp(Severity, 0.f, 1.f) * 10);
674 Вызывает FSlateApplicationBase::Get().GetRenderer()->SetColorVisionDeficiencyType(Type, AdjustedSeverity, CorrectDeficiency, ShowCorrectionWithDeficiency)
```

<a id="sym-1587157"></a>

## UWidgetBlueprintLibrary::SetHardwareCursor

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 678 · function

```
bool UWidgetBlueprintLibrary::SetHardwareCursor(const UObject * WorldContextObject,EMouseCursor::Type CursorShape,FName CursorName,FVector2D HotSpot)
```

AST · строки 678–690

```
680 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
681 Если ( World && World->IsGameWorld() )
683   Если ( UGameViewportClient* ViewportClient = World->GetGameViewport() )
685     Возвращает ViewportClient->SetHardwareCursor(CursorShape, CursorName, HotSpot)
689 Возвращает false
```

<a id="sym-1587158"></a>

## UWidgetBlueprintLibrary::SetWindowTitleBarState

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 692 · function

```
void UWidgetBlueprintLibrary::SetWindowTitleBarState(UWidget * TitleBarContent,EWindowTitleBarMode Mode,bool bTitleBarDragEnabled,bool bWindowButtonsVisible,bool bTitleBarVisible)
```

AST · строки 692–703

```
694 Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
695 Если (GameEngine != nullptr && GameEngine->GameViewport)
697   Объявляет — TSharedPtr<IGameLayerManager> LayerManager = GameEngine->GameViewport->GetGameLayerManager();
698   Если (LayerManager.IsValid())
700     Вызывает LayerManager->SetWindowTitleBarState(TitleBarContent ? TitleBarContent->GetCachedWidget() : nullptr, Mode, bTitleBarDragEnabled, bWindowButtonsVisible, bTitleBarVisible)
```

<a id="sym-1587159"></a>

## UWidgetBlueprintLibrary::RestorePreviousWindowTitleBarState

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 705 · function

```
void UWidgetBlueprintLibrary::RestorePreviousWindowTitleBarState()
```

AST · строки 705–716

```
707 Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
708 Если (GameEngine != nullptr && GameEngine->GameViewport)
710   Объявляет — TSharedPtr<IGameLayerManager> LayerManager = GameEngine->GameViewport->GetGameLayerManager();
711   Если (LayerManager.IsValid())
713     Вызывает LayerManager->RestorePreviousWindowTitleBarState()
```

<a id="sym-1587160"></a>

## OnGameWindowCloseButtonClickedSimpleDelegate

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 720 · function

```
void OnGameWindowCloseButtonClickedSimpleDelegate()
```

AST · строки 720–735

```
722 Если (OnGameWindowCloseButtonClicked.IsBound())
724   Вызывает OnGameWindowCloseButtonClicked.Execute()
726 Иначе
728   Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
729   Объявляет — TSharedPtr<SWindow> GameViewportWindow = GameEngine->GameViewportWindow.Pin();
730   Если (GameViewportWindow.IsValid())
732     Вызывает GameViewportWindow->RequestDestroyWindow()
```

<a id="sym-1587161"></a>

## UWidgetBlueprintLibrary::SetWindowTitleBarOnCloseClickedDelegate

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 737 · function

```
void UWidgetBlueprintLibrary::SetWindowTitleBarOnCloseClickedDelegate(UWidgetBlueprintLibrary::FOnGameWindowCloseButtonClickedDelegate Delegate)
```

AST · строки 737–741

```
739 Записывает в OnGameWindowCloseButtonClicked значение Delegate
740 Вызывает SWindowTitleBarArea::SetOnCloseButtonClickedDelegate(FSimpleDelegate::CreateStatic(&OnGameWindowCloseButtonClickedSimpleDelegate))
```

<a id="sym-1587162"></a>

## UWidgetBlueprintLibrary::SetWindowTitleBarCloseButtonActive

Source/Runtime/UMG/Private/WidgetBlueprintLibrary.cpp, строка 743 · function

```
void UWidgetBlueprintLibrary::SetWindowTitleBarCloseButtonActive(bool bActive)
```

Передаёт управление SWindowTitleBarArea::SetIsCloseButtonActive с аргументами bActive. Сам вызов записан как отдельная инструкция.

AST · строки 743–746

```
745 Вызывает SWindowTitleBarArea::SetIsCloseButtonActive(bActive)
```

<a id="sym-1587163"></a>

## FWidgetChild::FWidgetChild

Source/Runtime/UMG/Private/WidgetChild.cpp, строка 11 · function

```
FWidgetChild::FWidgetChild()
```

AST · строки 11–12

```
12 Пустое тело функции.
```

<a id="sym-1587164"></a>

## FWidgetChild::FWidgetChild

Source/Runtime/UMG/Private/WidgetChild.cpp, строка 14 · function

```
FWidgetChild::FWidgetChild(const class UUserWidget * Outer,FName InWidgetName)
```

AST · строки 14–21

```
15 Инициализирует — :WidgetName(InWidgetName)
17 Если (!WidgetName.IsNone() && Outer && Outer->WidgetTree)
19   Записывает в WidgetPtr значение Outer->WidgetTree->FindWidget(WidgetName)
```

<a id="sym-1587165"></a>

## FWidgetChild::Resolve

Source/Runtime/UMG/Private/WidgetChild.cpp, строка 23 · function

```
UWidget * FWidgetChild::Resolve(const UWidgetTree * WidgetTree)
```

AST · строки 23–35

```
25 Если (!WidgetName.IsNone() && WidgetTree)
27   Записывает в WidgetPtr значение WidgetTree->FindWidget(WidgetName)
29 Иначе
31   Записывает в WidgetPtr значение nullptr
34 Возвращает WidgetPtr.Get()
```

<a id="sym-1587166"></a>

## UWidgetLayoutLibrary::UWidgetLayoutLibrary

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 44 · function

```
UWidgetLayoutLibrary::UWidgetLayoutLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 44–47

```
45 Инициализирует — : Super(ObjectInitializer)
46 Пустое тело функции.
```

<a id="sym-1587167"></a>

## UWidgetLayoutLibrary::ProjectWorldLocationToWidgetPosition

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 49 · function

```
bool UWidgetLayoutLibrary::ProjectWorldLocationToWidgetPosition(const APlayerController * PlayerController,FVector WorldLocation,FVector2D & ViewportPosition,bool bPlayerViewportRelative)
```

AST · строки 49–55

```
51 Объявляет — FVector ScreenPosition3D;
52 Объявляет — const bool bSuccess = ProjectWorldLocationToWidgetPositionWithDistance(PlayerController, WorldLocation, ScreenPosition3D, bPlayerViewportRelative);
53 Записывает в ViewportPosition значение FVector2D(ScreenPosition3D.X, ScreenPosition3D.Y)
54 Возвращает bSuccess
```

<a id="sym-1587168"></a>

## UWidgetLayoutLibrary::ProjectWorldLocationToWidgetPositionWithDistance

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 57 · function

```
bool UWidgetLayoutLibrary::ProjectWorldLocationToWidgetPositionWithDistance(const APlayerController * PlayerController,FVector WorldLocation,FVector & ViewportPosition,bool bPlayerViewportRelative)
```

AST · строки 57–85

```
59 Если ( PlayerController )
61   Объявляет — FVector PixelLocation;
62   Объявляет — const bool bProjected = PlayerController->ProjectWorldLocationToScreenWithDistance(WorldLocation, PixelLocation, bPlayerViewportRelative);
64   Если ( bProjected )
70     Объявляет — FVector2D ScreenPosition(FMath::RoundToDouble(PixelLocation.X), FMath::RoundToDouble(PixelLocation.Y));
72     Объявляет — FVector2D ViewportPosition2D;
73     Вызывает USlateBlueprintLibrary::ScreenToViewport(PlayerController, ScreenPosition, ViewportPosition2D)
74     Записывает в ViewportPosition.X значение ViewportPosition2D.X
75     Записывает в ViewportPosition.Y значение ViewportPosition2D.Y
76     Записывает в ViewportPosition.Z значение PixelLocation.Z
78     Возвращает true
82 Записывает в ViewportPosition значение FVector::ZeroVector
84 Возвращает false
```

<a id="sym-1587169"></a>

## UWidgetLayoutLibrary::GetViewportScale

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 87 · function

```
float UWidgetLayoutLibrary::GetViewportScale(const UObject * WorldContextObject)
```

AST · строки 87–110

```
89 Объявляет — static TFrameValue<float> ViewportScaleCache;
91 Если ( !ViewportScaleCache.IsSet() || WITH_EDITOR )
93   Объявляет — float ViewportScale = 1.0f;
95   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
96   Если ( World && World->IsGameWorld() )
98     Если ( UGameViewportClient* ViewportClient = World->GetGameViewport() )
100       Объявляет — FVector2D ViewportSize;
101       Вызывает ViewportClient->GetViewportSize(ViewportSize)
102       Записывает в ViewportScale значение GetDefault<UUserInterfaceSettings>()->GetDPIScaleBasedOnSize(FIntPoint(FMath::TruncToInt32(ViewportSize.X), FMath::TruncToInt32(ViewportSize.Y)))
106   Записывает в ViewportScaleCache значение ViewportScale
109 Возвращает ViewportScaleCache.GetValue()
```

<a id="sym-1587170"></a>

## UWidgetLayoutLibrary::GetViewportScale

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 112 · function

```
float UWidgetLayoutLibrary::GetViewportScale(const UGameViewportClient * ViewportClient)
```

AST · строки 112–127

```
114 Объявляет — FVector2D ViewportSize;
115 Вызывает ViewportClient->GetViewportSize(ViewportSize)
117 Объявляет — float UserResolutionScale = GetDefault<UUserInterfaceSettings>()->GetDPIScaleBasedOnSize(FIntPoint(FMath::TruncToInt32(ViewportSize.X), FMath::TruncToInt32(ViewportSize.Y)));
126 Возвращает UserResolutionScale
```

<a id="sym-1587171"></a>

## UWidgetLayoutLibrary::GetMousePositionOnPlatform

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 129 · function

```
FVector2D UWidgetLayoutLibrary::GetMousePositionOnPlatform()
```

AST · строки 129–137

```
131 Если ( FSlateApplication::IsInitialized() )
133   Возвращает FSlateApplication::Get().GetCursorPos()
136 Возвращает FVector2D(0, 0)
```

<a id="sym-1587172"></a>

## UWidgetLayoutLibrary::GetMousePositionOnViewport

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 139 · function

```
FVector2D UWidgetLayoutLibrary::GetMousePositionOnViewport(const UObject * WorldContextObject)
```

AST · строки 139–149

```
141 Если ( FSlateApplication::IsInitialized() )
143   Объявляет — FVector2D MousePosition = FSlateApplication::Get().GetCursorPos();
144   Объявляет — FGeometry ViewportGeometry = GetViewportWidgetGeometry(WorldContextObject);
145   Возвращает ViewportGeometry.AbsoluteToLocal(MousePosition)
148 Возвращает FVector2D(0, 0)
```

<a id="sym-1587173"></a>

## UWidgetLayoutLibrary::GetMousePositionScaledByDPI

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 151 · function

```
bool UWidgetLayoutLibrary::GetMousePositionScaledByDPI(const APlayerController * Player,float & LocationX,float & LocationY)
```

AST · строки 151–163

```
153 Если ( Player && Player->GetMousePosition(LocationX, LocationY) )
155   Объявляет — float Scale = UWidgetLayoutLibrary::GetViewportScale(Player);
156   Записывает в LocationX значение LocationX / Scale
157   Записывает в LocationY значение LocationY / Scale
159   Возвращает true
162 Возвращает false
```

<a id="sym-1587174"></a>

## UWidgetLayoutLibrary::GetMousePositionScaledByDPI

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 164 · function

```
bool UWidgetLayoutLibrary::GetMousePositionScaledByDPI(const APlayerController * Player,double & LocationX,double & LocationY)
```

AST · строки 164–173

```
166 Объявляет — float X = (float)LocationX, Y = (float)LocationY;
167 Если (GetMousePositionScaledByDPI(Player, X, Y))
169   Записывает в LocationX значение X
169   Записывает в LocationY значение Y
170   Возвращает true
172 Возвращает false
```

<a id="sym-1587175"></a>

## UWidgetLayoutLibrary::GetViewportSize

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 175 · function

```
FVector2D UWidgetLayoutLibrary::GetViewportSize(const UObject * WorldContextObject)
```

AST · строки 175–196

```
177 Объявляет — static TFrameValue<FVector2D> ViewportSizeCache;
179 Если ( !ViewportSizeCache.IsSet() || WITH_EDITOR )
181   Объявляет — FVector2D ViewportSize(1, 1);
183   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
184   Если ( World && World->IsGameWorld() )
186     Если ( UGameViewportClient* ViewportClient = World->GetGameViewport() )
188       Вызывает ViewportClient->GetViewportSize(ViewportSize)
192   Записывает в ViewportSizeCache значение ViewportSize
195 Возвращает ViewportSizeCache.GetValue()
```

<a id="sym-1587176"></a>

## UWidgetLayoutLibrary::GetViewportWidgetGeometry

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 198 · function

```
FGeometry UWidgetLayoutLibrary::GetViewportWidgetGeometry(const UObject * WorldContextObject)
```

AST · строки 198–214

```
200 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
201 Если ( World && World->IsGameWorld() )
203   Если ( UGameViewportClient* ViewportClient = World->GetGameViewport() )
205     Объявляет — TSharedPtr<IGameLayerManager> LayerManager = ViewportClient->GetGameLayerManager();
206     Если ( LayerManager.IsValid() )
208       Возвращает LayerManager->GetViewportWidgetHostGeometry()
213 Возвращает FGeometry()
```

<a id="sym-1587177"></a>

## UWidgetLayoutLibrary::GetPlayerScreenWidgetGeometry

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 216 · function

```
FGeometry UWidgetLayoutLibrary::GetPlayerScreenWidgetGeometry(APlayerController * PlayerController)
```

AST · строки 216–232

```
218 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(PlayerController, EGetWorldErrorMode::LogAndReturnNull);
219 Если ( World && World->IsGameWorld() )
221   Если ( UGameViewportClient* ViewportClient = World->GetGameViewport() )
223     Объявляет — TSharedPtr<IGameLayerManager> LayerManager = ViewportClient->GetGameLayerManager();
224     Если ( LayerManager.IsValid() )
226       Возвращает LayerManager->GetPlayerWidgetHostGeometry(PlayerController->GetLocalPlayer())
231 Возвращает FGeometry()
```

<a id="sym-1587178"></a>

## UWidgetLayoutLibrary::SlotAsBorderSlot

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 234 · function

```
UBorderSlot * UWidgetLayoutLibrary::SlotAsBorderSlot(UWidget * Widget)
```

AST · строки 234–242

```
236 Если (Widget)
238   Возвращает Cast<UBorderSlot>(Widget->Slot)
241 Возвращает nullptr
```

<a id="sym-1587179"></a>

## UWidgetLayoutLibrary::SlotAsCanvasSlot

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 244 · function

```
UCanvasPanelSlot * UWidgetLayoutLibrary::SlotAsCanvasSlot(UWidget * Widget)
```

AST · строки 244–252

```
246 Если (Widget)
248   Возвращает Cast<UCanvasPanelSlot>(Widget->Slot)
251 Возвращает nullptr
```

<a id="sym-1587180"></a>

## UWidgetLayoutLibrary::SlotAsGridSlot

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 254 · function

```
UGridSlot * UWidgetLayoutLibrary::SlotAsGridSlot(UWidget * Widget)
```

AST · строки 254–262

```
256 Если (Widget)
258   Возвращает Cast<UGridSlot>(Widget->Slot)
261 Возвращает nullptr
```

<a id="sym-1587181"></a>

## UWidgetLayoutLibrary::SlotAsHorizontalBoxSlot

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 264 · function

```
UHorizontalBoxSlot * UWidgetLayoutLibrary::SlotAsHorizontalBoxSlot(UWidget * Widget)
```

AST · строки 264–272

```
266 Если (Widget)
268   Возвращает Cast<UHorizontalBoxSlot>(Widget->Slot)
271 Возвращает nullptr
```

<a id="sym-1587182"></a>

## UWidgetLayoutLibrary::SlotAsOverlaySlot

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 274 · function

```
UOverlaySlot * UWidgetLayoutLibrary::SlotAsOverlaySlot(UWidget * Widget)
```

AST · строки 274–282

```
276 Если (Widget)
278   Возвращает Cast<UOverlaySlot>(Widget->Slot)
281 Возвращает nullptr
```

<a id="sym-1587183"></a>

## UWidgetLayoutLibrary::SlotAsUniformGridSlot

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 284 · function

```
UUniformGridSlot * UWidgetLayoutLibrary::SlotAsUniformGridSlot(UWidget * Widget)
```

AST · строки 284–292

```
286 Если (Widget)
288   Возвращает Cast<UUniformGridSlot>(Widget->Slot)
291 Возвращает nullptr
```

<a id="sym-1587184"></a>

## UWidgetLayoutLibrary::SlotAsVerticalBoxSlot

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 294 · function

```
UVerticalBoxSlot * UWidgetLayoutLibrary::SlotAsVerticalBoxSlot(UWidget * Widget)
```

AST · строки 294–302

```
296 Если (Widget)
298   Возвращает Cast<UVerticalBoxSlot>(Widget->Slot)
301 Возвращает nullptr
```

<a id="sym-1587185"></a>

## UWidgetLayoutLibrary::SlotAsScrollBoxSlot

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 304 · function

```
UScrollBoxSlot * UWidgetLayoutLibrary::SlotAsScrollBoxSlot(UWidget * Widget)
```

AST · строки 304–312

```
306 Если (Widget)
308   Возвращает Cast<UScrollBoxSlot>(Widget->Slot)
311 Возвращает nullptr
```

<a id="sym-1587186"></a>

## UWidgetLayoutLibrary::SlotAsSafeBoxSlot

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 314 · function

```
USafeZoneSlot * UWidgetLayoutLibrary::SlotAsSafeBoxSlot(UWidget * Widget)
```

AST · строки 314–322

```
316 Если (Widget)
318   Возвращает Cast<USafeZoneSlot>(Widget->Slot)
321 Возвращает nullptr
```

<a id="sym-1587187"></a>

## UWidgetLayoutLibrary::SlotAsScaleBoxSlot

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 324 · function

```
UScaleBoxSlot * UWidgetLayoutLibrary::SlotAsScaleBoxSlot(UWidget * Widget)
```

AST · строки 324–332

```
326 Если (Widget)
328   Возвращает Cast<UScaleBoxSlot>(Widget->Slot)
331 Возвращает nullptr
```

<a id="sym-1587188"></a>

## UWidgetLayoutLibrary::SlotAsSizeBoxSlot

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 334 · function

```
USizeBoxSlot * UWidgetLayoutLibrary::SlotAsSizeBoxSlot(UWidget * Widget)
```

AST · строки 334–342

```
336 Если (Widget)
338   Возвращает Cast<USizeBoxSlot>(Widget->Slot)
341 Возвращает nullptr
```

<a id="sym-1587189"></a>

## UWidgetLayoutLibrary::SlotAsStackBoxSlot

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 344 · function

```
UStackBoxSlot * UWidgetLayoutLibrary::SlotAsStackBoxSlot(UWidget * Widget)
```

AST · строки 344–352

```
346 Если (Widget)
348   Возвращает Cast<UStackBoxSlot>(Widget->Slot)
351 Возвращает nullptr
```

<a id="sym-1587190"></a>

## UWidgetLayoutLibrary::SlotAsWrapBoxSlot

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 354 · function

```
UWrapBoxSlot * UWidgetLayoutLibrary::SlotAsWrapBoxSlot(UWidget * Widget)
```

AST · строки 354–362

```
356 Если (Widget)
358   Возвращает Cast<UWrapBoxSlot>(Widget->Slot)
361 Возвращает nullptr
```

<a id="sym-1587191"></a>

## UWidgetLayoutLibrary::SlotAsWidgetSwitcherSlot

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 364 · function

```
UWidgetSwitcherSlot * UWidgetLayoutLibrary::SlotAsWidgetSwitcherSlot(UWidget * Widget)
```

AST · строки 364–372

```
366 Если (Widget)
368   Возвращает Cast<UWidgetSwitcherSlot>(Widget->Slot)
371 Возвращает nullptr
```

<a id="sym-1587192"></a>

## UWidgetLayoutLibrary::RemoveAllWidgets

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 374 · function

```
void UWidgetLayoutLibrary::RemoveAllWidgets(const UObject * WorldContextObject)
```

AST · строки 374–384

```
376 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
377 Если ( World && World->IsGameWorld() )
379   Если ( UGameViewportClient* ViewportClient = World->GetGameViewport() )
381     Вызывает ViewportClient->RemoveAllViewportWidgets()
```

<a id="sym-1587193"></a>

## UWidgetLayoutLibrary::GetDesignTimeInfo

Source/Runtime/UMG/Private/WidgetLayoutLibrary.cpp, строка 386 · function

```
FWidgetDesignTimeInfo UWidgetLayoutLibrary::GetDesignTimeInfo(const UWidget * Widget)
```

AST · строки 386–411

```
388 Объявляет — FWidgetDesignTimeInfo Info;
391 Если (!Widget || !Widget->IsDesignTime())
393   Вызывает UE_LOGF(LogUMG, Error, "GetDesignTimeInfo() called outside of a design-time preview. This function should only be called from PreConstruct in the UMG Designer.")
394   Возвращает Info
397 Ветка препроцессора — #if WITH_EDITOR
398   Объявляет — int32 PreviewWidth = 0;
399   Объявляет — int32 PreviewHeight = 0;
401   Объявляет — const FString ConfigSection = TEXT("UMGEditor.Designer");
403   Вызывает GConfig->GetInt(*ConfigSection, TEXT("PreviewWidth"), PreviewWidth, GEditorPerProjectIni)
404   Вызывает GConfig->GetInt(*ConfigSection, TEXT("PreviewHeight"), PreviewHeight, GEditorPerProjectIni)
406   Записывает в Info.PreviewSize значение FVector2D(static_cast<double>(PreviewWidth), static_cast<double>(PreviewHeight))
407   Записывает в Info.bIsPortrait значение PreviewHeight > PreviewWidth
410 Возвращает Info
```

<a id="sym-1587194"></a>

## UWidgetTree::UWidgetTree

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 16 · function

```
UWidgetTree::UWidgetTree(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-1587195"></a>

## UWidgetTree::IsCapturingAsRootObjectForTransaction

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 22 · function

```
bool UWidgetTree::IsCapturingAsRootObjectForTransaction() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–26

```
25 Возвращает true
```

<a id="sym-1587196"></a>

## UWidgetTree::GetWorld

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 29 · function

```
UWorld * UWidgetTree::GetWorld() const
```

AST · строки 29–38

```
32 Если ( UUserWidget* OwningWidget = Cast<UUserWidget>(GetOuter()) )
34   Возвращает OwningWidget->GetWorld()
37 Возвращает nullptr
```

<a id="sym-1587197"></a>

## UWidgetTree::FindWidget

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 40 · function

```
UWidget * UWidgetTree::FindWidget(const FName & Name) const
```

AST · строки 40–54

```
42 Объявляет — UWidget* FoundWidget = nullptr;
44 Вызывает ForEachWidgetUntil([&FoundWidget, &Name] (UWidget* Widget) { if ( Widget->GetFName() == Name ) { FoundWidget = Widget; return false; } return true; })
53 Возвращает FoundWidget
```

<a id="sym-1587198"></a>

## UWidgetTree::FindWidget::__anon25aa045f0102

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 44 · function

```
UWidgetTree::FindWidget::__anon25aa045f0102(UWidget* Widget)
```

Лямбда AST · строки 44–51

```
44 Захват лямбды — [&FoundWidget, &Name]
45 Если ( Widget->GetFName() == Name )
47   Записывает в FoundWidget значение Widget
48   Возвращает false
50 Возвращает true
```

<a id="sym-1587199"></a>

## UWidgetTree::FindWidget

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 56 · function

```
UWidget * UWidgetTree::FindWidget(TSharedRef<SWidget> InWidget) const
```

AST · строки 56–70

```
58 Объявляет — UWidget* FoundWidget = nullptr;
60 Вызывает ForEachWidgetUntil([&FoundWidget, &InWidget] (UWidget* Widget) { if ( Widget->GetCachedWrappedWidget() == InWidget ) { FoundWidget = Widget; return false; } return true; })
69 Возвращает FoundWidget
```

<a id="sym-1587200"></a>

## UWidgetTree::FindWidget::__anon25aa045f0202

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 60 · function

```
UWidgetTree::FindWidget::__anon25aa045f0202(UWidget* Widget)
```

Лямбда AST · строки 60–67

```
60 Захват лямбды — [&FoundWidget, &InWidget]
61 Если ( Widget->GetCachedWrappedWidget() == InWidget )
63   Записывает в FoundWidget значение Widget
64   Возвращает false
66 Возвращает true
```

<a id="sym-1587201"></a>

## UWidgetTree::FindWidgetParent

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 72 · function

```
UPanelWidget * UWidgetTree::FindWidgetParent(UWidget * Widget,int32 & OutChildIndex)
```

AST · строки 72–85

```
74 Объявляет — UPanelWidget* Parent = Widget->GetParent();
75 Если ( Parent != nullptr )
77   Записывает в OutChildIndex значение Parent->GetChildIndex(Widget)
79 Иначе
81   Записывает в OutChildIndex значение 0
84 Возвращает Parent
```

<a id="sym-1587202"></a>

## UWidgetTree::FindWidgetChild

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 87 · function

```
UWidget * UWidgetTree::FindWidgetChild(UPanelWidget * ParentWidget,FName ChildWidgetName,int32 & OutChildIndex)
```

AST · строки 87–121

```
89 Записывает в OutChildIndex значение INDEX_NONE
90 Объявляет — UWidget* FoundChild = nullptr;
92 Если (ParentWidget)
94   Объявляет — const auto CheckWidgetFunc = [&FoundChild, ChildWidgetName](UWidget* Widget) { if (!FoundChild && Widget->GetFName() == ChildWidgetName) { FoundChild = Widget; } };
103   Цикл — for (int32 ChildIdx = 0; ChildIdx < ParentWidget->GetChildrenCount(); ++ChildIdx)
105     Вызывает CheckWidgetFunc(ParentWidget->GetChildAt(ChildIdx))
107     Если (!FoundChild)
109       Вызывает ForWidgetAndChildren(ParentWidget->GetChildAt(ChildIdx), CheckWidgetFunc)
112     Если (FoundChild)
114       Записывает в OutChildIndex значение ChildIdx
115       Выходит из ближайшего цикла или switch — break;
120 Возвращает FoundChild
```

<a id="sym-1587203"></a>

## UWidgetTree::FindWidgetChild::__anon25aa045f0302

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 95 · function

```
UWidgetTree::FindWidgetChild::__anon25aa045f0302(UWidget* Widget)
```

Лямбда AST · строки 95–100

```
94 Захват лямбды — [&FoundChild, ChildWidgetName]
96 Если (!FoundChild && Widget->GetFName() == ChildWidgetName)
98   Записывает в FoundChild значение Widget
```

<a id="sym-1587204"></a>

## UWidgetTree::FindChildIndex

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 123 · function

```
int32 UWidgetTree::FindChildIndex(const UPanelWidget * ParentWidget,const UWidget * ChildWidget)
```

AST · строки 123–138

```
125 Объявляет — const UWidget* CurrentWidget = ChildWidget;
126 Цикл с условием — while (CurrentWidget)
128   Объявляет — const UPanelWidget* NextParent = CurrentWidget->Slot ? CurrentWidget->Slot->Parent : nullptr;
129   Если (NextParent && NextParent == ParentWidget)
131     Возвращает NextParent->GetChildIndex(CurrentWidget)
134   Записывает в CurrentWidget значение NextParent
137 Возвращает INDEX_NONE
```

<a id="sym-1587205"></a>

## UWidgetTree::RemoveWidget

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 140 · function

```
bool UWidgetTree::RemoveWidget(UWidget * InRemovedWidget)
```

AST · строки 140–172

```
142 Объявляет — bool bRemoved = false;
144 Объявляет — UPanelWidget* InRemovedWidgetParent = InRemovedWidget->GetParent();
145 Если ( InRemovedWidgetParent )
147   Если ( InRemovedWidgetParent->RemoveChild(InRemovedWidget) )
149     Записывает в bRemoved значение true
153 Иначе
153   Если ( InRemovedWidget == RootWidget )
155     Записывает в RootWidget значение nullptr
156     Записывает в bRemoved значение true
158   Иначе
160     Перебор — for (const auto& KVP : NamedSlotBindings)
162       Если (KVP.Value == InRemovedWidget)
164         Записывает в bRemoved значение true
165         Вызывает SetContentForSlot(KVP.Key, nullptr)
166         Выходит из ближайшего цикла или switch — break;
171 Возвращает bRemoved
```

<a id="sym-1587206"></a>

## UWidgetTree::TryMoveWidgetToNewTree

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 174 · function

```
bool UWidgetTree::TryMoveWidgetToNewTree(UWidget * Widget,UWidgetTree * DestinationTree)
```

AST · строки 174–187

```
176 Объявляет — bool bWidgetMoved = false;
179 Объявляет — UWidgetTree* OriginalTree = Widget ? Cast<UWidgetTree>(Widget->GetOuter()) : nullptr;
181 Если (DestinationTree && OriginalTree && OriginalTree != DestinationTree)
183   Записывает в bWidgetMoved значение Widget->Rename(*Widget->GetName(), DestinationTree, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
186 Возвращает bWidgetMoved
```

<a id="sym-1587207"></a>

## UWidgetTree::GetAllWidgets

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 189 · function

```
void UWidgetTree::GetAllWidgets(TArray<UWidget * > & Widgets) const
```

AST · строки 189–194

```
191 Вызывает ForEachWidget([&Widgets] (UWidget* Widget) { Widgets.Add(Widget); })
```

<a id="sym-1587208"></a>

## UWidgetTree::GetAllWidgets::__anon25aa045f0402

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 191 · function

```
UWidgetTree::GetAllWidgets::__anon25aa045f0402(UWidget* Widget)
```

Лямбда AST · строки 191–193

```
191 Захват лямбды — [&Widgets]
192 Вызывает Widgets.Add(Widget)
```

<a id="sym-1587209"></a>

## UWidgetTree::GetChildWidgets

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 196 · function

```
void UWidgetTree::GetChildWidgets(UWidget * Parent,TArray<UWidget * > & Widgets)
```

AST · строки 196–201

```
198 Вызывает ForWidgetAndChildren(Parent, [&Widgets] (UWidget* Widget) { Widgets.Add(Widget); })
```

<a id="sym-1587210"></a>

## UWidgetTree::GetChildWidgets::__anon25aa045f0502

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 198 · function

```
UWidgetTree::GetChildWidgets::__anon25aa045f0502(UWidget* Widget)
```

Лямбда AST · строки 198–200

```
198 Захват лямбды — [&Widgets]
199 Вызывает Widgets.Add(Widget)
```

<a id="sym-1587211"></a>

## UWidgetTree::ForEachWidget

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 203 · function

```
void UWidgetTree::ForEachWidget(TFunctionRef<void (UWidget *)> Predicate) const
```

AST · строки 203–225

```
206 Если ( RootWidget )
208   Вызывает Predicate(RootWidget)
210   Вызывает ForWidgetAndChildren(RootWidget, Predicate)
217 Перебор — for (const auto& NamedSlotsEntry : NamedSlotBindings)
219   Если (UWidget* NamedSlotContent = NamedSlotsEntry.Value)
221     Вызывает Predicate(NamedSlotContent)
222     Вызывает ForWidgetAndChildren(NamedSlotContent, Predicate)
```

<a id="sym-1587212"></a>

## UWidgetTree::ForEachWidgetAndDescendants

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 227 · function

```
void UWidgetTree::ForEachWidgetAndDescendants(TFunctionRef<void (UWidget *)> Predicate) const
```

AST · строки 227–244

```
229 Вызывает ForEachWidget([this, &Predicate] (UWidget* Widget) { if ( Widget != RootWidget ) { if (const UUserWidget* UserWidgetChild = Cast<UUserWidget>(Widget)) { if ( UserWidgetChild->WidgetTree ) { UserWidgetChild->WidgetTree->ForEachWidgetAndDescendants(Predicate); return; } } } Predicate(Widget); })
```

<a id="sym-1587213"></a>

## UWidgetTree::ForEachWidgetAndDescendants::__anon25aa045f0602

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 229 · function

```
UWidgetTree::ForEachWidgetAndDescendants::__anon25aa045f0602(UWidget* Widget)
```

Лямбда AST · строки 229–243

```
229 Захват лямбды — [this, &Predicate]
230 Если ( Widget != RootWidget )
232   Если (const UUserWidget* UserWidgetChild = Cast<UUserWidget>(Widget))
234     Если ( UserWidgetChild->WidgetTree )
236       Вызывает UserWidgetChild->WidgetTree->ForEachWidgetAndDescendants(Predicate)
237       Завершает вызов без значения
242 Вызывает Predicate(Widget)
```

<a id="sym-1587214"></a>

## UWidgetTree::ForWidgetAndChildren

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 246 · function

```
void UWidgetTree::ForWidgetAndChildren(UWidget * Widget,TFunctionRef<void (UWidget *)> Predicate)
```

AST · строки 246–278

```
249 Если ( INamedSlotInterface* NamedSlotHost = Cast<INamedSlotInterface>(Widget) )
251   Объявляет — TArray<FName> SlotNames;
252   Вызывает NamedSlotHost->GetSlotNames(SlotNames)
254   Перебор — for ( FName SlotName : SlotNames )
256     Если ( UWidget* SlotContent = NamedSlotHost->GetContentForSlot(SlotName) )
258       Вызывает Predicate(SlotContent)
260       Вызывает ForWidgetAndChildren(SlotContent, Predicate)
266 Если ( UPanelWidget* PanelParent = Cast<UPanelWidget>(Widget) )
268   Цикл — for ( int32 ChildIndex = 0; ChildIndex < PanelParent->GetChildrenCount(); ChildIndex++ )
270     Если ( UWidget* ChildWidget = PanelParent->GetChildAt(ChildIndex) )
272       Вызывает Predicate(ChildWidget)
274       Вызывает ForWidgetAndChildren(ChildWidget, Predicate)
```

<a id="sym-1587215"></a>

## UWidgetTree::ForEachWidgetUntil

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 280 · function

```
void UWidgetTree::ForEachWidgetUntil(TFunctionRef<bool (UWidget *)> Predicate) const
```

AST · строки 280–311

```
283 Если ( RootWidget )
285   Если (!Predicate(RootWidget))
287     Завершает вызов без значения
290   Если (!ForEachWidgetAndChildrenUntil(RootWidget, Predicate))
292     Завершает вызов без значения
296 Перебор — for (const auto& NamedSlotsEntry : NamedSlotBindings)
298   Если (UWidget* NamedSlotContent = NamedSlotsEntry.Value)
300     Если (!Predicate(NamedSlotContent))
302       Завершает вызов без значения
305     Если (!ForEachWidgetAndChildrenUntil(NamedSlotContent, Predicate))
307       Завершает вызов без значения
```

<a id="sym-1587216"></a>

## UWidgetTree::ForEachWidgetAndChildrenUntil

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 313 · function

```
bool UWidgetTree::ForEachWidgetAndChildrenUntil(UWidget * Widget,TFunctionRef<bool (UWidget *)> Predicate)
```

AST · строки 313–359

```
316 Если ( INamedSlotInterface* NamedSlotHost = Cast<INamedSlotInterface>(Widget) )
318   Объявляет — TArray<FName> SlotNames;
319   Вызывает NamedSlotHost->GetSlotNames(SlotNames)
321   Перебор — for ( FName SlotName : SlotNames )
323     Если ( UWidget* SlotContent = NamedSlotHost->GetContentForSlot(SlotName) )
325       Если (!Predicate(SlotContent))
327         Возвращает false
330       Если (!ForEachWidgetAndChildrenUntil(SlotContent, Predicate))
332         Возвращает false
339 Если ( UPanelWidget* PanelParent = Cast<UPanelWidget>(Widget) )
341   Цикл — for ( int32 ChildIndex = 0; ChildIndex < PanelParent->GetChildrenCount(); ChildIndex++ )
343     Если ( UWidget* ChildWidget = PanelParent->GetChildAt(ChildIndex) )
345       Если (!Predicate(ChildWidget))
347         Возвращает false
350       Если (!ForEachWidgetAndChildrenUntil(ChildWidget, Predicate))
352         Возвращает false
358 Возвращает true
```

<a id="sym-1587217"></a>

## UWidgetTree::GetSlotNames

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 364 · function

```
void UWidgetTree::GetSlotNames(TArray<FName> & SlotNames) const
```

Передаёт управление NamedSlotBindings.GetKeys с аргументами SlotNames. Сам вызов записан как отдельная инструкция.

AST · строки 364–369

```
368 Вызывает NamedSlotBindings.GetKeys(SlotNames)
```

<a id="sym-1587218"></a>

## UWidgetTree::GetContentForSlot

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 371 · function

```
UWidget * UWidgetTree::GetContentForSlot(FName SlotName) const
```

Возвращает результат NamedSlotBindings.FindRef с аргументами SlotName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает NamedSlotBindings.FindRef(SlotName)
```

<a id="sym-1587219"></a>

## UWidgetTree::SetContentForSlot

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 376 · function

```
void UWidgetTree::SetContentForSlot(FName SlotName,UWidget * Content)
```

AST · строки 376–386

```
378 Если (Content)
380   Вызывает NamedSlotBindings.Add(SlotName, Content)
382 Иначе
384   Вызывает NamedSlotBindings.Remove(SlotName)
```

<a id="sym-1587220"></a>

## UWidgetTree::PreSave

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 390 · function

```
void UWidgetTree::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 390–415

```
392 Если (!ObjectSaveContext.IsCooking())
394   Ветка препроцессора — #if WITH_EDITORONLY_DATA
396     Вызывает AllWidgets.Empty()
397     Вызывает GetAllWidgets(MutableView(AllWidgets))
401 Ветка препроцессора — #if WITH_EDITOR && UE_BUILD_DEBUG
402   Вызывает ForEachWidgetAndDescendants([this](UWidget* InChildWidget) { // Each widget tree is expected to only contain direct children, // adding a check to see if any of them contain anything but direct children. // It's unclear if this is actually a problem, but it is unexpected based on // the design, so adding a check to see if that proves not to be the case. if (InChildWidget->GetOuter() != this) { UE_LOGF(LogUMG, Warning, "WidgetTree(%ls) Contains Foreign Child (%ls)", *GetPathName(), *InChildWidget->GetPathName()); } })
414 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-1587221"></a>

## UWidgetTree::PreSave::__anon25aa045f0702

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 402 · function

```
UWidgetTree::PreSave::__anon25aa045f0702(UWidget* InChildWidget)
```

Лямбда AST · строки 402–411

```
402 Захват лямбды — [this]
407 Если (InChildWidget->GetOuter() != this)
409   Вызывает UE_LOGF(LogUMG, Warning, "WidgetTree(%ls) Contains Foreign Child (%ls)", *GetPathName(), *InChildWidget->GetPathName())
```

<a id="sym-1587222"></a>

## UWidgetTree::PostLoad

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 417 · function

```
void UWidgetTree::PostLoad()
```

AST · строки 417–425

```
419 Вызывает Super::PostLoad()
421 Ветка препроцессора — #if WITH_EDITORONLY_DATA
422   Вызывает FixupOrphanedWidgetNames()
423   Вызывает AllWidgets.Empty()
```

<a id="sym-1587223"></a>

## UWidgetTree::FixupOrphanedWidgetNames

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 429 · function

```
void UWidgetTree::FixupOrphanedWidgetNames()
```

AST · строки 429–478

```
432 Объявляет — TSet<UWidget*> Widgets;
433 Объявляет — TSet<UWidget*> ReferencedWidgets;
434 Вызывает ForEachWidget([&](UWidget* Widget) { Widgets.Add(Widget); if (UPanelWidget* Panel = Cast<UPanelWidget>(Widget)) { for (int32 i = 0; i < Panel->GetChildrenCount(); ++i) { if (UWidget* Child = Panel->GetChildAt(i)) { ReferencedWidgets.Add(Child); } } } })
449 Перебор — for (const auto& NamedSlotEntry : NamedSlotBindings)
451   Если (UWidget* NamedSlotContent = NamedSlotEntry.Value)
453     Вызывает ReferencedWidgets.Add(NamedSlotContent)
457 Объявляет — TMap<FName, UWidget*> NameToWidgetMap;
458 Перебор — for(UWidget* Widget : Widgets)
460   Объявляет — FName Name = Widget->GetFName();
461   Если (UWidget** ExistingWidget = NameToWidgetMap.Find(Name))
464     Объявляет — UWidget* WidgetToRename = ReferencedWidgets.Contains(Widget) ? *ExistingWidget : Widget;
465     Объявляет — const FName NewName = MakeUniqueObjectName(WidgetToRename->GetOuter(), WidgetToRename->GetClass(), Name);
467     Вызывает UE_LOGF(LogUMG, Warning, "WidgetTree(%ls) Contain duplicate FName (%ls). Referencing both '%ls' and '%ls'", *GetPathName(), *Name.ToString(), *((*ExistingWidget)->GetPathName()), *Widget->GetPathName())
468     Вызывает UE_LOGF(LogUMG, Warning, "Renaming '%ls' to '%ls'", *WidgetToRename->GetName(), *NewName.ToString())
470     Вызывает WidgetToRename->Rename(*NewName.ToString(), nullptr, REN_DoNotDirty)
471     Записывает в NameToWidgetMap[NewName] значение Widget
473   Иначе
475     Вызывает NameToWidgetMap.Add(Name, Widget)
```

<a id="sym-1587224"></a>

## UWidgetTree::FixupOrphanedWidgetNames::__anon25aa045f0802

Source/Runtime/UMG/Private/WidgetTree.cpp, строка 435 · function

```
UWidgetTree::FixupOrphanedWidgetNames::__anon25aa045f0802(UWidget* Widget)
```

Лямбда AST · строки 435–447

```
434 Захват лямбды — [&]
436 Вызывает Widgets.Add(Widget)
437 Если (UPanelWidget* Panel = Cast<UPanelWidget>(Widget))
439   Цикл — for (int32 i = 0; i < Panel->GetChildrenCount(); ++i)
441     Если (UWidget* Child = Panel->GetChildAt(i))
443       Вызывает ReferencedWidgets.Add(Child)
```

<a id="sym-1587225"></a>

## UMovieScene2DTransformPropertySystem::UMovieScene2DTransformPropertySystem

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformPropertySystem.h, строка 15 · prototype

```
UMovieScene2DTransformPropertySystem::UMovieScene2DTransformPropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584253)

<a id="sym-1587226"></a>

## UMovieScene2DTransformPropertySystem::OnRun

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformPropertySystem.h, строка 17 · prototype

```
void UMovieScene2DTransformPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584254)

<a id="sym-1587227"></a>

## FMovieScene2DTransformMask::FMovieScene2DTransformMask

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformSection.h, строка 42 · function

```
FMovieScene2DTransformMask::FMovieScene2DTransformMask()
```

AST · строки 42–44

```
43 Инициализирует — : Mask(0)
44 Пустое тело функции.
```

<a id="sym-1587228"></a>

## FMovieScene2DTransformMask::FMovieScene2DTransformMask

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformSection.h, строка 46 · function

```
FMovieScene2DTransformMask::FMovieScene2DTransformMask(EMovieScene2DTransformChannel Channel)
```

AST · строки 46–48

```
47 Инициализирует — : Mask((__underlying_type(EMovieScene2DTransformChannel))Channel)
48 Пустое тело функции.
```

<a id="sym-1587229"></a>

## FMovieScene2DTransformMask::GetChannels

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformSection.h, строка 50 · function

```
EMovieScene2DTransformChannel FMovieScene2DTransformMask::GetChannels() const
```

AST · строки 50–53

```
52 Возвращает (EMovieScene2DTransformChannel)Mask
```

<a id="sym-1587230"></a>

## FMovieScene2DTransformMask::GetTranslationFactor

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformSection.h, строка 55 · function

```
FVector2D FMovieScene2DTransformMask::GetTranslationFactor() const
```

AST · строки 55–61

```
57 Объявляет — EMovieScene2DTransformChannel Channels = GetChannels();
58 Возвращает FVector2D( EnumHasAllFlags(Channels, EMovieScene2DTransformChannel::TranslationX) ? 1.f : 0.f, EnumHasAllFlags(Channels, EMovieScene2DTransformChannel::TranslationY) ? 1.f : 0.f)
```

<a id="sym-1587231"></a>

## FMovieScene2DTransformMask::GetRotationFactor

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformSection.h, строка 63 · function

```
float FMovieScene2DTransformMask::GetRotationFactor() const
```

AST · строки 63–71

```
65 Объявляет — EMovieScene2DTransformChannel Channels = GetChannels();
66 Если (EnumHasAllFlags(Channels, EMovieScene2DTransformChannel::Rotation))
68   Возвращает 1.f
70 Возвращает 0.f
```

<a id="sym-1587232"></a>

## FMovieScene2DTransformMask::GetScaleFactor

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformSection.h, строка 73 · function

```
FVector2D FMovieScene2DTransformMask::GetScaleFactor() const
```

AST · строки 73–79

```
75 Объявляет — EMovieScene2DTransformChannel Channels = GetChannels();
76 Возвращает FVector2D( EnumHasAllFlags(Channels, EMovieScene2DTransformChannel::ScaleX) ? 1.f : 0.f, EnumHasAllFlags(Channels, EMovieScene2DTransformChannel::ScaleY) ? 1.f : 0.f)
```

<a id="sym-1587233"></a>

## FMovieScene2DTransformMask::GetShearFactor

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformSection.h, строка 81 · function

```
FVector2D FMovieScene2DTransformMask::GetShearFactor() const
```

AST · строки 81–87

```
83 Объявляет — EMovieScene2DTransformChannel Channels = GetChannels();
84 Возвращает FVector2D( EnumHasAllFlags(Channels, EMovieScene2DTransformChannel::ShearX) ? 1.f : 0.f, EnumHasAllFlags(Channels, EMovieScene2DTransformChannel::ShearY) ? 1.f : 0.f)
```

<a id="sym-1587234"></a>

## UMovieScene2DTransformSection::GetMask

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformSection.h, строка 110 · prototype

```
FMovieScene2DTransformMask UMovieScene2DTransformSection::GetMask() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584264)

Комментарий исходника

```
Access the mask that defines which channels this track should animate
```

<a id="sym-1587235"></a>

## UMovieScene2DTransformSection::SetMask

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformSection.h, строка 115 · prototype

```
void UMovieScene2DTransformSection::SetMask(FMovieScene2DTransformMask NewMask)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584265)

Комментарий исходника

```
Set the mask that defines which channels this track should animate
```

<a id="sym-1587236"></a>

## UMovieScene2DTransformSection::GetMaskByName

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformSection.h, строка 120 · prototype

```
FMovieScene2DTransformMask UMovieScene2DTransformSection::GetMaskByName(const FName & InName) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584267)

Комментарий исходника

```
Get the mask by name
```

<a id="sym-1587237"></a>

## UMovieScene2DTransformSection::GetCurrentValue

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformSection.h, строка 122 · prototype

```
FWidgetTransform UMovieScene2DTransformSection::GetCurrentValue(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584268)

<a id="sym-1587238"></a>

## UMovieScene2DTransformSection::CacheChannelProxy

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformSection.h, строка 126 · prototype

```
EMovieSceneChannelProxyType UMovieScene2DTransformSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584266)

<a id="sym-1587239"></a>

## UMovieScene2DTransformSection::ImportEntityImpl

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformSection.h, строка 130 · prototype

```
void UMovieScene2DTransformSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584269)

<a id="sym-1587240"></a>

## UMovieScene2DTransformTrack::UMovieScene2DTransformTrack

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformTrack.h, строка 24 · prototype

```
UMovieScene2DTransformTrack::UMovieScene2DTransformTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584270)

<a id="sym-1587241"></a>

## UMovieScene2DTransformTrack::SupportsType

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformTrack.h, строка 27 · prototype

```
bool UMovieScene2DTransformTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584271)

Комментарий исходника

```
~ UMovieSceneTrack interface
```

<a id="sym-1587242"></a>

## UMovieScene2DTransformTrack::CreateNewSection

Source/Runtime/UMG/Public/Animation/MovieScene2DTransformTrack.h, строка 28 · prototype

```
UMovieSceneSection * UMovieScene2DTransformTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584272)

<a id="sym-1587243"></a>

## UMovieSceneMarginSection::PopulateEvaluationFieldImpl

Source/Runtime/UMG/Public/Animation/MovieSceneMarginSection.h, строка 45 · prototype

```
bool UMovieSceneMarginSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584284)

<a id="sym-1587244"></a>

## UMovieSceneMarginSection::ImportEntityImpl

Source/Runtime/UMG/Public/Animation/MovieSceneMarginSection.h, строка 46 · prototype

```
void UMovieSceneMarginSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584285)

<a id="sym-1587245"></a>

## UMovieSceneMarginTrack::UMovieSceneMarginTrack

Source/Runtime/UMG/Public/Animation/MovieSceneMarginTrack.h, строка 20 · prototype

```
UMovieSceneMarginTrack::UMovieSceneMarginTrack(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584286)

<a id="sym-1587246"></a>

## UMovieSceneMarginTrack::SupportsType

Source/Runtime/UMG/Public/Animation/MovieSceneMarginTrack.h, строка 24 · prototype

```
bool UMovieSceneMarginTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584287)

<a id="sym-1587247"></a>

## UMovieSceneMarginTrack::CreateNewSection

Source/Runtime/UMG/Public/Animation/MovieSceneMarginTrack.h, строка 25 · prototype

```
UMovieSceneSection * UMovieSceneMarginTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584288)

<a id="sym-1587248"></a>

## UE::MovieScene::FWidgetMaterialPath::FWidgetMaterialPath

Source/Runtime/UMG/Public/Animation/MovieSceneUMGComponentTypes.h, строка 23 · prototype

```
UE::MovieScene::FWidgetMaterialPath::FWidgetMaterialPath()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1587249"></a>

## UE::MovieScene::FWidgetMaterialPath::FWidgetMaterialPath

Source/Runtime/UMG/Public/Animation/MovieSceneUMGComponentTypes.h, строка 24 · function

```
UE::MovieScene::FWidgetMaterialPath::FWidgetMaterialPath(TArrayView<const FName> Names)
```

AST · строки 24–26

```
25 Инициализирует — : Path(Names.GetData(), Names.Num())
26 Пустое тело функции.
```

<a id="sym-1587250"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/UMG/Public/Animation/MovieSceneUMGComponentTypes.h, строка 41 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FIntermediateWidgetTransform & In,FWidgetTransform & Out)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584291)

<a id="sym-1587251"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/UMG/Public/Animation/MovieSceneUMGComponentTypes.h, строка 42 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FWidgetTransform & In,FIntermediateWidgetTransform & Out)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584292)

<a id="sym-1587252"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/UMG/Public/Animation/MovieSceneUMGComponentTypes.h, строка 51 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FIntermediateMargin & In,FMargin & Out)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584293)

<a id="sym-1587253"></a>

## UE::MovieScene::ConvertOperationalProperty

Source/Runtime/UMG/Public/Animation/MovieSceneUMGComponentTypes.h, строка 52 · prototype

```
void UE::MovieScene::ConvertOperationalProperty(const FMargin & In,FIntermediateMargin & Out)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584294)

<a id="sym-1587254"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/UMG/Public/Animation/MovieSceneUMGComponentTypes.h, строка 54 · prototype

```
void UE::MovieScene::UnpackChannelsFromOperational(const FIntermediateMargin & In,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584289)

<a id="sym-1587255"></a>

## UE::MovieScene::UnpackChannelsFromOperational

Source/Runtime/UMG/Public/Animation/MovieSceneUMGComponentTypes.h, строка 55 · prototype

```
void UE::MovieScene::UnpackChannelsFromOperational(const FIntermediateWidgetTransform & In,const FProperty & Property,FUnpackedChannelValues & OutUnpackedValues)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584290)

<a id="sym-1587256"></a>

## UE::MovieScene::FMovieSceneUMGComponentTypes::~FMovieSceneUMGComponentTypes

Source/Runtime/UMG/Public/Animation/MovieSceneUMGComponentTypes.h, строка 62 · prototype

```
UE::MovieScene::FMovieSceneUMGComponentTypes::~FMovieSceneUMGComponentTypes()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584304)

<a id="sym-1587257"></a>

## UE::MovieScene::FMovieSceneUMGComponentTypes::Destroy

Source/Runtime/UMG/Public/Animation/MovieSceneUMGComponentTypes.h, строка 73 · prototype

```
void UE::MovieScene::FMovieSceneUMGComponentTypes::Destroy()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584305)

<a id="sym-1587258"></a>

## UE::MovieScene::FMovieSceneUMGComponentTypes::Get

Source/Runtime/UMG/Public/Animation/MovieSceneUMGComponentTypes.h, строка 75 · prototype

```
FMovieSceneUMGComponentTypes * UE::MovieScene::FMovieSceneUMGComponentTypes::Get()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584306)

<a id="sym-1587259"></a>

## UE::MovieScene::FMovieSceneUMGComponentTypes::FMovieSceneUMGComponentTypes

Source/Runtime/UMG/Public/Animation/MovieSceneUMGComponentTypes.h, строка 78 · prototype

```
UE::MovieScene::FMovieSceneUMGComponentTypes::FMovieSceneUMGComponentTypes()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584301)

<a id="sym-1587260"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialSystem.h, строка 24 · function

```
uint32 UE::MovieScene::GetTypeHash(const FWidgetMaterialKey & In)
```

AST · строки 24–27

```
26 Возвращает GetTypeHash(In.Object) ^ GetTypeHash(In.WidgetMaterialHandle)
```

<a id="sym-1587261"></a>

## UE::MovieScene::operator ==

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialSystem.h, строка 28 · function

```
bool UE::MovieScene::operator ==(const FWidgetMaterialKey & A,const FWidgetMaterialKey & B)
```

AST · строки 28–31

```
30 Возвращает A.Object == B.Object && A.WidgetMaterialHandle == B.WidgetMaterialHandle
```

<a id="sym-1587262"></a>

## UE::MovieScene::FWidgetMaterialAccessor::FWidgetMaterialAccessor

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialSystem.h, строка 41 · prototype

```
UE::MovieScene::FWidgetMaterialAccessor::FWidgetMaterialAccessor(const FWidgetMaterialKey & InKey)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584307)

<a id="sym-1587263"></a>

## UE::MovieScene::FWidgetMaterialAccessor::FWidgetMaterialAccessor

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialSystem.h, строка 42 · prototype

```
UE::MovieScene::FWidgetMaterialAccessor::FWidgetMaterialAccessor(UObject * InObject,FWidgetMaterialHandle InWidgetMaterialHandle)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584308)

<a id="sym-1587264"></a>

## UE::MovieScene::FWidgetMaterialAccessor::operator bool

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialSystem.h, строка 44 · prototype

```
UE::MovieScene::FWidgetMaterialAccessor::operator bool() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584309)

<a id="sym-1587265"></a>

## UE::MovieScene::FWidgetMaterialAccessor::GetMaterial

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialSystem.h, строка 46 · prototype

```
UMaterialInterface * UE::MovieScene::FWidgetMaterialAccessor::GetMaterial() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584311)

<a id="sym-1587266"></a>

## UE::MovieScene::FWidgetMaterialAccessor::SetMaterial

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialSystem.h, строка 47 · prototype

```
void UE::MovieScene::FWidgetMaterialAccessor::SetMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584312)

<a id="sym-1587267"></a>

## UE::MovieScene::FWidgetMaterialAccessor::CreateDynamicMaterial

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialSystem.h, строка 48 · prototype

```
UMaterialInstanceDynamic * UE::MovieScene::FWidgetMaterialAccessor::CreateDynamicMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584313)

<a id="sym-1587268"></a>

## UE::MovieScene::FWidgetMaterialAccessor::ToString

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialSystem.h, строка 49 · prototype

```
FString UE::MovieScene::FWidgetMaterialAccessor::ToString() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584310)

<a id="sym-1587269"></a>

## UMovieSceneWidgetMaterialSystem::UMovieSceneWidgetMaterialSystem

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialSystem.h, строка 79 · prototype

```
UMovieSceneWidgetMaterialSystem::UMovieSceneWidgetMaterialSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584314)

<a id="sym-1587270"></a>

## UMovieSceneWidgetMaterialSystem::OnLink

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialSystem.h, строка 83 · prototype

```
void UMovieSceneWidgetMaterialSystem::OnLink()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584315)

<a id="sym-1587271"></a>

## UMovieSceneWidgetMaterialSystem::OnUnlink

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialSystem.h, строка 84 · prototype

```
void UMovieSceneWidgetMaterialSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584316)

<a id="sym-1587272"></a>

## UMovieSceneWidgetMaterialSystem::OnRun

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialSystem.h, строка 85 · prototype

```
void UMovieSceneWidgetMaterialSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584317)

<a id="sym-1587273"></a>

## UMovieSceneWidgetMaterialSystem::SavePreAnimatedState

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialSystem.h, строка 87 · prototype

```
void UMovieSceneWidgetMaterialSystem::SavePreAnimatedState(const FPreAnimationParameters & InParameters)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584318)

<a id="sym-1587274"></a>

## UMovieSceneWidgetMaterialTrack::GetTrackName

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialTrack.h, строка 40 · prototype

```
FName UMovieSceneWidgetMaterialTrack::GetTrackName() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584325)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-1587275"></a>

## UMovieSceneWidgetMaterialTrack::SupportsType

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialTrack.h, строка 42 · prototype

```
bool UMovieSceneWidgetMaterialTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584321)

<a id="sym-1587276"></a>

## UMovieSceneWidgetMaterialTrack::CreateNewSection

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialTrack.h, строка 43 · prototype

```
UMovieSceneSection * UMovieSceneWidgetMaterialTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584320)

<a id="sym-1587277"></a>

## UMovieSceneWidgetMaterialTrack::ImportEntityImpl

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialTrack.h, строка 46 · prototype

```
void UMovieSceneWidgetMaterialTrack::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584322)

Комментарий исходника

```
~ IMovieSceneEntityProvider
```

<a id="sym-1587278"></a>

## UMovieSceneWidgetMaterialTrack::PopulateEvaluationFieldImpl

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialTrack.h, строка 47 · prototype

```
bool UMovieSceneWidgetMaterialTrack::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584324)

<a id="sym-1587279"></a>

## UMovieSceneWidgetMaterialTrack::ExtendEntityImpl

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialTrack.h, строка 50 · prototype

```
void UMovieSceneWidgetMaterialTrack::ExtendEntityImpl(UMovieSceneParameterSection * Section,UMovieSceneEntitySystemLinker * EntityLinker,const UE::MovieScene::FEntityImportParams & Params,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584323)

Комментарий исходника

```
~ IMovieSceneParameterSectionExtender
```

<a id="sym-1587280"></a>

## UMovieSceneWidgetMaterialTrack::GetDefaultDisplayName

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialTrack.h, строка 53 · prototype

```
FText UMovieSceneWidgetMaterialTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584326)

<a id="sym-1587281"></a>

## UMovieSceneWidgetMaterialTrack::GetBrushPropertyNamePath

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialTrack.h, строка 59 · function

```
const TArray<FName> & UMovieSceneWidgetMaterialTrack::GetBrushPropertyNamePath() const
```

Границы Ctags · строки 59–59

```
59 Возвращает BrushPropertyNamePath
```

<a id="sym-1587282"></a>

## UMovieSceneWidgetMaterialTrack::SetBrushPropertyNamePath

Source/Runtime/UMG/Public/Animation/MovieSceneWidgetMaterialTrack.h, строка 62 · prototype

```
void UMovieSceneWidgetMaterialTrack::SetBrushPropertyNamePath(TArray<FName> InBrushPropertyNamePath)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584327)

Комментарий исходника

```
Sets the name of the brush property which has the material to animate.
```

<a id="sym-1587283"></a>

## UUMGSequencePlayer::UUMGSequencePlayer

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 25 · prototype

```
UUMGSequencePlayer::UUMGSequencePlayer(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584328)

<a id="sym-1587284"></a>

## UUMGSequencePlayer::InitSequencePlayer

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 27 · prototype

```
void UUMGSequencePlayer::InitSequencePlayer(FWidgetAnimationState & InState)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584329)

<a id="sym-1587285"></a>

## UUMGSequencePlayer::InitSequencePlayer

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 30 · prototype

```
void UUMGSequencePlayer::InitSequencePlayer(UWidgetAnimation & InAnimation,UUserWidget & InUserWidget)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584330)

<a id="sym-1587286"></a>

## UUMGSequencePlayer::Tick

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 34 · prototype

```
void UUMGSequencePlayer::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584331)

Комментарий исходника

```
Updates the running movie
```

<a id="sym-1587287"></a>

## UUMGSequencePlayer::Play

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 38 · prototype

```
void UUMGSequencePlayer::Play(float StartAtTime,int32 InNumLoopsToPlay,EUMGSequencePlayMode::Type InPlayMode,float InPlaybackSpeed,bool bRestoreState)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584332)

Комментарий исходника

```
Begins playing or restarts an animation
```

<a id="sym-1587288"></a>

## UUMGSequencePlayer::PlayTo

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 42 · prototype

```
void UUMGSequencePlayer::PlayTo(float StartAtTime,float EndAtTime,int32 InNumLoopsToPlay,EUMGSequencePlayMode::Type InPlayMode,float InPlaybackSpeed,bool bRestoreState)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584333)

Комментарий исходника

```
Begins playing or restarts an animation  and plays to the specified end time
```

<a id="sym-1587289"></a>

## UUMGSequencePlayer::Stop

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 46 · prototype

```
void UUMGSequencePlayer::Stop()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584336)

Комментарий исходника

```
Stops a running animation and resets time
```

<a id="sym-1587290"></a>

## UUMGSequencePlayer::Pause

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 50 · prototype

```
void UUMGSequencePlayer::Pause()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584334)

Комментарий исходника

```
Pauses a running animation
```

<a id="sym-1587291"></a>

## UUMGSequencePlayer::Reverse

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 54 · prototype

```
void UUMGSequencePlayer::Reverse()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584335)

Комментарий исходника

```
Reverses a running animation
```

<a id="sym-1587292"></a>

## UUMGSequencePlayer::SetCurrentTime

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 57 · prototype

```
void UUMGSequencePlayer::SetCurrentTime(float InTime)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584337)

<a id="sym-1587293"></a>

## UUMGSequencePlayer::GetCurrentTime

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 60 · prototype

```
FQualifiedFrameTime UUMGSequencePlayer::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584338)

<a id="sym-1587294"></a>

## UUMGSequencePlayer::GetAnimation

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 64 · prototype

```
const UWidgetAnimation * UUMGSequencePlayer::GetAnimation() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584339)

Комментарий исходника

```
@return The current animation being played
```

<a id="sym-1587295"></a>

## UUMGSequencePlayer::GetUserTag

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 68 · prototype

```
FName UUMGSequencePlayer::GetUserTag() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584340)

Комментарий исходника

```
@return
```

<a id="sym-1587296"></a>

## UUMGSequencePlayer::SetUserTag

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 71 · prototype

```
void UUMGSequencePlayer::SetUserTag(FName InUserTag)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584341)

<a id="sym-1587297"></a>

## UUMGSequencePlayer::SetNumLoopsToPlay

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 75 · prototype

```
void UUMGSequencePlayer::SetNumLoopsToPlay(int32 InNumLoopsToPlay)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584342)

Комментарий исходника

```
Sets the number of loops to play
```

<a id="sym-1587298"></a>

## UUMGSequencePlayer::SetPlaybackSpeed

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 79 · prototype

```
void UUMGSequencePlayer::SetPlaybackSpeed(float PlaybackSpeed)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584343)

Комментарий исходника

```
Sets the animation playback rate
```

<a id="sym-1587299"></a>

## UUMGSequencePlayer::IsPlayingForward

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 83 · prototype

```
bool UUMGSequencePlayer::IsPlayingForward() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584344)

Комментарий исходника

```
Gets the current time position in the player (in seconds).
```

<a id="sym-1587300"></a>

## UUMGSequencePlayer::IsStopping

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 87 · prototype

```
bool UUMGSequencePlayer::IsStopping() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584345)

Комментарий исходника

```
Check whether this player is currently being stopped
```

<a id="sym-1587301"></a>

## UUMGSequencePlayer::GetEvaluationTemplate

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 92 · prototype

```
FMovieSceneRootEvaluationTemplateInstance & UUMGSequencePlayer::GetEvaluationTemplate()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584346)

<a id="sym-1587302"></a>

## UUMGSequencePlayer::ConstructEntitySystemLinker

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 95 · prototype

```
UMovieSceneEntitySystemLinker * UUMGSequencePlayer::ConstructEntitySystemLinker()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584347)

<a id="sym-1587303"></a>

## UUMGSequencePlayer::AsUObject

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 98 · prototype

```
UObject * UUMGSequencePlayer::AsUObject()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584348)

<a id="sym-1587304"></a>

## UUMGSequencePlayer::GetPlaybackStatus

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 101 · prototype

```
EMovieScenePlayerStatus::Type UUMGSequencePlayer::GetPlaybackStatus() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584349)

<a id="sym-1587305"></a>

## UUMGSequencePlayer::SetPlaybackStatus

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 104 · prototype

```
void UUMGSequencePlayer::SetPlaybackStatus(EMovieScenePlayerStatus::Type InPlaybackStatus)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584350)

<a id="sym-1587306"></a>

## UUMGSequencePlayer::GetPlaybackClient

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 107 · prototype

```
IMovieScenePlaybackClient * UUMGSequencePlayer::GetPlaybackClient()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584351)

<a id="sym-1587307"></a>

## UUMGSequencePlayer::GetSpawnRegister

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 110 · prototype

```
FMovieSceneSpawnRegister & UUMGSequencePlayer::GetSpawnRegister()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584352)

<a id="sym-1587308"></a>

## UUMGSequencePlayer::GetPlaybackContext

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 113 · prototype

```
UObject * UUMGSequencePlayer::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584353)

<a id="sym-1587309"></a>

## UUMGSequencePlayer::InitializeRootInstance

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 116 · prototype

```
void UUMGSequencePlayer::InitializeRootInstance(TSharedRef<UE::MovieScene::FSharedPlaybackState> NewSharedPlaybackState)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584354)

<a id="sym-1587310"></a>

## UUMGSequencePlayer::BeginDestroy

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 120 · prototype

```
void UUMGSequencePlayer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584357)

<a id="sym-1587311"></a>

## UUMGSequencePlayer::RemoveEvaluationData

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 124 · prototype

```
void UUMGSequencePlayer::RemoveEvaluationData()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584355)

Комментарий исходника

```
Disable this sequence player by removing any of its animation data from the entity manager
```

<a id="sym-1587312"></a>

## UUMGSequencePlayer::TearDown

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 127 · prototype

```
void UUMGSequencePlayer::TearDown()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584356)

<a id="sym-1587313"></a>

## UUMGSequencePlayer::DECLARE_EVENT_OneParam

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 129 · prototype

```
UUMGSequencePlayer::DECLARE_EVENT_OneParam(UUMGSequencePlayer,FOnSequenceFinishedPlaying,UUMGSequencePlayer &)
```

Явное объявление · строки 129–129

```
Объявляет событие. Аргументы объявления — (UUMGSequencePlayer,FOnSequenceFinishedPlaying,UUMGSequencePlayer &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1587314"></a>

## UUMGSequencePlayer::OnSequenceFinishedPlaying

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 132 · prototype

```
FOnSequenceFinishedPlaying & UUMGSequencePlayer::OnSequenceFinishedPlaying()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584358)

<a id="sym-1587315"></a>

## UUMGSequencePlayer::BroadcastSequenceFinishedPlaying

Source/Runtime/UMG/Public/Animation/UMGSequencePlayer.h, строка 137 · prototype

```
void UUMGSequencePlayer::BroadcastSequenceFinishedPlaying()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584359)

Комментарий исходника

```
Internal API.
```

<a id="sym-1587316"></a>

## UUMGSequenceTickManager::UUMGSequenceTickManager

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 38 · prototype

```
UUMGSequenceTickManager::UUMGSequenceTickManager(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584360)

<a id="sym-1587317"></a>

## UUMGSequenceTickManager::Initialize

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 40 · prototype

```
void UUMGSequenceTickManager::Initialize(UObject * Owner)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584361)

<a id="sym-1587318"></a>

## UUMGSequenceTickManager::GetLinker

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 42 · function

```
UMovieSceneEntitySystemLinker * UUMGSequenceTickManager::GetLinker()
```

AST · строки 42–42

```
42 Возвращает Linker
```

<a id="sym-1587319"></a>

## UUMGSequenceTickManager::GetRunner

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 43 · function

```
TSharedPtr<FMovieSceneEntitySystemRunner> UUMGSequenceTickManager::GetRunner()
```

AST · строки 43–43

```
43 Возвращает Runner
```

<a id="sym-1587320"></a>

## UUMGSequenceTickManager::AddLatentAction

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 45 · prototype

```
void UUMGSequenceTickManager::AddLatentAction(FMovieSceneSequenceLatentActionDelegate Delegate)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584370)

<a id="sym-1587321"></a>

## UUMGSequenceTickManager::ClearLatentActions

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 46 · prototype

```
void UUMGSequenceTickManager::ClearLatentActions(UObject * Object)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584371)

<a id="sym-1587322"></a>

## UUMGSequenceTickManager::RunLatentActions

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 47 · prototype

```
void UUMGSequenceTickManager::RunLatentActions()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584372)

<a id="sym-1587323"></a>

## UUMGSequenceTickManager::Get

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 49 · prototype

```
UUMGSequenceTickManager * UUMGSequenceTickManager::Get(UObject * PlaybackContext)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584374)

<a id="sym-1587324"></a>

## UUMGSequenceTickManager::ForceFlush

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 51 · prototype

```
void UUMGSequenceTickManager::ForceFlush()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584368)

<a id="sym-1587325"></a>

## UUMGSequenceTickManager::AddWidget

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 53 · prototype

```
void UUMGSequenceTickManager::AddWidget(UUserWidget * InWidget)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584362)

<a id="sym-1587326"></a>

## UUMGSequenceTickManager::RemoveWidget

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 54 · prototype

```
void UUMGSequenceTickManager::RemoveWidget(UUserWidget * InWidget)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584363)

<a id="sym-1587327"></a>

## UUMGSequenceTickManager::OnWidgetTicked

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 56 · prototype

```
void UUMGSequenceTickManager::OnWidgetTicked(UUserWidget * InWidget)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584364)

<a id="sym-1587328"></a>

## UUMGSequenceTickManager::BeginDestroy

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 59 · prototype

```
void UUMGSequenceTickManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584365)

<a id="sym-1587329"></a>

## UUMGSequenceTickManager::HandleSlatePostTick

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 61 · prototype

```
void UUMGSequenceTickManager::HandleSlatePostTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584369)

<a id="sym-1587330"></a>

## UUMGSequenceTickManager::TickWidgetAnimations

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 62 · prototype

```
void UUMGSequenceTickManager::TickWidgetAnimations(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584366)

<a id="sym-1587331"></a>

## UUMGSequenceTickManager::TickWidgetAnimations

Source/Runtime/UMG/Public/Animation/UMGSequenceTickManager.h, строка 63 · prototype

```
bool UUMGSequenceTickManager::TickWidgetAnimations(float DeltaSeconds,UUserWidget * UserWidget,FSequenceTickManagerWidgetData & UserWidgetData,bool bIsCurrentlyEvaluating)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584367)

<a id="sym-1587332"></a>

## UWidgetAnimation::GetNullAnimation

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 37 · prototype

```
UWidgetAnimation * UWidgetAnimation::GetNullAnimation()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584377)

Комментарий исходника

```
Get a placeholder animation.

@return Placeholder animation.
```

<a id="sym-1587333"></a>

## UWidgetAnimation::GetDisplayLabel

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 40 · function

```
const FString & UWidgetAnimation::GetDisplayLabel() const
```

Границы Ctags · строки 40–43

```
42 Возвращает DisplayLabel
```

<a id="sym-1587334"></a>

## UWidgetAnimation::SetDisplayLabel

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 46 · prototype

```
void UWidgetAnimation::SetDisplayLabel(const FString & InDisplayLabel)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584378)

Комментарий исходника

```
Sets the friendly name of the animation to display in the editor
```

<a id="sym-1587335"></a>

## UWidgetAnimation::GetDisplayName

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 49 · prototype

```
FText UWidgetAnimation::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584379)

Комментарий исходника

```
Returns the DisplayLabel if set, otherwise the object name
```

<a id="sym-1587336"></a>

## UWidgetAnimation::GetStartTime

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 59 · prototype

```
float UWidgetAnimation::GetStartTime() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584384)

Комментарий исходника

```
Get the start time of this animation.

@return Start time in seconds.
@see GetEndTime
```

<a id="sym-1587337"></a>

## UWidgetAnimation::GetEndTime

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 68 · prototype

```
float UWidgetAnimation::GetEndTime() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584385)

Комментарий исходника

```
Get the end time of this animation.

@return End time in seconds.
@see GetStartTime
```

<a id="sym-1587338"></a>

## UWidgetAnimation::BindToAnimationStarted

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 77 · prototype

```
void UWidgetAnimation::BindToAnimationStarted(UUserWidget * Widget,FWidgetAnimationDynamicEvent Delegate)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584386)

<a id="sym-1587339"></a>

## UWidgetAnimation::UnbindFromAnimationStarted

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 80 · prototype

```
void UWidgetAnimation::UnbindFromAnimationStarted(UUserWidget * Widget,FWidgetAnimationDynamicEvent Delegate)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584387)

<a id="sym-1587340"></a>

## UWidgetAnimation::UnbindAllFromAnimationStarted

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 83 · prototype

```
void UWidgetAnimation::UnbindAllFromAnimationStarted(UUserWidget * Widget)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584388)

<a id="sym-1587341"></a>

## UWidgetAnimation::BindToAnimationFinished

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 86 · prototype

```
void UWidgetAnimation::BindToAnimationFinished(UUserWidget * Widget,FWidgetAnimationDynamicEvent Delegate)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584389)

<a id="sym-1587342"></a>

## UWidgetAnimation::UnbindFromAnimationFinished

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 89 · prototype

```
void UWidgetAnimation::UnbindFromAnimationFinished(UUserWidget * Widget,FWidgetAnimationDynamicEvent Delegate)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584390)

<a id="sym-1587343"></a>

## UWidgetAnimation::UnbindAllFromAnimationFinished

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 92 · prototype

```
void UWidgetAnimation::UnbindAllFromAnimationFinished(UUserWidget * Widget)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584391)

<a id="sym-1587344"></a>

## UWidgetAnimation::BindPossessableObject

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 97 · prototype

```
void UWidgetAnimation::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584392)

Комментарий исходника

```
UMovieSceneAnimation overrides
```

<a id="sym-1587345"></a>

## UWidgetAnimation::CanPossessObject

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 98 · prototype

```
bool UWidgetAnimation::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584393)

<a id="sym-1587346"></a>

## UWidgetAnimation::GetMovieScene

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 99 · prototype

```
UMovieScene * UWidgetAnimation::GetMovieScene() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584395)

<a id="sym-1587347"></a>

## UWidgetAnimation::GetParentObject

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 100 · prototype

```
UObject * UWidgetAnimation::GetParentObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584397)

<a id="sym-1587348"></a>

## UWidgetAnimation::UnbindPossessableObjects

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 101 · prototype

```
void UWidgetAnimation::UnbindPossessableObjects(const FGuid & ObjectId)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584398)

<a id="sym-1587349"></a>

## UWidgetAnimation::UnbindObjects

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 102 · function

```
void UWidgetAnimation::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * InContext)
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1587350"></a>

## UWidgetAnimation::UnbindInvalidObjects

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 103 · function

```
void UWidgetAnimation::UnbindInvalidObjects(const FGuid & ObjectId,UObject * InContext)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1587351"></a>

## UWidgetAnimation::LocateBoundObjects

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 104 · prototype

```
void UWidgetAnimation::LocateBoundObjects(const FGuid & ObjectId,const UE::UniversalObjectLocator::FResolveParams & ResolveParams,TSharedPtr<const FSharedPlaybackState> SharedPlaybackState,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584394)

<a id="sym-1587352"></a>

## UWidgetAnimation::CreateDirectorInstance

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 105 · prototype

```
UObject * UWidgetAnimation::CreateDirectorInstance(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID SequenceID)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584396)

<a id="sym-1587353"></a>

## UWidgetAnimation::IterateDynamicBindings

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 109 · prototype

```
void UWidgetAnimation::IterateDynamicBindings(TFunction<void (const FGuid &,FMovieSceneDynamicBinding &)> InCallback)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584383)

<a id="sym-1587354"></a>

## UWidgetAnimation::IsTrackSupportedImpl

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 110 · prototype

```
ETrackSupport UWidgetAnimation::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584380)

<a id="sym-1587355"></a>

## UWidgetAnimation::IsFilterSupportedImpl

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 111 · prototype

```
bool UWidgetAnimation::IsFilterSupportedImpl(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584381)

<a id="sym-1587356"></a>

## UWidgetAnimation::GetCustomBrushForBinding

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 112 · prototype

```
const FSlateBrush * UWidgetAnimation::GetCustomBrushForBinding(FGuid BindingID) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584382)

<a id="sym-1587357"></a>

## UWidgetAnimation::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 114 · prototype

```
UWidgetAnimation::DECLARE_MULTICAST_DELEGATE_OneParam(FFixupWidgetDynamicBindingsEvent,UWidgetAnimation *)
```

Явное объявление · строки 114–114

```
Объявляет многоадресный делегат. Аргументы объявления — (FFixupWidgetDynamicBindingsEvent,UWidgetAnimation *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1587358"></a>

## UWidgetAnimation::IsPostLoadThreadSafe

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 120 · prototype

```
bool UWidgetAnimation::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584403)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1587359"></a>

## UWidgetAnimation::GetBindings

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 124 · function

```
const TArray<FWidgetAnimationBinding> & UWidgetAnimation::GetBindings() const
```

Границы Ctags · строки 124–124

```
124 Возвращает AnimationBindings
```

<a id="sym-1587360"></a>

## UWidgetAnimation::RemoveBinding

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 127 · prototype

```
void UWidgetAnimation::RemoveBinding(const UObject & PossessedObject)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584400)

Комментарий исходника

```
Remove Animation Binding
```

<a id="sym-1587361"></a>

## UWidgetAnimation::RemoveBinding

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 128 · prototype

```
void UWidgetAnimation::RemoveBinding(const FWidgetAnimationBinding & Binding)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584402)

<a id="sym-1587362"></a>

## UWidgetAnimation::GetLegacyFinishOnStop

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 132 · function

```
bool UWidgetAnimation::GetLegacyFinishOnStop() const
```

AST · строки 132–132

```
132 Возвращает bLegacyFinishOnStop
```

<a id="sym-1587363"></a>

## UWidgetAnimation::PostLoad

Source/Runtime/UMG/Public/Animation/WidgetAnimation.h, строка 137 · prototype

```
void UWidgetAnimation::PostLoad()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584376)

Комментарий исходника

```
Called after this object has been deserialized
```

<a id="sym-1587364"></a>

## FWidgetAnimationBinding::GENERATED_USTRUCT_BODY

Source/Runtime/UMG/Public/Animation/WidgetAnimationBinding.h, строка 28 · prototype

```
FWidgetAnimationBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1587365"></a>

## FWidgetAnimationBinding::FindRuntimeObject

Source/Runtime/UMG/Public/Animation/WidgetAnimationBinding.h, строка 52 · prototype

```
UObject * FWidgetAnimationBinding::FindRuntimeObject(const UWidgetTree & WidgetTree,UUserWidget & UserWidget) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584404)

Комментарий исходника

```
Locates a runtime object to animate from the provided tree of widgets.
@return the runtime object to animate or null if not found
```

<a id="sym-1587366"></a>

## FWidgetAnimationBinding::FindRuntimeObject

Source/Runtime/UMG/Public/Animation/WidgetAnimationBinding.h, строка 54 · prototype

```
UObject * FWidgetAnimationBinding::FindRuntimeObject(const UWidgetTree & WidgetTree,UUserWidget & UserWidget,const UMovieSceneSequence * Sequence,TSharedPtr<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584405)

<a id="sym-1587367"></a>

## operator ==

Source/Runtime/UMG/Public/Animation/WidgetAnimationBinding.h, строка 63 · function

```
bool operator ==(const FWidgetAnimationBinding & X,const FWidgetAnimationBinding & Y)
```

AST · строки 63–66

```
65 Возвращает (X.WidgetName == Y.WidgetName) && (X.SlotWidgetName == Y.SlotWidgetName) && (X.AnimationGuid == Y.AnimationGuid) && (X.bIsRootWidget == Y.bIsRootWidget) && (X.DynamicBinding.Function == Y.DynamicBinding.Function)
```

<a id="sym-1587368"></a>

## FBlueprintWidgetAnimationDelegateBinding::GENERATED_USTRUCT_BODY

Source/Runtime/UMG/Public/Animation/WidgetAnimationDelegateBinding.h, строка 16 · prototype

```
FBlueprintWidgetAnimationDelegateBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1587369"></a>

## FBlueprintWidgetAnimationDelegateBinding::FBlueprintWidgetAnimationDelegateBinding

Source/Runtime/UMG/Public/Animation/WidgetAnimationDelegateBinding.h, строка 30 · function

```
FBlueprintWidgetAnimationDelegateBinding::FBlueprintWidgetAnimationDelegateBinding()
```

AST · строки 30–36

```
31 Инициализирует — : Action(EWidgetAnimationEvent::Started) , AnimationToBind(NAME_None) , FunctionNameToBind(NAME_None) , UserTag(NAME_None)
35 Пустое тело функции.
```

<a id="sym-1587370"></a>

## UWidgetAnimationDelegateBinding::BindDynamicDelegates

Source/Runtime/UMG/Public/Animation/WidgetAnimationDelegateBinding.h, строка 47 · prototype

```
void UWidgetAnimationDelegateBinding::BindDynamicDelegates(UObject * InInstance) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584407)

<a id="sym-1587371"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Animation/WidgetAnimationEvents.h, строка 10 · prototype

```
UDELEGATE () DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnWidgetAnimationPlaybackStatusChanged)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWidgetAnimationPlaybackStatusChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1587372"></a>

## DECLARE_DYNAMIC_DELEGATE

Source/Runtime/UMG/Public/Animation/WidgetAnimationEvents.h, строка 13 · prototype

```
UDELEGATE () DECLARE_DYNAMIC_DELEGATE(FWidgetAnimationDynamicEvent)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FWidgetAnimationDynamicEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-1587373"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Animation/WidgetAnimationEvents.h, строка 16 · prototype

```
UDELEGATE () DECLARE_DYNAMIC_MULTICAST_DELEGATE(FWidgetAnimationDynamicEvents)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FWidgetAnimationDynamicEvents). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1587374"></a>

## FWidgetAnimationHandle::FWidgetAnimationHandle

Source/Runtime/UMG/Public/Animation/WidgetAnimationHandle.h, строка 28 · prototype

```
FWidgetAnimationHandle::FWidgetAnimationHandle()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584408)

Комментарий исходника

```
Creates an invalid handle.
```

<a id="sym-1587375"></a>

## FWidgetAnimationHandle::GetAnimationState

Source/Runtime/UMG/Public/Animation/WidgetAnimationHandle.h, строка 31 · prototype

```
FWidgetAnimationState * FWidgetAnimationHandle::GetAnimationState() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584412)

Комментарий исходника

```
Gets the animation state.
```

<a id="sym-1587376"></a>

## FWidgetAnimationHandle::PinAnimationState

Source/Runtime/UMG/Public/Animation/WidgetAnimationHandle.h, строка 34 · prototype

```
TSharedPtr<FWidgetAnimationState> FWidgetAnimationHandle::PinAnimationState() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584413)

Комментарий исходника

```
Gets the animation state.
```

<a id="sym-1587377"></a>

## FWidgetAnimationHandle::GetSequencePlayer

Source/Runtime/UMG/Public/Animation/WidgetAnimationHandle.h, строка 39 · prototype

```
UUMGSequencePlayer * FWidgetAnimationHandle::GetSequencePlayer() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584411)

Комментарий исходника

```
For backwards compatibility in C++ code.
```

<a id="sym-1587378"></a>

## FWidgetAnimationHandle::operator UUMGSequencePlayer*

Source/Runtime/UMG/Public/Animation/WidgetAnimationHandle.h, строка 40 · function

```
FWidgetAnimationHandle::operator UUMGSequencePlayer*() const
```

Возвращает результат GetSequencePlayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–40

```
40 Возвращает GetSequencePlayer()
```

<a id="sym-1587379"></a>

## FWidgetAnimationHandle::IsValid

Source/Runtime/UMG/Public/Animation/WidgetAnimationHandle.h, строка 48 · prototype

```
bool FWidgetAnimationHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584410)

Комментарий исходника

```
Returns whether this handle is valid.
A valid handle may still return a null animation state if the animation has finished playing.
```

<a id="sym-1587380"></a>

## FWidgetAnimationHandle::GetUserTag

Source/Runtime/UMG/Public/Animation/WidgetAnimationHandle.h, строка 51 · prototype

```
FName FWidgetAnimationHandle::GetUserTag() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584414)

Комментарий исходника

```
Gets the user tag associated with the running animation.
```

<a id="sym-1587381"></a>

## FWidgetAnimationHandle::SetUserTag

Source/Runtime/UMG/Public/Animation/WidgetAnimationHandle.h, строка 54 · prototype

```
void FWidgetAnimationHandle::SetUserTag(FName InUserTag)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584415)

Комментарий исходника

```
Sets the user tag associated with the running animation.
```

<a id="sym-1587382"></a>

## GetTypeHash

Source/Runtime/UMG/Public/Animation/WidgetAnimationHandle.h, строка 59 · function

```
uint32 GetTypeHash(const FWidgetAnimationHandle & Handle)
```

Возвращает результат GetTypeHash с аргументами Handle.WeakState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает GetTypeHash(Handle.WeakState)
```

<a id="sym-1587383"></a>

## FWidgetAnimationHandle::FWidgetAnimationHandle

Source/Runtime/UMG/Public/Animation/WidgetAnimationHandle.h, строка 67 · prototype

```
FWidgetAnimationHandle::FWidgetAnimationHandle(TSharedPtr<FWidgetAnimationState> InState)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584409)

Комментарий исходника

```
Creates a handle for the given running animation on the given widget.
```

<a id="sym-1587384"></a>

## UWidgetAnimationHandleFunctionLibrary::GetUserTag

Source/Runtime/UMG/Public/Animation/WidgetAnimationHandle.h, строка 87 · prototype

```
UE_API FName UWidgetAnimationHandleFunctionLibrary::GetUserTag(const FWidgetAnimationHandle & Target)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584416)

<a id="sym-1587385"></a>

## UWidgetAnimationHandleFunctionLibrary::SetUserTag

Source/Runtime/UMG/Public/Animation/WidgetAnimationHandle.h, строка 90 · prototype

```
UE_API void UWidgetAnimationHandleFunctionLibrary::SetUserTag(FWidgetAnimationHandle & Target,FName InUserTag)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584417)

<a id="sym-1587386"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Animation/WidgetAnimationPlayCallbackProxy.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FWidgetAnimationResult)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FWidgetAnimationResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1587387"></a>

## UWidgetAnimationPlayCallbackProxy::CreatePlayAnimationProxyObject

Source/Runtime/UMG/Public/Animation/WidgetAnimationPlayCallbackProxy.h, строка 31 · prototype

```
UWidgetAnimationPlayCallbackProxy * UWidgetAnimationPlayCallbackProxy::CreatePlayAnimationProxyObject(UUMGSequencePlayer * & Result,UUserWidget * Widget,UWidgetAnimation * InAnimation,float StartAtTime=0.0f,int32 NumLoopsToPlay=1,EUMGSequencePlayMode::Type PlayMode=EUMGSequencePlayMode::Forward,float PlaybackSpeed=1.0f)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584418)

<a id="sym-1587388"></a>

## UWidgetAnimationPlayCallbackProxy::NewPlayAnimationProxyObject

Source/Runtime/UMG/Public/Animation/WidgetAnimationPlayCallbackProxy.h, строка 45 · prototype

```
UWidgetAnimationPlayCallbackProxy * UWidgetAnimationPlayCallbackProxy::NewPlayAnimationProxyObject(FWidgetAnimationHandle & Result,UUserWidget * Widget,UWidgetAnimation * InAnimation,float StartAtTime=0.0f,int32 NumLoopsToPlay=1,EUMGSequencePlayMode::Type PlayMode=EUMGSequencePlayMode::Forward,float PlaybackSpeed=1.0f)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584419)

<a id="sym-1587389"></a>

## UWidgetAnimationPlayCallbackProxy::CreatePlayAnimationTimeRangeProxyObject

Source/Runtime/UMG/Public/Animation/WidgetAnimationPlayCallbackProxy.h, строка 59 · prototype

```
UWidgetAnimationPlayCallbackProxy * UWidgetAnimationPlayCallbackProxy::CreatePlayAnimationTimeRangeProxyObject(UUMGSequencePlayer * & Result,UUserWidget * Widget,UWidgetAnimation * InAnimation,float StartAtTime=0.0f,float EndAtTime=0.0f,int32 NumLoopsToPlay=1,EUMGSequencePlayMode::Type PlayMode=EUMGSequencePlayMode::Forward,float PlaybackSpeed=1.0f)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584420)

<a id="sym-1587390"></a>

## UWidgetAnimationPlayCallbackProxy::NewPlayAnimationTimeRangeProxyObject

Source/Runtime/UMG/Public/Animation/WidgetAnimationPlayCallbackProxy.h, строка 74 · prototype

```
UWidgetAnimationPlayCallbackProxy * UWidgetAnimationPlayCallbackProxy::NewPlayAnimationTimeRangeProxyObject(FWidgetAnimationHandle & Result,UUserWidget * Widget,UWidgetAnimation * InAnimation,float StartAtTime=0.0f,float EndAtTime=0.0f,int32 NumLoopsToPlay=1,EUMGSequencePlayMode::Type PlayMode=EUMGSequencePlayMode::Forward,float PlaybackSpeed=1.0f)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584421)

<a id="sym-1587391"></a>

## UWidgetAnimationPlayCallbackProxy::ExecutePlayAnimation

Source/Runtime/UMG/Public/Animation/WidgetAnimationPlayCallbackProxy.h, строка 86 · prototype

```
void UWidgetAnimationPlayCallbackProxy::ExecutePlayAnimation(UUserWidget * Widget,UWidgetAnimation * InAnimation,float StartAtTime,int32 NumLoopsToPlay,EUMGSequencePlayMode::Type PlayMode,float PlaybackSpeed)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584423)

<a id="sym-1587392"></a>

## UWidgetAnimationPlayCallbackProxy::ExecutePlayAnimationTimeRange

Source/Runtime/UMG/Public/Animation/WidgetAnimationPlayCallbackProxy.h, строка 87 · prototype

```
void UWidgetAnimationPlayCallbackProxy::ExecutePlayAnimationTimeRange(UUserWidget * Widget,UWidgetAnimation * InAnimation,float StartAtTime,float EndAtTime,int32 NumLoopsToPlay,EUMGSequencePlayMode::Type PlayMode,float PlaybackSpeed)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584424)

<a id="sym-1587393"></a>

## UWidgetAnimationPlayCallbackProxy::OnSequenceFinished

Source/Runtime/UMG/Public/Animation/WidgetAnimationPlayCallbackProxy.h, строка 88 · prototype

```
void UWidgetAnimationPlayCallbackProxy::OnSequenceFinished(FWidgetAnimationState & State)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584425)

<a id="sym-1587394"></a>

## UWidgetAnimationPlayCallbackProxy::OnAnimationFinished

Source/Runtime/UMG/Public/Animation/WidgetAnimationPlayCallbackProxy.h, строка 89 · prototype

```
bool UWidgetAnimationPlayCallbackProxy::OnAnimationFinished(float DeltaTime)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584426)

<a id="sym-1587395"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnWidgetAnimationEvent,FWidgetAnimationState &)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWidgetAnimationEvent,FWidgetAnimationState &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1587396"></a>

## FWidgetAnimationState::FWidgetAnimationState

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 52 · prototype

```
FWidgetAnimationState::FWidgetAnimationState()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584429)

Комментарий исходника

```
Builds a new widget animation state.
```

<a id="sym-1587397"></a>

## FWidgetAnimationState::Initialize

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 55 · prototype

```
void FWidgetAnimationState::Initialize(UWidgetAnimation * InAnimation,UUserWidget * InUserWidget)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584430)

Комментарий исходника

```
Initializes the widget animation state.
```

<a id="sym-1587398"></a>

## FWidgetAnimationState::GetUserWidget

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 58 · function

```
UUserWidget * FWidgetAnimationState::GetUserWidget() const
```

Возвращает результат WeakUserWidget.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает WeakUserWidget.Get()
```

<a id="sym-1587399"></a>

## FWidgetAnimationState::GetAnimation

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 61 · function

```
const UWidgetAnimation * FWidgetAnimationState::GetAnimation() const
```

AST · строки 61–61

```
61 Возвращает Animation
```

<a id="sym-1587400"></a>

## FWidgetAnimationState::GetSharedPlaybackState

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 64 · function

```
TSharedPtr<UE::MovieScene::FSharedPlaybackState> FWidgetAnimationState::GetSharedPlaybackState() const
```

Возвращает результат WeakPlaybackState.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает WeakPlaybackState.Pin()
```

<a id="sym-1587401"></a>

## FWidgetAnimationState::GetUserTag

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 67 · function

```
FName FWidgetAnimationState::GetUserTag() const
```

AST · строки 67–67

```
67 Возвращает UserTag
```

<a id="sym-1587402"></a>

## FWidgetAnimationState::SetUserTag

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 70 · function

```
void FWidgetAnimationState::SetUserTag(FName InUserTag)
```

Выполняет присваивание UserTag из InUserTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в UserTag значение InUserTag
```

<a id="sym-1587403"></a>

## FWidgetAnimationState::IsStopping

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 73 · function

```
bool FWidgetAnimationState::IsStopping() const
```

AST · строки 73–73

```
73 Возвращает bIsStopping
```

<a id="sym-1587404"></a>

## FWidgetAnimationState::IsPendingDelete

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 76 · function

```
bool FWidgetAnimationState::IsPendingDelete() const
```

AST · строки 76–76

```
76 Возвращает bIsPendingDelete
```

<a id="sym-1587405"></a>

## FWidgetAnimationState::GetOnWidgetAnimationFinished

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 79 · function

```
FOnWidgetAnimationEvent & FWidgetAnimationState::GetOnWidgetAnimationFinished()
```

Границы Ctags · строки 79–79

```
79 Возвращает OnWidgetAnimationFinishedEvent
```

<a id="sym-1587406"></a>

## FWidgetAnimationState::GetOrCreateLegacyPlayer

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 84 · prototype

```
UUMGSequencePlayer * FWidgetAnimationState::GetOrCreateLegacyPlayer()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584436)

Комментарий исходника

```
Gets a legacy player object for backwards compatibility, lazily created it if needed.
```

<a id="sym-1587407"></a>

## FWidgetAnimationState::GetLegacyPlayer

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 87 · prototype

```
UUMGSequencePlayer * FWidgetAnimationState::GetLegacyPlayer() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584437)

Комментарий исходника

```
Gets a legacy player object for backwards compatibility, returning null if none exists yet.
```

<a id="sym-1587408"></a>

## FWidgetAnimationState::GetAnimationHandle

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 90 · prototype

```
FWidgetAnimationHandle FWidgetAnimationState::GetAnimationHandle() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584438)

Комментарий исходника

```
Gets the widget animation handle for the animation being played.
```

<a id="sym-1587409"></a>

## FWidgetAnimationState::IsPlayingForward

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 93 · prototype

```
bool FWidgetAnimationState::IsPlayingForward() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584439)

Комментарий исходника

```
Gets whether the animation is playing forwards or backwards.
```

<a id="sym-1587410"></a>

## FWidgetAnimationState::GetPlaybackStatus

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 96 · prototype

```
EMovieScenePlayerStatus::Type FWidgetAnimationState::GetPlaybackStatus() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584440)

Комментарий исходника

```
Gets the playback status of the animation.
```

<a id="sym-1587411"></a>

## FWidgetAnimationState::SetPlaybackStatus

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 99 · prototype

```
void FWidgetAnimationState::SetPlaybackStatus(EMovieScenePlayerStatus::Type InPlaybackStatus)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584441)

Комментарий исходника

```
Sets the playback status of the animation.
```

<a id="sym-1587412"></a>

## FWidgetAnimationState::GetCurrentTime

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 102 · prototype

```
FQualifiedFrameTime FWidgetAnimationState::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584442)

Комментарий исходника

```
Gets the current time of the animation.
```

<a id="sym-1587413"></a>

## FWidgetAnimationState::SetCurrentTime

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 105 · prototype

```
void FWidgetAnimationState::SetCurrentTime(float InTime)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584443)

Комментарий исходника

```
Sets the current time of the animation.
```

<a id="sym-1587414"></a>

## FWidgetAnimationState::SetNumLoopsToPlay

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 108 · prototype

```
void FWidgetAnimationState::SetNumLoopsToPlay(int32 InNumLoopsToPlay)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584444)

Комментарий исходника

```
Sets the number of loops to play.
```

<a id="sym-1587415"></a>

## FWidgetAnimationState::SetPlaybackSpeed

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 111 · prototype

```
void FWidgetAnimationState::SetPlaybackSpeed(float PlaybackSpeed)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584445)

Комментарий исходника

```
Sets the animation playback rate.
```

<a id="sym-1587416"></a>

## FWidgetAnimationState::Tick

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 114 · prototype

```
void FWidgetAnimationState::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584433)

Комментарий исходника

```
Update the animation.
```

<a id="sym-1587417"></a>

## FWidgetAnimationState::Play

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 117 · prototype

```
void FWidgetAnimationState::Play(const FWidgetAnimationStatePlayParams & PlayParams)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584446)

Комментарий исходника

```
Begins playing or restarts an animation.
```

<a id="sym-1587418"></a>

## FWidgetAnimationState::Stop

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 120 · prototype

```
void FWidgetAnimationState::Stop()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584447)

Комментарий исходника

```
Stops a running animation and resets time.
```

<a id="sym-1587419"></a>

## FWidgetAnimationState::Pause

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 123 · prototype

```
void FWidgetAnimationState::Pause()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584448)

Комментарий исходника

```
Pauses a running animation.
```

<a id="sym-1587420"></a>

## FWidgetAnimationState::Reverse

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 126 · prototype

```
void FWidgetAnimationState::Reverse()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584449)

Комментарий исходника

```
Reverses a running animation.
```

<a id="sym-1587421"></a>

## FWidgetAnimationState::RemoveEvaluationData

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 129 · prototype

```
void FWidgetAnimationState::RemoveEvaluationData()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584450)

Комментарий исходника

```
Disable this sequence player by removing any of its animation data from the entity manager.
```

<a id="sym-1587422"></a>

## FWidgetAnimationState::TearDown

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 132 · prototype

```
void FWidgetAnimationState::TearDown()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584451)

Комментарий исходника

```
Tears down the animation.
```

<a id="sym-1587423"></a>

## FWidgetAnimationState::IsValid

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 135 · prototype

```
bool FWidgetAnimationState::IsValid() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584452)

Комментарий исходника

```
Returns whether this animation is valid. An uninitialized or torn-down state is not valid.
```

<a id="sym-1587424"></a>

## FWidgetAnimationState::AddReferencedObjects

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 138 · prototype

```
void FWidgetAnimationState::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584453)

Комментарий исходника

```
Collect objects for the GC.
```

<a id="sym-1587425"></a>

## FWidgetAnimationState::NeedsLegacyPlayer

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 142 · prototype

```
bool FWidgetAnimationState::NeedsLegacyPlayer() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584431)

<a id="sym-1587426"></a>

## FWidgetAnimationState::FlushIfPrivateLinker

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 144 · prototype

```
void FWidgetAnimationState::FlushIfPrivateLinker()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584432)

<a id="sym-1587427"></a>

## FWidgetAnimationState::OnBegunPlay

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 146 · prototype

```
void FWidgetAnimationState::OnBegunPlay()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584434)

<a id="sym-1587428"></a>

## FWidgetAnimationState::OnStopped

Source/Runtime/UMG/Public/Animation/WidgetAnimationState.h, строка 147 · prototype

```
void FWidgetAnimationState::OnStopped()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584435)

<a id="sym-1587429"></a>

## FWidgetMaterialHandle::FWidgetMaterialHandle

Source/Runtime/UMG/Public/Animation/WidgetMaterialTrackUtilities.h, строка 16 · function

```
FWidgetMaterialHandle::FWidgetMaterialHandle()
```

AST · строки 16–19

```
17 Инициализирует — : TypeName(NAME_None) , Data(nullptr)
19 Пустое тело функции.
```

<a id="sym-1587430"></a>

## FWidgetMaterialHandle::FWidgetMaterialHandle

Source/Runtime/UMG/Public/Animation/WidgetMaterialTrackUtilities.h, строка 21 · function

```
FWidgetMaterialHandle::FWidgetMaterialHandle(FName InTypeName,void * InData)
```

AST · строки 21–24

```
22 Инициализирует — : TypeName(InTypeName) , Data(InData)
24 Пустое тело функции.
```

<a id="sym-1587431"></a>

## GetTypeHash

Source/Runtime/UMG/Public/Animation/WidgetMaterialTrackUtilities.h, строка 26 · function

```
uint32 GetTypeHash(const FWidgetMaterialHandle & In)
```

AST · строки 26–29

```
28 Возвращает HashCombine(GetTypeHash(In.TypeName), GetTypeHash(In.Data))
```

<a id="sym-1587432"></a>

## operator ==

Source/Runtime/UMG/Public/Animation/WidgetMaterialTrackUtilities.h, строка 30 · function

```
bool operator ==(const FWidgetMaterialHandle & A,const FWidgetMaterialHandle & B)
```

AST · строки 30–33

```
32 Возвращает A.TypeName == B.TypeName && A.Data == B.Data
```

<a id="sym-1587433"></a>

## operator !=

Source/Runtime/UMG/Public/Animation/WidgetMaterialTrackUtilities.h, строка 34 · function

```
bool operator !=(const FWidgetMaterialHandle & A,const FWidgetMaterialHandle & B)
```

AST · строки 34–37

```
36 Возвращает !(A == B)
```

<a id="sym-1587434"></a>

## FWidgetMaterialHandle::IsValid

Source/Runtime/UMG/Public/Animation/WidgetMaterialTrackUtilities.h, строка 40 · function

```
bool FWidgetMaterialHandle::IsValid() const
```

AST · строки 40–40

```
40 Возвращает TypeName != NAME_None && Data != nullptr
```

<a id="sym-1587435"></a>

## FWidgetMaterialHandle::GetMaterial

Source/Runtime/UMG/Public/Animation/WidgetMaterialTrackUtilities.h, строка 43 · prototype

```
UMaterialInterface * FWidgetMaterialHandle::GetMaterial() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584467)

Комментарий исходника

```
Gets the currently bound material
```

<a id="sym-1587436"></a>

## FWidgetMaterialHandle::SetMaterial

Source/Runtime/UMG/Public/Animation/WidgetMaterialTrackUtilities.h, строка 46 · prototype

```
void FWidgetMaterialHandle::SetMaterial(UMaterialInterface * InMaterial,UWidget * OwnerWidget)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584468)

Комментарий исходника

```
Sets the new bound material
```

<a id="sym-1587437"></a>

## FWidgetMaterialPropertyPath::FWidgetMaterialPropertyPath

Source/Runtime/UMG/Public/Animation/WidgetMaterialTrackUtilities.h, строка 57 · function

```
FWidgetMaterialPropertyPath::FWidgetMaterialPropertyPath(const TArray<FProperty * > & InPropertyPath,const FString & InDisplayName)
```

AST · строки 57–60

```
58 Инициализирует — : PropertyPath(InPropertyPath) , DisplayName(InDisplayName)
60 Пустое тело функции.
```

<a id="sym-1587438"></a>

## WidgetMaterialTrackUtilities::GetMaterialHandle

Source/Runtime/UMG/Public/Animation/WidgetMaterialTrackUtilities.h, строка 68 · prototype

```
FWidgetMaterialHandle WidgetMaterialTrackUtilities::GetMaterialHandle(UWidget * Widget,TArrayView<const FName> BrushPropertyNamePath)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584470)

Комментарий исходника

```
Gets a material handle from a property on a widget by the properties FName path.
```

<a id="sym-1587439"></a>

## WidgetMaterialTrackUtilities::GetMaterialBrushPropertyPaths

Source/Runtime/UMG/Public/Animation/WidgetMaterialTrackUtilities.h, строка 71 · prototype

```
void WidgetMaterialTrackUtilities::GetMaterialBrushPropertyPaths(UWidget * Widget,TArray<FWidgetMaterialPropertyPath> & MaterialBrushPropertyPaths)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584472)

Комментарий исходника

```
Gets the property paths on a widget which are slate brush properties, and who's slate brush has a valid material.
```

<a id="sym-1587440"></a>

## WidgetMaterialTrackUtilities::GetTrackNameFromPropertyNamePath

Source/Runtime/UMG/Public/Animation/WidgetMaterialTrackUtilities.h, строка 74 · prototype

```
FName WidgetMaterialTrackUtilities::GetTrackNameFromPropertyNamePath(TArrayView<const FName> PropertyNamePath)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584473)

Комментарий исходника

```
Converts a property name path into a single name which is appropriate for a track name.
```

<a id="sym-1587441"></a>

## UBoolBinding::UBoolBinding

Source/Runtime/UMG/Public/Binding/BoolBinding.h, строка 18 · prototype

```
UBoolBinding::UBoolBinding()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584474)

<a id="sym-1587442"></a>

## UBoolBinding::IsSupportedSource

Source/Runtime/UMG/Public/Binding/BoolBinding.h, строка 20 · prototype

```
bool UBoolBinding::IsSupportedSource(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584475)

<a id="sym-1587443"></a>

## UBoolBinding::IsSupportedDestination

Source/Runtime/UMG/Public/Binding/BoolBinding.h, строка 21 · prototype

```
bool UBoolBinding::IsSupportedDestination(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584476)

<a id="sym-1587444"></a>

## UBoolBinding::GetValue

Source/Runtime/UMG/Public/Binding/BoolBinding.h, строка 24 · prototype

```
bool UBoolBinding::GetValue() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584477)

<a id="sym-1587445"></a>

## UBrushBinding::UBrushBinding

Source/Runtime/UMG/Public/Binding/BrushBinding.h, строка 19 · prototype

```
UBrushBinding::UBrushBinding()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584478)

<a id="sym-1587446"></a>

## UBrushBinding::IsSupportedSource

Source/Runtime/UMG/Public/Binding/BrushBinding.h, строка 21 · prototype

```
bool UBrushBinding::IsSupportedSource(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584480)

<a id="sym-1587447"></a>

## UBrushBinding::IsSupportedDestination

Source/Runtime/UMG/Public/Binding/BrushBinding.h, строка 22 · prototype

```
bool UBrushBinding::IsSupportedDestination(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584479)

<a id="sym-1587448"></a>

## UBrushBinding::GetValue

Source/Runtime/UMG/Public/Binding/BrushBinding.h, строка 25 · prototype

```
FSlateBrush UBrushBinding::GetValue() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584481)

<a id="sym-1587449"></a>

## UCheckedStateBinding::UCheckedStateBinding

Source/Runtime/UMG/Public/Binding/CheckedStateBinding.h, строка 20 · prototype

```
UCheckedStateBinding::UCheckedStateBinding()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584482)

<a id="sym-1587450"></a>

## UCheckedStateBinding::IsSupportedSource

Source/Runtime/UMG/Public/Binding/CheckedStateBinding.h, строка 22 · prototype

```
bool UCheckedStateBinding::IsSupportedSource(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584483)

<a id="sym-1587451"></a>

## UCheckedStateBinding::IsSupportedDestination

Source/Runtime/UMG/Public/Binding/CheckedStateBinding.h, строка 23 · prototype

```
bool UCheckedStateBinding::IsSupportedDestination(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584484)

<a id="sym-1587452"></a>

## UCheckedStateBinding::GetValue

Source/Runtime/UMG/Public/Binding/CheckedStateBinding.h, строка 26 · prototype

```
ECheckBoxState UCheckedStateBinding::GetValue() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584485)

<a id="sym-1587453"></a>

## UColorBinding::UColorBinding

Source/Runtime/UMG/Public/Binding/ColorBinding.h, строка 19 · prototype

```
UColorBinding::UColorBinding()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584486)

<a id="sym-1587454"></a>

## UColorBinding::IsSupportedSource

Source/Runtime/UMG/Public/Binding/ColorBinding.h, строка 21 · prototype

```
bool UColorBinding::IsSupportedSource(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584488)

<a id="sym-1587455"></a>

## UColorBinding::IsSupportedDestination

Source/Runtime/UMG/Public/Binding/ColorBinding.h, строка 22 · prototype

```
bool UColorBinding::IsSupportedDestination(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584487)

<a id="sym-1587456"></a>

## UColorBinding::Bind

Source/Runtime/UMG/Public/Binding/ColorBinding.h, строка 24 · prototype

```
void UColorBinding::Bind(FProperty * Property,FScriptDelegate * Delegate)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584489)

<a id="sym-1587457"></a>

## UColorBinding::GetSlateValue

Source/Runtime/UMG/Public/Binding/ColorBinding.h, строка 27 · prototype

```
FSlateColor UColorBinding::GetSlateValue() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584490)

<a id="sym-1587458"></a>

## UColorBinding::GetLinearValue

Source/Runtime/UMG/Public/Binding/ColorBinding.h, строка 30 · prototype

```
FLinearColor UColorBinding::GetLinearValue() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584491)

<a id="sym-1587459"></a>

## FDynamicPropertyPath::GENERATED_USTRUCT_BODY

Source/Runtime/UMG/Public/Binding/DynamicPropertyPath.h, строка 20 · prototype

```
FDynamicPropertyPath::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1587460"></a>

## FDynamicPropertyPath::FDynamicPropertyPath

Source/Runtime/UMG/Public/Binding/DynamicPropertyPath.h, строка 28 · prototype

```
FDynamicPropertyPath::FDynamicPropertyPath(const FString & Path)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584493)

<a id="sym-1587461"></a>

## FDynamicPropertyPath::FDynamicPropertyPath

Source/Runtime/UMG/Public/Binding/DynamicPropertyPath.h, строка 31 · prototype

```
FDynamicPropertyPath::FDynamicPropertyPath(const TArray<FString> & PropertyChain)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584494)

<a id="sym-1587462"></a>

## FDynamicPropertyPath::GetValue

Source/Runtime/UMG/Public/Binding/DynamicPropertyPath.h, строка 35 · function

```
bool FDynamicPropertyPath::GetValue(UObject * InContainer,T & OutValue) const
```

AST · строки 35–39

```
37 Объявляет — FProperty* OutProperty;
38 Возвращает GetValue<T>(InContainer, OutValue, OutProperty)
```

<a id="sym-1587463"></a>

## FDynamicPropertyPath::GetValue

Source/Runtime/UMG/Public/Binding/DynamicPropertyPath.h, строка 43 · function

```
bool FDynamicPropertyPath::GetValue(UObject * InContainer,T & OutValue,FProperty * & OutProperty) const
```

Возвращает результат PropertyPathHelpers::GetPropertyValue с аргументами InContainer, *this, OutValue, OutProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает PropertyPathHelpers::GetPropertyValue(InContainer, *this, OutValue, OutProperty)
```

<a id="sym-1587464"></a>

## UFloatBinding::UFloatBinding

Source/Runtime/UMG/Public/Binding/FloatBinding.h, строка 18 · prototype

```
UFloatBinding::UFloatBinding()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584495)

<a id="sym-1587465"></a>

## UFloatBinding::IsSupportedSource

Source/Runtime/UMG/Public/Binding/FloatBinding.h, строка 20 · prototype

```
bool UFloatBinding::IsSupportedSource(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584497)

<a id="sym-1587466"></a>

## UFloatBinding::IsSupportedDestination

Source/Runtime/UMG/Public/Binding/FloatBinding.h, строка 21 · prototype

```
bool UFloatBinding::IsSupportedDestination(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584496)

<a id="sym-1587467"></a>

## UFloatBinding::GetValue

Source/Runtime/UMG/Public/Binding/FloatBinding.h, строка 24 · prototype

```
float UFloatBinding::GetValue() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584498)

<a id="sym-1587468"></a>

## UInt32Binding::UInt32Binding

Source/Runtime/UMG/Public/Binding/Int32Binding.h, строка 18 · prototype

```
UInt32Binding::UInt32Binding()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584499)

<a id="sym-1587469"></a>

## UInt32Binding::IsSupportedSource

Source/Runtime/UMG/Public/Binding/Int32Binding.h, строка 20 · prototype

```
bool UInt32Binding::IsSupportedSource(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584501)

<a id="sym-1587470"></a>

## UInt32Binding::IsSupportedDestination

Source/Runtime/UMG/Public/Binding/Int32Binding.h, строка 21 · prototype

```
bool UInt32Binding::IsSupportedDestination(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584500)

<a id="sym-1587471"></a>

## UInt32Binding::GetValue

Source/Runtime/UMG/Public/Binding/Int32Binding.h, строка 24 · prototype

```
int32 UInt32Binding::GetValue() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584502)

<a id="sym-1587472"></a>

## UMouseCursorBinding::UMouseCursorBinding

Source/Runtime/UMG/Public/Binding/MouseCursorBinding.h, строка 19 · prototype

```
UMouseCursorBinding::UMouseCursorBinding()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584503)

<a id="sym-1587473"></a>

## UMouseCursorBinding::IsSupportedSource

Source/Runtime/UMG/Public/Binding/MouseCursorBinding.h, строка 21 · prototype

```
bool UMouseCursorBinding::IsSupportedSource(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584504)

<a id="sym-1587474"></a>

## UMouseCursorBinding::IsSupportedDestination

Source/Runtime/UMG/Public/Binding/MouseCursorBinding.h, строка 22 · prototype

```
bool UMouseCursorBinding::IsSupportedDestination(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584505)

<a id="sym-1587475"></a>

## UMouseCursorBinding::GetValue

Source/Runtime/UMG/Public/Binding/MouseCursorBinding.h, строка 25 · prototype

```
EMouseCursor::Type UMouseCursorBinding::GetValue() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584506)

<a id="sym-1587476"></a>

## UPropertyBinding::UPropertyBinding

Source/Runtime/UMG/Public/Binding/PropertyBinding.h, строка 22 · prototype

```
UPropertyBinding::UPropertyBinding()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584508)

<a id="sym-1587477"></a>

## UPropertyBinding::IsSupportedSource

Source/Runtime/UMG/Public/Binding/PropertyBinding.h, строка 24 · prototype

```
bool UPropertyBinding::IsSupportedSource(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584509)

<a id="sym-1587478"></a>

## UPropertyBinding::IsSupportedDestination

Source/Runtime/UMG/Public/Binding/PropertyBinding.h, строка 25 · prototype

```
bool UPropertyBinding::IsSupportedDestination(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584510)

<a id="sym-1587479"></a>

## UPropertyBinding::Bind

Source/Runtime/UMG/Public/Binding/PropertyBinding.h, строка 27 · prototype

```
void UPropertyBinding::Bind(FProperty * Property,FScriptDelegate * Delegate)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584511)

<a id="sym-1587480"></a>

## FWidgetStateBitfield::FWidgetStateBitfield

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 29 · prototype

```
FWidgetStateBitfield::FWidgetStateBitfield()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584518)

Комментарий исходника

```
Default, will convert to false as a bool
```

<a id="sym-1587481"></a>

## FWidgetStateBitfield::FWidgetStateBitfield

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 32 · prototype

```
FWidgetStateBitfield::FWidgetStateBitfield(const FName InStateName)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584519)

Комментарий исходника

```
Interprets name as binary state on
```

<a id="sym-1587482"></a>

## FWidgetStateBitfield::FWidgetStateBitfield

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 36 · prototype

```
FWidgetStateBitfield::FWidgetStateBitfield(const FName InStateName,const uint8 InValue)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584520)

Комментарий исходника

```
Interprets name value pair as enum state
```

<a id="sym-1587483"></a>

## FWidgetStateBitfield::operator ~

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 43 · prototype

```
FWidgetStateBitfield FWidgetStateBitfield::operator ~() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584521)

Комментарий исходника

```
Negation of binary and enum states, maintains enum state usage, but marks states as not allowed.
```

<a id="sym-1587484"></a>

## FWidgetStateBitfield::Intersect

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 51 · prototype

```
FWidgetStateBitfield FWidgetStateBitfield::Intersect(const FWidgetStateBitfield & Rhs) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584522)

Комментарий исходника

```
Intersection of binary and enum states, with union on enum state usage so enum state mismatches can fail
Intersections will remove not allowed enum states, allowing for failure on bool conversion due to empty used states.
Approximation of bitwise '&'. Non-commutative, will use LHS enum state set if RHS does not use enum. Additionally,
if the RHS has binary states & the LHS does not meet those, all enum states will be marked unused to ensure failure
```

<a id="sym-1587485"></a>

## FWidgetStateBitfield::Union

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 58 · prototype

```
FWidgetStateBitfield FWidgetStateBitfield::Union(const FWidgetStateBitfield & Rhs) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584523)

Комментарий исходника

```
Union of binary and enum states, allows for a single enum state to have multiple values in a bitfield.
Unions will grow enum state set if allowance is same, otherwise the allowed set is maintained.
Approximation of bitwise '|'. Commutative.
```

<a id="sym-1587486"></a>

## FWidgetStateBitfield::operator bool

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 63 · prototype

```
FWidgetStateBitfield::operator bool() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584524)

Комментарий исходника

```
True if any binary or enum state is set, and no empty used enum states exist
```

<a id="sym-1587487"></a>

## FWidgetStateBitfield::HasBinaryStates

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 66 · prototype

```
bool FWidgetStateBitfield::HasBinaryStates() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584525)

Комментарий исходника

```
True if any binary state is set
```

<a id="sym-1587488"></a>

## FWidgetStateBitfield::HasEnumStates

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 70 · prototype

```
bool FWidgetStateBitfield::HasEnumStates() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584526)

Комментарий исходника

```
True if any enum state is used, does not indicate if state is actually set. Use 'HasEmptyUsedEnumStates' for that.
```

<a id="sym-1587489"></a>

## FWidgetStateBitfield::HasEmptyUsedEnumStates

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 74 · prototype

```
bool FWidgetStateBitfield::HasEmptyUsedEnumStates() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584527)

Комментарий исходника

```
True if any enum used enum states are empty, usually indicating a failed '&' test
```

<a id="sym-1587490"></a>

## FWidgetStateBitfield::HasAnyFlags

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 83 · prototype

```
bool FWidgetStateBitfield::HasAnyFlags(const FWidgetStateBitfield & InBitfield) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584528)

Комментарий исходника

```
True if any state flag is met
```

<a id="sym-1587491"></a>

## FWidgetStateBitfield::HasAllFlags

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 86 · prototype

```
bool FWidgetStateBitfield::HasAllFlags(const FWidgetStateBitfield & InBitfield) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584529)

Комментарий исходника

```
True if all state flags are met
```

<a id="sym-1587492"></a>

## FWidgetStateBitfield::HasAnyBinaryFlags

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 89 · prototype

```
bool FWidgetStateBitfield::HasAnyBinaryFlags(const FWidgetStateBitfield & InBitfield) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584530)

Комментарий исходника

```
True if any binary state flag is met
```

<a id="sym-1587493"></a>

## FWidgetStateBitfield::HasAllBinaryFlags

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 92 · prototype

```
bool FWidgetStateBitfield::HasAllBinaryFlags(const FWidgetStateBitfield & InBitfield) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584531)

Комментарий исходника

```
True if all binary state flags are met
```

<a id="sym-1587494"></a>

## FWidgetStateBitfield::HasAnyEnumFlags

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 96 · prototype

```
bool FWidgetStateBitfield::HasAnyEnumFlags(const FWidgetStateBitfield & InBitfield) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584532)

Комментарий исходника

```
True if any enum state flag is met
```

<a id="sym-1587495"></a>

## FWidgetStateBitfield::HasAllEnumFlags

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 100 · prototype

```
bool FWidgetStateBitfield::HasAllEnumFlags(const FWidgetStateBitfield & InBitfield) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584533)

Комментарий исходника

```
True if all enum state flags are met
```

<a id="sym-1587496"></a>

## FWidgetStateBitfield::SetState

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 105 · prototype

```
void FWidgetStateBitfield::SetState(const FWidgetStateBitfield & InBitfield)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584534)

Комментарий исходника

```
Set state to given value, just calls assignment operator for you
```

<a id="sym-1587497"></a>

## FWidgetStateBitfield::NegateStates

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 108 · prototype

```
void FWidgetStateBitfield::NegateStates()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584535)

Комментарий исходника

```
Negate both binary and enum states
```

<a id="sym-1587498"></a>

## FWidgetStateBitfield::SetBinaryState

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 116 · prototype

```
void FWidgetStateBitfield::SetBinaryState(uint8 BinaryStateIndex,bool BinaryStateValue)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584536)

Комментарий исходника

```
Set binary state to given value

@param BinaryStateIndex Index for Binary state to assign value to
@param BinaryStateValue Value to assign for given Binary state
```

<a id="sym-1587499"></a>

## FWidgetStateBitfield::SetBinaryState

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 124 · prototype

```
void FWidgetStateBitfield::SetBinaryState(const FWidgetStateBitfield & BinaryStateBitfield,bool BinaryStateValue)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584537)

Комментарий исходника

```
Set Binary state to given value, using a bitfield to indicate states that should be changed

@param BinaryStateBitfield state bitfield, all marked states will be set with given value
@param BinaryStateValue Value to assign for given Binary state
```

<a id="sym-1587500"></a>

## FWidgetStateBitfield::SetBinaryStateSlow

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 127 · prototype

```
void FWidgetStateBitfield::SetBinaryStateSlow(FName BinaryStateName,bool BinaryStateValue)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584538)

Комментарий исходника

```
Set Binary state to given value, slow version w/ FName map lookup
```

<a id="sym-1587501"></a>

## FWidgetStateBitfield::NegateBinaryStates

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 130 · prototype

```
void FWidgetStateBitfield::NegateBinaryStates()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584539)

Комментарий исходника

```
Negate only binary states
```

<a id="sym-1587502"></a>

## FWidgetStateBitfield::SetEnumState

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 139 · prototype

```
void FWidgetStateBitfield::SetEnumState(uint8 EnumStateIndex,uint8 EnumStateValue)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584540)

Комментарий исходника

```
Set enum state to given value, clearing all existing values for that state  

@param EnumStateIndex Index for enum state to assign value to
@param EnumStateValue Value to assign for given enum state
```

<a id="sym-1587503"></a>

## FWidgetStateBitfield::SetEnumState

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 147 · prototype

```
void FWidgetStateBitfield::SetEnumState(const FWidgetStateBitfield & EnumStateBitfield)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584541)

Комментарий исходника

```
Set enum state to given value, clearing all existing values for states in use

@param EnumStateBitfield state bitfield, all used states will copy-overwrite current enum state
```

<a id="sym-1587504"></a>

## FWidgetStateBitfield::SetEnumStateSlow

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 151 · prototype

```
void FWidgetStateBitfield::SetEnumStateSlow(FName EnumStateName,uint8 EnumStateValue)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584542)

Комментарий исходника

```
Set enum state to given value, clearing all existing values for that state, slow version w/ FName map lookup
```

<a id="sym-1587505"></a>

## FWidgetStateBitfield::ClearEnumState

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 159 · prototype

```
void FWidgetStateBitfield::ClearEnumState(const FWidgetStateBitfield & EnumStateBitfield)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584543)

Комментарий исходника

```
Clear all existing values for given states & mark the states unused

@param EnumStateBitfield state bitfield, all used states will be cleared
```

<a id="sym-1587506"></a>

## FWidgetStateBitfield::ClearEnumState

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 167 · prototype

```
void FWidgetStateBitfield::ClearEnumState(uint8 EnumStateIndex)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584544)

Комментарий исходника

```
Clear all existing values for given state & mark the state unused

@param EnumStateIndex Index for enum state to mark as unused
```

<a id="sym-1587507"></a>

## FWidgetStateBitfield::ClearEnumState

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 171 · prototype

```
void FWidgetStateBitfield::ClearEnumState(FName EnumStateName)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584545)

Комментарий исходника

```
Clear all existing values for given state & mark the state unused, slow version w/ map lookup
```

<a id="sym-1587508"></a>

## FWidgetStateBitfield::NegateEnumStates

Source/Runtime/UMG/Public/Binding/States/WidgetStateBitfield.h, строка 175 · prototype

```
void FWidgetStateBitfield::NegateEnumStates()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584546)

Комментарий исходника

```
Negate only enum states, does not change usage, but marks existing values as not allowed
```

<a id="sym-1587509"></a>

## UWidgetBinaryStateRegistration::UWidgetBinaryStateRegistration

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 27 · prototype

```
UWidgetBinaryStateRegistration::UWidgetBinaryStateRegistration()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1587510"></a>

## UWidgetBinaryStateRegistration::~UWidgetBinaryStateRegistration

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 28 · prototype

```
UWidgetBinaryStateRegistration::~UWidgetBinaryStateRegistration()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1587511"></a>

## UWidgetBinaryStateRegistration::GetStateName

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 31 · prototype

```
FName UWidgetBinaryStateRegistration::GetStateName() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584547)

Комментарий исходника

```
Called once during WidgetStateSettings initialization to get this widget state's name
```

<a id="sym-1587512"></a>

## UWidgetBinaryStateRegistration::GetRegisteredWidgetState

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 34 · prototype

```
bool UWidgetBinaryStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584548)

Комментарий исходника

```
Called on widget registration to correctly initialize widget state based on the current widget
```

<a id="sym-1587513"></a>

## UWidgetBinaryStateRegistration::InitializeStaticBitfields

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 40 · prototype

```
void UWidgetBinaryStateRegistration::InitializeStaticBitfields() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584549)

Комментарий исходника

```
Called to give CDO chance to initialize any static state bitfields that might be declared for convenience
```

<a id="sym-1587514"></a>

## UWidgetHoveredStateRegistration::GetStateName

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 56 · prototype

```
FName UWidgetHoveredStateRegistration::GetStateName() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584550)

Комментарий исходника

```
~ Begin UWidgetBinaryStateRegistration Interface.
```

<a id="sym-1587515"></a>

## UWidgetHoveredStateRegistration::GetRegisteredWidgetState

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 57 · prototype

```
bool UWidgetHoveredStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584551)

<a id="sym-1587516"></a>

## UWidgetHoveredStateRegistration::InitializeStaticBitfields

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 64 · prototype

```
void UWidgetHoveredStateRegistration::InitializeStaticBitfields() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584552)

Комментарий исходника

```
~ Begin UWidgetBinaryStateRegistration Interface.
```

<a id="sym-1587517"></a>

## UWidgetPressedStateRegistration::GetStateName

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 81 · prototype

```
FName UWidgetPressedStateRegistration::GetStateName() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584553)

Комментарий исходника

```
~ Begin UWidgetBinaryStateRegistration Interface.
```

<a id="sym-1587518"></a>

## UWidgetPressedStateRegistration::GetRegisteredWidgetState

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 82 · prototype

```
bool UWidgetPressedStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584554)

<a id="sym-1587519"></a>

## UWidgetPressedStateRegistration::InitializeStaticBitfields

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 89 · prototype

```
void UWidgetPressedStateRegistration::InitializeStaticBitfields() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584555)

Комментарий исходника

```
~ Begin UWidgetBinaryStateRegistration Interface.
```

<a id="sym-1587520"></a>

## UWidgetDisabledStateRegistration::GetStateName

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 106 · prototype

```
FName UWidgetDisabledStateRegistration::GetStateName() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584556)

Комментарий исходника

```
~ Begin UWidgetBinaryStateRegistration Interface.
```

<a id="sym-1587521"></a>

## UWidgetDisabledStateRegistration::GetRegisteredWidgetState

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 107 · prototype

```
bool UWidgetDisabledStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584557)

<a id="sym-1587522"></a>

## UWidgetDisabledStateRegistration::InitializeStaticBitfields

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 114 · prototype

```
void UWidgetDisabledStateRegistration::InitializeStaticBitfields() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584558)

Комментарий исходника

```
~ Begin UWidgetBinaryStateRegistration Interface.
```

<a id="sym-1587523"></a>

## UWidgetSelectedStateRegistration::GetStateName

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 131 · prototype

```
FName UWidgetSelectedStateRegistration::GetStateName() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584559)

Комментарий исходника

```
~ Begin UWidgetBinaryStateRegistration Interface.
```

<a id="sym-1587524"></a>

## UWidgetSelectedStateRegistration::GetRegisteredWidgetState

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 132 · prototype

```
bool UWidgetSelectedStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584560)

<a id="sym-1587525"></a>

## UWidgetSelectedStateRegistration::InitializeStaticBitfields

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 139 · prototype

```
void UWidgetSelectedStateRegistration::InitializeStaticBitfields() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584561)

Комментарий исходника

```
~ Begin UWidgetBinaryStateRegistration Interface.
```

<a id="sym-1587526"></a>

## UWidgetEnumStateRegistration::UWidgetEnumStateRegistration

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 152 · prototype

```
UWidgetEnumStateRegistration::UWidgetEnumStateRegistration()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1587527"></a>

## UWidgetEnumStateRegistration::~UWidgetEnumStateRegistration

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 153 · prototype

```
UWidgetEnumStateRegistration::~UWidgetEnumStateRegistration()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1587528"></a>

## UWidgetEnumStateRegistration::GetStateName

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 156 · prototype

```
FName UWidgetEnumStateRegistration::GetStateName() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584562)

Комментарий исходника

```
Called once during WidgetStateSettings initialization to get this widget state's name
```

<a id="sym-1587529"></a>

## UWidgetEnumStateRegistration::GetRegisteredWidgetUsesState

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 159 · prototype

```
bool UWidgetEnumStateRegistration::GetRegisteredWidgetUsesState(const UWidget * InWidget) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584563)

Комментарий исходника

```
Called on widget registration to determine if this widget uses the given state
```

<a id="sym-1587530"></a>

## UWidgetEnumStateRegistration::GetRegisteredWidgetState

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 162 · prototype

```
uint8 UWidgetEnumStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584564)

Комментарий исходника

```
Called on widget registration to correctly initialize widget state based on the current widget
```

<a id="sym-1587531"></a>

## UWidgetEnumStateRegistration::InitializeStaticBitfields

Source/Runtime/UMG/Public/Binding/States/WidgetStateRegistration.h, строка 168 · prototype

```
void UWidgetEnumStateRegistration::InitializeStaticBitfields() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584565)

Комментарий исходника

```
Called to give CDO chance to initialize any static state bitfields that might be declared for convenience
```

<a id="sym-1587532"></a>

## UWidgetStateSettings::Get

Source/Runtime/UMG/Public/Binding/States/WidgetStateSettings.h, строка 32 · function

```
const UWidgetStateSettings * UWidgetStateSettings::Get()
```

AST · строки 32–35

```
34 Возвращает GetDefault<UWidgetStateSettings>()
```

<a id="sym-1587533"></a>

## UWidgetStateSettings::PostInitProperties

Source/Runtime/UMG/Public/Binding/States/WidgetStateSettings.h, строка 38 · prototype

```
void UWidgetStateSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584566)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1587534"></a>

## UWidgetStateSettings::GetAllStateNames

Source/Runtime/UMG/Public/Binding/States/WidgetStateSettings.h, строка 44 · prototype

```
void UWidgetStateSettings::GetAllStateNames(TArray<FName> & OutStateNames) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584567)

Комментарий исходника

```
Obtain a list of all known States.
```

<a id="sym-1587535"></a>

## UWidgetStateSettings::GetBinaryStateNames

Source/Runtime/UMG/Public/Binding/States/WidgetStateSettings.h, строка 47 · prototype

```
void UWidgetStateSettings::GetBinaryStateNames(TArray<FName> & OutBinaryStateNames) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584568)

Комментарий исходника

```
Obtain a list of all known Binary States.
```

<a id="sym-1587536"></a>

## UWidgetStateSettings::GetEnumStateNames

Source/Runtime/UMG/Public/Binding/States/WidgetStateSettings.h, строка 50 · prototype

```
void UWidgetStateSettings::GetEnumStateNames(TArray<FName> & OutEnumStateNames) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584569)

Комментарий исходника

```
Obtain a list of all known Enum States.
```

<a id="sym-1587537"></a>

## UWidgetStateSettings::GetBinaryStateIndex

Source/Runtime/UMG/Public/Binding/States/WidgetStateSettings.h, строка 53 · prototype

```
uint8 UWidgetStateSettings::GetBinaryStateIndex(const FName InBinaryStateName) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584570)

Комментарий исходника

```
Get Index corresponding to this binary state, which may dynamically change - but not within a game session.
```

<a id="sym-1587538"></a>

## UWidgetStateSettings::GetEnumStateIndex

Source/Runtime/UMG/Public/Binding/States/WidgetStateSettings.h, строка 56 · prototype

```
uint8 UWidgetStateSettings::GetEnumStateIndex(const FName InEnumStateName) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584571)

Комментарий исходника

```
Get Index corresponding to this enum state, which may dynamically change - but not within a game session.
```

<a id="sym-1587539"></a>

## UWidgetStateSettings::GetBinaryStateName

Source/Runtime/UMG/Public/Binding/States/WidgetStateSettings.h, строка 59 · prototype

```
FName UWidgetStateSettings::GetBinaryStateName(const uint8 InBinaryStateIndex) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584572)

Комментарий исходника

```
Get Name corresponding to this binary state index, which may dynamically change - but not within a game session.
```

<a id="sym-1587540"></a>

## UWidgetStateSettings::GetEnumStateName

Source/Runtime/UMG/Public/Binding/States/WidgetStateSettings.h, строка 62 · prototype

```
FName UWidgetStateSettings::GetEnumStateName(const uint8 InEnumStateIndex) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584573)

Комментарий исходника

```
Get Name corresponding to this enum state index, which may dynamically change - but not within a game session.
```

<a id="sym-1587541"></a>

## UWidgetStateSettings::GetInitialRegistrationBitfield

Source/Runtime/UMG/Public/Binding/States/WidgetStateSettings.h, строка 65 · prototype

```
FWidgetStateBitfield UWidgetStateSettings::GetInitialRegistrationBitfield(const UWidget * InWidget) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584574)

Комментарий исходника

```
Gets bitfield of widget based on current state and given on registration state initializers
```

<a id="sym-1587542"></a>

## UTextBinding::IsSupportedSource

Source/Runtime/UMG/Public/Binding/TextBinding.h, строка 18 · prototype

```
bool UTextBinding::IsSupportedSource(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584576)

<a id="sym-1587543"></a>

## UTextBinding::IsSupportedDestination

Source/Runtime/UMG/Public/Binding/TextBinding.h, строка 19 · prototype

```
bool UTextBinding::IsSupportedDestination(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584575)

<a id="sym-1587544"></a>

## UTextBinding::Bind

Source/Runtime/UMG/Public/Binding/TextBinding.h, строка 21 · prototype

```
void UTextBinding::Bind(FProperty * Property,FScriptDelegate * Delegate)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584577)

<a id="sym-1587545"></a>

## UTextBinding::GetTextValue

Source/Runtime/UMG/Public/Binding/TextBinding.h, строка 24 · prototype

```
FText UTextBinding::GetTextValue() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584578)

<a id="sym-1587546"></a>

## UTextBinding::GetStringValue

Source/Runtime/UMG/Public/Binding/TextBinding.h, строка 27 · prototype

```
FString UTextBinding::GetStringValue() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584579)

<a id="sym-1587547"></a>

## UVisibilityBinding::UVisibilityBinding

Source/Runtime/UMG/Public/Binding/VisibilityBinding.h, строка 21 · prototype

```
UVisibilityBinding::UVisibilityBinding()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584580)

<a id="sym-1587548"></a>

## UVisibilityBinding::IsSupportedSource

Source/Runtime/UMG/Public/Binding/VisibilityBinding.h, строка 23 · prototype

```
bool UVisibilityBinding::IsSupportedSource(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584581)

<a id="sym-1587549"></a>

## UVisibilityBinding::IsSupportedDestination

Source/Runtime/UMG/Public/Binding/VisibilityBinding.h, строка 24 · prototype

```
bool UVisibilityBinding::IsSupportedDestination(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584582)

<a id="sym-1587550"></a>

## UVisibilityBinding::GetValue

Source/Runtime/UMG/Public/Binding/VisibilityBinding.h, строка 27 · prototype

```
ESlateVisibility UVisibilityBinding::GetValue() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584583)

<a id="sym-1587551"></a>

## UWidgetBinding::UWidgetBinding

Source/Runtime/UMG/Public/Binding/WidgetBinding.h, строка 20 · prototype

```
UWidgetBinding::UWidgetBinding()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584584)

<a id="sym-1587552"></a>

## UWidgetBinding::IsSupportedSource

Source/Runtime/UMG/Public/Binding/WidgetBinding.h, строка 22 · prototype

```
bool UWidgetBinding::IsSupportedSource(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584586)

<a id="sym-1587553"></a>

## UWidgetBinding::IsSupportedDestination

Source/Runtime/UMG/Public/Binding/WidgetBinding.h, строка 23 · prototype

```
bool UWidgetBinding::IsSupportedDestination(FProperty * Property) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584585)

<a id="sym-1587554"></a>

## UWidgetBinding::GetValue

Source/Runtime/UMG/Public/Binding/WidgetBinding.h, строка 26 · prototype

```
UWidget * UWidgetBinding::GetValue() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584587)

<a id="sym-1587555"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Blueprint/AsyncTaskDownloadImage.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FDownloadImageDelegate,UTexture2DDynamic *,Texture)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FDownloadImageDelegate,UTexture2DDynamic *,Texture). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1587556"></a>

## UAsyncTaskDownloadImage::DownloadImage

Source/Runtime/UMG/Public/Blueprint/AsyncTaskDownloadImage.h, строка 23 · prototype

```
UAsyncTaskDownloadImage * UAsyncTaskDownloadImage::DownloadImage(FString URL)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584596)

<a id="sym-1587557"></a>

## UAsyncTaskDownloadImage::Start

Source/Runtime/UMG/Public/Blueprint/AsyncTaskDownloadImage.h, строка 35 · prototype

```
void UAsyncTaskDownloadImage::Start(FString URL)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584597)

<a id="sym-1587558"></a>

## UAsyncTaskDownloadImage::HandleImageRequest

Source/Runtime/UMG/Public/Blueprint/AsyncTaskDownloadImage.h, строка 40 · prototype

```
void UAsyncTaskDownloadImage::HandleImageRequest(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584598)

Комментарий исходника

```
Handles image requests coming from the web
```

<a id="sym-1587559"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Blueprint/DragDropOperation.h, строка 28 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnDragDropMulticast,UDragDropOperation *,Operation)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDragDropMulticast,UDragDropOperation *,Operation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1587560"></a>

## UDragDropOperation::ConvertSlateDropZoneToUMG

Source/Runtime/UMG/Public/Blueprint/DragDropOperation.h, строка 60 · prototype

```
EUMGItemDropZone UDragDropOperation::ConvertSlateDropZoneToUMG(TOptional<EItemDropZone> DropZone)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586563)

<a id="sym-1587561"></a>

## UDragDropOperation::Drop

Source/Runtime/UMG/Public/Blueprint/DragDropOperation.h, строка 105 · prototype

```
void UDragDropOperation::Drop(const FPointerEvent & PointerEvent)
```

Явное объявление · строки 105–105

```
105 Событие UDragDropOperation::Drop допускает переопределение в Blueprint. Нативная точка реализации — Drop_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1587.md#sym-1586564)

<a id="sym-1587562"></a>

## UDragDropOperation::DragCancelled

Source/Runtime/UMG/Public/Blueprint/DragDropOperation.h, строка 109 · prototype

```
void UDragDropOperation::DragCancelled(const FPointerEvent & PointerEvent)
```

Явное объявление · строки 109–109

```
109 Событие UDragDropOperation::DragCancelled допускает переопределение в Blueprint. Нативная точка реализации — DragCancelled_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1587.md#sym-1586565)

<a id="sym-1587563"></a>

## UDragDropOperation::Dragged

Source/Runtime/UMG/Public/Blueprint/DragDropOperation.h, строка 113 · prototype

```
void UDragDropOperation::Dragged(const FPointerEvent & PointerEvent)
```

Явное объявление · строки 113–113

```
113 Событие UDragDropOperation::Dragged допускает переопределение в Blueprint. Нативная точка реализации — Dragged_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1587.md#sym-1586566)

<a id="sym-1587564"></a>

## UGameViewportSubsystem::Initialize

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 58 · prototype

```
void UGameViewportSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584601)

Комментарий исходника

```
~ Begin Subsystem
```

<a id="sym-1587565"></a>

## UGameViewportSubsystem::Deinitialize

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 59 · prototype

```
void UGameViewportSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584602)

<a id="sym-1587566"></a>

## UGameViewportSubsystem::Get

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 62 · prototype

```
UGameViewportSubsystem * UGameViewportSubsystem::Get()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584604)

<a id="sym-1587567"></a>

## UGameViewportSubsystem::Get

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 65 · prototype

```
UGameViewportSubsystem * UGameViewportSubsystem::Get(UWorld * World)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584603)

<a id="sym-1587568"></a>

## UGameViewportSubsystem::IsWidgetAdded

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 70 · prototype

```
bool UGameViewportSubsystem::IsWidgetAdded(const UWidget * Widget) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584605)

Комментарий исходника

```
@return true if the widget was added to the viewport using AddWidget or AddWidgetForPlayer.
```

<a id="sym-1587569"></a>

## UGameViewportSubsystem::AddWidget

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 74 · prototype

```
bool UGameViewportSubsystem::AddWidget(UWidget * Widget,FGameViewportWidgetSlot Slot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584606)

Комментарий исходника

```
Adds it to the game's viewport.
```

<a id="sym-1587570"></a>

## UGameViewportSubsystem::AddWidgetForPlayer

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 81 · prototype

```
bool UGameViewportSubsystem::AddWidgetForPlayer(UWidget * Widget,ULocalPlayer * Player,FGameViewportWidgetSlot Slot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584607)

Комментарий исходника

```
Adds the widget to the game's viewport in the section dedicated to the player. This is valuable in a split screen
game where you need to only show a widget over a player's portion of the viewport.
```

<a id="sym-1587571"></a>

## UGameViewportSubsystem::RemoveWidget

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 85 · prototype

```
void UGameViewportSubsystem::RemoveWidget(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584609)

Комментарий исходника

```
Removes the widget from the viewport.
```

<a id="sym-1587572"></a>

## UGameViewportSubsystem::GetWidgetSlot

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 89 · prototype

```
FGameViewportWidgetSlot UGameViewportSubsystem::GetWidgetSlot(const UWidget * Widget) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584611)

Комментарий исходника

```
The slot info from previously added widget or info that is store for later.
```

<a id="sym-1587573"></a>

## UGameViewportSubsystem::SetWidgetSlot

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 93 · prototype

```
void UGameViewportSubsystem::SetWidgetSlot(UWidget * Widget,FGameViewportWidgetSlot Slot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584612)

Комментарий исходника

```
Update the slot info of a previously added widget or Store the slot info for later use.
```

<a id="sym-1587574"></a>

## UGameViewportSubsystem::DECLARE_EVENT_TwoParams

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 96 · prototype

```
UGameViewportSubsystem::DECLARE_EVENT_TwoParams(UGameViewportSubsystem,FWidgetAddedEvent,UWidget *,ULocalPlayer *)
```

Явное объявление · строки 96–96

```
Объявляет событие. Аргументы объявления — (UGameViewportSubsystem,FWidgetAddedEvent,UWidget *,ULocalPlayer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1587575"></a>

## UGameViewportSubsystem::DECLARE_EVENT_OneParam

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 100 · prototype

```
UGameViewportSubsystem::DECLARE_EVENT_OneParam(UGameViewportSubsystem,FWidgetRemovedEvent,UWidget *)
```

Явное объявление · строки 100–100

```
Объявляет событие. Аргументы объявления — (UGameViewportSubsystem,FWidgetRemovedEvent,UWidget *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1587576"></a>

## UGameViewportSubsystem::SetWidgetSlotPosition

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 112 · prototype

```
FGameViewportWidgetSlot UGameViewportSubsystem::SetWidgetSlotPosition(FGameViewportWidgetSlot Slot,const UWidget * Widget,FVector2D Position,bool bRemoveDPIScale)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

[Разбор связанной реализации](symbols-1585.md#sym-1584613)

Комментарий исходника

```
Helper function to set the position in the viewport for the Slot.
@param Position The 2D position to set the widget to in the viewport.
@param bRemoveDPIScale If you've already calculated inverse DPI, set this to false.
Otherwise inverse DPI is applied to the position so that when the location is scaled
by DPI, it ends up in the expected position.
```

<a id="sym-1587577"></a>

## UGameViewportSubsystem::SetWidgetSlotDesiredSize

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 118 · prototype

```
FGameViewportWidgetSlot UGameViewportSubsystem::SetWidgetSlotDesiredSize(FGameViewportWidgetSlot Slot,FVector2D Size)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584614)

Комментарий исходника

```
Helper function to set the desired size in the viewport for the Slot.
```

<a id="sym-1587578"></a>

## UGameViewportSubsystem::AddToScreen

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 130 · prototype

```
bool UGameViewportSubsystem::AddToScreen(UWidget * Widget,ULocalPlayer * Player,FGameViewportWidgetSlot & Slot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584608)

<a id="sym-1587579"></a>

## UGameViewportSubsystem::RemoveWidgetInternal

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 131 · prototype

```
void UGameViewportSubsystem::RemoveWidgetInternal(UWidget * Widget,const TWeakPtr<SConstraintCanvas> & FullScreenWidget,const TWeakObjectPtr<ULocalPlayer> & LocalPlayer)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584610)

<a id="sym-1587580"></a>

## UGameViewportSubsystem::HandleWorldCleanup

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 132 · prototype

```
void UGameViewportSubsystem::HandleWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResoures)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584615)

<a id="sym-1587581"></a>

## UGameViewportSubsystem::HandleRemoveWorld

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 133 · prototype

```
void UGameViewportSubsystem::HandleRemoveWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584616)

<a id="sym-1587582"></a>

## UGameViewportSubsystem::HandleLevelRemovedFromWorld

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 134 · prototype

```
void UGameViewportSubsystem::HandleLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584617)

<a id="sym-1587583"></a>

## UGameViewportSubsystem::GetFullScreenOffsetForWidget

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 136 · prototype

```
FMargin UGameViewportSubsystem::GetFullScreenOffsetForWidget(UWidget * Widget) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1587584"></a>

## UGameViewportSubsystem::GetOffsetAttribute

Source/Runtime/UMG/Public/Blueprint/GameViewportSubsystem.h, строка 137 · prototype

```
TPair<FMargin,bool> UGameViewportSubsystem::GetOffsetAttribute(UWidget * Widget,const FGameViewportWidgetSlot & Slot) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1587585"></a>

## IUserListEntry::IsListItemSelected

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 32 · prototype

```
bool IUserListEntry::IsListItemSelected() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584627)

Комментарий исходника

```
Returns true if the item represented by this entry is currently selected in the owning list view.
```

<a id="sym-1587586"></a>

## IUserListEntry::IsListItemExpanded

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 35 · prototype

```
bool IUserListEntry::IsListItemExpanded() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584628)

Комментарий исходника

```
Returns true if the item represented by this entry is currently expanded and showing its children. Tree view entries only.
```

<a id="sym-1587587"></a>

## IUserListEntry::GetOwningListView

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 38 · prototype

```
UListViewBase * IUserListEntry::GetOwningListView() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584629)

Комментарий исходника

```
Returns the list view that contains this entry.
```

<a id="sym-1587588"></a>

## IUserListEntry::IsListItemSelectable

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 45 · function

```
bool IUserListEntry::IsListItemSelectable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1587589"></a>

## IUserListEntry::ReleaseEntry

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 49 · prototype

```
void IUserListEntry::ReleaseEntry(UUserWidget & ListEntryWidget)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584619)

Комментарий исходника

```
Functionality largely for "internal" use/plumbing - see SObjectTableRow's usage. You shouldn't have any cause to call these directly.
```

<a id="sym-1587590"></a>

## IUserListEntry::UpdateItemSelection

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 50 · prototype

```
void IUserListEntry::UpdateItemSelection(UUserWidget & ListEntryWidget,bool bIsSelected)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584620)

<a id="sym-1587591"></a>

## IUserListEntry::UpdateItemExpansion

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 51 · prototype

```
void IUserListEntry::UpdateItemExpansion(UUserWidget & ListEntryWidget,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584621)

<a id="sym-1587592"></a>

## IUserListEntry::UpdateEntryDropIndicator

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 52 · prototype

```
void IUserListEntry::UpdateEntryDropIndicator(UUserWidget & ListEntryWidget,TOptional<EItemDropZone> DropZone)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584622)

<a id="sym-1587593"></a>

## IUserListEntry::UpdateEntryDragOverState

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 53 · prototype

```
void IUserListEntry::UpdateEntryDragOverState(UUserWidget & ListEntryWidget,bool bIsDraggingOver)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584623)

<a id="sym-1587594"></a>

## IUserListEntry::EndEntryDropOperation

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 54 · prototype

```
void IUserListEntry::EndEntryDropOperation(UUserWidget & ListEntryWidget,bool bSuccess)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584624)

<a id="sym-1587595"></a>

## IUserListEntry::HandleEntryDropped

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 55 · prototype

```
void IUserListEntry::HandleEntryDropped(UUserWidget & ListEntryWidget,UDragDropOperation * Operation)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584626)

<a id="sym-1587596"></a>

## IUserListEntry::HandleEntryDragged

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 56 · prototype

```
void IUserListEntry::HandleEntryDragged(UUserWidget & ListEntryWidget,UDragDropOperation * Operation)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584625)

<a id="sym-1587597"></a>

## IUserListEntry::NativeOnItemSelectionChanged

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 63 · prototype

```
void IUserListEntry::NativeOnItemSelectionChanged(bool bIsSelected)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584631)

Комментарий исходника

```
These follow the same pattern as the NativeOn[X] methods in UUserWidget - super calls are expected in order to route the event to BP.
See the BP events below for descriptions.
```

<a id="sym-1587598"></a>

## IUserListEntry::NativeOnItemExpansionChanged

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 64 · prototype

```
void IUserListEntry::NativeOnItemExpansionChanged(bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584632)

<a id="sym-1587599"></a>

## IUserListEntry::NativeOnEntryReleased

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 65 · prototype

```
void IUserListEntry::NativeOnEntryReleased()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584630)

<a id="sym-1587600"></a>

## IUserListEntry::BP_OnItemSelectionChanged

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 69 · prototype

```
void IUserListEntry::BP_OnItemSelectionChanged(bool bIsSelected)
```

Явное объявление · строки 69–69

```
69 Объявляет событие IUserListEntry::BP_OnItemSelectionChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587601"></a>

## IUserListEntry::BP_OnItemExpansionChanged

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 73 · prototype

```
void IUserListEntry::BP_OnItemExpansionChanged(bool bIsExpanded)
```

Явное объявление · строки 73–73

```
73 Объявляет событие IUserListEntry::BP_OnItemExpansionChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587602"></a>

## IUserListEntry::BP_OnEntryReleased

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 77 · prototype

```
void IUserListEntry::BP_OnEntryReleased()
```

Явное объявление · строки 77–77

```
77 Объявляет событие IUserListEntry::BP_OnEntryReleased для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587603"></a>

## IUserListEntry::BP_OnUpdateEntryDropIndicator

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 81 · prototype

```
void IUserListEntry::BP_OnUpdateEntryDropIndicator(EUMGItemDropZone DropZone)
```

Явное объявление · строки 81–81

```
81 Объявляет событие IUserListEntry::BP_OnUpdateEntryDropIndicator для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587604"></a>

## IUserListEntry::BP_OnEntryDragOverChanged

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 85 · prototype

```
void IUserListEntry::BP_OnEntryDragOverChanged(bool bIsDraggingOver)
```

Явное объявление · строки 85–85

```
85 Объявляет событие IUserListEntry::BP_OnEntryDragOverChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587605"></a>

## IUserListEntry::BP_OnEndEntryDropOperation

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 89 · prototype

```
void IUserListEntry::BP_OnEndEntryDropOperation(bool bSuccess)
```

Явное объявление · строки 89–89

```
89 Объявляет событие IUserListEntry::BP_OnEndEntryDropOperation для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587606"></a>

## IUserListEntry::BP_OnEntryDropped

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 93 · prototype

```
void IUserListEntry::BP_OnEntryDropped(UDragDropOperation * Operation)
```

Явное объявление · строки 93–93

```
93 Объявляет событие IUserListEntry::BP_OnEntryDropped для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587607"></a>

## IUserListEntry::BP_OnEntryDragged

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 97 · prototype

```
void IUserListEntry::BP_OnEntryDragged(UDragDropOperation * Operation)
```

Явное объявление · строки 97–97

```
97 Объявляет событие IUserListEntry::BP_OnEntryDragged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587608"></a>

## UUserListEntryLibrary::IsListItemSelected

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 113 · prototype

```
bool UUserListEntryLibrary::IsListItemSelected(TScriptInterface<IUserListEntry> UserListEntry)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584633)

Комментарий исходника

```
Returns true if the item represented by this entry is currently selected in the owning list view. 
@param UserListEntry Note: Visually not transmitted, but this defaults to "self". No need to hook up if calling internally.
```

<a id="sym-1587609"></a>

## UUserListEntryLibrary::IsListItemExpanded

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 120 · prototype

```
bool UUserListEntryLibrary::IsListItemExpanded(TScriptInterface<IUserListEntry> UserListEntry)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584634)

Комментарий исходника

```
Returns true if the item represented by this entry is currently expanded and showing its children. Tree view entries only.
@param UserListEntry Note: Visually not transmitted, but this defaults to "self". No need to hook up if calling internally.
```

<a id="sym-1587610"></a>

## UUserListEntryLibrary::GetOwningListView

Source/Runtime/UMG/Public/Blueprint/IUserListEntry.h, строка 127 · prototype

```
UListViewBase * UUserListEntryLibrary::GetOwningListView(TScriptInterface<IUserListEntry> UserListEntry)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584635)

Комментарий исходника

```
Returns the list view that contains this entry.
@param UserListEntry Note: Visually not transmitted, but this defaults to "self". No need to hook up if calling internally.
```

<a id="sym-1587611"></a>

## IUserObjectListEntry::GetListItem

Source/Runtime/UMG/Public/Blueprint/IUserObjectListEntry.h, строка 25 · function

```
ItemObjectT * IUserObjectListEntry::GetListItem() const
```

AST · строки 25–29

```
27 Операция — static_assert(TIsDerivedFrom<ItemObjectT, UObject>::IsDerived, "Items represented by an ObjectListEntry are always expected to be UObjects.");
28 Возвращает Cast<ItemObjectT>(GetListItemObjectInternal())
```

<a id="sym-1587612"></a>

## IUserObjectListEntry::NativeOnListItemObjectSet

Source/Runtime/UMG/Public/Blueprint/IUserObjectListEntry.h, строка 33 · prototype

```
void IUserObjectListEntry::NativeOnListItemObjectSet(UObject * ListItemObject)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584637)

Комментарий исходника

```
Follows the same pattern as the NativeOn[X] methods in UUserWidget - super calls are expected in order to route the event to BP.
```

<a id="sym-1587613"></a>

## IUserObjectListEntry::OnListItemObjectSet

Source/Runtime/UMG/Public/Blueprint/IUserObjectListEntry.h, строка 37 · prototype

```
void IUserObjectListEntry::OnListItemObjectSet(UObject * ListItemObject)
```

Явное объявление · строки 37–37

```
37 Объявляет событие IUserObjectListEntry::OnListItemObjectSet для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587614"></a>

## IUserObjectListEntry::GetListItemObjectInternal

Source/Runtime/UMG/Public/Blueprint/IUserObjectListEntry.h, строка 40 · prototype

```
UObject * IUserObjectListEntry::GetListItemObjectInternal() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584638)

<a id="sym-1587615"></a>

## IUserObjectListEntry::SetListItemObject

Source/Runtime/UMG/Public/Blueprint/IUserObjectListEntry.h, строка 43 · prototype

```
void IUserObjectListEntry::SetListItemObject(UUserWidget & ListEntryWidget,UObject * ListItemObject)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584639)

<a id="sym-1587616"></a>

## UUserObjectListEntryLibrary::GetListItemObject

Source/Runtime/UMG/Public/Blueprint/IUserObjectListEntry.h, строка 58 · prototype

```
UObject * UUserObjectListEntryLibrary::GetListItemObject(TScriptInterface<IUserObjectListEntry> UserObjectListEntry)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584640)

Комментарий исходника

```
Returns the item in the owning list view that this entry is currently assigned to represent. 
@param UserObjectListEntry Note: Visually not transmitted, but this defaults to "self". No need to hook up if calling internally.
```

<a id="sym-1587617"></a>

## UUserObjectListEntryLibrary::GetListItemIndex

Source/Runtime/UMG/Public/Blueprint/IUserObjectListEntry.h, строка 62 · prototype

```
int32 UUserObjectListEntryLibrary::GetListItemIndex(TScriptInterface<IUserObjectListEntry> UserObjectListEntry)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584641)

Комментарий исходника

```
Returns the index of the list item in the owning UListView
```

<a id="sym-1587618"></a>

## UUserObjectListEntryLibrary::IsFirstWidget

Source/Runtime/UMG/Public/Blueprint/IUserObjectListEntry.h, строка 66 · prototype

```
bool UUserObjectListEntryLibrary::IsFirstWidget(TScriptInterface<IUserObjectListEntry> UserObjectListEntry)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584642)

Комментарий исходника

```
Returns true if the widget list entry is the first item in the list view
```

<a id="sym-1587619"></a>

## UUserObjectListEntryLibrary::IsLastWidget

Source/Runtime/UMG/Public/Blueprint/IUserObjectListEntry.h, строка 70 · prototype

```
bool UUserObjectListEntryLibrary::IsLastWidget(TScriptInterface<IUserObjectListEntry> UserObjectListEntry)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584643)

Комментарий исходника

```
Returns true if the widget list entry is the last item in the list view
```

<a id="sym-1587620"></a>

## USlateBlueprintLibrary::IsUnderLocation

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 26 · prototype

```
bool USlateBlueprintLibrary::IsUnderLocation(const FGeometry & Geometry,const FVector2D & AbsoluteCoordinate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586816)

Комментарий исходника

```
Absolute coordinates could be either desktop or window space depending on what space the root of the widget hierarchy is in.

@return true if the provided location in absolute coordinates is within the bounds of this geometry.
```

<a id="sym-1587621"></a>

## USlateBlueprintLibrary::AbsoluteToLocal

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 36 · prototype

```
FVector2D USlateBlueprintLibrary::AbsoluteToLocal(const FGeometry & Geometry,FVector2D AbsoluteCoordinate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586817)

Комментарий исходника

```
Transforms absolute coordinates into local coordinates

Absolute coordinates could be either desktop or window space depending on what space the root of the widget hierarchy is in.

@return Transforms AbsoluteCoordinate into the local space of this Geometry.
```

<a id="sym-1587622"></a>

## USlateBlueprintLibrary::LocalToAbsolute

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 46 · prototype

```
FVector2D USlateBlueprintLibrary::LocalToAbsolute(const FGeometry & Geometry,FVector2D LocalCoordinate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586818)

Комментарий исходника

```
Transforms local coordinates into absolute coordinates

Absolute coordinates could be either desktop or window space depending on what space the root of the widget hierarchy is in.

@return  Absolute coordinates
```

<a id="sym-1587623"></a>

## USlateBlueprintLibrary::GetLocalTopLeft

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 50 · prototype

```
FVector2D USlateBlueprintLibrary::GetLocalTopLeft(const FGeometry & Geometry)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586819)

Комментарий исходника

```
Returns the local top/left of the geometry in local space.
```

<a id="sym-1587624"></a>

## USlateBlueprintLibrary::GetLocalSize

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 54 · prototype

```
FVector2D USlateBlueprintLibrary::GetLocalSize(const FGeometry & Geometry)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586820)

Комментарий исходника

```
Returns the size of the geometry in local space.
```

<a id="sym-1587625"></a>

## USlateBlueprintLibrary::GetAbsoluteSize

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 58 · prototype

```
FVector2D USlateBlueprintLibrary::GetAbsoluteSize(const FGeometry & Geometry)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586821)

Комментарий исходника

```
Returns the size of the geometry in absolute space.
```

<a id="sym-1587626"></a>

## USlateBlueprintLibrary::Scalar_AbsoluteToLocal

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 62 · prototype

```
float USlateBlueprintLibrary::Scalar_AbsoluteToLocal(const FGeometry & Geometry,float AbsoluteScalar)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586828)

Комментарий исходника

```
Transforms a scalar from absolute space to local space
```

<a id="sym-1587627"></a>

## USlateBlueprintLibrary::Scalar_LocalToAbsolute

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 66 · prototype

```
float USlateBlueprintLibrary::Scalar_LocalToAbsolute(const FGeometry & Geometry,float LocalScalar)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586829)

Комментарий исходника

```
Transforms a scalar from local space to absolute space
```

<a id="sym-1587628"></a>

## USlateBlueprintLibrary::Vector_AbsoluteToLocal

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 70 · prototype

```
FVector2D USlateBlueprintLibrary::Vector_AbsoluteToLocal(const FGeometry & Geometry,FVector2D AbsoluteVector)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586830)

Комментарий исходника

```
Transforms a vector from absolute space to local space
```

<a id="sym-1587629"></a>

## USlateBlueprintLibrary::Vector_LocalToAbsolute

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 74 · prototype

```
FVector2D USlateBlueprintLibrary::Vector_LocalToAbsolute(const FGeometry & Geometry,FVector2D LocalVector)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586831)

Комментарий исходника

```
Transforms a vector from local space to absolute space
```

<a id="sym-1587630"></a>

## USlateBlueprintLibrary::TransformScalarAbsoluteToLocal

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 79 · prototype

```
float USlateBlueprintLibrary::TransformScalarAbsoluteToLocal(const FGeometry & Geometry,float AbsoluteScalar)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586832)

<a id="sym-1587631"></a>

## USlateBlueprintLibrary::TransformScalarLocalToAbsolute

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 84 · prototype

```
float USlateBlueprintLibrary::TransformScalarLocalToAbsolute(const FGeometry & Geometry,float LocalScalar)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586833)

<a id="sym-1587632"></a>

## USlateBlueprintLibrary::TransformVectorAbsoluteToLocal

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 89 · prototype

```
FVector2D USlateBlueprintLibrary::TransformVectorAbsoluteToLocal(const FGeometry & Geometry,FVector2D AbsoluteVector)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586834)

<a id="sym-1587633"></a>

## USlateBlueprintLibrary::TransformVectorLocalToAbsolute

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 94 · prototype

```
FVector2D USlateBlueprintLibrary::TransformVectorLocalToAbsolute(const FGeometry & Geometry,FVector2D LocalVector)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586835)

<a id="sym-1587634"></a>

## USlateBlueprintLibrary::EqualEqual_SlateBrush

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 98 · prototype

```
bool USlateBlueprintLibrary::EqualEqual_SlateBrush(const FSlateBrush & A,const FSlateBrush & B)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586822)

Комментарий исходника

```
Returns whether brushes A and B are identical.
```

<a id="sym-1587635"></a>

## USlateBlueprintLibrary::LocalToViewport

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 110 · prototype

```
void USlateBlueprintLibrary::LocalToViewport(const UObject * WorldContextObject,const FGeometry & Geometry,FVector2D LocalCoordinate,FVector2D & PixelPosition,FVector2D & ViewportPosition)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586823)

Комментарий исходника

```
Translates local coordinate of the geometry provided into local viewport coordinates.

@param PixelPosition The position in the game's viewport, usable for line traces and 
other uses where you need a coordinate in the space of viewport resolution units.
@param ViewportPosition The position in the space of other widgets in the viewport.  Like if you wanted
to add another widget to the viewport at the same position in viewport space as this location, this is
what you would use.
```

<a id="sym-1587636"></a>

## USlateBlueprintLibrary::AbsoluteToViewport

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 122 · prototype

```
void USlateBlueprintLibrary::AbsoluteToViewport(const UObject * WorldContextObject,FVector2D AbsoluteDesktopCoordinate,FVector2D & PixelPosition,FVector2D & ViewportPosition)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586824)

Комментарий исходника

```
Translates absolute coordinate in desktop space of the geometry provided into local viewport coordinates.

@param PixelPosition The position in the game's viewport, usable for line traces and
other uses where you need a coordinate in the space of viewport resolution units.
@param ViewportPosition The position in the space of other widgets in the viewport.  Like if you wanted
to add another widget to the viewport at the same position in viewport space as this location, this is
what you would use.
```

<a id="sym-1587637"></a>

## USlateBlueprintLibrary::ScreenToWidgetLocal

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 129 · prototype

```
void USlateBlueprintLibrary::ScreenToWidgetLocal(const UObject * WorldContextObject,const FGeometry & Geometry,FVector2D ScreenPosition,FVector2D & LocalCoordinate,bool bIncludeWindowPosition=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586825)

Комментарий исходника

```
Translates a screen position in pixels into the local space of a widget with the given geometry. 
If bIncludeWindowPosition is true, then this method will also remove the game window's position (useful when in windowed mode).
```

<a id="sym-1587638"></a>

## USlateBlueprintLibrary::ScreenToWidgetAbsolute

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 136 · prototype

```
void USlateBlueprintLibrary::ScreenToWidgetAbsolute(const UObject * WorldContextObject,FVector2D ScreenPosition,FVector2D & AbsoluteCoordinate,bool bIncludeWindowPosition=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586826)

Комментарий исходника

```
Translates a screen position in pixels into absolute application coordinates.
If bIncludeWindowPosition is true, then this method will also remove the game window's position (useful when in windowed mode).
```

<a id="sym-1587639"></a>

## USlateBlueprintLibrary::ScreenToViewport

Source/Runtime/UMG/Public/Blueprint/SlateBlueprintLibrary.h, строка 142 · prototype

```
void USlateBlueprintLibrary::ScreenToViewport(const UObject * WorldContextObject,FVector2D ScreenPosition,FVector2D & ViewportPosition)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586827)

Комментарий исходника

```
Translates a screen position in pixels into the local space of the viewport widget.
```

<a id="sym-1587640"></a>

## FQueuedWidgetAnimationTransition::FQueuedWidgetAnimationTransition

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 109 · function

```
FQueuedWidgetAnimationTransition::FQueuedWidgetAnimationTransition()
```

AST · строки 109–112

```
110 Инициализирует — : WidgetAnimation(nullptr) , TransitionMode(EQueuedWidgetAnimationMode::None)
112 Пустое тело функции.
```

<a id="sym-1587641"></a>

## FAnimationEventBinding::FAnimationEventBinding

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 146 · function

```
FAnimationEventBinding::FAnimationEventBinding()
```

AST · строки 146–152

```
147 Инициализирует — : Animation(nullptr) , Delegate() , AnimationEvent(EWidgetAnimationEvent::Started) , UserTag(NAME_None)
151 Пустое тело функции.
```

<a id="sym-1587642"></a>

## FPaintContext::FPaintContext

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 184 · prototype

```
FPaintContext::FPaintContext()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586861)

Комментарий исходника

```
Don't ever use this constructor.  Needed for code generation.
```

<a id="sym-1587643"></a>

## FPaintContext::FPaintContext

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 186 · function

```
FPaintContext::FPaintContext(const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & InOutDrawElements,const int32 InLayerId,const FWidgetStyle & InWidgetStyle,const bool bInParentEnabled)
```

AST · строки 186–195

```
187 Инициализирует — : AllottedGeometry(InAllottedGeometry) , MyCullingRect(InMyCullingRect) , OutDrawElements(InOutDrawElements) , LayerId(InLayerId) , WidgetStyle(InWidgetStyle) , bParentEnabled(bInParentEnabled) , MaxLayer(InLayerId)
194 Пустое тело функции.
```

<a id="sym-1587644"></a>

## FPaintContext::operator =

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 198 · function

```
void FPaintContext::operator =(const FPaintContext & Other)
```

AST · строки 198–204

```
200 Объявляет — FPaintContext* Ptr = this;
201 Вызывает Ptr->~FPaintContext()
202 Операция — new(Ptr) FPaintContext(Other.AllottedGeometry, Other.MyCullingRect, Other.OutDrawElements, Other.LayerId, Other.WidgetStyle, Other.bParentEnabled)
203 Записывает в Ptr->MaxLayer значение Other.MaxLayer
```

<a id="sym-1587645"></a>

## FNamedSlotBinding::FNamedSlotBinding

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 225 · function

```
FNamedSlotBinding::FNamedSlotBinding()
```

AST · строки 225–228

```
226 Инициализирует — : Name(NAME_None) , Content(nullptr)
228 Пустое тело функции.
```

<a id="sym-1587646"></a>

## UUserWidgetFunctionLibrary::Conv_UMGSequencePlayer

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 264 · prototype

```
UUMGSequencePlayer * UUserWidgetFunctionLibrary::Conv_UMGSequencePlayer(const FWidgetAnimationHandle & WidgetAnimationHandle)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586862)

<a id="sym-1587647"></a>

## UUserWidgetFunctionLibrary::GetOuterUserWidget

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 267 · prototype

```
UUserWidget * UUserWidgetFunctionLibrary::GetOuterUserWidget(const UWidget * Widget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586863)

<a id="sym-1587648"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 270 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnConstructEvent)
```

Явное объявление · строки 270–270

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConstructEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1587649"></a>

## DECLARE_DYNAMIC_DELEGATE

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 272 · prototype

```
DECLARE_DYNAMIC_DELEGATE(FOnInputAction)
```

Явное объявление · строки 272–272

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnInputAction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-1587650"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 274 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnVisibilityChangedEvent,ESlateVisibility,InVisibility)
```

Явное объявление · строки 274–274

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVisibilityChangedEvent,ESlateVisibility,InVisibility). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1587651"></a>

## UUserWidget::UUserWidget

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 286 · prototype

```
UUserWidget::UUserWidget(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586864)

<a id="sym-1587652"></a>

## UUserWidget::GetWorld

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 289 · prototype

```
class:UWorld * UUserWidget::GetWorld() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586884)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-1587653"></a>

## UUserWidget::PostDuplicate

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 290 · prototype

```
void UUserWidget::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586875)

<a id="sym-1587654"></a>

## UUserWidget::BeginDestroy

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 291 · prototype

```
void UUserWidget::BeginDestroy()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586874)

<a id="sym-1587655"></a>

## UUserWidget::PostLoad

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 292 · prototype

```
void UUserWidget::PostLoad()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587064)

<a id="sym-1587656"></a>

## UUserWidget::DuplicateAndInitializeFromWidgetTree

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 295 · prototype

```
void UUserWidget::DuplicateAndInitializeFromWidgetTree(UWidgetTree * InWidgetTree,const TMap<FName,UWidget * > & NamedSlotContentToMerge)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586869)

<a id="sym-1587657"></a>

## UUserWidget::Initialize

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 297 · prototype

```
bool UUserWidget::Initialize()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586866)

<a id="sym-1587658"></a>

## UUserWidget::GetDesiredTickFrequency

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 299 · function

```
EWidgetTickFrequency UUserWidget::GetDesiredTickFrequency() const
```

AST · строки 299–299

```
299 Возвращает TickFrequency
```

<a id="sym-1587659"></a>

## UUserWidget::GetWidgetTreeOwningClass

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 307 · prototype

```
UWidgetBlueprintGeneratedClass * UUserWidget::GetWidgetTreeOwningClass() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586865)

Комментарий исходника

```
Returns the BlueprintGeneratedClass that generated the WidgetTree.
A child UserWidget that extends a parent UserWidget will not have a new WidgetTree.
The child UserWidget will have the same WidgetTree as the parent UserWidget.
This function returns the parent UserWidget's BlueprintClass.
```

<a id="sym-1587660"></a>

## UUserWidget::UpdateCanTick

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 309 · prototype

```
void UUserWidget::UpdateCanTick()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587020)

<a id="sym-1587661"></a>

## UUserWidget::InitializeNativeClassData

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 313 · function

```
void UUserWidget::InitializeNativeClassData()
```

AST · строки 313–313

```
313 Пустое тело функции.
```

<a id="sym-1587662"></a>

## UUserWidget::GetLegacyPlayerRequirement

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 316 · function

```
ERequiresLegacyPlayer UUserWidget::GetLegacyPlayerRequirement() const
```

AST · строки 316–316

```
316 Возвращает ERequiresLegacyPlayer::AutoDetect
```

<a id="sym-1587663"></a>

## UUserWidget::InitializeNamedSlots

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 318 · prototype

```
void UUserWidget::InitializeNamedSlots()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586868)

<a id="sym-1587664"></a>

## UUserWidget::ReleaseSlateResources

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 322 · prototype

```
void UUserWidget::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586876)

Комментарий исходника

```
~ Begin UVisual interface
```

<a id="sym-1587665"></a>

## UUserWidget::SynchronizeProperties

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 326 · prototype

```
void UUserWidget::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586877)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1587666"></a>

## UUserWidget::GetSlotNames

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 330 · prototype

```
void UUserWidget::GetSlotNames(TArray<FName> & SlotNames) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586939)

Комментарий исходника

```
~ Begin UNamedSlotInterface Begin
```

<a id="sym-1587667"></a>

## UUserWidget::GetContentForSlot

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 331 · prototype

```
UWidget * UUserWidget::GetContentForSlot(FName SlotName) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586941)

<a id="sym-1587668"></a>

## UUserWidget::SetContentForSlot

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 332 · prototype

```
void UUserWidget::SetContentForSlot(FName SlotName,UWidget * Content)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586942)

<a id="sym-1587669"></a>

## UUserWidget::AddToViewport

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 342 · prototype

```
void UUserWidget::AddToViewport(int32 ZOrder=0)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

[Разбор связанной реализации](symbols-1587.md#sym-1586944)

Комментарий исходника

```
Adds it to the game's viewport and fills the entire screen, unless SetDesiredSizeInViewport is called
to explicitly set the size.

@param ZOrder The higher the number, the more on top this widget will be.
```

<a id="sym-1587670"></a>

## UUserWidget::AddToPlayerScreen

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 351 · prototype

```
bool UUserWidget::AddToPlayerScreen(int32 ZOrder=0)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

[Разбор связанной реализации](symbols-1587.md#sym-1586945)

Комментарий исходника

```
Adds the widget to the game's viewport in a section dedicated to the player.  This is valuable in a split screen
game where you need to only show a widget over a player's portion of the viewport.

@param ZOrder The higher the number, the more on top this widget will be.
```

<a id="sym-1587671"></a>

## UUserWidget::RemoveFromViewport

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 358 · prototype

```
void UUserWidget::RemoveFromViewport()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586946)

Комментарий исходника

```
Removes the widget from the viewport.
```

<a id="sym-1587672"></a>

## UUserWidget::SetPositionInViewport

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 368 · prototype

```
void UUserWidget::SetPositionInViewport(FVector2D Position,bool bRemoveDPIScale=true)
```

[Подробный разбор функции](../Ввод-движение-и-виджеты.md)

[Разбор связанной реализации](symbols-1587.md#sym-1586958)

Комментарий исходника

```
Sets the widgets position in the viewport.
@param Position The 2D position to set the widget to in the viewport.
@param bRemoveDPIScale If you've already calculated inverse DPI, set this to false.  
Otherwise inverse DPI is applied to the position so that when the location is scaled 
by DPI, it ends up in the expected position.
```

<a id="sym-1587673"></a>

## UUserWidget::SetDesiredSizeInViewport

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 372 · prototype

```
void UUserWidget::SetDesiredSizeInViewport(FVector2D Size)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586959)

<a id="sym-1587674"></a>

## UUserWidget::SetAnchorsInViewport

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 376 · prototype

```
void UUserWidget::SetAnchorsInViewport(FAnchors Anchors)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586960)

<a id="sym-1587675"></a>

## UUserWidget::SetAlignmentInViewport

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 380 · prototype

```
void UUserWidget::SetAlignmentInViewport(FVector2D Alignment)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586961)

<a id="sym-1587676"></a>

## UUserWidget::GetAnchorsInViewport

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 384 · prototype

```
FAnchors UUserWidget::GetAnchorsInViewport() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586963)

<a id="sym-1587677"></a>

## UUserWidget::GetAlignmentInViewport

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 388 · prototype

```
FVector2D UUserWidget::GetAlignmentInViewport() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586964)

<a id="sym-1587678"></a>

## UUserWidget::GetIsVisible

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 393 · prototype

```
bool UUserWidget::GetIsVisible() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586947)

<a id="sym-1587679"></a>

## UUserWidget::SetVisibility

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 396 · prototype

```
void UUserWidget::SetVisibility(ESlateVisibility InVisibility)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586948)

Комментарий исходника

```
Sets the visibility of the widget.
```

<a id="sym-1587680"></a>

## UUserWidget::SetPlayerContext

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 399 · prototype

```
void UUserWidget::SetPlayerContext(const FLocalPlayerContext & InPlayerContext)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586949)

Комментарий исходника

```
Sets the player context associated with this UI.
```

<a id="sym-1587681"></a>

## UUserWidget::GetPlayerContext

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 402 · prototype

```
const FLocalPlayerContext & UUserWidget::GetPlayerContext() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586951)

Комментарий исходника

```
Gets the player context associated with this UI.
```

<a id="sym-1587682"></a>

## UUserWidget::GetOwningLocalPlayer

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 408 · prototype

```
ULocalPlayer * UUserWidget::GetOwningLocalPlayer() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586952)

Комментарий исходника

```
Gets the local player associated with this UI.
@return The owning local player.
```

<a id="sym-1587683"></a>

## UUserWidget::GetOwningLocalPlayer

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 415 · function

```
T * UUserWidget::GetOwningLocalPlayer() const
```

AST · строки 415–418

```
417 Возвращает Cast<T>(GetOwningLocalPlayer())
```

<a id="sym-1587684"></a>

## UUserWidget::SetOwningLocalPlayer

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 424 · prototype

```
void UUserWidget::SetOwningLocalPlayer(ULocalPlayer * LocalPlayer)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586953)

Комментарий исходника

```
Sets the player associated with this UI via LocalPlayer reference.
@param LocalPlayer The local player you want to be the conceptual owner of this UI.
```

<a id="sym-1587685"></a>

## UUserWidget::GetOwningPlayer

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 430 · prototype

```
APlayerController * UUserWidget::GetOwningPlayer() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586954)

Комментарий исходника

```
Gets the player controller associated with this UI.
@return The player controller that owns the UI.
```

<a id="sym-1587686"></a>

## UUserWidget::GetOwningPlayer

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 437 · function

```
T * UUserWidget::GetOwningPlayer() const
```

AST · строки 437–440

```
439 Возвращает Cast<T>(GetOwningPlayer())
```

<a id="sym-1587687"></a>

## UUserWidget::SetOwningPlayer

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 447 · prototype

```
void UUserWidget::SetOwningPlayer(APlayerController * LocalPlayerController)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586955)

Комментарий исходника

```
Sets the local player associated with this UI via PlayerController reference.
@param LocalPlayerController The PlayerController of the local player you want to be the conceptual owner of this UI.
```

<a id="sym-1587688"></a>

## UUserWidget::GetOwningPlayerPawn

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 454 · prototype

```
class:APawn * UUserWidget::GetOwningPlayerPawn() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586956)

Комментарий исходника

```
Gets the player pawn associated with this UI.
@return Gets the owning player pawn that's owned by the player controller assigned to this widget.
```

<a id="sym-1587689"></a>

## UUserWidget::GetOwningPlayerPawn

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 462 · function

```
T * UUserWidget::GetOwningPlayerPawn() const
```

AST · строки 462–465

```
464 Возвращает Cast<T>(GetOwningPlayerPawn())
```

<a id="sym-1587690"></a>

## UUserWidget::GetOwningPlayerState

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 473 · function

```
TPlayerState * UUserWidget::GetOwningPlayerState(bool bChecked=false) const
```

AST · строки 473–482

```
475 Если (auto Controller = GetOwningPlayer())
477   Возвращает !bChecked ? Cast<TPlayerState>(Controller->PlayerState) : CastChecked<TPlayerState>(Controller->PlayerState, ECastCheckedType::NullAllowed)
481 Возвращает nullptr
```

<a id="sym-1587691"></a>

## UUserWidget::GetOwningPlayerCameraManager

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 489 · prototype

```
class:APlayerCameraManager * UUserWidget::GetOwningPlayerCameraManager() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586957)

Комментарий исходника

```
Gets the player camera manager associated with this UI.
@return Gets the owning player camera manager that's owned by the player controller assigned to this widget.
```

<a id="sym-1587692"></a>

## UUserWidget::GetOwningPlayerCameraManager

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 497 · function

```
T * UUserWidget::GetOwningPlayerCameraManager() const
```

AST · строки 497–500

```
499 Возвращает Cast<T>(GetOwningPlayerCameraManager())
```

<a id="sym-1587693"></a>

## UUserWidget::OnInitialized

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 508 · prototype

```
void UUserWidget::OnInitialized()
```

Явное объявление · строки 508–508

```
508 Объявляет событие UUserWidget::OnInitialized для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587694"></a>

## UUserWidget::PreConstruct

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 523 · prototype

```
void UUserWidget::PreConstruct(bool IsDesignTime)
```

Явное объявление · строки 523–523

```
523 Объявляет событие UUserWidget::PreConstruct для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587695"></a>

## UUserWidget::Construct

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 531 · prototype

```
void UUserWidget::Construct()
```

Явное объявление · строки 531–531

```
531 Объявляет событие UUserWidget::Construct для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587696"></a>

## UUserWidget::Destruct

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 538 · prototype

```
void UUserWidget::Destruct()
```

Явное объявление · строки 538–538

```
538 Объявляет событие UUserWidget::Destruct для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587697"></a>

## UUserWidget::Tick

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 547 · prototype

```
void UUserWidget::Tick(FGeometry MyGeometry,float InDeltaTime)
```

Явное объявление · строки 547–547

```
547 Объявляет событие UUserWidget::Tick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587698"></a>

## UUserWidget::OnPaint

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 553 · prototype

```
void UUserWidget::OnPaint(FPaintContext & Context) const
```

Явное объявление · строки 553–553

```
553 Объявляет событие UUserWidget::OnPaint для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587699"></a>

## UUserWidget::IsInteractable

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 559 · prototype

```
bool UUserWidget::IsInteractable() const
```

Явное объявление · строки 559–559

```
559 Объявляет событие UUserWidget::IsInteractable для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587700"></a>

## UUserWidget::OnFocusReceived

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 569 · prototype

```
FEventReply UUserWidget::OnFocusReceived(FGeometry MyGeometry,FFocusEvent InFocusEvent)
```

Явное объявление · строки 569–569

```
569 Объявляет событие UUserWidget::OnFocusReceived для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587701"></a>

## UUserWidget::OnFocusLost

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 577 · prototype

```
void UUserWidget::OnFocusLost(FFocusEvent InFocusEvent)
```

Явное объявление · строки 577–577

```
577 Объявляет событие UUserWidget::OnFocusLost для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587702"></a>

## UUserWidget::OnAddedToFocusPath

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 586 · prototype

```
void UUserWidget::OnAddedToFocusPath(FFocusEvent InFocusEvent)
```

Явное объявление · строки 586–586

```
586 Объявляет событие UUserWidget::OnAddedToFocusPath для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587703"></a>

## UUserWidget::OnRemovedFromFocusPath

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 595 · prototype

```
void UUserWidget::OnRemovedFromFocusPath(FFocusEvent InFocusEvent)
```

Явное объявление · строки 595–595

```
595 Объявляет событие UUserWidget::OnRemovedFromFocusPath для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587704"></a>

## UUserWidget::OnKeyChar

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 605 · prototype

```
FEventReply UUserWidget::OnKeyChar(FGeometry MyGeometry,FCharacterEvent InCharacterEvent)
```

Явное объявление · строки 605–605

```
605 Объявляет событие UUserWidget::OnKeyChar для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587705"></a>

## UUserWidget::OnPreviewKeyDown

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 619 · prototype

```
FEventReply UUserWidget::OnPreviewKeyDown(FGeometry MyGeometry,FKeyEvent InKeyEvent)
```

Явное объявление · строки 619–619

```
619 Объявляет событие UUserWidget::OnPreviewKeyDown для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587706"></a>

## UUserWidget::OnKeyDown

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 629 · prototype

```
FEventReply UUserWidget::OnKeyDown(FGeometry MyGeometry,FKeyEvent InKeyEvent)
```

Явное объявление · строки 629–629

```
629 Объявляет событие UUserWidget::OnKeyDown для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587707"></a>

## UUserWidget::OnKeyUp

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 639 · prototype

```
FEventReply UUserWidget::OnKeyUp(FGeometry MyGeometry,FKeyEvent InKeyEvent)
```

Явное объявление · строки 639–639

```
639 Объявляет событие UUserWidget::OnKeyUp для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587708"></a>

## UUserWidget::OnAnalogValueChanged

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 649 · prototype

```
FEventReply UUserWidget::OnAnalogValueChanged(FGeometry MyGeometry,FAnalogInputEvent InAnalogInputEvent)
```

Явное объявление · строки 649–649

```
649 Объявляет событие UUserWidget::OnAnalogValueChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587709"></a>

## UUserWidget::OnMouseButtonDown

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 659 · prototype

```
FEventReply UUserWidget::OnMouseButtonDown(FGeometry MyGeometry,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 659–659

```
659 Объявляет событие UUserWidget::OnMouseButtonDown для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587710"></a>

## UUserWidget::OnPreviewMouseButtonDown

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 673 · prototype

```
FEventReply UUserWidget::OnPreviewMouseButtonDown(FGeometry MyGeometry,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 673–673

```
673 Объявляет событие UUserWidget::OnPreviewMouseButtonDown для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587711"></a>

## UUserWidget::OnMouseButtonUp

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 683 · prototype

```
FEventReply UUserWidget::OnMouseButtonUp(FGeometry MyGeometry,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 683–683

```
683 Объявляет событие UUserWidget::OnMouseButtonUp для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587712"></a>

## UUserWidget::OnMouseMove

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 693 · prototype

```
FEventReply UUserWidget::OnMouseMove(FGeometry MyGeometry,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 693–693

```
693 Объявляет событие UUserWidget::OnMouseMove для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587713"></a>

## UUserWidget::OnMouseEnter

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 702 · prototype

```
void UUserWidget::OnMouseEnter(FGeometry MyGeometry,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 702–702

```
702 Объявляет событие UUserWidget::OnMouseEnter для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587714"></a>

## UUserWidget::OnMouseLeave

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 710 · prototype

```
void UUserWidget::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Явное объявление · строки 710–710

```
710 Объявляет событие UUserWidget::OnMouseLeave для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587715"></a>

## UUserWidget::OnMouseWheel

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 719 · prototype

```
FEventReply UUserWidget::OnMouseWheel(FGeometry MyGeometry,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 719–719

```
719 Объявляет событие UUserWidget::OnMouseWheel для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587716"></a>

## UUserWidget::OnMouseButtonDoubleClick

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 729 · prototype

```
FEventReply UUserWidget::OnMouseButtonDoubleClick(FGeometry InMyGeometry,const FPointerEvent & InMouseEvent)
```

Явное объявление · строки 729–729

```
729 Объявляет событие UUserWidget::OnMouseButtonDoubleClick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587717"></a>

## UUserWidget::OnDragDetected

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 746 · prototype

```
void UUserWidget::OnDragDetected(FGeometry MyGeometry,const FPointerEvent & PointerEvent,UDragDropOperation * & Operation)
```

Явное объявление · строки 746–746

```
746 Объявляет событие UUserWidget::OnDragDetected для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587718"></a>

## UUserWidget::OnDragCancelled

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 756 · prototype

```
void UUserWidget::OnDragCancelled(const FPointerEvent & PointerEvent,UDragDropOperation * Operation)
```

Явное объявление · строки 756–756

```
756 Объявляет событие UUserWidget::OnDragCancelled для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587719"></a>

## UUserWidget::OnDragEnter

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 766 · prototype

```
void UUserWidget::OnDragEnter(FGeometry MyGeometry,FPointerEvent PointerEvent,UDragDropOperation * Operation)
```

Явное объявление · строки 766–766

```
766 Объявляет событие UUserWidget::OnDragEnter для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587720"></a>

## UUserWidget::OnDragLeave

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 775 · prototype

```
void UUserWidget::OnDragLeave(FPointerEvent PointerEvent,UDragDropOperation * Operation)
```

Явное объявление · строки 775–775

```
775 Объявляет событие UUserWidget::OnDragLeave для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587721"></a>

## UUserWidget::OnDragOver

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 787 · prototype

```
bool UUserWidget::OnDragOver(FGeometry MyGeometry,FPointerEvent PointerEvent,UDragDropOperation * Operation)
```

Явное объявление · строки 787–787

```
787 Объявляет событие UUserWidget::OnDragOver для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587722"></a>

## UUserWidget::OnDrop

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 799 · prototype

```
bool UUserWidget::OnDrop(FGeometry MyGeometry,FPointerEvent PointerEvent,UDragDropOperation * Operation)
```

Явное объявление · строки 799–799

```
799 Объявляет событие UUserWidget::OnDrop для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587723"></a>

## UUserWidget::OnTouchGesture

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 809 · prototype

```
FEventReply UUserWidget::OnTouchGesture(FGeometry MyGeometry,const FPointerEvent & GestureEvent)
```

Явное объявление · строки 809–809

```
809 Объявляет событие UUserWidget::OnTouchGesture для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587724"></a>

## UUserWidget::OnTouchStarted

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 818 · prototype

```
FEventReply UUserWidget::OnTouchStarted(FGeometry MyGeometry,const FPointerEvent & InTouchEvent)
```

Явное объявление · строки 818–818

```
818 Объявляет событие UUserWidget::OnTouchStarted для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587725"></a>

## UUserWidget::OnTouchMoved

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 827 · prototype

```
FEventReply UUserWidget::OnTouchMoved(FGeometry MyGeometry,const FPointerEvent & InTouchEvent)
```

Явное объявление · строки 827–827

```
827 Объявляет событие UUserWidget::OnTouchMoved для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587726"></a>

## UUserWidget::OnTouchEnded

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 836 · prototype

```
FEventReply UUserWidget::OnTouchEnded(FGeometry MyGeometry,const FPointerEvent & InTouchEvent)
```

Явное объявление · строки 836–836

```
836 Объявляет событие UUserWidget::OnTouchEnded для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587727"></a>

## UUserWidget::OnMotionDetected

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 846 · prototype

```
FEventReply UUserWidget::OnMotionDetected(FGeometry MyGeometry,FMotionEvent InMotionEvent)
```

Явное объявление · строки 846–846

```
846 Объявляет событие UUserWidget::OnMotionDetected для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587728"></a>

## UUserWidget::OnMouseCaptureLost

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 852 · prototype

```
void UUserWidget::OnMouseCaptureLost()
```

Явное объявление · строки 852–852

```
852 Объявляет событие UUserWidget::OnMouseCaptureLost для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587729"></a>

## UUserWidget::CancelLatentActions

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 858 · prototype

```
void UUserWidget::CancelLatentActions()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587006)

Комментарий исходника

```
Cancels any pending Delays or timer callbacks for this widget.
```

<a id="sym-1587730"></a>

## UUserWidget::StopAnimationsAndLatentActions

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 864 · prototype

```
void UUserWidget::StopAnimationsAndLatentActions()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587007)

Комментарий исходника

```
Cancels any pending Delays or timer callbacks for this widget, and stops all active animations on the widget.
```

<a id="sym-1587731"></a>

## UUserWidget::OnTouchForceChanged

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 873 · prototype

```
FEventReply UUserWidget::OnTouchForceChanged(FGeometry MyGeometry,const FPointerEvent & InTouchEvent)
```

Явное объявление · строки 873–873

```
873 Объявляет событие UUserWidget::OnTouchForceChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587732"></a>

## UUserWidget::OnTouchFirstMove

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 882 · prototype

```
FEventReply UUserWidget::OnTouchFirstMove(FGeometry MyGeometry,const FPointerEvent & InTouchEvent)
```

Явное объявление · строки 882–882

```
882 Объявляет событие UUserWidget::OnTouchFirstMove для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1587733"></a>

## UUserWidget::BindToAnimationStarted

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 892 · prototype

```
void UUserWidget::BindToAnimationStarted(UWidgetAnimation * Animation,FWidgetAnimationDynamicEvent Delegate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586977)

Комментарий исходника

```
Bind an animation started delegate.
@param Animation the animation to listen for starting or finishing.
@param Delegate the delegate to call when the animation's state changes
```

<a id="sym-1587734"></a>

## UUserWidget::UnbindFromAnimationStarted

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 900 · prototype

```
void UUserWidget::UnbindFromAnimationStarted(UWidgetAnimation * Animation,FWidgetAnimationDynamicEvent Delegate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586978)

Комментарий исходника

```
Unbind an animation started delegate.
@param Animation the animation to listen for starting or finishing.
@param Delegate the delegate to call when the animation's state changes
```

<a id="sym-1587735"></a>

## UUserWidget::UnbindAllFromAnimationStarted

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 903 · prototype

```
void UUserWidget::UnbindAllFromAnimationStarted(UWidgetAnimation * Animation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586980)

<a id="sym-1587736"></a>

## UUserWidget::BindToAnimationFinished

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 911 · prototype

```
void UUserWidget::BindToAnimationFinished(UWidgetAnimation * Animation,FWidgetAnimationDynamicEvent Delegate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586984)

Комментарий исходника

```
Bind an animation finished delegate.
@param Animation the animation to listen for starting or finishing.
@param Delegate the delegate to call when the animation's state changes
```

<a id="sym-1587737"></a>

## UUserWidget::UnbindFromAnimationFinished

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 919 · prototype

```
void UUserWidget::UnbindFromAnimationFinished(UWidgetAnimation * Animation,FWidgetAnimationDynamicEvent Delegate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586985)

Комментарий исходника

```
Unbind an animation finished delegate.
@param Animation the animation to listen for starting or finishing.
@param Delegate the delegate to call when the animation's state changes
```

<a id="sym-1587738"></a>

## UUserWidget::UnbindAllFromAnimationFinished

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 922 · prototype

```
void UUserWidget::UnbindAllFromAnimationFinished(UWidgetAnimation * Animation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586982)

<a id="sym-1587739"></a>

## UUserWidget::BindToAnimationEvent

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 932 · prototype

```
void UUserWidget::BindToAnimationEvent(UWidgetAnimation * Animation,FWidgetAnimationDynamicEvent Delegate,EWidgetAnimationEvent AnimationEvent,FName UserTag=NAME_None)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586987)

Комментарий исходника

```
Allows binding to a specific animation's event.
@param Animation the animation to listen for starting or finishing.
@param Delegate the delegate to call when the animation's state changes
@param AnimationEvent the event to watch for.
@param UserTag Scopes the delegate to only be called when the animation completes with a specific tag set on it when it was played.
```

<a id="sym-1587740"></a>

## UUserWidget::IsEditorUtility

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 935 · function

```
bool UUserWidget::IsEditorUtility() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 935–935

```
935 Возвращает false
```

<a id="sym-1587741"></a>

## UUserWidget::OnAnimationStarted

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 945 · prototype

```
void UUserWidget::OnAnimationStarted(const UWidgetAnimation * Animation)
```

Явное объявление · строки 945–945

```
945 Событие UUserWidget::OnAnimationStarted допускает переопределение в Blueprint. Нативная точка реализации — OnAnimationStarted_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1587.md#sym-1586975)

<a id="sym-1587742"></a>

## UUserWidget::OnAnimationStarted_Implementation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 947 · prototype

```
void UUserWidget::OnAnimationStarted_Implementation(const UWidgetAnimation * Animation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586975)

<a id="sym-1587743"></a>

## UUserWidget::OnAnimationFinished

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 955 · prototype

```
void UUserWidget::OnAnimationFinished(const UWidgetAnimation * Animation)
```

Явное объявление · строки 955–955

```
955 Событие UUserWidget::OnAnimationFinished допускает переопределение в Blueprint. Нативная точка реализации — OnAnimationFinished_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1587.md#sym-1586976)

<a id="sym-1587744"></a>

## UUserWidget::OnAnimationFinished_Implementation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 957 · prototype

```
void UUserWidget::OnAnimationFinished_Implementation(const UWidgetAnimation * Animation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586976)

<a id="sym-1587745"></a>

## UUserWidget::BroadcastAnimationStateChange

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 961 · prototype

```
void UUserWidget::BroadcastAnimationStateChange(const UUMGSequencePlayer & Player,EWidgetAnimationEvent AnimationEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586924)

Комментарий исходника

```
Broadcast any events based on a state transition for the sequence player, started, finished...etc.
```

<a id="sym-1587746"></a>

## UUserWidget::BroadcastAnimationStateChange

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 965 · prototype

```
void UUserWidget::BroadcastAnimationStateChange(const FWidgetAnimationState & State,EWidgetAnimationEvent AnimationEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586925)

<a id="sym-1587747"></a>

## UUserWidget::BroadcastAnimationStateChange

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 967 · prototype

```
void UUserWidget::BroadcastAnimationStateChange(const UWidgetAnimation * Animation,FName UserTag,EWidgetAnimationEvent AnimationEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586926)

<a id="sym-1587748"></a>

## UUserWidget::BroadcastAnimationStartedPlaying

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 969 · prototype

```
void UUserWidget::BroadcastAnimationStartedPlaying(FWidgetAnimationState & State)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586921)

<a id="sym-1587749"></a>

## UUserWidget::BroadcastAnimationFinishedPlaying

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 970 · prototype

```
void UUserWidget::BroadcastAnimationFinishedPlaying(FWidgetAnimationState & State)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586923)

<a id="sym-1587750"></a>

## UUserWidget::OnAnimationStartedPlaying

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 975 · function

```
FOnWidgetAnimationEvent & UUserWidget::OnAnimationStartedPlaying()
```

Границы Ctags · строки 975–975

```
975 Возвращает OnAnimationStartedPlayingEvent
```

<a id="sym-1587751"></a>

## UUserWidget::OnAnimationFinishedPlaying

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 978 · function

```
FOnWidgetAnimationEvent & UUserWidget::OnAnimationFinishedPlaying()
```

Границы Ctags · строки 978–978

```
978 Возвращает OnAnimationFinishedPlayingEvent
```

<a id="sym-1587752"></a>

## UUserWidget::OnAnimationStartedPlaying

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 981 · function

```
void UUserWidget::OnAnimationStartedPlaying(UUMGSequencePlayer & Player)
```

AST · строки 981–981

```
981 Пустое тело функции.
```

<a id="sym-1587753"></a>

## UUserWidget::OnAnimationFinishedPlaying

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 984 · function

```
void UUserWidget::OnAnimationFinishedPlaying(UUMGSequencePlayer & Player)
```

AST · строки 984–984

```
984 Пустое тело функции.
```

<a id="sym-1587754"></a>

## UUserWidget::DECLARE_EVENT_OneParam

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1015 · prototype

```
UUserWidget::DECLARE_EVENT_OneParam(UUserWidget,FNativeOnVisibilityChangedEvent,ESlateVisibility)
```

Явное объявление · строки 1015–1015

```
Объявляет событие. Аргументы объявления — (UUserWidget,FNativeOnVisibilityChangedEvent,ESlateVisibility). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1587755"></a>

## UUserWidget::DECLARE_EVENT_OneParam

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1018 · prototype

```
UUserWidget::DECLARE_EVENT_OneParam(UUserWidget,FNativeOnDestruct,UUserWidget *)
```

Явное объявление · строки 1018–1018

```
Объявляет событие. Аргументы объявления — (UUserWidget,FNativeOnDestruct,UUserWidget *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1587756"></a>

## UUserWidget::SetColorAndOpacity

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1056 · prototype

```
void UUserWidget::SetColorAndOpacity(FLinearColor InColorAndOpacity)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586878)

Комментарий исходника

```
Sets the tint of the widget, this affects all child widgets.

@param InColorAndOpacity	The tint to apply to all child widgets.
```

<a id="sym-1587757"></a>

## UUserWidget::GetColorAndOpacity

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1061 · prototype

```
const FLinearColor & UUserWidget::GetColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586879)

Комментарий исходника

```
Gets the tint of the widget.
```

<a id="sym-1587758"></a>

## UUserWidget::SetForegroundColor

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1070 · prototype

```
void UUserWidget::SetForegroundColor(FSlateColor InForegroundColor)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586880)

Комментарий исходника

```
Sets the foreground color of the widget, this is inherited by sub widgets.  Any color property 
that is marked as inherit will use this color.

@param InForegroundColor	The foreground color.
```

<a id="sym-1587759"></a>

## UUserWidget::GetForegroundColor

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1076 · prototype

```
const FSlateColor & UUserWidget::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586881)

Комментарий исходника

```
Gets the foreground color of the widget, this is inherited by sub widgets.  Any color property
that is marked as inherit uses this color.
```

<a id="sym-1587760"></a>

## UUserWidget::SetPadding

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1082 · prototype

```
void UUserWidget::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586882)

Комментарий исходника

```
Sets the padding for the user widget, putting a larger gap between the widget border and it's root widget.
```

<a id="sym-1587761"></a>

## UUserWidget::GetPadding

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1087 · prototype

```
FMargin UUserWidget::GetPadding() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586883)

Комментарий исходника

```
Gets the padding for the user widget.
```

<a id="sym-1587762"></a>

## UUserWidget::GetInputActionPriority

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1092 · prototype

```
int32 UUserWidget::GetInputActionPriority() const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587015)

Комментарий исходника

```
Gets the priority of the input action.
```

<a id="sym-1587763"></a>

## UUserWidget::IsInputActionBlocking

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1097 · prototype

```
bool UUserWidget::IsInputActionBlocking() const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587017)

Комментарий исходника

```
Returns whether the input action is blocking.
```

<a id="sym-1587764"></a>

## UUserWidget::IsFocusable

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1102 · prototype

```
bool UUserWidget::IsFocusable() const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587025)

Комментарий исходника

```
Sets whether this widget to accept focus when clicked, or when navigated to.
```

<a id="sym-1587765"></a>

## UUserWidget::SetIsFocusable

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1104 · prototype

```
void UUserWidget::SetIsFocusable(bool InIsFocusable)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587026)

<a id="sym-1587766"></a>

## UUserWidget::QueuePlayAnimation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1117 · prototype

```
void UUserWidget::QueuePlayAnimation(UWidgetAnimation * InAnimation,float StartAtTime=0.0f,int32 NumLoopsToPlay=1,EUMGSequencePlayMode::Type PlayMode=EUMGSequencePlayMode::Forward,float PlaybackSpeed=1.0f,bool bRestoreState=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586894)

Комментарий исходника

```
Plays an animation in this widget a specified number of times

@param InAnimation The animation to play
@param StartAtTime The time in the animation from which to start playing, relative to the start position. For looped animations, this will only affect the first playback of the animation.
@param NumLoopsToPlay The number of times to loop this animation (0 to loop indefinitely)
@param PlaybackSpeed The speed at which the animation should play
@param PlayMode Specifies the playback mode
@param bRestoreState Restores widgets to their pre-animated state when the animation stops
```

<a id="sym-1587767"></a>

## UUserWidget::QueuePlayAnimationTimeRange

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1131 · prototype

```
void UUserWidget::QueuePlayAnimationTimeRange(UWidgetAnimation * InAnimation,float StartAtTime=0.0f,float EndAtTime=0.0f,int32 NumLoopsToPlay=1,EUMGSequencePlayMode::Type PlayMode=EUMGSequencePlayMode::Forward,float PlaybackSpeed=1.0f,bool bRestoreState=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586896)

Комментарий исходника

```
Plays an animation in this widget a specified number of times stopping at a specified time

@param InAnimation The animation to play
@param StartAtTime The time in the animation from which to start playing, relative to the start position. For looped animations, this will only affect the first playback of the animation.
@param EndAtTime The absolute time in the animation where to stop, this is only considered in the last loop.
@param NumLoopsToPlay The number of times to loop this animation (0 to loop indefinitely)
@param PlayMode Specifies the playback mode
@param PlaybackSpeed The speed at which the animation should play
@param bRestoreState Restores widgets to their pre-animated state when the animation stops
```

<a id="sym-1587768"></a>

## UUserWidget::QueuePlayAnimationForward

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1144 · prototype

```
void UUserWidget::QueuePlayAnimationForward(UWidgetAnimation * InAnimation,float PlaybackSpeed=1.0f,bool bRestoreState=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586898)

Комментарий исходника

```
Plays an animation on this widget relative to it's current state forward.  You should use this version in situations where
say a user can click a button and that causes a panel to slide out, and you want to reverse that same animation to begin sliding
in the opposite direction.

@param InAnimation The animation to play
@param PlayMode Specifies the playback mode
@param PlaybackSpeed The speed at which the animation should play
@param bRestoreState Restores widgets to their pre-animated state when the animation stops
```

<a id="sym-1587769"></a>

## UUserWidget::QueuePlayAnimationReverse

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1157 · prototype

```
void UUserWidget::QueuePlayAnimationReverse(UWidgetAnimation * InAnimation,float PlaybackSpeed=1.0f,bool bRestoreState=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586900)

Комментарий исходника

```
Plays an animation on this widget relative to it's current state in reverse.  You should use this version in situations where
say a user can click a button and that causes a panel to slide out, and you want to reverse that same animation to begin sliding
in the opposite direction.

@param InAnimation The animation to play
@param PlayMode Specifies the playback mode
@param PlaybackSpeed The speed at which the animation should play
@param bRestoreState Restores widgets to their pre-animated state when the animation stops
```

<a id="sym-1587770"></a>

## UUserWidget::QueueStopAnimation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1165 · prototype

```
void UUserWidget::QueueStopAnimation(const UWidgetAnimation * InAnimation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586902)

Комментарий исходника

```
Stops an already running animation in this widget

@param The name of the animation to stop
```

<a id="sym-1587771"></a>

## UUserWidget::QueueStopAllAnimations

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1171 · prototype

```
void UUserWidget::QueueStopAllAnimations()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586904)

Комментарий исходника

```
Stop All actively running animations.
```

<a id="sym-1587772"></a>

## UUserWidget::QueuePauseAnimation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1180 · prototype

```
float UUserWidget::QueuePauseAnimation(const UWidgetAnimation * InAnimation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586905)

Комментарий исходника

```
Pauses an already running animation in this widget

@param The name of the animation to pause
@return the time point the animation was at when it was paused, relative to its start position.  Use this as the StartAtTime when you trigger PlayAnimation.
```

<a id="sym-1587773"></a>

## UUserWidget::PlayAnimation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1193 · prototype

```
FWidgetAnimationHandle UUserWidget::PlayAnimation(UWidgetAnimation * InAnimation,float StartAtTime=0.0f,int32 NumLoopsToPlay=1,EUMGSequencePlayMode::Type PlayMode=EUMGSequencePlayMode::Forward,float PlaybackSpeed=1.0f,bool bRestoreState=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586907)

Комментарий исходника

```
Plays an animation in this widget a specified number of times

@param InAnimation The animation to play
@param StartAtTime The time in the animation from which to start playing, relative to the start position. For looped animations, this will only affect the first playback of the animation.
@param NumLoopsToPlay The number of times to loop this animation (0 to loop indefinitely)
@param PlaybackSpeed The speed at which the animation should play
@param PlayMode Specifies the playback mode
@param bRestoreState Restores widgets to their pre-animated state when the animation stops
```

<a id="sym-1587774"></a>

## UUserWidget::PlayAnimationTimeRange

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1207 · prototype

```
FWidgetAnimationHandle UUserWidget::PlayAnimationTimeRange(UWidgetAnimation * InAnimation,float StartAtTime=0.0f,float EndAtTime=0.0f,int32 NumLoopsToPlay=1,EUMGSequencePlayMode::Type PlayMode=EUMGSequencePlayMode::Forward,float PlaybackSpeed=1.0f,bool bRestoreState=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586908)

Комментарий исходника

```
Plays an animation in this widget a specified number of times stopping at a specified time

@param InAnimation The animation to play
@param StartAtTime The time in the animation from which to start playing, relative to the start position. For looped animations, this will only affect the first playback of the animation.
@param EndAtTime The absolute time in the animation where to stop, this is only considered in the last loop.
@param NumLoopsToPlay The number of times to loop this animation (0 to loop indefinitely)
@param PlayMode Specifies the playback mode
@param PlaybackSpeed The speed at which the animation should play
@param bRestoreState Restores widgets to their pre-animated state when the animation stops
```

<a id="sym-1587775"></a>

## UUserWidget::PlayAnimationForward

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1220 · prototype

```
FWidgetAnimationHandle UUserWidget::PlayAnimationForward(UWidgetAnimation * InAnimation,float PlaybackSpeed=1.0f,bool bRestoreState=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586909)

Комментарий исходника

```
Plays an animation on this widget relative to it's current state forward.  You should use this version in situations where
say a user can click a button and that causes a panel to slide out, and you want to reverse that same animation to begin sliding
in the opposite direction.

@param InAnimation The animation to play
@param PlayMode Specifies the playback mode
@param PlaybackSpeed The speed at which the animation should play
@param bRestoreState Restores widgets to their pre-animated state when the animation stops
```

<a id="sym-1587776"></a>

## UUserWidget::PlayAnimationReverse

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1233 · prototype

```
FWidgetAnimationHandle UUserWidget::PlayAnimationReverse(UWidgetAnimation * InAnimation,float PlaybackSpeed=1.0f,bool bRestoreState=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586910)

Комментарий исходника

```
Plays an animation on this widget relative to it's current state in reverse.  You should use this version in situations where
say a user can click a button and that causes a panel to slide out, and you want to reverse that same animation to begin sliding
in the opposite direction.

@param InAnimation The animation to play
@param PlayMode Specifies the playback mode
@param PlaybackSpeed The speed at which the animation should play
@param bRestoreState Restores widgets to their pre-animated state when the animation stops
```

<a id="sym-1587777"></a>

## UUserWidget::StopAnimation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1241 · prototype

```
void UUserWidget::StopAnimation(const UWidgetAnimation * InAnimation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586911)

Комментарий исходника

```
Stops an already running animation in this widget

@param The name of the animation to stop
```

<a id="sym-1587778"></a>

## UUserWidget::StopAllAnimations

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1249 · prototype

```
void UUserWidget::StopAllAnimations()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586912)

Комментарий исходника

```
Stop All actively running animations.

@param The name of the animation to stop
```

<a id="sym-1587779"></a>

## UUserWidget::PauseAnimation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1258 · prototype

```
float UUserWidget::PauseAnimation(const UWidgetAnimation * InAnimation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586913)

Комментарий исходника

```
Pauses an already running animation in this widget

@param The name of the animation to pause
@return the time point the animation was at when it was paused, relative to its start position.  Use this as the StartAtTime when you trigger PlayAnimation.
```

<a id="sym-1587780"></a>

## UUserWidget::GetAnimationCurrentTime

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1267 · prototype

```
float UUserWidget::GetAnimationCurrentTime(const UWidgetAnimation * InAnimation) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586914)

Комментарий исходника

```
Gets the current time of the animation in this widget

@param The name of the animation to get the current time for
@return the current time of the animation.
```

<a id="sym-1587781"></a>

## UUserWidget::SetAnimationCurrentTime

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1276 · prototype

```
void UUserWidget::SetAnimationCurrentTime(const UWidgetAnimation * InAnimation,float InTime)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586915)

Комментарий исходника

```
Sets the current time of the animation in this widget. Does not change state.

@param The name of the animation to get the current time for
@param The current time of the animation.
```

<a id="sym-1587782"></a>

## UUserWidget::IsAnimationPlaying

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1285 · prototype

```
bool UUserWidget::IsAnimationPlaying(const UWidgetAnimation * InAnimation) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586916)

Комментарий исходника

```
Gets whether an animation is currently playing on this widget.

@param InAnimation The animation to check the playback status of
@return True if the animation is currently playing
```

<a id="sym-1587783"></a>

## UUserWidget::IsAnyAnimationPlaying

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1291 · prototype

```
bool UUserWidget::IsAnyAnimationPlaying() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586917)

Комментарий исходника

```
@return True if any animation is currently playing
```

<a id="sym-1587784"></a>

## UUserWidget::SetNumLoopsToPlay

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1300 · prototype

```
void UUserWidget::SetNumLoopsToPlay(const UWidgetAnimation * InAnimation,int32 NumLoopsToPlay)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586918)

Комментарий исходника

```
Changes the number of loops to play given a playing animation

@param InAnimation The animation that is already playing
@param NumLoopsToPlay The number of loops to play. (0 to loop indefinitely)
```

<a id="sym-1587785"></a>

## UUserWidget::SetPlaybackSpeed

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1309 · prototype

```
void UUserWidget::SetPlaybackSpeed(const UWidgetAnimation * InAnimation,float PlaybackSpeed=1.0f)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586919)

Комментарий исходника

```
Changes the playback rate of a playing animation

@param InAnimation The animation that is already playing
@param PlaybackRate Playback rate multiplier (1 is default)
```

<a id="sym-1587786"></a>

## UUserWidget::ReverseAnimation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1317 · prototype

```
void UUserWidget::ReverseAnimation(const UWidgetAnimation * InAnimation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586920)

Комментарий исходника

```
If an animation is playing, this function will reverse the playback.

@param InAnimation The playing animation that we want to reverse
```

<a id="sym-1587787"></a>

## UUserWidget::IsAnimationPlayingForward

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1325 · prototype

```
bool UUserWidget::IsAnimationPlayingForward(const UWidgetAnimation * InAnimation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586922)

Комментарий исходника

```
returns true if the animation is currently playing forward, false otherwise.

@param InAnimation The playing animation that we want to know about
```

<a id="sym-1587788"></a>

## UUserWidget::FlushAnimations

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1331 · prototype

```
void UUserWidget::FlushAnimations()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587005)

Комментарий исходника

```
Flushes all animations on all widgets to guarantee that any queued updates are processed before this call returns
```

<a id="sym-1587789"></a>

## UUserWidget::GetExtension

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1335 · function

```
ExtensionType * UUserWidget::GetExtension() const
```

AST · строки 1335–1338

```
1337 Возвращает CastChecked<ExtensionType>(GetExtension(ExtensionType::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-1587790"></a>

## UUserWidget::GetExtension

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1342 · prototype

```
UUserWidgetExtension * UUserWidget::GetExtension(TSubclassOf<UUserWidgetExtension> ExtensionType) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587076)

Комментарий исходника

```
Find the first extension of the requested type.
```

<a id="sym-1587791"></a>

## UUserWidget::GetExtensions

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1346 · prototype

```
TArray<UUserWidgetExtension * > UUserWidget::GetExtensions(TSubclassOf<UUserWidgetExtension> ExtensionType) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587077)

Комментарий исходника

```
Find the extensions of the requested type.
```

<a id="sym-1587792"></a>

## UUserWidget::AddExtension

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1350 · function

```
ExtensionType * UUserWidget::AddExtension()
```

AST · строки 1350–1353

```
1352 Возвращает CastChecked<ExtensionType>(AddExtension(ExtensionType::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-1587793"></a>

## UUserWidget::AddExtension

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1357 · prototype

```
UUserWidgetExtension * UUserWidget::AddExtension(TSubclassOf<UUserWidgetExtension> InExtensionType)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587078)

Комментарий исходника

```
Add the extension of the requested type.
```

<a id="sym-1587794"></a>

## UUserWidget::GetOrAddExtension

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1361 · function

```
ExtensionType & UUserWidget::GetOrAddExtension()
```

Границы Ctags · строки 1361–1364

```
1363 Возвращает *CastChecked<ExtensionType>(GetOrAddExtension(ExtensionType::StaticClass()))
```

<a id="sym-1587795"></a>

## UUserWidget::GetOrAddExtension

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1368 · prototype

```
UUserWidgetExtension * UUserWidget::GetOrAddExtension(TSubclassOf<UUserWidgetExtension> InExtensionType)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587079)

Комментарий исходника

```
Find an existing extension of the request type, or create it if not found
```

<a id="sym-1587796"></a>

## UUserWidget::RemoveExtension

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1372 · prototype

```
void UUserWidget::RemoveExtension(UUserWidgetExtension * InExtension)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587080)

Комментарий исходника

```
Remove the extension.
```

<a id="sym-1587797"></a>

## UUserWidget::RemoveExtensions

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1376 · function

```
void UUserWidget::RemoveExtensions()
```

AST · строки 1376–1379

```
1378 Возвращает RemoveExtensions(ExtensionType::StaticClass())
```

<a id="sym-1587798"></a>

## UUserWidget::RemoveExtensions

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1383 · prototype

```
void UUserWidget::RemoveExtensions(TSubclassOf<UUserWidgetExtension> InExtensionType)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587081)

Комментарий исходника

```
Remove all extensions of the requested type.
```

<a id="sym-1587799"></a>

## UUserWidget::PlaySound

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1391 · prototype

```
void UUserWidget::PlaySound(class USoundBase * SoundToPlay)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586927)

Комментарий исходника

```
Plays a sound through the UI

@param The sound to play
```

<a id="sym-1587800"></a>

## UUserWidget::SetDesiredFocusWidget

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1399 · prototype

```
bool UUserWidget::SetDesiredFocusWidget(FName WidgetName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586928)

Комментарий исходника

```
Sets the child Widget that should receive focus when this UserWidget gets focus using it's name. 

@param WidgetName Name of the Widget to forward the focus to when this widget receives focus.
@return True if the Widget is set properly. Will return false if we can't find a child widget with the specified name.
```

<a id="sym-1587801"></a>

## UUserWidget::SetDesiredFocusWidget

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1408 · prototype

```
bool UUserWidget::SetDesiredFocusWidget(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586929)

Комментарий исходника

```
Sets the child Widget that should receive focus when this UserWidget gets focus. 

@param Widget Widget to forward the focus to when this widget receives focus
@return True if the Widget is set properly. Will return false if it's not a child of this UserWidget.
```

<a id="sym-1587802"></a>

## UUserWidget::GetDesiredFocusWidgetName

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1411 · prototype

```
FName UUserWidget::GetDesiredFocusWidgetName() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586930)

Комментарий исходника

```
@returns The Name of the Widget that should receive focus when this UserWidget gets focus.
```

<a id="sym-1587803"></a>

## UUserWidget::GetDesiredFocusWidget

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1414 · prototype

```
UWidget * UUserWidget::GetDesiredFocusWidget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586931)

Комментарий исходника

```
@returns The Widget that should receive focus when this UserWidget gets focus.
```

<a id="sym-1587804"></a>

## UUserWidget::GetWidgetHandle

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1417 · prototype

```
UWidget * UUserWidget::GetWidgetHandle(TSharedRef<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586932)

Комментарий исходника

```
@returns The UObject wrapper for a given SWidget
```

<a id="sym-1587805"></a>

## UUserWidget::GetRootWidget

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1420 · prototype

```
UWidget * UUserWidget::GetRootWidget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586943)

Комментарий исходника

```
@returns The root UObject widget wrapper
```

<a id="sym-1587806"></a>

## UUserWidget::GetSlateWidgetFromName

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1423 · prototype

```
TSharedPtr<SWidget> UUserWidget::GetSlateWidgetFromName(const FName & Name) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586937)

Комментарий исходника

```
@returns The slate widget corresponding to a given name
```

<a id="sym-1587807"></a>

## UUserWidget::GetWidgetFromName

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1426 · prototype

```
UWidget * UUserWidget::GetWidgetFromName(const FName & Name) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586938)

Комментарий исходника

```
@returns The uobject widget corresponding to a given name
```

<a id="sym-1587808"></a>

## UUserWidget::IsAsset

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1429 · prototype

```
bool UUserWidget::IsAsset() const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587062)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1587809"></a>

## UUserWidget::PreSave

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1430 · prototype

```
void UUserWidget::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587063)

<a id="sym-1587810"></a>

## UUserWidget::IsPlayingAnimation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1435 · prototype

```
bool UUserWidget::IsPlayingAnimation() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586893)

Комментарий исходника

```
Are we currently playing any animations?
```

<a id="sym-1587811"></a>

## UUserWidget::GetPaletteCategory

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1439 · prototype

```
const FText UUserWidget::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586966)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1587812"></a>

## UUserWidget::SetDesignerFlags

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1442 · prototype

```
void UUserWidget::SetDesignerFlags(EWidgetDesignFlags NewFlags)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586967)

<a id="sym-1587813"></a>

## UUserWidget::OnDesignerChanged

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1443 · prototype

```
void UUserWidget::OnDesignerChanged(const FDesignerChangedEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586968)

<a id="sym-1587814"></a>

## UUserWidget::PostEditChangeProperty

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1444 · prototype

```
void UUserWidget::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586972)

<a id="sym-1587815"></a>

## UUserWidget::UpdateBindingForSlot

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1447 · prototype

```
void UUserWidget::UpdateBindingForSlot(FName SlotName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586974)

Комментарий исходника

```
Update the binding for this namedslot if the name is not found but GUID is matched.
```

<a id="sym-1587816"></a>

## UUserWidget::AssignGUIDToBindings

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1450 · prototype

```
void UUserWidget::AssignGUIDToBindings()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586973)

Комментарий исходника

```
Add the GUID of each Namedslot widget to its corresponding binding, if any.
```

<a id="sym-1587817"></a>

## UUserWidget::ValidateBlueprint

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1457 · prototype

```
void UUserWidget::ValidateBlueprint(const UWidgetTree & BlueprintWidgetTree,class IWidgetCompilerLog & CompileLog) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586970)

Комментарий исходника

```
Final step of Widget Blueprint compilation. Allows widgets to perform custom validation and trigger compiler outputs as needed.
@see ValidateCompiledDefaults
@see ValidateCompiledWidgetTree
```

<a id="sym-1587818"></a>

## UUserWidget::ValidateCompiledWidgetTree

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1467 · function

```
void UUserWidget::ValidateCompiledWidgetTree(const UWidgetTree & BlueprintWidgetTree,class IWidgetCompilerLog & CompileLog) const
```

Границы Ctags · строки 1467–1467

```
1467 Пустое тело функции.
```

<a id="sym-1587819"></a>

## UUserWidget::CreateWidgetInstance

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1470 · prototype

```
UUserWidget * UUserWidget::CreateWidgetInstance(UWidget & OwningWidget,TSubclassOf<UUserWidget> UserWidgetClass,FName WidgetName)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587065)

<a id="sym-1587820"></a>

## UUserWidget::CreateWidgetInstance

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1471 · prototype

```
UUserWidget * UUserWidget::CreateWidgetInstance(UWidgetTree & OwningWidgetTree,TSubclassOf<UUserWidget> UserWidgetClass,FName WidgetName)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587066)

<a id="sym-1587821"></a>

## UUserWidget::CreateWidgetInstance

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1472 · prototype

```
UUserWidget * UUserWidget::CreateWidgetInstance(APlayerController & OwnerPC,TSubclassOf<UUserWidget> UserWidgetClass,FName WidgetName)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587067)

<a id="sym-1587822"></a>

## UUserWidget::CreateWidgetInstance

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1473 · prototype

```
UUserWidget * UUserWidget::CreateWidgetInstance(UGameInstance & GameInstance,TSubclassOf<UUserWidget> UserWidgetClass,FName WidgetName)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587068)

<a id="sym-1587823"></a>

## UUserWidget::CreateWidgetInstance

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1474 · prototype

```
UUserWidget * UUserWidget::CreateWidgetInstance(UWorld & World,TSubclassOf<UUserWidget> UserWidgetClass,FName WidgetName)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587069)

<a id="sym-1587824"></a>

## UUserWidget::CreateInstanceInternal

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1478 · prototype

```
UUserWidget * UUserWidget::CreateInstanceInternal(UObject * Outer,TSubclassOf<UUserWidget> UserWidgetClass,FName WidgetName,UWorld * World,ULocalPlayer * LocalPlayer)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587070)

<a id="sym-1587825"></a>

## UUserWidget::ClearStoppedAnimationStates

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1480 · prototype

```
void UUserWidget::ClearStoppedAnimationStates()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587072)

<a id="sym-1587826"></a>

## UUserWidget::UpdatePlayerContextIfInvalid

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1483 · prototype

```
void UUserWidget::UpdatePlayerContextIfInvalid(const FLocalPlayerContext & ParentPlayerContext)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587073)

Комментарий исходника

```
If this widget's player context is invalid, this function will set it to the provided player context, otherwise it will keep its current player context and call CheckUpdatePlayerContext on its children
```

<a id="sym-1587827"></a>

## UUserWidget::AddReferencedObjects

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1574 · prototype

```
void UUserWidget::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587071)

<a id="sym-1587828"></a>

## UUserWidget::RebuildWidget

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1576 · prototype

```
TSharedRef<SWidget> UUserWidget::RebuildWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586933)

<a id="sym-1587829"></a>

## UUserWidget::OnWidgetRebuilt

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1577 · prototype

```
void UUserWidget::OnWidgetRebuilt()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586935)

<a id="sym-1587830"></a>

## UUserWidget::GetFullScreenOffset

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1580 · prototype

```
FMargin UUserWidget::GetFullScreenOffset() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586962)

<a id="sym-1587831"></a>

## UUserWidget::NativeOnInitialized

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1582 · prototype

```
void UUserWidget::NativeOnInitialized()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586988)

<a id="sym-1587832"></a>

## UUserWidget::NativePreConstruct

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1583 · prototype

```
void UUserWidget::NativePreConstruct()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586990)

<a id="sym-1587833"></a>

## UUserWidget::NativeConstruct

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1584 · prototype

```
void UUserWidget::NativeConstruct()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586992)

<a id="sym-1587834"></a>

## UUserWidget::NativeDestruct

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1585 · prototype

```
void UUserWidget::NativeDestruct()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586994)

<a id="sym-1587835"></a>

## UUserWidget::NativeTick

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1586 · prototype

```
void UUserWidget::NativeTick(const FGeometry & MyGeometry,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587003)

<a id="sym-1587836"></a>

## UUserWidget::NativePaint

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1592 · prototype

```
int32 UUserWidget::NativePaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587021)

Комментарий исходника

```
Native implemented paint function for the Widget
Returns the maximum LayerID painted on
```

<a id="sym-1587837"></a>

## UUserWidget::GetMinimumDesiredSize

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1594 · function

```
FVector2D UUserWidget::GetMinimumDesiredSize() const
```

AST · строки 1594–1594

```
1594 Возвращает MinimumDesiredSize
```

<a id="sym-1587838"></a>

## UUserWidget::SetMinimumDesiredSize

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1595 · prototype

```
void UUserWidget::SetMinimumDesiredSize(FVector2D InMinimumDesiredSize)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587022)

<a id="sym-1587839"></a>

## UUserWidget::NativeIsInteractable

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1597 · prototype

```
bool UUserWidget::NativeIsInteractable() const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587023)

<a id="sym-1587840"></a>

## UUserWidget::NativeSupportsKeyboardFocus

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1598 · prototype

```
bool UUserWidget::NativeSupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587024)

<a id="sym-1587841"></a>

## UUserWidget::NativeSupportsCustomNavigation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1599 · function

```
bool UUserWidget::NativeSupportsCustomNavigation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1599–1599

```
1599 Возвращает false
```

<a id="sym-1587842"></a>

## UUserWidget::NativeOnFocusReceived

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1601 · prototype

```
FReply UUserWidget::NativeOnFocusReceived(const FGeometry & InGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587027)

<a id="sym-1587843"></a>

## UUserWidget::NativeOnFocusLost

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1602 · prototype

```
void UUserWidget::NativeOnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587028)

<a id="sym-1587844"></a>

## UUserWidget::NativeOnFocusChanging

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1603 · prototype

```
void UUserWidget::NativeOnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587029)

<a id="sym-1587845"></a>

## UUserWidget::NativeOnAddedToFocusPath

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1604 · prototype

```
void UUserWidget::NativeOnAddedToFocusPath(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587030)

<a id="sym-1587846"></a>

## UUserWidget::NativeOnRemovedFromFocusPath

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1605 · prototype

```
void UUserWidget::NativeOnRemovedFromFocusPath(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587031)

<a id="sym-1587847"></a>

## UUserWidget::NativeOnNavigation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1606 · prototype

```
FNavigationReply UUserWidget::NativeOnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent,const FNavigationReply & InDefaultReply)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587032)

<a id="sym-1587848"></a>

## UUserWidget::NativeOnKeyChar

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1607 · prototype

```
FReply UUserWidget::NativeOnKeyChar(const FGeometry & InGeometry,const FCharacterEvent & InCharEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587033)

<a id="sym-1587849"></a>

## UUserWidget::NativeOnPreviewKeyDown

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1608 · prototype

```
FReply UUserWidget::NativeOnPreviewKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587034)

<a id="sym-1587850"></a>

## UUserWidget::NativeOnKeyDown

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1609 · prototype

```
FReply UUserWidget::NativeOnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587035)

<a id="sym-1587851"></a>

## UUserWidget::NativeOnKeyUp

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1610 · prototype

```
FReply UUserWidget::NativeOnKeyUp(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587036)

<a id="sym-1587852"></a>

## UUserWidget::NativeOnAnalogValueChanged

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1611 · prototype

```
FReply UUserWidget::NativeOnAnalogValueChanged(const FGeometry & InGeometry,const FAnalogInputEvent & InAnalogEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587037)

<a id="sym-1587853"></a>

## UUserWidget::NativeOnMouseButtonDown

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1612 · prototype

```
FReply UUserWidget::NativeOnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587038)

<a id="sym-1587854"></a>

## UUserWidget::NativeOnPreviewMouseButtonDown

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1613 · prototype

```
FReply UUserWidget::NativeOnPreviewMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587039)

<a id="sym-1587855"></a>

## UUserWidget::NativeOnMouseButtonUp

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1614 · prototype

```
FReply UUserWidget::NativeOnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587040)

<a id="sym-1587856"></a>

## UUserWidget::NativeOnMouseMove

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1615 · prototype

```
FReply UUserWidget::NativeOnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587041)

<a id="sym-1587857"></a>

## UUserWidget::NativeOnMouseEnter

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1616 · prototype

```
void UUserWidget::NativeOnMouseEnter(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587042)

<a id="sym-1587858"></a>

## UUserWidget::NativeOnMouseLeave

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1617 · prototype

```
void UUserWidget::NativeOnMouseLeave(const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587043)

<a id="sym-1587859"></a>

## UUserWidget::NativeOnMouseWheel

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1618 · prototype

```
FReply UUserWidget::NativeOnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587044)

<a id="sym-1587860"></a>

## UUserWidget::NativeOnMouseButtonDoubleClick

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1619 · prototype

```
FReply UUserWidget::NativeOnMouseButtonDoubleClick(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587045)

<a id="sym-1587861"></a>

## UUserWidget::NativeOnDragDetected

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1620 · prototype

```
void UUserWidget::NativeOnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent,UDragDropOperation * & OutOperation)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587046)

<a id="sym-1587862"></a>

## UUserWidget::NativeOnDragEnter

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1621 · prototype

```
void UUserWidget::NativeOnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent,UDragDropOperation * InOperation)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587047)

<a id="sym-1587863"></a>

## UUserWidget::NativeOnDragLeave

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1622 · prototype

```
void UUserWidget::NativeOnDragLeave(const FDragDropEvent & InDragDropEvent,UDragDropOperation * InOperation)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587048)

<a id="sym-1587864"></a>

## UUserWidget::NativeOnDragOver

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1623 · prototype

```
bool UUserWidget::NativeOnDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent,UDragDropOperation * InOperation)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587049)

<a id="sym-1587865"></a>

## UUserWidget::NativeOnDrop

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1624 · prototype

```
bool UUserWidget::NativeOnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent,UDragDropOperation * InOperation)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587050)

<a id="sym-1587866"></a>

## UUserWidget::NativeOnDragCancelled

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1625 · prototype

```
void UUserWidget::NativeOnDragCancelled(const FDragDropEvent & InDragDropEvent,UDragDropOperation * InOperation)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587051)

<a id="sym-1587867"></a>

## UUserWidget::NativeOnTouchGesture

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1626 · prototype

```
FReply UUserWidget::NativeOnTouchGesture(const FGeometry & InGeometry,const FPointerEvent & InGestureEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587052)

<a id="sym-1587868"></a>

## UUserWidget::NativeOnTouchStarted

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1627 · prototype

```
FReply UUserWidget::NativeOnTouchStarted(const FGeometry & InGeometry,const FPointerEvent & InGestureEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587053)

<a id="sym-1587869"></a>

## UUserWidget::NativeOnTouchMoved

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1628 · prototype

```
FReply UUserWidget::NativeOnTouchMoved(const FGeometry & InGeometry,const FPointerEvent & InGestureEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587054)

<a id="sym-1587870"></a>

## UUserWidget::NativeOnTouchEnded

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1629 · prototype

```
FReply UUserWidget::NativeOnTouchEnded(const FGeometry & InGeometry,const FPointerEvent & InGestureEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587055)

<a id="sym-1587871"></a>

## UUserWidget::NativeOnMotionDetected

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1630 · prototype

```
FReply UUserWidget::NativeOnMotionDetected(const FGeometry & InGeometry,const FMotionEvent & InMotionEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587056)

<a id="sym-1587872"></a>

## UUserWidget::NativeOnTouchForceChanged

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1631 · prototype

```
FReply UUserWidget::NativeOnTouchForceChanged(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587057)

<a id="sym-1587873"></a>

## UUserWidget::NativeOnTouchFirstMove

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1632 · prototype

```
FReply UUserWidget::NativeOnTouchFirstMove(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587058)

<a id="sym-1587874"></a>

## UUserWidget::NativeOnCursorQuery

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1633 · prototype

```
FCursorReply UUserWidget::NativeOnCursorQuery(const FGeometry & InGeometry,const FPointerEvent & InCursorEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587059)

<a id="sym-1587875"></a>

## UUserWidget::NativeOnNavigation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1634 · prototype

```
FNavigationReply UUserWidget::NativeOnNavigation(const FGeometry & InGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587060)

<a id="sym-1587876"></a>

## UUserWidget::NativeOnMouseCaptureLost

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1635 · prototype

```
void UUserWidget::NativeOnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587061)

<a id="sym-1587877"></a>

## UUserWidget::NativeOnFinishedPointerInput

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1636 · function

```
void UUserWidget::NativeOnFinishedPointerInput()
```

AST · строки 1636–1636

```
1636 Пустое тело функции.
```

<a id="sym-1587878"></a>

## UUserWidget::TickActionsAndAnimation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1643 · prototype

```
void UUserWidget::TickActionsAndAnimation(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587004)

Комментарий исходника

```
Ticks the active sequences and latent actions that have been scheduled for this Widget.
```

<a id="sym-1587879"></a>

## UUserWidget::PostTickActionsAndAnimation

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1646 · function

```
void UUserWidget::PostTickActionsAndAnimation(float InDeltaTime)
```

AST · строки 1646–1646

```
1646 Пустое тело функции.
```

<a id="sym-1587880"></a>

## UUserWidget::RemoveObsoleteBindings

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1648 · prototype

```
void UUserWidget::RemoveObsoleteBindings(const TArray<FName> & NamedSlots)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586965)

<a id="sym-1587881"></a>

## UUserWidget::GetAnimationState

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1650 · prototype

```
TSharedPtr<const FWidgetAnimationState> UUserWidget::GetAnimationState(const UWidgetAnimation * InAnimation) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586885)

<a id="sym-1587882"></a>

## UUserWidget::GetAnimationState

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1651 · prototype

```
TSharedPtr<FWidgetAnimationState> UUserWidget::GetAnimationState(const UWidgetAnimation * InAnimation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586886)

<a id="sym-1587883"></a>

## UUserWidget::GetOrAddAnimationState

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1652 · prototype

```
TSharedPtr<FWidgetAnimationState> UUserWidget::GetOrAddAnimationState(UWidgetAnimation * InAnimation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586887)

<a id="sym-1587884"></a>

## UUserWidget::ExecuteQueuedAnimationTransitions

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1654 · prototype

```
void UUserWidget::ExecuteQueuedAnimationTransitions()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586888)

<a id="sym-1587885"></a>

## UUserWidget::ConditionalTearDownAnimations

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1656 · prototype

```
void UUserWidget::ConditionalTearDownAnimations()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586889)

<a id="sym-1587886"></a>

## UUserWidget::TearDownAnimations

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1658 · prototype

```
void UUserWidget::TearDownAnimations()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586890)

<a id="sym-1587887"></a>

## UUserWidget::DisableAnimations

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1660 · prototype

```
void UUserWidget::DisableAnimations()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586891)

<a id="sym-1587888"></a>

## UUserWidget::Invalidate

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1662 · prototype

```
void UUserWidget::Invalidate(EInvalidateWidgetReason InvalidateReason)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586892)

<a id="sym-1587889"></a>

## UUserWidget::ListenForInputAction

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1669 · prototype

```
void UUserWidget::ListenForInputAction(FName ActionName,TEnumAsByte<EInputEvent> EventType,bool bConsume,FOnInputAction Callback)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587008)

Комментарий исходника

```
Listens for a particular Player Input Action by name.  This requires that those actions are being executed, and
that we're not currently in UI-Only Input Mode.
```

<a id="sym-1587890"></a>

## UUserWidget::StopListeningForInputAction

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1675 · prototype

```
void UUserWidget::StopListeningForInputAction(FName ActionName,TEnumAsByte<EInputEvent> EventType)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587009)

Комментарий исходника

```
Removes the binding for a particular action's callback.
```

<a id="sym-1587891"></a>

## UUserWidget::StopListeningForAllInputActions

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1681 · prototype

```
void UUserWidget::StopListeningForAllInputActions()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587010)

Комментарий исходника

```
Stops listening to all input actions, and unregisters the input component with the player controller.
```

<a id="sym-1587892"></a>

## UUserWidget::RegisterInputComponent

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1689 · prototype

```
void UUserWidget::RegisterInputComponent()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587012)

Комментарий исходника

```
ListenForInputAction will automatically Register an Input Component with the player input system.
If you however, want to Pause and Resume, listening for a set of actions, the best way is to use
UnregisterInputComponent to pause, and RegisterInputComponent to resume listening.
```

<a id="sym-1587893"></a>

## UUserWidget::UnregisterInputComponent

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1697 · prototype

```
void UUserWidget::UnregisterInputComponent()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587013)

Комментарий исходника

```
StopListeningForAllInputActions will automatically Register an Input Component with the player input system.
If you however, want to Pause and Resume, listening for a set of actions, the best way is to use
UnregisterInputComponent to pause, and RegisterInputComponent to resume listening.
```

<a id="sym-1587894"></a>

## UUserWidget::IsListeningForInputAction

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1703 · prototype

```
bool UUserWidget::IsListeningForInputAction(FName ActionName) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587011)

Комментарий исходника

```
Checks if the action has a registered callback with the input component.
```

<a id="sym-1587895"></a>

## UUserWidget::SetInputActionPriority

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1706 · prototype

```
void UUserWidget::SetInputActionPriority(int32 NewPriority)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587014)

<a id="sym-1587896"></a>

## UUserWidget::SetInputActionBlocking

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1709 · prototype

```
void UUserWidget::SetInputActionBlocking(bool bShouldBlock)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587016)

<a id="sym-1587897"></a>

## UUserWidget::OnInputAction

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1711 · prototype

```
void UUserWidget::OnInputAction(FOnInputAction Callback)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587018)

<a id="sym-1587898"></a>

## UUserWidget::InitializeInputComponent

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1714 · prototype

```
void UUserWidget::InitializeInputComponent()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587019)

<a id="sym-1587899"></a>

## UUserWidget::CreateInputComponent

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1740 · prototype

```
void UUserWidget::CreateInputComponent()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586996)

Комментарий исходника

```
Spawns the InputComponent and binds any script delegates if bAutomaticallyRegisterInputOnConstruction is true.

bAutomaticallyRegisterInputOnConstruction is true when there are input event nodes in the graph
of this widget, which would in turn need to be bound in order to receive their callbacks.

This should only happen once per widget when it is spawned and initialized.
```

<a id="sym-1587900"></a>

## UUserWidget::StartProcessingInputScriptDelegates

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1746 · prototype

```
void UUserWidget::StartProcessingInputScriptDelegates()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586997)

Комментарий исходника

```
Pushes the input component to the input stack and allows for any
script delegates on this widget to get called.
```

<a id="sym-1587901"></a>

## UUserWidget::StopProcessingInputScriptDelegates

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1755 · prototype

```
void UUserWidget::StopProcessingInputScriptDelegates()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586998)

Комментарий исходника

```
Removes this widget's input component from the input stack,
stopping any script delegates from being called.

This does not actually destroy or unbind any of the delegates yet, because the widget may be added 
to the viewport again the future, and the binding process can be expensive.
```

<a id="sym-1587902"></a>

## UUserWidget::DestroyInputComponent

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1761 · prototype

```
void UUserWidget::DestroyInputComponent()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586999)

Комментарий исходника

```
Unbinds all script delegates that this widget has bound to on its input component,
removes it from the input stack, and deletes the actual input component object.
```

<a id="sym-1587903"></a>

## UUserWidget::HandleOwningLocalPlayerControllerChanged

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1769 · prototype

```
void UUserWidget::HandleOwningLocalPlayerControllerChanged(APlayerController * NewPlayerController)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587002)

Комментарий исходника

```
A callback bound to this widget's owning local player which will fire when the player controller has changed.
```

<a id="sym-1587904"></a>

## UUserWidget::StartListeningForPlayerControllerChanges

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1770 · prototype

```
void UUserWidget::StartListeningForPlayerControllerChanges()
```

[Разбор связанной реализации](symbols-1587.md#sym-1587000)

<a id="sym-1587905"></a>

## UUserWidget::StopListeningForPlayerControllerChanges

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1771 · prototype

```
void UUserWidget::StopListeningForPlayerControllerChanges()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587001)

<a id="sym-1587906"></a>

## UUserWidget::OnLatentActionsChanged

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1778 · prototype

```
void UUserWidget::OnLatentActionsChanged(UObject * ObjectWhichChanged,ELatentActionChangeType ChangeType)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587075)

<a id="sym-1587907"></a>

## UUserWidget::GetInitializingFromWidgetTree

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1786 · prototype

```
uint32 & UUserWidget::GetInitializingFromWidgetTree()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586859)

<a id="sym-1587908"></a>

## UUserWidget::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1790 · prototype

```
UUserWidget::PROPERTY_BINDING_IMPLEMENTATION(FLinearColor,ColorAndOpacity)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1587909"></a>

## UUserWidget::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1791 · prototype

```
UUserWidget::PROPERTY_BINDING_IMPLEMENTATION(FSlateColor,ForegroundColor)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1587910"></a>

## CreateWidgetHelpers::ValidateUserWidgetClass

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1813 · prototype

```
bool CreateWidgetHelpers::ValidateUserWidgetClass(const UClass * UserWidgetClass)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587082)

<a id="sym-1587911"></a>

## CreateWidget

Source/Runtime/UMG/Public/Blueprint/UserWidget.h, строка 1819 · function

```
WidgetT * CreateWidget(OwnerType OwningObject,TSubclassOf<UUserWidget> UserWidgetClass=WidgetT::StaticClass (),FName WidgetName=NAME_None)
```

AST · строки 1819–1837

```
1821 Операция — static_assert(TIsDerivedFrom<WidgetT, UUserWidget>::IsDerived, "CreateWidget can only be used to create UserWidget instances. If creating a UWidget, use WidgetTree::ConstructWidget.");
1823 Операция — static_assert(TIsDerivedFrom<TPointedToType<OwnerType>, UWidget>::IsDerived || TIsDerivedFrom<TPointedToType<OwnerType>, UWidgetTree>::IsDerived || TIsDerivedFrom<TPointedToType<OwnerType>, APlayerController>::IsDerived || TIsDerivedFrom<TPointedToType<OwnerType>, UGameInstance>::IsDerived || TIsDerivedFrom<TPointedToType<OwnerType>, UWorld>::IsDerived, "The given OwningObject is not of a supported type for use with CreateWidget.");
1829 Вызывает SCOPE_CYCLE_COUNTER(STAT_CreateWidget)
1830 Объявляет — FScopeCycleCounterUObject WidgetObjectCycleCounter(UserWidgetClass, GET_STATID(STAT_CreateWidget));
1832 Если (OwningObject)
1834   Возвращает Cast<WidgetT>(UUserWidget::CreateWidgetInstance(*OwningObject, UserWidgetClass, WidgetName))
1836 Возвращает nullptr
```

<a id="sym-1587912"></a>

## UUserWidgetBlueprint::AllowEditorWidget

Source/Runtime/UMG/Public/Blueprint/UserWidgetBlueprint.h, строка 15 · function

```
bool UUserWidgetBlueprint::AllowEditorWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15–15

```
15 Возвращает false
```

<a id="sym-1587913"></a>

## UUserWidgetBlueprint::ShouldAutomaticallyRegisterInputOnConstruction

Source/Runtime/UMG/Public/Blueprint/UserWidgetBlueprint.h, строка 17 · function

```
bool UUserWidgetBlueprint::ShouldAutomaticallyRegisterInputOnConstruction() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-1587914"></a>

## FUserWidgetPool::FUserWidgetPool

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 31 · prototype

```
FUserWidgetPool::FUserWidgetPool()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1587915"></a>

## FUserWidgetPool::FUserWidgetPool

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 32 · prototype

```
FUserWidgetPool::FUserWidgetPool(UWidget & InOwningWidget)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584644)

<a id="sym-1587916"></a>

## FUserWidgetPool::~FUserWidgetPool

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 33 · prototype

```
FUserWidgetPool::~FUserWidgetPool()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584645)

<a id="sym-1587917"></a>

## FUserWidgetPool::SetWorld

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 36 · prototype

```
void FUserWidgetPool::SetWorld(UWorld * OwningWorld)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584646)

Комментарий исходника

```
In the case that you don't have an owner widget, you should set a world to your pool, or it won't be able to construct widgets.
```

<a id="sym-1587918"></a>

## FUserWidgetPool::SetDefaultPlayerController

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 43 · prototype

```
void FUserWidgetPool::SetDefaultPlayerController(APlayerController * InDefaultPlayerController)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584647)

Комментарий исходника

```
In the case a pool has no owner widget, a default player controller can optionally be specified allowing greater control  
in split screen scenarios. The following priority rules are applied when determining the controller which should own created widgets:
Controller of owning widget (if set) > Default player controller (if set) > First local player controller from world.
```

<a id="sym-1587919"></a>

## FUserWidgetPool::RebuildWidgets

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 46 · prototype

```
void FUserWidgetPool::RebuildWidgets()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584648)

Комментарий исходника

```
Triggers RebuildWidget on all currently active UserWidget instances
```

<a id="sym-1587920"></a>

## FUserWidgetPool::AddReferencedObjects

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 49 · prototype

```
void FUserWidgetPool::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584649)

Комментарий исходника

```
Report any references to UObjects to the reference collector (only necessary if this is not already a UPROPERTY)
```

<a id="sym-1587921"></a>

## FUserWidgetPool::IsInitialized

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 51 · function

```
bool FUserWidgetPool::IsInitialized() const
```

AST · строки 51–51

```
51 Возвращает OwningWidget.IsValid() || OwningWorld.IsValid()
```

<a id="sym-1587922"></a>

## FUserWidgetPool::GetActiveWidgets

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 52 · function

```
const TArray<UUserWidget * > & FUserWidgetPool::GetActiveWidgets() const
```

Границы Ctags · строки 52–52

```
52 Возвращает ActiveWidgets
```

<a id="sym-1587923"></a>

## FUserWidgetPool::GetOrCreateInstance

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 59 · function

```
UserWidgetT * FUserWidgetPool::GetOrCreateInstance(TSubclassOf<UserWidgetT> WidgetClass)
```

AST · строки 59–67

```
62 Возвращает AddActiveWidgetInternal(WidgetClass, [] (UUserWidget* Widget, TSharedRef<SWidget> Content) { return SNew(SObjectWidget, Widget)[Content]; })
```

<a id="sym-1587924"></a>

## FUserWidgetPool::GetOrCreateInstance::__anon5bbd04750102

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 64 · function

```
FUserWidgetPool::GetOrCreateInstance::__anon5bbd04750102(UUserWidget* Widget, TSharedRef<SWidget> Content)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — []
65 Возвращает SNew(SObjectWidget, Widget)[Content]
```

<a id="sym-1587925"></a>

## FUserWidgetPool::GetOrCreateInstance

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 73 · function

```
UserWidgetT * FUserWidgetPool::GetOrCreateInstance(TSubclassOf<UserWidgetT> WidgetClass,WidgetConstructFunc ConstructWidgetFunc)
```

Возвращает результат AddActiveWidgetInternal с аргументами WidgetClass, ConstructWidgetFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает AddActiveWidgetInternal(WidgetClass, ConstructWidgetFunc)
```

<a id="sym-1587926"></a>

## FUserWidgetPool::Release

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 79 · prototype

```
void FUserWidgetPool::Release(UUserWidget * Widget,bool bReleaseSlate=false)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584650)

Комментарий исходника

```
Return a widget object to the pool, allowing it to be reused in the future
```

<a id="sym-1587927"></a>

## FUserWidgetPool::Release

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 82 · prototype

```
void FUserWidgetPool::Release(TArray<UUserWidget * > Widgets,bool bReleaseSlate=false)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584651)

Комментарий исходника

```
Return a widget object to the pool, allowing it to be reused in the future
```

<a id="sym-1587928"></a>

## FUserWidgetPool::ReleaseAll

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 85 · prototype

```
void FUserWidgetPool::ReleaseAll(bool bReleaseSlate=false)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584652)

Комментарий исходника

```
Returns all active widget objects to the inactive pool and optionally destroys all cached underlying slate widgets.
```

<a id="sym-1587929"></a>

## FUserWidgetPool::ResetPool

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 88 · prototype

```
void FUserWidgetPool::ResetPool()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584653)

Комментарий исходника

```
Full reset of all created widget objects (and any cached underlying slate)
```

<a id="sym-1587930"></a>

## FUserWidgetPool::ReleaseInactiveSlateResources

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 91 · prototype

```
void FUserWidgetPool::ReleaseInactiveSlateResources()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584654)

Комментарий исходника

```
Reset of all cached underlying Slate widgets, only for inactive widgets in the pool.
```

<a id="sym-1587931"></a>

## FUserWidgetPool::ReleaseSlateResources

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 94 · function

```
void FUserWidgetPool::ReleaseSlateResources()
```

Передаёт управление ReleaseAllSlateResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–94

```
94 Вызывает ReleaseAllSlateResources()
```

<a id="sym-1587932"></a>

## FUserWidgetPool::ReleaseAllSlateResources

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 97 · prototype

```
void FUserWidgetPool::ReleaseAllSlateResources()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584655)

Комментарий исходника

```
Reset of all cached underlying Slate widgets, but not the active UUserWidget objects
```

<a id="sym-1587933"></a>

## FUserWidgetPool::AddActiveWidgetInternal

Source/Runtime/UMG/Public/Blueprint/UserWidgetPool.h, строка 101 · function

```
UserWidgetT * FUserWidgetPool::AddActiveWidgetInternal(TSubclassOf<UserWidgetT> WidgetClass,WidgetConstructFunc ConstructWidgetFunc)
```

AST · строки 101–152

```
103 Если (!ensure(IsInitialized()) || !WidgetClass)
105   Возвращает nullptr
108 Объявляет — UUserWidget* WidgetInstance = nullptr;
109 Перебор — for (UUserWidget* InactiveWidget : InactiveWidgets)
111   Если (InactiveWidget->GetClass() == WidgetClass)
113     Записывает в WidgetInstance значение InactiveWidget
114     Вызывает InactiveWidgets.RemoveSingleSwap(InactiveWidget)
115     Выходит из ближайшего цикла или switch — break;
119 Объявляет — UWidget* OwningWidgetPtr = OwningWidget.Get();
120 Если (!WidgetInstance)
122   Если (OwningWidgetPtr)
124     Записывает в WidgetInstance значение CreateWidget(OwningWidgetPtr, WidgetClass)
126   Иначе
126     Если (APlayerController* PlayerControllerPtr = DefaultPlayerController.Get())
128       Записывает в WidgetInstance значение CreateWidget(PlayerControllerPtr, WidgetClass)
130     Иначе
132       Записывает в WidgetInstance значение CreateWidget(OwningWorld.Get(), WidgetClass)
136 Если (WidgetInstance)
138   Вызывает ActiveWidgets.Add(WidgetInstance)
141   Если (!OwningWidgetPtr || OwningWidgetPtr->GetCachedWidget().IsValid())
143     Объявляет — TSharedPtr<SWidget>& CachedSlateWidget = CachedSlateByWidgetObject.FindOrAdd(WidgetInstance);
144     Если (!CachedSlateWidget.IsValid())
146       Записывает в CachedSlateWidget значение WidgetInstance->TakeDerivedWidget(ConstructWidgetFunc)
151 Возвращает Cast<UserWidgetT>(WidgetInstance)
```

<a id="sym-1587934"></a>

## FDelegateRuntimeBinding::GENERATED_USTRUCT_BODY

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 31 · prototype

```
FDelegateRuntimeBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1587935"></a>

## FWidgetBlueprintGeneratedClassDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 60 · prototype

```
FWidgetBlueprintGeneratedClassDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FGetAssetTagsWithContext,const UWidgetBlueprintGeneratedClass *,FAssetRegistryTagsContext)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
delegate for generating widget asset registry tags.
```

<a id="sym-1587936"></a>

## FWidgetBlueprintGeneratedClassDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 61 · prototype

```
FWidgetBlueprintGeneratedClassDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FGetAssetTags,const UWidgetBlueprintGeneratedClass *,TArray<UObject::FAssetRegistryTag> &)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-1587937"></a>

## FWidgetBlueprintGeneratedClassDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 62 · prototype

```
FWidgetBlueprintGeneratedClassDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FCollectSaveOverrides,const UWidgetBlueprintGeneratedClass *,FObjectCollectSaveOverridesContext)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-1587938"></a>

## UWidgetBlueprintGeneratedClass::UWidgetBlueprintGeneratedClass

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 86 · prototype

```
UWidgetBlueprintGeneratedClass::UWidgetBlueprintGeneratedClass()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587087)

<a id="sym-1587939"></a>

## UWidgetBlueprintGeneratedClass::GetWidgetTreeArchetype

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 159 · function

```
UWidgetTree * UWidgetBlueprintGeneratedClass::GetWidgetTreeArchetype() const
```

AST · строки 159–159

```
159 Возвращает WidgetTree
```

<a id="sym-1587940"></a>

## UWidgetBlueprintGeneratedClass::SetWidgetTreeArchetype

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 160 · prototype

```
void UWidgetBlueprintGeneratedClass::SetWidgetTreeArchetype(UWidgetTree * InWidgetTree)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587098)

<a id="sym-1587941"></a>

## UWidgetBlueprintGeneratedClass::GetNamedSlotArchetypeContent

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 162 · prototype

```
void UWidgetBlueprintGeneratedClass::GetNamedSlotArchetypeContent(TFunctionRef<void (FName,UWidget *)> Predicate) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587099)

<a id="sym-1587942"></a>

## UWidgetBlueprintGeneratedClass::FindWidgetTreeOwningClass

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 165 · prototype

```
UWidgetBlueprintGeneratedClass * UWidgetBlueprintGeneratedClass::FindWidgetTreeOwningClass() const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587101)

Комментарий исходника

```
Walks up the hierarchy looking for a valid widget tree.
```

<a id="sym-1587943"></a>

## UWidgetBlueprintGeneratedClass::Serialize

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 168 · prototype

```
void UWidgetBlueprintGeneratedClass::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587100)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-1587944"></a>

## UWidgetBlueprintGeneratedClass::PostLoad

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 169 · prototype

```
void UWidgetBlueprintGeneratedClass::PostLoad()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587095)

<a id="sym-1587945"></a>

## UWidgetBlueprintGeneratedClass::NeedsLoadForServer

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 170 · prototype

```
bool UWidgetBlueprintGeneratedClass::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587097)

<a id="sym-1587946"></a>

## UWidgetBlueprintGeneratedClass::GetAssetRegistryTags

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 172 · prototype

```
void UWidgetBlueprintGeneratedClass::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587105)

<a id="sym-1587947"></a>

## UWidgetBlueprintGeneratedClass::CollectSaveOverrides

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 173 · prototype

```
void UWidgetBlueprintGeneratedClass::CollectSaveOverrides(FObjectCollectSaveOverridesContext SaveContext)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587106)

<a id="sym-1587948"></a>

## UWidgetBlueprintGeneratedClass::PurgeClass

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 177 · prototype

```
void UWidgetBlueprintGeneratedClass::PurgeClass(bool bRecompilingOnLoad)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587096)

<a id="sym-1587949"></a>

## UWidgetBlueprintGeneratedClass::InitializeWidget

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 184 · prototype

```
void UWidgetBlueprintGeneratedClass::InitializeWidget(UUserWidget * UserWidget) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587094)

Комментарий исходника

```
This is the function that makes UMG work.  Once a user widget is constructed, it will post load
call into its generated class and ask to be initialized.  The class will perform all the delegate
binding and wiring necessary to have the user's widget perform as desired.
```

<a id="sym-1587950"></a>

## UWidgetBlueprintGeneratedClass::InitializeWidgetStatic

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 186 · prototype

```
void UWidgetBlueprintGeneratedClass::InitializeWidgetStatic(UUserWidget * UserWidget,const UClass * InClass,UWidgetTree * InWidgetTree,const UClass * InWidgetTreeWidgetClass,const TArrayView<UWidgetAnimation * > InAnimations,const TArrayView<const FDelegateRuntimeBinding> InBindings)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587089)

<a id="sym-1587951"></a>

## UWidgetBlueprintGeneratedClass::ClassRequiresNativeTick

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 193 · function

```
bool UWidgetBlueprintGeneratedClass::ClassRequiresNativeTick() const
```

AST · строки 193–193

```
193 Возвращает bClassRequiresNativeTick
```

<a id="sym-1587952"></a>

## UWidgetBlueprintGeneratedClass::SetClassRequiresNativeTick

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 196 · prototype

```
void UWidgetBlueprintGeneratedClass::SetClassRequiresNativeTick(bool InClassRequiresNativeTick)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587093)

<a id="sym-1587953"></a>

## UWidgetBlueprintGeneratedClass::GetExtension

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 201 · function

```
ExtensionType * UWidgetBlueprintGeneratedClass::GetExtension(bool bIncludeSuper=true)
```

AST · строки 201–204

```
203 Возвращает Cast<ExtensionType>(GetExtension(ExtensionType::StaticClass(), bIncludeSuper))
```

<a id="sym-1587954"></a>

## UWidgetBlueprintGeneratedClass::GetExtension

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 207 · prototype

```
UWidgetBlueprintGeneratedClassExtension * UWidgetBlueprintGeneratedClass::GetExtension(TSubclassOf<UWidgetBlueprintGeneratedClassExtension> InExtensionType,bool bIncludeSuper=true)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587102)

Комментарий исходника

```
Find the first extension of the requested type.
```

<a id="sym-1587955"></a>

## UWidgetBlueprintGeneratedClass::GetExtensions

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 210 · prototype

```
TArray<UWidgetBlueprintGeneratedClassExtension * > UWidgetBlueprintGeneratedClass::GetExtensions(TSubclassOf<UWidgetBlueprintGeneratedClassExtension> InExtensionType,bool bIncludeSuper=true)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587103)

Комментарий исходника

```
Find the extensions of the requested type.
```

<a id="sym-1587956"></a>

## UWidgetBlueprintGeneratedClass::ForEachExtension

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 213 · function

```
void UWidgetBlueprintGeneratedClass::ForEachExtension(Predicate Pred,bool bIncludeSuper=true) const
```

AST · строки 213–227

```
215 Перебор — for (UWidgetBlueprintGeneratedClassExtension* Extension : Extensions)
217   Вызывает check(Extension)
218   Вызывает Pred(Extension)
220 Если (bIncludeSuper)
222   Если (UWidgetBlueprintGeneratedClass* ParentClass = Cast<UWidgetBlueprintGeneratedClass>(GetSuperClass()))
224     Вызывает ParentClass->ForEachExtension(MoveTemp(Pred))
```

<a id="sym-1587957"></a>

## UWidgetBlueprintGeneratedClass::InitializeBindingsStatic

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 230 · prototype

```
void UWidgetBlueprintGeneratedClass::InitializeBindingsStatic(UUserWidget * UserWidget,const TArrayView<const FDelegateRuntimeBinding> InBindings,const TMap<FName,FObjectPropertyBase * > & InPropertyMap)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587088)

<a id="sym-1587958"></a>

## UWidgetBlueprintGeneratedClass::BindAnimationsStatic

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 231 · prototype

```
void UWidgetBlueprintGeneratedClass::BindAnimationsStatic(UUserWidget * Instance,const TArrayView<UWidgetAnimation * > InAnimations,const TMap<FName,FObjectPropertyBase * > & InPropertyMap)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587092)

<a id="sym-1587959"></a>

## UWidgetBlueprintGeneratedClass::GetExtensions

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintGeneratedClass.h, строка 233 · prototype

```
void UWidgetBlueprintGeneratedClass::GetExtensions(TArray<UWidgetBlueprintGeneratedClassExtension * > & OutExtensions,TSubclassOf<UWidgetBlueprintGeneratedClassExtension> InExtensionType,bool bIncludeSuper)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587104)

<a id="sym-1587960"></a>

## UWidgetBlueprintLibrary::Create

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 34 · prototype

```
class:UUserWidget * UWidgetBlueprintLibrary::Create(UObject * WorldContextObject,TSubclassOf<class UUserWidget> WidgetType,APlayerController * OwningPlayer)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587108)

Комментарий исходника

```
Creates a widget
```

<a id="sym-1587961"></a>

## UWidgetBlueprintLibrary::CreateDragDropOperation

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 41 · prototype

```
UDragDropOperation * UWidgetBlueprintLibrary::CreateDragDropOperation(TSubclassOf<UDragDropOperation> OperationClass)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587109)

Комментарий исходника

```
Creates a new drag and drop operation that can be returned from a drag begin to inform the UI what i
being dragged and dropped and what it looks like.
```

<a id="sym-1587962"></a>

## UWidgetBlueprintLibrary::SetInputMode_UIOnlyEx

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 49 · prototype

```
void UWidgetBlueprintLibrary::SetInputMode_UIOnlyEx(APlayerController * PlayerController,UWidget * InWidgetToFocus=nullptr,EMouseLockMode InMouseLockMode=EMouseLockMode::DoNotLock,const bool bFlushInput=false)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587110)

Комментарий исходника

```
Setup an input mode that allows only the UI to respond to user input.

Note: This means that any bound Input Events in the widget will not be called!
```

<a id="sym-1587963"></a>

## UWidgetBlueprintLibrary::SetInputMode_GameAndUIEx

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 56 · prototype

```
void UWidgetBlueprintLibrary::SetInputMode_GameAndUIEx(APlayerController * PlayerController,UWidget * InWidgetToFocus=nullptr,EMouseLockMode InMouseLockMode=EMouseLockMode::DoNotLock,bool bHideCursorDuringCapture=true,const bool bFlushInput=false)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587111)

Комментарий исходника

```
Setup an input mode that allows only the UI to respond to user input, and if the UI doesn't handle it player input / player controller gets a chance.

Note: This means that any bound Input events in the widget will be called.
```

<a id="sym-1587964"></a>

## UWidgetBlueprintLibrary::SetInputMode_GameOnly

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 64 · prototype

```
void UWidgetBlueprintLibrary::SetInputMode_GameOnly(APlayerController * PlayerController,const bool bFlushInput=false)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587112)

Комментарий исходника

```
Setup an input mode that allows only player input / player controller to respond to user input.

Note: Any bound Input Events in this widget will be called.
```

<a id="sym-1587965"></a>

## UWidgetBlueprintLibrary::SetFocusToGameViewport

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 68 · prototype

```
void UWidgetBlueprintLibrary::SetFocusToGameViewport()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587113)

<a id="sym-1587966"></a>

## UWidgetBlueprintLibrary::DrawBox

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 72 · prototype

```
void UWidgetBlueprintLibrary::DrawBox(FPaintContext & Context,FVector2D Position,FVector2D Size,USlateBrushAsset * Brush,FLinearColor Tint=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587114)

Комментарий исходника

```
Draws a box
```

<a id="sym-1587967"></a>

## UWidgetBlueprintLibrary::DrawSpline

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 85 · prototype

```
void UWidgetBlueprintLibrary::DrawSpline(FPaintContext & Context,FVector2D Start,FVector2D StartDir,FVector2D End,FVector2D EndDir,FLinearColor Tint=FLinearColor::White,float Thickness=1.0f)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587115)

Комментарий исходника

```
Draws a hermite spline.

@param Start			Starting position of the spline in local space.
@param StartDir		The direction of the spline from the start point.
@param End			Ending position of the spline in local space.
@param EndDir		The direction of the spline to the end point.
@param Tint			Color to render the spline.
@param Thickness		How many pixels thick this spline should be.
```

<a id="sym-1587968"></a>

## UWidgetBlueprintLibrary::DrawLine

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 97 · prototype

```
void UWidgetBlueprintLibrary::DrawLine(FPaintContext & Context,FVector2D PositionA,FVector2D PositionB,FLinearColor Tint=FLinearColor::White,bool bAntiAlias=true,float Thickness=1.0f)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587116)

Комментарий исходника

```
Draws a line.

@param PositionA		Starting position of the line in local space.
@param PositionB		Ending position of the line in local space.
@param Tint			Color to render the line.
@param bAntialias	Whether the line should be antialiased.
@param Thickness		How many pixels thick this line should be.
```

<a id="sym-1587969"></a>

## UWidgetBlueprintLibrary::DrawLines

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 108 · prototype

```
void UWidgetBlueprintLibrary::DrawLines(FPaintContext & Context,const TArray<FVector2D> & Points,FLinearColor Tint=FLinearColor::White,bool bAntiAlias=true,float Thickness=1.0f)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587117)

Комментарий исходника

```
Draws several line segments.

@param Points		Line pairs, each line needs to be 2 separate points in the array.
@param Tint			Color to render the line.
@param bAntialias	Whether the line should be antialiased.
@param Thickness		How many pixels thick this line should be.
```

<a id="sym-1587970"></a>

## UWidgetBlueprintLibrary::DrawText

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 118 · prototype

```
void UWidgetBlueprintLibrary::DrawText(FPaintContext & Context,const FString & InString,FVector2D Position,FLinearColor Tint=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587118)

Комментарий исходника

```
Draws text.

@param InString		The string to draw.
@param Position		The starting position where the text is drawn in local space.
@param Tint			Color to render the line.
```

<a id="sym-1587971"></a>

## UWidgetBlueprintLibrary::DrawTextFormatted

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 128 · prototype

```
void UWidgetBlueprintLibrary::DrawTextFormatted(FPaintContext & Context,const FText & Text,FVector2D Position,UFont * Font,float FontSize=16.0f,FName FontTypeFace=FName ("Regular"),FLinearColor Tint=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587119)

Комментарий исходника

```
Draws text.

@param Text			The string to draw.
@param Position		The starting position where the text is drawn in local space.
@param Tint			Color to render the line.
```

<a id="sym-1587972"></a>

## UWidgetBlueprintLibrary::Handled

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 135 · prototype

```
FEventReply UWidgetBlueprintLibrary::Handled()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587120)

Комментарий исходника

```
The event reply to use when you choose to handle an event.  This will prevent the event 
from continuing to bubble up / down the widget hierarchy.
```

<a id="sym-1587973"></a>

## UWidgetBlueprintLibrary::Unhandled

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 139 · prototype

```
FEventReply UWidgetBlueprintLibrary::Unhandled()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587121)

Комментарий исходника

```
The event reply to use when you choose not to handle an event.
```

<a id="sym-1587974"></a>

## UWidgetBlueprintLibrary::CaptureMouse

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 143 · prototype

```
FEventReply UWidgetBlueprintLibrary::CaptureMouse(FEventReply & Reply,UWidget * CapturingWidget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587122)

<a id="sym-1587975"></a>

## UWidgetBlueprintLibrary::ReleaseMouseCapture

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 147 · prototype

```
FEventReply UWidgetBlueprintLibrary::ReleaseMouseCapture(FEventReply & Reply)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587123)

<a id="sym-1587976"></a>

## UWidgetBlueprintLibrary::LockMouse

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 150 · prototype

```
FEventReply UWidgetBlueprintLibrary::LockMouse(FEventReply & Reply,UWidget * CapturingWidget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587124)

<a id="sym-1587977"></a>

## UWidgetBlueprintLibrary::UnlockMouse

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 153 · prototype

```
FEventReply UWidgetBlueprintLibrary::UnlockMouse(FEventReply & Reply)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587125)

<a id="sym-1587978"></a>

## UWidgetBlueprintLibrary::SetUserFocus

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 157 · prototype

```
FEventReply UWidgetBlueprintLibrary::SetUserFocus(FEventReply & Reply,UWidget * FocusWidget,bool bInAllUsers=false)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587126)

<a id="sym-1587979"></a>

## UWidgetBlueprintLibrary::CaptureJoystick

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 160 · prototype

```
FEventReply UWidgetBlueprintLibrary::CaptureJoystick(FEventReply & Reply,UWidget * CapturingWidget,bool bInAllJoysticks=false)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587127)

<a id="sym-1587980"></a>

## UWidgetBlueprintLibrary::ClearUserFocus

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 164 · prototype

```
FEventReply UWidgetBlueprintLibrary::ClearUserFocus(FEventReply & Reply,bool bInAllUsers=false)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587128)

<a id="sym-1587981"></a>

## UWidgetBlueprintLibrary::ReleaseJoystickCapture

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 167 · prototype

```
FEventReply UWidgetBlueprintLibrary::ReleaseJoystickCapture(FEventReply & Reply,bool bInAllJoysticks=false)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587129)

<a id="sym-1587982"></a>

## UWidgetBlueprintLibrary::SetMousePosition

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 171 · prototype

```
FEventReply UWidgetBlueprintLibrary::SetMousePosition(FEventReply & Reply,FVector2D NewMousePosition)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587130)

<a id="sym-1587983"></a>

## UWidgetBlueprintLibrary::DetectDrag

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 181 · prototype

```
FEventReply UWidgetBlueprintLibrary::DetectDrag(FEventReply & Reply,UWidget * WidgetDetectingDrag,FKey DragKey)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587131)

Комментарий исходника

```
Ask Slate to detect if a user starts dragging in this widget later.  Slate internally tracks the movement
and if it surpasses the drag threshold, Slate will send an OnDragDetected event to the widget.

@param WidgetDetectingDrag  Detect dragging in this widget
@param DragKey		       This button should be pressed to detect the drag
```

<a id="sym-1587984"></a>

## UWidgetBlueprintLibrary::DetectDragIfPressed

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 191 · prototype

```
FEventReply UWidgetBlueprintLibrary::DetectDragIfPressed(const FPointerEvent & PointerEvent,UWidget * WidgetDetectingDrag,FKey DragKey)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587132)

Комментарий исходника

```
Given the pointer event, emit the DetectDrag reply if the provided key was pressed.
If the DragKey is a touch key, that will also automatically work.
@param PointerEvent	The pointer device event coming in.
@param WidgetDetectingDrag  Detect dragging in this widget.
@param DragKey		       This button should be pressed to detect the drag, won't emit the DetectDrag FEventReply unless this is pressed.
```

<a id="sym-1587985"></a>

## UWidgetBlueprintLibrary::EndDragDrop

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 197 · prototype

```
FEventReply UWidgetBlueprintLibrary::EndDragDrop(FEventReply & Reply)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587133)

Комментарий исходника

```
An event should return FReply::Handled().EndDragDrop() to request that the current drag/drop operation be terminated.
```

<a id="sym-1587986"></a>

## UWidgetBlueprintLibrary::IsDragDropping

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 203 · prototype

```
bool UWidgetBlueprintLibrary::IsDragDropping()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587134)

Комментарий исходника

```
Returns true if a drag/drop event is occurring that a widget can handle.
```

<a id="sym-1587987"></a>

## UWidgetBlueprintLibrary::GetDragDroppingContent

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 209 · prototype

```
UDragDropOperation * UWidgetBlueprintLibrary::GetDragDroppingContent()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587135)

Комментарий исходника

```
Returns the drag and drop operation that is currently occurring if any, otherwise nothing.
```

<a id="sym-1587988"></a>

## UWidgetBlueprintLibrary::CancelDragDrop

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 215 · prototype

```
void UWidgetBlueprintLibrary::CancelDragDrop()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587136)

Комментарий исходника

```
Cancels any current drag drop operation.
```

<a id="sym-1587989"></a>

## UWidgetBlueprintLibrary::MakeBrushFromAsset

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 223 · prototype

```
FSlateBrush UWidgetBlueprintLibrary::MakeBrushFromAsset(USlateBrushAsset * BrushAsset)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587137)

Комментарий исходника

```
Creates a Slate Brush from a Slate Brush Asset

@return A new slate brush using the asset's brush.
```

<a id="sym-1587990"></a>

## UWidgetBlueprintLibrary::MakeBrushFromTexture

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 234 · prototype

```
FSlateBrush UWidgetBlueprintLibrary::MakeBrushFromTexture(UTexture2D * Texture,int32 Width=0,int32 Height=0)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587138)

Комментарий исходника

```
Creates a Slate Brush from a Texture2D

@param Width  When less than or equal to zero, the Width of the brush will default to the Width of the Texture
@param Height  When less than or equal to zero, the Height of the brush will default to the Height of the Texture

@return A new slate brush using the texture.
```

<a id="sym-1587991"></a>

## UWidgetBlueprintLibrary::MakeBrushFromMaterial

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 243 · prototype

```
FSlateBrush UWidgetBlueprintLibrary::MakeBrushFromMaterial(UMaterialInterface * Material,int32 Width=32,int32 Height=32)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587139)

Комментарий исходника

```
Creates a Slate Brush from a Material.  Materials don't have an implicit size, so providing a widget and height
is required to hint slate with how large the image wants to be by default.

@return A new slate brush using the material.
```

<a id="sym-1587992"></a>

## UWidgetBlueprintLibrary::GetBrushResource

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 249 · prototype

```
UObject * UWidgetBlueprintLibrary::GetBrushResource(const FSlateBrush & Brush)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587140)

Комментарий исходника

```
Gets the resource object on a brush.  This could be a UTexture2D or a UMaterialInterface.
```

<a id="sym-1587993"></a>

## UWidgetBlueprintLibrary::GetBrushResourceAsTexture2D

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 255 · prototype

```
UTexture2D * UWidgetBlueprintLibrary::GetBrushResourceAsTexture2D(const FSlateBrush & Brush)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587141)

Комментарий исходника

```
Gets the brush resource as a texture 2D.
```

<a id="sym-1587994"></a>

## UWidgetBlueprintLibrary::GetBrushResourceAsMaterial

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 261 · prototype

```
UMaterialInterface * UWidgetBlueprintLibrary::GetBrushResourceAsMaterial(const FSlateBrush & Brush)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587142)

Комментарий исходника

```
Gets the brush resource as a material.
```

<a id="sym-1587995"></a>

## UWidgetBlueprintLibrary::SetBrushResourceToTexture

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 267 · prototype

```
void UWidgetBlueprintLibrary::SetBrushResourceToTexture(FSlateBrush & Brush,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587143)

Комментарий исходника

```
Sets the resource on a brush to be a UTexture2D.
```

<a id="sym-1587996"></a>

## UWidgetBlueprintLibrary::SetBrushResourceToMaterial

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 273 · prototype

```
void UWidgetBlueprintLibrary::SetBrushResourceToMaterial(FSlateBrush & Brush,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587144)

Комментарий исходника

```
Sets the resource on a brush to be a Material.
```

<a id="sym-1587997"></a>

## UWidgetBlueprintLibrary::NoResourceBrush

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 281 · prototype

```
FSlateBrush UWidgetBlueprintLibrary::NoResourceBrush()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587145)

Комментарий исходника

```
Creates a Slate Brush that wont draw anything, the "Null Brush".

@return A new slate brush that wont draw anything.
```

<a id="sym-1587998"></a>

## UWidgetBlueprintLibrary::GetDynamicMaterial

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 290 · prototype

```
UMaterialInstanceDynamic * UWidgetBlueprintLibrary::GetDynamicMaterial(FSlateBrush & Brush)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587146)

Комментарий исходника

```
Gets the material that allows changes to parameters at runtime.  The brush must already have a material assigned to it, 
if it does it will automatically be converted to a MID.

@return A material that supports dynamic input from the game.
```

<a id="sym-1587999"></a>

## UWidgetBlueprintLibrary::DismissAllMenus

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 294 · prototype

```
void UWidgetBlueprintLibrary::DismissAllMenus()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587147)

Комментарий исходника

```
Closes any popup menu
```

<a id="sym-1588000"></a>

## UWidgetBlueprintLibrary::GetAllWidgetsOfClass

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 303 · prototype

```
void UWidgetBlueprintLibrary::GetAllWidgetsOfClass(const UObject * WorldContextObject,TArray<UUserWidget * > & FoundWidgets,TSubclassOf<UUserWidget> WidgetClass,bool TopLevelOnly=true)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587148)

Комментарий исходника

```
Find all widgets of a certain class.
@param FoundWidgets The widgets that were found matching the filter.
@param WidgetClass The widget class to filter by.
@param TopLevelOnly Only the widgets that are direct children of the viewport will be returned.
```

