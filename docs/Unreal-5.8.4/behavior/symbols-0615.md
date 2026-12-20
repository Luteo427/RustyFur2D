# Записи 614001–615000

[По модулям](README.md) · [Предыдущий том](symbols-0614.md) · [Следующий том](symbols-0616.md)

<a id="sym-614001"></a>

## UAbilitySystemComponent::CallServerEndAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4312 · function

```
void UAbilitySystemComponent::CallServerEndAbility(FGameplayAbilitySpecHandle AbilityHandle,FGameplayAbilityActivationInfo ActivationInfo,FPredictionKey PredictionKey)
```

AST · строки 4312–4334

```
4314 Вызывает UE_CLOGF(AbilitySystemLogServerRPCBatching, LogAbilitySystem, Display, "::CallServerEndAbility %ls (%d %ls) %ls", *AbilityHandle.ToString(), ActivationInfo.bCanBeEndedByOtherInstance, *ActivationInfo.GetActivationPredictionKey().ToString(), *PredictionKey.ToString())
4317 Если (FServerAbilityRPCBatch* ExistingBatchData = LocalServerAbilityRPCBatchData.FindByKey(AbilityHandle))
4319   Если (!ExistingBatchData->Started)
4322     Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(AbilityHandle);
4323     Вызывает UE_CLOGF(AbilitySystemLogServerRPCBatching, LogAbilitySystem, Display, "::CallServerEndAbility called for ability (%ls) when CallServerTryActivateAbility has not been called", Spec ? *GetNameSafe(Spec->Ability) : TEXT("INVALID"))
4324     Вызывает ServerEndAbility(AbilityHandle, ActivationInfo, PredictionKey)
4325     Завершает вызов без значения
4328   Записывает в ExistingBatchData->Ended значение true
4330 Иначе
4332   Вызывает ServerEndAbility(AbilityHandle, ActivationInfo, PredictionKey)
```

<a id="sym-614002"></a>

## UAbilitySystemDebugHUDExtension_Tags::ToggleExtension

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 40 · function

```
void UAbilitySystemDebugHUDExtension_Tags::ToggleExtension(const TArray<FString> & Args,UWorld * World)
```

AST · строки 40–71

```
42 Объявляет — UAbilitySystemDebugHUDExtension_Tags* Extension = GetMutableDefault<UAbilitySystemDebugHUDExtension_Tags>();
43 Если (Args.IsEmpty())
45   Объявляет — const bool bIsCurrentlyEnabled = Extension->bEnabled || !Extension->TagsToDisplay.IsEmpty();
47   Если (bIsCurrentlyEnabled)
49     Вызывает Extension->TagsToDisplay.Empty()
52   Записывает в Extension->bEnabled значение !bIsCurrentlyEnabled
54 Иначе
56   Перебор — for (const FString& Tag : Args)
58     Объявляет — FSetElementId Element = Extension->TagsToDisplay.FindId(Tag);
59     Если (Element.IsValidId())
61       Вызывает Extension->TagsToDisplay.Remove(Element)
63     Иначе
65       Вызывает Extension->TagsToDisplay.Add(Tag)
70 Вызывает AAbilitySystemDebugHUD::NotifyExtensionEnableChanged(World)
```

<a id="sym-614003"></a>

## UAbilitySystemDebugHUDExtension_Tags::IsEnabled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 73 · function

```
bool UAbilitySystemDebugHUDExtension_Tags::IsEnabled() const
```

AST · строки 73–76

```
75 Возвращает bEnabled || !TagsToDisplay.IsEmpty()
```

<a id="sym-614004"></a>

## UAbilitySystemDebugHUDExtension_Tags::GetDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 78 · function

```
void UAbilitySystemDebugHUDExtension_Tags::GetDebugStrings(const AActor * Actor,const UAbilitySystemComponent * Comp,OUT TArray<FString> & OutDebugStrings) const
```

AST · строки 78–114

```
80 Если (!Comp)
82   Завершает вызов без значения
86 Объявляет — TMap<FGameplayTag, uint32> TagCounts;
87 Цикл — for (FActiveGameplayEffectsContainer::ConstIterator ActiveEffectIt = Comp->GetActiveGameplayEffects().CreateConstIterator(); ActiveEffectIt; ++ActiveEffectIt)
89   Объявляет — FGameplayTagContainer EffectTagContainer;
90   Вызывает ActiveEffectIt->Spec.GetAllGrantedTags(EffectTagContainer)
92   Цикл — for (auto EffectTagIt = EffectTagContainer.CreateConstIterator(); EffectTagIt; ++EffectTagIt)
94     Операция — ++TagCounts.FindOrAdd(*EffectTagIt, 0)
98 Объявляет — FGameplayTagContainer Container;
99 Вызывает Comp->GetOwnedGameplayTags(Container)
100 Цикл — for (auto ContainerIt = Container.CreateConstIterator(); ContainerIt; ++ContainerIt)
102   Если (TagsToDisplay.IsEmpty() || TagsToDisplay.Contains(ContainerIt->ToString()))
104     Если (const uint32* TagCount = TagCounts.Find(*ContainerIt))
106       Вызывает OutDebugStrings.Add(FString::Printf(TEXT("%s x%d"), *ContainerIt->ToString(), *TagCount))
108     Иначе
110       Вызывает OutDebugStrings.Add(ContainerIt->ToString())
```

<a id="sym-614005"></a>

## UAbilitySystemDebugHUDExtension_Attributes::ToggleExtension

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 116 · function

```
void UAbilitySystemDebugHUDExtension_Attributes::ToggleExtension(const TArray<FString> & Args,UWorld * World)
```

AST · строки 116–134

```
118 Объявляет — UAbilitySystemDebugHUDExtension_Attributes* Extension = GetMutableDefault<UAbilitySystemDebugHUDExtension_Attributes>();
120 Перебор — for (const FString& Arg : Args)
122   Объявляет — FSetElementId FoundId = Extension->AttributesToDisplay.FindId(Arg);
123   Если (FoundId.IsValidId())
125     Вызывает Extension->AttributesToDisplay.Remove(FoundId)
127   Иначе
129     Вызывает Extension->AttributesToDisplay.Add(Arg)
133 Вызывает AAbilitySystemDebugHUD::NotifyExtensionEnableChanged(World)
```

<a id="sym-614006"></a>

## UAbilitySystemDebugHUDExtension_Attributes::ToggleIncludeModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 136 · function

```
void UAbilitySystemDebugHUDExtension_Attributes::ToggleIncludeModifiers()
```

AST · строки 136–140

```
138 Объявляет — UAbilitySystemDebugHUDExtension_Attributes* Extension = GetMutableDefault<UAbilitySystemDebugHUDExtension_Attributes>();
139 Записывает в Extension->bIncludeModifiers значение !Extension->bIncludeModifiers
```

<a id="sym-614007"></a>

## UAbilitySystemDebugHUDExtension_Attributes::ClearDisplayedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 142 · function

```
void UAbilitySystemDebugHUDExtension_Attributes::ClearDisplayedAttributes(const TArray<FString> & Args,UWorld * World)
```

AST · строки 142–148

```
144 Объявляет — UAbilitySystemDebugHUDExtension_Attributes* Extension = GetMutableDefault<UAbilitySystemDebugHUDExtension_Attributes>();
145 Вызывает Extension->AttributesToDisplay.Empty()
147 Вызывает AAbilitySystemDebugHUD::NotifyExtensionEnableChanged(World)
```

<a id="sym-614008"></a>

## UAbilitySystemDebugHUDExtension_Attributes::IsEnabled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 150 · function

```
bool UAbilitySystemDebugHUDExtension_Attributes::IsEnabled() const
```

AST · строки 150–153

```
152 Возвращает AttributesToDisplay.Num() > 0
```

<a id="sym-614009"></a>

## UAbilitySystemDebugHUDExtension_Attributes::GetDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 155 · function

```
void UAbilitySystemDebugHUDExtension_Attributes::GetDebugStrings(const AActor * Actor,const UAbilitySystemComponent * Comp,OUT TArray<FString> & OutDebugStrings) const
```

AST · строки 155–204

```
157 Если (!Comp)
159   Завершает вызов без значения
162 Объявляет — const FActiveGameplayEffectsContainer& ActiveEffects = Comp->GetActiveGameplayEffects();
164 Объявляет — TArray<UObject*> Objects;
165 Вызывает GetObjectsWithOuter(Comp->GetOwnerActor(), Objects)
167 Объявляет — TMultiMap<FGameplayAttribute, FActiveGameplayEffectsContainer::DebugExecutedGameplayEffectData> EffectMap;
169 Вызывает ActiveEffects.GetActiveGameplayEffectDataByAttribute(EffectMap)
171 Перебор — for (UObject* Object : Objects)
173   Объявляет — UAttributeSet* AttributeSet = Cast<UAttributeSet>(Object);
174   Если (AttributeSet)
176     Объявляет — UClass* Class = AttributeSet->GetClass();
178     Цикл — for (TFieldIterator<FProperty> PropertyIt(Class, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
180       Объявляет — FProperty* Property = *PropertyIt;
182       Если (AttributesToDisplay.Contains(Property->GetName()))
184         Объявляет — FGameplayAttribute Attribute(Property);
185         Вызывает OutDebugStrings.Add(FString::Printf(TEXT("%s: %f (Base: %f)"), *Property->GetName(), Comp->GetNumericAttribute(Attribute), Comp->GetNumericAttributeBase(Attribute)))
188         Если (bIncludeModifiers)
190           Объявляет — TArray<FActiveGameplayEffectsContainer::DebugExecutedGameplayEffectData> AttributeEffects;
191           Вызывает EffectMap.MultiFind(Attribute, AttributeEffects)
193           Перебор — for (const FActiveGameplayEffectsContainer::DebugExecutedGameplayEffectData& DebugData : AttributeEffects)
195             Вызывает OutDebugStrings.Add(FString::Printf(TEXT("%s %s"), *DebugData.GameplayEffectName, *DebugData.ActivationState))
196             Вызывает OutDebugStrings.Add(FString::Printf(TEXT("%s %f"), *EGameplayModOpToString(DebugData.ModifierOp), DebugData.Magnitude))
197             Вызывает OutDebugStrings.Add(FString::Printf(TEXT("Stack Count: %i"), DebugData.StackCount))
```

<a id="sym-614010"></a>

## UAbilitySystemDebugHUDExtension_BlockedAbilityTags::ToggleExtension

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 206 · function

```
void UAbilitySystemDebugHUDExtension_BlockedAbilityTags::ToggleExtension(const TArray<FString> & Args,UWorld * World)
```

AST · строки 206–237

```
208 Объявляет — UAbilitySystemDebugHUDExtension_BlockedAbilityTags* Extension = GetMutableDefault<UAbilitySystemDebugHUDExtension_BlockedAbilityTags>();
209 Если (Args.IsEmpty())
211   Объявляет — const bool bIsCurrentlyEnabled = Extension->bEnabled || !Extension->TagsToDisplay.IsEmpty();
213   Если (bIsCurrentlyEnabled)
215     Вызывает Extension->TagsToDisplay.Empty()
218   Записывает в Extension->bEnabled значение !bIsCurrentlyEnabled
220 Иначе
222   Перебор — for (const FString& Tag : Args)
224     Объявляет — FSetElementId Element = Extension->TagsToDisplay.FindId(Tag);
225     Если (Element.IsValidId())
227       Вызывает Extension->TagsToDisplay.Remove(Element)
229     Иначе
231       Вызывает Extension->TagsToDisplay.Add(Tag)
236 Вызывает AAbilitySystemDebugHUD::NotifyExtensionEnableChanged(World)
```

<a id="sym-614011"></a>

## UAbilitySystemDebugHUDExtension_BlockedAbilityTags::IsEnabled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 239 · function

```
bool UAbilitySystemDebugHUDExtension_BlockedAbilityTags::IsEnabled() const
```

AST · строки 239–242

```
241 Возвращает bEnabled || !TagsToDisplay.IsEmpty()
```

<a id="sym-614012"></a>

## UAbilitySystemDebugHUDExtension_BlockedAbilityTags::GetDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 244 · function

```
void UAbilitySystemDebugHUDExtension_BlockedAbilityTags::GetDebugStrings(const AActor * Actor,const UAbilitySystemComponent * Comp,OUT TArray<FString> & OutDebugStrings) const
```

AST · строки 244–280

```
246 Если (!Comp)
248   Завершает вызов без значения
252 Объявляет — TMap<FGameplayTag, uint32> TagCounts;
253 Цикл — for (FActiveGameplayEffectsContainer::ConstIterator ActiveEffectIt = Comp->GetActiveGameplayEffects().CreateConstIterator(); ActiveEffectIt; ++ActiveEffectIt)
255   Объявляет — FGameplayTagContainer EffectTagContainer;
256   Вызывает ActiveEffectIt->Spec.GetAllBlockedAbilityTags(EffectTagContainer)
258   Цикл — for (auto EffectTagIt = EffectTagContainer.CreateConstIterator(); EffectTagIt; ++EffectTagIt)
260     Операция — ++TagCounts.FindOrAdd(*EffectTagIt, 0)
264 Объявляет — FGameplayTagContainer Container;
265 Вызывает Comp->GetBlockedAbilityTags(Container)
266 Цикл — for (auto ContainerIt = Container.CreateConstIterator(); ContainerIt; ++ContainerIt)
268   Если (TagsToDisplay.IsEmpty() || TagsToDisplay.Contains(ContainerIt->ToString()))
270     Если (const uint32* TagCount = TagCounts.Find(*ContainerIt))
272       Вызывает OutDebugStrings.Add(FString::Printf(TEXT("%s x%d"), *ContainerIt->ToString(), *TagCount))
274     Иначе
276       Вызывает OutDebugStrings.Add(ContainerIt->ToString())
```

<a id="sym-614013"></a>

## AAbilitySystemDebugHUD::AAbilitySystemDebugHUD

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 282 · function

```
AAbilitySystemDebugHUD::AAbilitySystemDebugHUD(const FObjectInitializer & ObjectInitializer)
```

AST · строки 282–285

```
282 Инициализирует — : Super(ObjectInitializer)
283 Пустое тело функции.
```

<a id="sym-614014"></a>

## AAbilitySystemDebugHUD::ToggleBasicHUD

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 287 · function

```
void AAbilitySystemDebugHUD::ToggleBasicHUD(const TArray<FString> & Args,UWorld * World)
```

AST · строки 287–292

```
289 Записывает в bEnableBasicHUD значение !bEnableBasicHUD
291 Вызывает NotifyExtensionEnableChanged(World)
```

<a id="sym-614015"></a>

## AAbilitySystemDebugHUD::NotifyExtensionEnableChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 294 · function

```
void AAbilitySystemDebugHUD::NotifyExtensionEnableChanged(UWorld * InWorld)
```

AST · строки 294–334

```
296 Если (!InWorld)
298   Завершает вызов без значения
301 Объявляет — AAbilitySystemDebugHUD* HUD = nullptr;
302 Если (TActorIterator<AAbilitySystemDebugHUD> It(InWorld); It)
304   Записывает в HUD значение *It
307 Объявляет — bool bAnyExtensionEnabled = bEnableBasicHUD;
308 Цикл — for (TObjectIterator<UAbilitySystemDebugHUDExtension> ExtIt(RF_NoFlags); ExtIt; ++ExtIt)
310   Обновляет bAnyExtensionEnabled операцией |= с ExtIt->IsEnabled()
313 Объявляет — static FDelegateHandle PostWorldInitDelegateHandle;
315 Если (!HUD && bAnyExtensionEnabled)
317   Вызывает CreateHUD(InWorld)
319   Записывает в PostWorldInitDelegateHandle значение FWorldDelegates::OnPostWorldInitialization.AddLambda([](UWorld* World, const UWorld::InitializationValues IVS) { if (World->WorldType == EWorldType::PIE || World->WorldType == EWorldType::Game) { CreateHUD(World); } })
328 Иначе
328   Если (HUD && !bAnyExtensionEnabled)
330     Вызывает FWorldDelegates::OnPostWorldInitialization.Remove(PostWorldInitDelegateHandle)
331     Вызывает UDebugDrawService::Unregister(DrawDebugDelegateHandle)
332     Вызывает HUD->Destroy()
```

<a id="sym-614016"></a>

## AAbilitySystemDebugHUD::NotifyExtensionEnableChanged::__anon134d82490202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 320 · function

```
AAbilitySystemDebugHUD::NotifyExtensionEnableChanged::__anon134d82490202(UWorld* World, const UWorld::InitializationValues IVS)
```

Лямбда AST · строки 320–325

```
319 Захват лямбды — []
321 Если (World->WorldType == EWorldType::PIE || World->WorldType == EWorldType::Game)
323   Вызывает CreateHUD(World)
```

<a id="sym-614017"></a>

## AAbilitySystemDebugHUD::CreateHUD

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 336 · function

```
void AAbilitySystemDebugHUD::CreateHUD(UWorld * World)
```

AST · строки 336–348

```
338 Объявляет — UClass* HUDClassToSpawn = HUDClass.Get();
339 Если (!HUDClassToSpawn)
341   Записывает в HUDClassToSpawn значение AAbilitySystemDebugHUD::StaticClass()
344 Объявляет — AAbilitySystemDebugHUD* HUD = World->SpawnActor<AAbilitySystemDebugHUD>();
346 Объявляет — FDebugDrawDelegate DrawDebugDelegate = FDebugDrawDelegate::CreateUObject(HUD, &AAbilitySystemDebugHUD::DrawDebugHUD);
347 Записывает в DrawDebugDelegateHandle значение UDebugDrawService::Register(TEXT("GameplayDebug"), DrawDebugDelegate)
```

<a id="sym-614018"></a>

## AAbilitySystemDebugHUD::DrawWithBackground

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 350 · function

```
void AAbilitySystemDebugHUD::DrawWithBackground(UFont * InFont,const FString & Text,const FColor & TextColor,EAlignHorizontal::Type HAlign,float & OffsetX,EAlignVertical::Type VAlign,float & OffsetY,float Alpha)
```

AST · строки 350–377

```
352 Объявляет — float SizeX, SizeY;
353 Вызывает Canvas->StrLen(InFont, Text, SizeX, SizeY)
355 Объявляет — const float PosX = (HAlign == EAlignHorizontal::Center) ? OffsetX + (Canvas->ClipX - SizeX) * 0.5f : (HAlign == EAlignHorizontal::Left) ? Canvas->OrgX + OffsetX : Canvas->ClipX - SizeX - OffsetX;
359 Объявляет — const float PosY = (VAlign == EAlignVertical::Center) ? OffsetY + (Canvas->ClipY - SizeY) * 0.5f : (VAlign == EAlignVertical::Top) ? Canvas->OrgY + OffsetY : Canvas->ClipY - SizeY - OffsetY;
363 Объявляет — const float BoxPadding = 5.0f;
365 Объявляет — const float X = PosX - BoxPadding;
366 Объявляет — const float Y = PosY - BoxPadding;
367 Объявляет — const float Z = 0.1f;
368 Объявляет — FCanvasTileItem TileItem(FVector2D(X, Y), FVector2D(SizeX + BoxPadding * 2.0f, SizeY + BoxPadding * 2.0f), FLinearColor(0.75f, 0.75f, 0.75f, Alpha));
369 Вызывает Canvas->DrawItem(TileItem)
371 Объявляет — FLinearColor TextCol(TextColor);
372 Записывает в TextCol.A значение Alpha
373 Объявляет — FCanvasTextItem TextItem(FVector2D(PosX, PosY), FText::FromString(Text), GEngine->GetSmallFont(), TextCol);
374 Вызывает Canvas->DrawItem(TextItem)
376 Обновляет OffsetY операцией += с 25
```

<a id="sym-614019"></a>

## AAbilitySystemDebugHUD::DrawDebugHUD

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 379 · function

```
void AAbilitySystemDebugHUD::DrawDebugHUD(UCanvas * InCanvas,APlayerController * Cont)
```

AST · строки 379–402

```
381 Записывает в Canvas значение InCanvas
382 Если (!Canvas)
384   Завершает вызов без значения
387 Объявляет — APlayerController *PC = GetWorld()->GetFirstPlayerController();
388 Если (!PC)
390   Завершает вызов без значения
393 Если (bEnableBasicHUD)
395   Если (UAbilitySystemComponent* AbilitySystemComponent = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(PC->GetPawn()))
397     Вызывает DrawDebugAbilitySystemComponent(AbilitySystemComponent)
401 Вызывает DrawAbilityDebugInfo(Canvas, PC)
```

<a id="sym-614020"></a>

## AAbilitySystemDebugHUD::ShouldDisplayDebugForActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 404 · function

```
bool AAbilitySystemDebugHUD::ShouldDisplayDebugForActor(UCanvas * InCanvas,const AActor * Actor,const FVector & CameraPosition,const FVector & CameraDir) const
```

AST · строки 404–441

```
406 Если (!Actor)
408   Возвращает false
411 Если (!Actor->WasRecentlyRendered(0.1f))
413   Возвращает false
416 Объявляет — const FVector ThisLocation = Actor->GetActorLocation();
417 Объявляет — const FVector CameraToActorVector = (ThisLocation - CameraPosition);
418 Объявляет — const bool bIsBehindCamera = ((CameraDir | CameraToActorVector) < 0.f);
419 Если (bIsBehindCamera)
421   Возвращает false
424 Объявляет — const bool bBeyondMaxDistance = CameraToActorVector.SizeSquared2D() > FMath::Square(DebugDrawMaxDistance);
425 Если (bBeyondMaxDistance)
427   Возвращает false
430 Объявляет — FVector ThisOrigin;
431 Объявляет — FVector BoxExtent;
432 Вызывает Actor->GetActorBounds(true, ThisOrigin, BoxExtent)
434 Объявляет — const FVector ScreenLoc = InCanvas->Project(ThisOrigin);
435 Если ((ScreenLoc.X < 0) || (ScreenLoc.X >= InCanvas->ClipX) || (ScreenLoc.Y < 0) || (ScreenLoc.Y >= InCanvas->ClipY))
437   Возвращает false
440 Возвращает true
```

<a id="sym-614021"></a>

## AAbilitySystemDebugHUD::DisplayDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 443 · function

```
void AAbilitySystemDebugHUD::DisplayDebugStrings(UCanvas * InCanvas,const AActor * Actor,const TArray<FString> & DebugStrings,const FVector & CameraPosition,const FVector & CameraDir,float & VerticalOffset) const
```

AST · строки 443–499

```
445 Если (DebugStrings.Num() == 0)
447   Завершает вызов без значения
450 Операция — struct FStringAndLineHeight { FString String; float LineHeight; FStringAndLineHeight(const FString& InString, float InLineHeight) : String(InString), LineHeight(InLineHeight) {} }
460 Объявляет — UFont* Font = GEngine->GetTinyFont();
461 Объявляет — TArray<FStringAndLineHeight> StringsToDraw;
462 Объявляет — float MaxWidth = 0.f;
463 Объявляет — float TotalHeight = 0.f;
464 Цикл — for (auto ContainerIt = DebugStrings.CreateConstIterator(); ContainerIt; ++ContainerIt)
466   Объявляет — const FString DrawString = *ContainerIt;
467   Объявляет — float TextWidth = 0.f;
468   Объявляет — float TextHeight = 0.f;
469   Вызывает InCanvas->TextSize(Font, DrawString, TextWidth, TextHeight)
470   Записывает в MaxWidth значение FMath::Max(MaxWidth, TextWidth)
471   Обновляет TotalHeight операцией += с TextHeight
472   Вызывает StringsToDraw.Emplace(FStringAndLineHeight(DrawString, TextHeight))
475 Объявляет — FVector ThisOrigin;
476 Объявляет — FVector BoxExtent;
477 Вызывает Actor->GetActorBounds(true, ThisOrigin, BoxExtent)
478 Объявляет — const FVector ScreenLoc = InCanvas->Project(ThisOrigin);
479 Объявляет — const float TextLeft = ScreenLoc.X - MaxWidth * 0.5f;
480 Объявляет — const float TextTop = ScreenLoc.Y - TotalHeight * 0.5f + VerticalOffset;
483 Объявляет — const FLinearColor BackgroundColor(0.106f, 0.039f, 0.039f, 0.3f);
484 Объявляет — const float BoxPadding = 2.f;
485 Объявляет — const FVector2D BoxLocation(TextLeft - BoxPadding, TextTop - BoxPadding);
486 Объявляет — const FVector2D BoxSize(MaxWidth + BoxPadding * 2, TotalHeight + BoxPadding * 2);
487 Обновляет VerticalOffset операцией += с BoxSize.Y + BoxPadding
488 Объявляет — FCanvasTileItem Tile(BoxLocation, BoxSize, BackgroundColor);
489 Вызывает InCanvas->DrawItem(Tile)
492 Вызывает InCanvas->SetDrawColor(FColor(242, 242, 242))
493 Объявляет — float DrawTop = TextTop;
494 Перебор — for (const FStringAndLineHeight& StringAndLineHeight : StringsToDraw)
496   Вызывает InCanvas->DrawText(Font, StringAndLineHeight.String, TextLeft, DrawTop)
497   Обновляет DrawTop операцией += с StringAndLineHeight.LineHeight
```

<a id="sym-614022"></a>

## AAbilitySystemDebugHUD::DisplayDebugStrings::FStringAndLineHeight::FStringAndLineHeight

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 455 · function

```
AAbilitySystemDebugHUD::DisplayDebugStrings::FStringAndLineHeight::FStringAndLineHeight(const FString & InString,float InLineHeight)
```

AST · строки 455–457

```
456 Инициализирует — : String(InString), LineHeight(InLineHeight)
457 Пустое тело функции.
```

<a id="sym-614023"></a>

## AAbilitySystemDebugHUD::DrawDebugAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 501 · function

```
void AAbilitySystemDebugHUD::DrawDebugAbilitySystemComponent(UAbilitySystemComponent * Component)
```

AST · строки 501–556

```
503 Объявляет — UWorld *World = GetWorld();
504 Объявляет — float GameWorldTime = World->GetTimeSeconds();
506 Объявляет — UFont* Font = GEngine->GetSmallFont();
507 Объявляет — FColor Color(38, 128, 0);
508 Объявляет — float X = 20.f;
509 Объявляет — float Y = 20.f;
511 Объявляет — FString String = FString::Printf(TEXT("%.2f"), Component->GetWorld()->GetTimeSeconds());
512 Вызывает DrawWithBackground(Font, String, Color, EAlignHorizontal::Left, X, EAlignVertical::Top, Y)
514 Записывает в String значение FString::Printf(TEXT("%s (%d)"), *Component->GetPathName(), Component->IsDefaultSubobject())
515 Вызывает DrawWithBackground(Font, String, Color, EAlignHorizontal::Left, X, EAlignVertical::Top, Y)
518 Записывает в String значение FString::Printf(TEXT("%s == %s"), *Component->GetArchetype()->GetPathName(), *Component->GetClass()->GetDefaultObject()->GetPathName())
519 Вызывает DrawWithBackground(Font, String, Color, EAlignHorizontal::Left, X, EAlignVertical::Top, Y)
522 Перебор — for (const UAttributeSet* Set : Component->GetSpawnedAttributes())
524   Если (!Set)
526     Переходит к следующей итерации — continue;
530   Вызывает DrawWithBackground(Font, FString::Printf(TEXT("%s (%d)"), *Set->GetName(), Set->IsDefaultSubobject()), Color, EAlignHorizontal::Left, X, EAlignVertical::Top, Y)
532   Записывает в String значение FString::Printf(TEXT("%s == %s"), *Set->GetArchetype()->GetPathName(), *Set->GetClass()->GetDefaultObject()->GetPathName())
533   Вызывает DrawWithBackground(Font, String, Color, EAlignHorizontal::Left, X, EAlignVertical::Top, Y)
535   Цикл — for (TFieldIterator<FProperty> PropertyIt(Set->GetClass(), EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
537     Объявляет — FProperty *Prop = *PropertyIt;
539     Объявляет — FString ValueString;
540     Объявляет — const void *PropertyValue = Prop->ContainerPtrToValuePtr<void>(Set);
541     Вызывает Prop->ExportTextItem_Direct(ValueString, PropertyValue, NULL, NULL, 0)
543     Записывает в String значение FString::Printf(TEXT("%s: %s"), *Prop->GetName(), *ValueString)
544     Вызывает DrawWithBackground(Font, String, Color, EAlignHorizontal::Left, X, EAlignVertical::Top, Y)
547   Обновляет Y операцией += с 25
549   Перебор — for (FActiveGameplayEffect& Effect : &Component->ActiveGameplayEffects)
551     Записывает в String значение FString::Printf(TEXT("%s. %s %.2f"), *Effect.Spec.ToSimpleString(), *Effect.PredictionKey.ToString(), Effect.GetTimeRemaining(GameWorldTime))
552     Вызывает DrawWithBackground(Font, String, Color, EAlignHorizontal::Left, X, EAlignVertical::Top, Y)
```

<a id="sym-614024"></a>

## AAbilitySystemDebugHUD::DrawAbilityDebugInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemDebugHUD.cpp, строка 558 · function

```
void AAbilitySystemDebugHUD::DrawAbilityDebugInfo(UCanvas * InCanvas,APlayerController * PC) const
```

AST · строки 558–610

```
560 Если (!PC)
563   Завершает вызов без значения
566 Объявляет — UWorld* PCWorld = PC->GetWorld();
568 Если (!PCWorld)
571   Завершает вызов без значения
574 Объявляет — FVector CameraPosition;
575 Объявляет — FRotator CameraRotation;
576 Вызывает PC->GetPlayerViewPoint(CameraPosition, CameraRotation)
577 Объявляет — const FVector CameraDir = CameraRotation.Vector();
579 Цикл — for (TObjectIterator<UAbilitySystemComponent> ASCIt; ASCIt; ++ASCIt)
581   Если (UAbilitySystemComponent* ASC = *ASCIt)
583     Если (ASC->GetWorld() == PCWorld)
586       Если (!ASC->AbilityActorInfo.IsValid())
588         Переходит к следующей итерации — continue;
591       Объявляет — const AActor* AvatarActor = ASC->GetAvatarActor();
592       Если (!ShouldDisplayDebugForActor(InCanvas, AvatarActor, CameraPosition, CameraDir))
594         Переходит к следующей итерации — continue;
597       Объявляет — float VerticalOffset = 0.f;
598       Цикл — for (TObjectIterator<UAbilitySystemDebugHUDExtension> ExtIt(EObjectFlags::RF_NoFlags); ExtIt; ++ExtIt)
600         Если (ExtIt->IsEnabled())
602           Объявляет — TArray<FString> DebugStrings;
603           Вызывает ExtIt->GetDebugStrings(AvatarActor, ASC, DebugStrings)
604           Вызывает DisplayDebugStrings(InCanvas, AvatarActor, DebugStrings, CameraPosition, CameraDir, VerticalOffset)
```

<a id="sym-614025"></a>

## UAbilitySystemGlobals::UAbilitySystemGlobals

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 45 · function

```
UAbilitySystemGlobals::UAbilitySystemGlobals(const FObjectInitializer & ObjectInitializer)
```

AST · строки 45–51

```
46 Инициализирует — : Super(ObjectInitializer)
48 Ветка препроцессора — #if WITH_EDITORONLY_DATA
49   Записывает в RegisteredReimportCallback значение false
```

<a id="sym-614026"></a>

## UAbilitySystemGlobals::IsAbilitySystemGlobalsInitialized

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 53 · function

```
bool UAbilitySystemGlobals::IsAbilitySystemGlobalsInitialized() const
```

AST · строки 53–56

```
55 Возвращает bInitialized
```

<a id="sym-614027"></a>

## UAbilitySystemGlobals::ShouldUseDebugTargetFromHud

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 58 · function

```
bool UAbilitySystemGlobals::ShouldUseDebugTargetFromHud()
```

AST · строки 58–61

```
60 Возвращает GetDefault<UGameplayAbilitiesDeveloperSettings>()->bUseDebugTargetFromHud
```

<a id="sym-614028"></a>

## UAbilitySystemGlobals::InitGlobalData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 63 · function

```
void UAbilitySystemGlobals::InitGlobalData()
```

AST · строки 63–96

```
66 Если (IsAbilitySystemGlobalsInitialized())
68   Завершает вызов без значения
70 Записывает в bInitialized значение true
72 Вызывает LLM_SCOPE_BYNAME(TEXT("AbilitySystem"))
73 Вызывает GetGlobalCurveTable()
74 Вызывает GetGlobalAttributeMetaDataTable()
76 Вызывает InitAttributeDefaults()
77 Вызывает ReloadAttributeDefaults()
79 Вызывает GetGameplayCueManager()
80 Вызывает GetGameplayTagResponseTable()
81 Вызывает InitGlobalTags()
82 Вызывает PerformDeveloperSettingsUpgrade()
84 Вызывает InitTargetDataScriptStructCache()
87 Вызывает FCoreUObjectDelegates::PreLoadMapWithContext.AddUObject(this, &UAbilitySystemGlobals::HandlePreLoadMap)
89 Ветка препроцессора — #if WITH_EDITOR
91   Если (GIsEditor)
93     Вызывает FEditorDelegates::PreBeginPIE.AddUObject(this, &UAbilitySystemGlobals::OnPreBeginPIE)
```

<a id="sym-614029"></a>

## UAbilitySystemGlobals::GetGlobalCurveTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 99 · function

```
UCurveTable * UAbilitySystemGlobals::GetGlobalCurveTable()
```

AST · строки 99–110

```
101 Если (!GlobalCurveTable)
103   Объявляет — const UGameplayAbilitiesDeveloperSettings* DeveloperSettings = GetDefault<UGameplayAbilitiesDeveloperSettings>();
104   Если (DeveloperSettings->GlobalCurveTableName.IsValid())
106     Записывает в GlobalCurveTable значение Cast<UCurveTable>(DeveloperSettings->GlobalCurveTableName.TryLoad())
109 Возвращает GlobalCurveTable
```

<a id="sym-614030"></a>

## UAbilitySystemGlobals::GetGlobalAttributeMetaDataTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 112 · function

```
UDataTable * UAbilitySystemGlobals::GetGlobalAttributeMetaDataTable()
```

AST · строки 112–123

```
114 Если (!GlobalAttributeMetaDataTable)
116   Объявляет — const UGameplayAbilitiesDeveloperSettings* DeveloperSettings = GetDefault<UGameplayAbilitiesDeveloperSettings>();
117   Если (DeveloperSettings->GlobalAttributeMetaDataTableName.IsValid())
119     Записывает в GlobalAttributeMetaDataTable значение Cast<UDataTable>(DeveloperSettings->GlobalAttributeMetaDataTableName.TryLoad())
122 Возвращает GlobalAttributeMetaDataTable
```

<a id="sym-614031"></a>

## UAbilitySystemGlobals::DeriveGameplayCueTagFromAssetName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 125 · function

```
bool UAbilitySystemGlobals::DeriveGameplayCueTagFromAssetName(FString AssetName,FGameplayTag & GameplayCueTag,FName & GameplayCueName)
```

AST · строки 125–154

```
127 Объявляет — FGameplayTag OriginalTag = GameplayCueTag;
130 Ветка препроцессора — #if WITH_EDITOR
131   Если (GIsEditor)
133     Если (GameplayCueTag.IsValid() == false)
135       Вызывает AssetName.RemoveFromStart(TEXT("Default__"))
136       Вызывает AssetName.RemoveFromStart(TEXT("REINST_"))
137       Вызывает AssetName.RemoveFromStart(TEXT("SKEL_"))
138       Вызывает AssetName.RemoveFromStart(TEXT("GC_"))
139       Вызывает AssetName.RemoveFromEnd(TEXT("_c"))
141       Вызывает AssetName.ReplaceInline(TEXT("_"), TEXT("."), ESearchCase::CaseSensitive)
143       Если (!AssetName.Contains(TEXT("GameplayCue")))
145         Записывает в AssetName значение FString(TEXT("GameplayCue.")) + AssetName
148       Записывает в GameplayCueTag значение UGameplayTagsManager::Get().RequestGameplayTag(FName(*AssetName), false)
150     Записывает в GameplayCueName значение GameplayCueTag.GetTagName()
153 Возвращает (OriginalTag != GameplayCueTag)
```

<a id="sym-614032"></a>

## UAbilitySystemGlobals::ShouldAllowGameplayModEvaluationChannels

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 156 · function

```
bool UAbilitySystemGlobals::ShouldAllowGameplayModEvaluationChannels() const
```

AST · строки 156–159

```
158 Возвращает GetDefault<UGameplayAbilitiesDeveloperSettings>()->bAllowGameplayModEvaluationChannels
```

<a id="sym-614033"></a>

## UAbilitySystemGlobals::IsGameplayModEvaluationChannelValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 161 · function

```
bool UAbilitySystemGlobals::IsGameplayModEvaluationChannelValid(EGameplayModEvaluationChannel Channel) const
```

AST · строки 161–166

```
164 Объявляет — const bool bAllowChannels = ShouldAllowGameplayModEvaluationChannels();
165 Возвращает bAllowChannels ? (!GetGameplayModEvaluationChannelAlias(Channel).IsNone()) : (Channel == EGameplayModEvaluationChannel::Channel0)
```

<a id="sym-614034"></a>

## UAbilitySystemGlobals::GetGameplayModEvaluationChannelAlias

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 168 · function

```
const FName & UAbilitySystemGlobals::GetGameplayModEvaluationChannelAlias(EGameplayModEvaluationChannel Channel) const
```

Границы Ctags · строки 168–171

```
170 Возвращает GetGameplayModEvaluationChannelAlias(static_cast<int32>(Channel))
```

<a id="sym-614035"></a>

## UAbilitySystemGlobals::GetGameplayModEvaluationChannelAlias

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 173 · function

```
const FName & UAbilitySystemGlobals::GetGameplayModEvaluationChannelAlias(int32 Index) const
```

Границы Ctags · строки 173–178

```
175 Объявляет — const UGameplayAbilitiesDeveloperSettings* DeveloperSettings = GetDefault<UGameplayAbilitiesDeveloperSettings>();
176 Вызывает check(Index >= 0 && Index < UE_ARRAY_COUNT(DeveloperSettings->GameplayModEvaluationChannelAliases))
177 Возвращает DeveloperSettings->GameplayModEvaluationChannelAliases[Index]
```

<a id="sym-614036"></a>

## UAbilitySystemGlobals::GetGameplayCueNotifyPaths

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 180 · function

```
TArray<FString> UAbilitySystemGlobals::GetGameplayCueNotifyPaths()
```

AST с фрагментами · строки 180–189

```
182 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS //Use set so we can append just unique paths TSet<FString> ReturnPaths = TSet(GameplayCueNotifyPaths);
185 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ReturnPaths.Append(GetDefault<UGameplayAbilitiesDeveloperSettings>()->GameplayCueNotifyPaths);
188 Возвращает ReturnPaths.Array()
```

<a id="sym-614037"></a>

## UAbilitySystemGlobals::AddGameplayCueNotifyPath

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 191 · function

```
void UAbilitySystemGlobals::AddGameplayCueNotifyPath(const FString & InPath)
```

AST с фрагментами · строки 191–196

```
193 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GameplayCueNotifyPaths.AddUnique(InPath);
195 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-614038"></a>

## UAbilitySystemGlobals::RemoveGameplayCueNotifyPath

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 198 · function

```
int32 UAbilitySystemGlobals::RemoveGameplayCueNotifyPath(const FString & InPath)
```

AST с фрагментами · строки 198–203

```
200 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GameplayCueNotifyPaths.Remove(InPath);
202 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-614039"></a>

## UAbilitySystemGlobals::OnTableReimported

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 207 · function

```
void UAbilitySystemGlobals::OnTableReimported(UObject * InObject)
```

AST · строки 207–217

```
209 Если (GIsEditor && !IsRunningCommandlet() && InObject)
211   Объявляет — UCurveTable* ReimportedCurveTable = Cast<UCurveTable>(InObject);
212   Если (ReimportedCurveTable && GlobalAttributeDefaultsTables.Contains(ReimportedCurveTable))
214     Вызывает ReloadAttributeDefaults()
```

<a id="sym-614040"></a>

## UAbilitySystemGlobals::AllocAbilityActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 221 · function

```
FGameplayAbilityActorInfo * UAbilitySystemGlobals::AllocAbilityActorInfo() const
```

AST · строки 221–224

```
223 Возвращает new FGameplayAbilityActorInfo()
```

<a id="sym-614041"></a>

## UAbilitySystemGlobals::AllocGameplayEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 226 · function

```
FGameplayEffectContext * UAbilitySystemGlobals::AllocGameplayEffectContext() const
```

AST · строки 226–229

```
228 Возвращает new FGameplayEffectContext()
```

<a id="sym-614042"></a>

## UAbilitySystemGlobals::GetAbilitySystemComponentFromActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 232 · function

```
UAbilitySystemComponent * UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(const AActor * Actor,bool LookForComponent)
```

AST · строки 232–252

```
234 Если (Actor == nullptr)
236   Возвращает nullptr
239 Объявляет — const IAbilitySystemInterface* ASI = Cast<IAbilitySystemInterface>(Actor);
240 Если (ASI)
242   Возвращает ASI->GetAbilitySystemComponent()
245 Если (LookForComponent)
248   Возвращает Actor->FindComponentByClass<UAbilitySystemComponent>()
251 Возвращает nullptr
```

<a id="sym-614043"></a>

## UAbilitySystemGlobals::ShouldPredictTargetGameplayEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 254 · function

```
bool UAbilitySystemGlobals::ShouldPredictTargetGameplayEffects() const
```

AST · строки 254–257

```
256 Возвращает GetDefault<UGameplayAbilitiesDeveloperSettings>()->PredictTargetGameplayEffects
```

<a id="sym-614044"></a>

## UAbilitySystemGlobals::ShouldReplicateActivationOwnedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 259 · function

```
bool UAbilitySystemGlobals::ShouldReplicateActivationOwnedTags() const
```

AST · строки 259–262

```
261 Возвращает GetDefault<UGameplayAbilitiesDeveloperSettings>()->ReplicateActivationOwnedTags
```

<a id="sym-614045"></a>

## UAbilitySystemGlobals::GetGameplayCueFunction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 266 · function

```
UFunction * UAbilitySystemGlobals::GetGameplayCueFunction(const FGameplayTag & ChildTag,UClass * Class,FName & MatchedTag)
```

AST · строки 266–303

```
268 Вызывает SCOPE_CYCLE_COUNTER(STAT_GetGameplayCueFunction)
282 Объявляет — FGameplayTagContainer TagAndParentsContainer = ChildTag.GetGameplayTagParents();
284 Цикл — for (auto InnerTagIt = TagAndParentsContainer.CreateConstIterator(); InnerTagIt; ++InnerTagIt)
286   Объявляет — FName CueName = InnerTagIt->GetTagName();
287   Если (UFunction* Func = Class->FindFunctionByName(CueName, EIncludeSuperFlag::IncludeSuper))
289     Записывает в MatchedTag значение CueName
290     Возвращает Func
294   Объявляет — FName NativeCueFuncName = *CueName.ToString().Replace(TEXT("."), TEXT("_"));
295   Если (UFunction* Func = Class->FindFunctionByName(NativeCueFuncName, EIncludeSuperFlag::IncludeSuper))
297     Записывает в MatchedTag значение CueName
298     Возвращает Func
302 Возвращает nullptr
```

<a id="sym-614046"></a>

## UAbilitySystemGlobals::InitGlobalTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 305 · function

```
void UAbilitySystemGlobals::InitGlobalTags()
```

AST с фрагментами · строки 305–326

```
307 Объявляет — auto TagFromDeprecatedName = [](FGameplayTag& Tag, FName DeprecatedName) { if (!Tag.IsValid() && !DeprecatedName.IsNone()) { Tag = FGameplayTag::RequestGameplayTag(DeprecatedName); return true; } return false; };
318 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TagFromDeprecatedName(ActivateFailIsDeadTag, ActivateFailIsDeadName);
320 Вызывает TagFromDeprecatedName(ActivateFailCooldownTag, ActivateFailCooldownName)
321 Вызывает TagFromDeprecatedName(ActivateFailCostTag, ActivateFailCostName)
322 Вызывает TagFromDeprecatedName(ActivateFailTagsBlockedTag, ActivateFailTagsBlockedName)
323 Вызывает TagFromDeprecatedName(ActivateFailTagsMissingTag, ActivateFailTagsMissingName)
324 Вызывает TagFromDeprecatedName(ActivateFailNetworkingTag, ActivateFailNetworkingName)
325 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-614047"></a>

## UAbilitySystemGlobals::InitGlobalTags::__anon60472ec50102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 308 · function

```
UAbilitySystemGlobals::InitGlobalTags::__anon60472ec50102(FGameplayTag& Tag, FName DeprecatedName)
```

Лямбда AST · строки 308–316

```
307 Захват лямбды — []
309 Если (!Tag.IsValid() && !DeprecatedName.IsNone())
311   Записывает в Tag значение FGameplayTag::RequestGameplayTag(DeprecatedName)
312   Возвращает true
315 Возвращает false
```

<a id="sym-614048"></a>

## UAbilitySystemGlobals::PerformDeveloperSettingsUpgrade

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 328 · function

```
void UAbilitySystemGlobals::PerformDeveloperSettingsUpgrade()
```

AST · строки 328–367

```
330 Объявляет — auto SyncTag = [](FGameplayTag& DestinationTag, const FGameplayTag& OurTag) { if (OurTag.IsValid() && DestinationTag != OurTag) { DestinationTag = OurTag; return true; } return false; };
341 Объявляет — UGameplayAbilitiesDeveloperSettings* DeveloperSettings = GetMutableDefault<UGameplayAbilitiesDeveloperSettings>();
343 Объявляет — bool bUpgraded = false;
344 Обновляет bUpgraded операцией |= с SyncTag(DeveloperSettings->ActivateFailCooldownTag, ActivateFailCooldownTag)
345 Обновляет bUpgraded операцией |= с SyncTag(DeveloperSettings->ActivateFailCostTag, ActivateFailCostTag)
346 Обновляет bUpgraded операцией |= с SyncTag(DeveloperSettings->ActivateFailNetworkingTag, ActivateFailNetworkingTag)
347 Обновляет bUpgraded операцией |= с SyncTag(DeveloperSettings->ActivateFailTagsBlockedTag, ActivateFailTagsBlockedTag)
348 Обновляет bUpgraded операцией |= с SyncTag(DeveloperSettings->ActivateFailTagsMissingTag, ActivateFailTagsMissingTag)
350 Если (bUpgraded)
352   Вызывает UE_LOGF(LogAbilitySystem, Warning, "AbilitySystemGlobals' Tags did not agree with GameplayAbilitiesDeveloperSettings.  Updating GameplayAbilitiesDeveloperSettings Config to use Tags from AbilitySystemGlobals")
354   Объявляет — bool bSuccess = DeveloperSettings->TryUpdateDefaultConfigFile();
355   Если (!bSuccess)
357     Вызывает UE_LOGF(LogAbilitySystem, Warning, "AbilitySystemGlobals config file (DefaultGame.ini) couldn't be saved. Make sure the file is writable to update it.")
362 Вызывает SyncTag(ActivateFailCooldownTag, DeveloperSettings->ActivateFailCooldownTag)
363 Вызывает SyncTag(ActivateFailCostTag, DeveloperSettings->ActivateFailCostTag)
364 Вызывает SyncTag(ActivateFailNetworkingTag, DeveloperSettings->ActivateFailNetworkingTag)
365 Вызывает SyncTag(ActivateFailTagsBlockedTag, DeveloperSettings->ActivateFailTagsBlockedTag)
366 Вызывает SyncTag(ActivateFailTagsMissingTag, DeveloperSettings->ActivateFailTagsMissingTag)
```

<a id="sym-614049"></a>

## UAbilitySystemGlobals::PerformDeveloperSettingsUpgrade::__anon60472ec50202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 331 · function

```
UAbilitySystemGlobals::PerformDeveloperSettingsUpgrade::__anon60472ec50202(FGameplayTag& DestinationTag, const FGameplayTag& OurTag)
```

Лямбда AST · строки 331–339

```
330 Захват лямбды — []
332 Если (OurTag.IsValid() && DestinationTag != OurTag)
334   Записывает в DestinationTag значение OurTag
335   Возвращает true
338 Возвращает false
```

<a id="sym-614050"></a>

## UAbilitySystemGlobals::InitTargetDataScriptStructCache

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 369 · function

```
void UAbilitySystemGlobals::InitTargetDataScriptStructCache()
```

AST · строки 369–396

```
371 Вызывает TargetDataStructCache.InitForType(FGameplayAbilityTargetData::StaticStruct())
372 Вызывает EffectContextStructCache.InitForType(FGameplayEffectContext::StaticStruct())
375 Если (!ModulesChangedHandle.IsValid())
377   Записывает в ModulesChangedHandle значение FModuleManager::Get().OnModulesChanged().AddWeakLambda(this, [this](FName ModuleName, EModuleChangeReason Reason) { if (Reason == EModuleChangeReason::ModuleLoaded) { TargetDataStructCache.SetInitDirty(); EffectContextStructCache.SetInitDirty(); } })
388 Если (!ModulesUnloadedHandle.IsValid())
390   Записывает в ModulesUnloadedHandle значение FCoreUObjectDelegates::CompiledInUObjectsRemovedDelegate.AddWeakLambda(this, [this](TConstArrayView<UPackage*> Packages) { TargetDataStructCache.RemoveInPackages(Packages); EffectContextStructCache.RemoveInPackages(Packages); })
```

<a id="sym-614051"></a>

## UAbilitySystemGlobals::InitTargetDataScriptStructCache::__anon60472ec50302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 378 · function

```
UAbilitySystemGlobals::InitTargetDataScriptStructCache::__anon60472ec50302(FName ModuleName, EModuleChangeReason Reason)
```

Лямбда AST · строки 378–384

```
377 Захват лямбды — [this]
379 Если (Reason == EModuleChangeReason::ModuleLoaded)
381   Вызывает TargetDataStructCache.SetInitDirty()
382   Вызывает EffectContextStructCache.SetInitDirty()
```

<a id="sym-614052"></a>

## UAbilitySystemGlobals::InitTargetDataScriptStructCache::__anon60472ec50402

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 391 · function

```
UAbilitySystemGlobals::InitTargetDataScriptStructCache::__anon60472ec50402(TConstArrayView<UPackage*> Packages)
```

Лямбда AST · строки 391–394

```
390 Захват лямбды — [this]
392 Вызывает TargetDataStructCache.RemoveInPackages(Packages)
393 Вызывает EffectContextStructCache.RemoveInPackages(Packages)
```

<a id="sym-614053"></a>

## UAbilitySystemGlobals::InitGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 400 · function

```
void UAbilitySystemGlobals::InitGameplayCueParameters(FGameplayCueParameters & CueParameters,const FGameplayEffectSpecForRPC & Spec)
```

AST · строки 400–407

```
402 Записывает в CueParameters.AggregatedSourceTags значение Spec.AggregatedSourceTags
403 Записывает в CueParameters.AggregatedTargetTags значение Spec.AggregatedTargetTags
404 Записывает в CueParameters.GameplayEffectLevel значение Spec.GetLevel()
405 Записывает в CueParameters.AbilityLevel значение Spec.GetAbilityLevel()
406 Вызывает InitGameplayCueParameters(CueParameters, Spec.GetContext())
```

<a id="sym-614054"></a>

## UAbilitySystemGlobals::InitGameplayCueParameters_GESpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 409 · function

```
void UAbilitySystemGlobals::InitGameplayCueParameters_GESpec(FGameplayCueParameters & CueParameters,const FGameplayEffectSpec & Spec)
```

AST · строки 409–440

```
411 Записывает в CueParameters.AggregatedSourceTags значение *Spec.CapturedSourceTags.GetAggregatedTags()
412 Записывает в CueParameters.AggregatedTargetTags значение *Spec.CapturedTargetTags.GetAggregatedTags()
415 Перебор — for (const FGameplayEffectCue& CueDef : Spec.Def->GameplayCues)
417   Объявляет — bool FoundMatch = false;
418   Если (CueDef.MagnitudeAttribute.IsValid())
420     Перебор — for (const FGameplayEffectModifiedAttribute& ModifiedAttribute : Spec.ModifiedAttributes)
422       Если (ModifiedAttribute.Attribute == CueDef.MagnitudeAttribute)
424         Записывает в CueParameters.RawMagnitude значение ModifiedAttribute.TotalMagnitude
425         Записывает в FoundMatch значение true
426         Выходит из ближайшего цикла или switch — break;
429     Если (FoundMatch)
431       Выходит из ближайшего цикла или switch — break;
436 Записывает в CueParameters.GameplayEffectLevel значение Spec.GetLevel()
437 Записывает в CueParameters.AbilityLevel значение Spec.GetEffectContext().GetAbilityLevel()
439 Вызывает InitGameplayCueParameters(CueParameters, Spec.GetContext())
```

<a id="sym-614055"></a>

## UAbilitySystemGlobals::InitGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 442 · function

```
void UAbilitySystemGlobals::InitGameplayCueParameters(FGameplayCueParameters & CueParameters,const FGameplayEffectContextHandle & EffectContext)
```

AST · строки 442–449

```
444 Если (EffectContext.IsValid())
447   Записывает в CueParameters.EffectContext значение EffectContext
```

<a id="sym-614056"></a>

## UAbilitySystemGlobals::StartAsyncLoadingObjectLibraries

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 453 · function

```
void UAbilitySystemGlobals::StartAsyncLoadingObjectLibraries()
```

AST · строки 453–459

```
455 Если (GlobalGameplayCueManager != nullptr)
457   Вызывает GlobalGameplayCueManager->InitializeRuntimeObjectLibrary()
```

<a id="sym-614057"></a>

## UAbilitySystemGlobals::AllocAttributeSetInitter

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 464 · function

```
void UAbilitySystemGlobals::AllocAttributeSetInitter()
```

AST · строки 464–467

```
466 Записывает в GlobalAttributeSetInitter значение TSharedPtr<FAttributeSetInitter>(new FAttributeSetInitterDiscreteLevels())
```

<a id="sym-614058"></a>

## UAbilitySystemGlobals::GetAttributeSetInitter

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 469 · function

```
FAttributeSetInitter * UAbilitySystemGlobals::GetAttributeSetInitter() const
```

AST · строки 469–473

```
471 Вызывает check(GlobalAttributeSetInitter.IsValid())
472 Возвращает GlobalAttributeSetInitter.Get()
```

<a id="sym-614059"></a>

## UAbilitySystemGlobals::AddAttributeDefaultTables

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 475 · function

```
void UAbilitySystemGlobals::AddAttributeDefaultTables(const FName OwnerName,const TArray<FSoftObjectPath> & AttribDefaultTableNames)
```

AST · строки 475–506

```
477 Объявляет — bool bModified = false;
478 Перебор — for (const FSoftObjectPath& TableName : AttribDefaultTableNames)
480   Если (TArray<FName>* Found = GlobalAttributeSetDefaultsTableNamesWithOwners.Find(TableName))
482     Вызывает Found->Add(OwnerName)
484   Иначе
486     Объявляет — TArray<FName> Owners = { OwnerName };
487     Вызывает GlobalAttributeSetDefaultsTableNamesWithOwners.Add(TableName, MoveTemp(Owners))
489     Объявляет — UCurveTable* AttribTable = Cast<UCurveTable>(TableName.TryLoad());
490     Если (AttribTable)
492       Вызывает GlobalAttributeDefaultsTables.AddUnique(AttribTable)
493       Если (!AttribTable->OnCurveTableChanged().IsBoundToObject(this))
495         Вызывает AttribTable->OnCurveTableChanged().AddUObject(this, &ThisClass::OnAttributeDefaultTableChanged)
497       Записывает в bModified значение true
502 Если (bModified)
504   Вызывает ReloadAttributeDefaults()
```

<a id="sym-614060"></a>

## UAbilitySystemGlobals::RemoveAttributeDefaultTables

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 508 · function

```
void UAbilitySystemGlobals::RemoveAttributeDefaultTables(const FName OwnerName,const TArray<FSoftObjectPath> & AttribDefaultTableNames)
```

AST · строки 508–547

```
510 Объявляет — bool bModified = false;
511 Объявляет — const UGameplayAbilitiesDeveloperSettings* DeveloperSettings = GetDefault<UGameplayAbilitiesDeveloperSettings>();
512 Перебор — for (const FSoftObjectPath& TableName : AttribDefaultTableNames)
514   Если (TableName.IsValid())
516     Если (TArray<FName>* Found = GlobalAttributeSetDefaultsTableNamesWithOwners.Find(TableName))
518       Вызывает Found->RemoveSingle(OwnerName)
521       Если (Found->IsEmpty())
523         Вызывает GlobalAttributeSetDefaultsTableNamesWithOwners.Remove(TableName)
526         Если (!DeveloperSettings->GlobalAttributeSetDefaultsTableNames.Contains(TableName))
529           Если (UCurveTable* AttribTable = Cast<UCurveTable>(TableName.ResolveObject()))
531             Если (GlobalAttributeDefaultsTables.Remove(AttribTable) > 0)
533               Вызывает AttribTable->OnCurveTableChanged().RemoveAll(this)
534               Записывает в bModified значение true
543 Если (bModified)
545   Вызывает ReloadAttributeDefaults()
```

<a id="sym-614061"></a>

## UAbilitySystemGlobals::OnAttributeDefaultTableChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 549 · function

```
void UAbilitySystemGlobals::OnAttributeDefaultTableChanged()
```

Передаёт управление ReloadAttributeDefaults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 549–552

```
551 Вызывает ReloadAttributeDefaults()
```

<a id="sym-614062"></a>

## UAbilitySystemGlobals::GetGlobalAttributeSetDefaultsTablePaths

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 554 · function

```
TArray<FSoftObjectPath> UAbilitySystemGlobals::GetGlobalAttributeSetDefaultsTablePaths() const
```

AST с фрагментами · строки 554–570

```
556 Объявляет — TArray<FSoftObjectPath> AttribSetDefaultsTables;
558 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Handle deprecated, single global table name if (GlobalAttributeSetDefaultsTableName.IsValid())
562 Вызывает AttribSetDefaultsTables.Add(GlobalAttributeSetDefaultsTableName)
564 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const UGameplayAbilitiesDeveloperSettings* DeveloperSettings = GetDefault<UGameplayAbilitiesDeveloperSettings>();
567 Вызывает AttribSetDefaultsTables.Append(DeveloperSettings->GlobalAttributeSetDefaultsTableNames)
569 Возвращает AttribSetDefaultsTables
```

<a id="sym-614063"></a>

## UAbilitySystemGlobals::InitAttributeDefaults

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 572 · function

```
void UAbilitySystemGlobals::InitAttributeDefaults()
```

AST · строки 572–590

```
574 Объявляет — TArray<FSoftObjectPath> AttribSetDefaultsTables = GetGlobalAttributeSetDefaultsTablePaths();
575 Перебор — for (const FSoftObjectPath& AttribSetDefaultsTablePath : AttribSetDefaultsTables)
577   Если (AttribSetDefaultsTablePath.IsValid())
579     Объявляет — UCurveTable* AttribTable = Cast<UCurveTable>(AttribSetDefaultsTablePath.TryLoad());
580     Если (ensureMsgf(AttribTable, TEXT("Could not load Global AttributeSet Defaults Table: %s"), *AttribSetDefaultsTablePath.ToString()))
582       Вызывает GlobalAttributeDefaultsTables.AddUnique(AttribTable)
583       Если (!AttribTable->OnCurveTableChanged().IsBoundToObject(this))
585         Вызывает AttribTable->OnCurveTableChanged().AddUObject(this, &ThisClass::OnAttributeDefaultTableChanged)
```

<a id="sym-614064"></a>

## UAbilitySystemGlobals::ReloadAttributeDefaults

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 592 · function

```
void UAbilitySystemGlobals::ReloadAttributeDefaults()
```

AST · строки 592–608

```
594 Если (!GlobalAttributeDefaultsTables.IsEmpty())
596   Вызывает AllocAttributeSetInitter()
597   Вызывает GetAttributeSetInitter()->PreloadAttributeSetData(GlobalAttributeDefaultsTables)
600   Ветка препроцессора — #if WITH_EDITOR
601     Если (GIsEditor && !RegisteredReimportCallback)
603       Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.AddUObject(this, &UAbilitySystemGlobals::OnTableReimported)
604       Записывает в RegisteredReimportCallback значение true
```

<a id="sym-614065"></a>

## UAbilitySystemGlobals::GetGameplayCueManager

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 612 · function

```
UGameplayCueManager * UAbilitySystemGlobals::GetGameplayCueManager()
```

AST · строки 612–659

```
614 Если (GlobalGameplayCueManager == nullptr)
616   Объявляет — const UGameplayAbilitiesDeveloperSettings* DeveloperSettings = GetDefault<UGameplayAbilitiesDeveloperSettings>();
618   Если (GlobalGameplayCueManager == nullptr && DeveloperSettings->GlobalGameplayCueManagerName.IsValid())
620     Записывает в GlobalGameplayCueManager значение LoadObject<UGameplayCueManager>(nullptr, *DeveloperSettings->GlobalGameplayCueManagerName.ToString(), nullptr, LOAD_None, nullptr)
621     Если (GlobalGameplayCueManager == nullptr)
623       Вызывает ABILITY_LOG(Error, TEXT("Unable to Load GameplayCueManager %s"), *DeveloperSettings->GlobalGameplayCueManagerName.ToString() )
628   Если ( GlobalGameplayCueManager == nullptr && DeveloperSettings->GlobalGameplayCueManagerClass.IsValid() )
630     Объявляет — UClass* GCMClass = LoadClass<UObject>(nullptr, *DeveloperSettings->GlobalGameplayCueManagerClass.ToString(), nullptr, LOAD_None, nullptr);
631     Если (GCMClass)
633       Записывает в GlobalGameplayCueManager значение NewObject<UGameplayCueManager>(this, GCMClass, NAME_None)
637   Если ( GlobalGameplayCueManager == nullptr)
640     Записывает в GlobalGameplayCueManager значение NewObject<UGameplayCueManager>(this, UGameplayCueManager::StaticClass(), NAME_None)
643   Вызывает GlobalGameplayCueManager->OnCreated()
645   Если (GetGameplayCueNotifyPaths().IsEmpty())
647     Вызывает AddGameplayCueNotifyPath(TEXT("/Game"))
648     Вызывает ABILITY_LOG(Warning, TEXT("No GameplayCueNotifyPaths were specified in DefaultGame.ini under [/Script/GameplayAbilities.AbilitySystemGlobals]. Falling back to using all of /Game/. This may be slow on large projects. Consider specifying which paths are to be searched."))
651   Если (GlobalGameplayCueManager->ShouldAsyncLoadObjectLibrariesAtStart())
653     Вызывает StartAsyncLoadingObjectLibraries()
657 Вызывает check(GlobalGameplayCueManager)
658 Возвращает GlobalGameplayCueManager
```

<a id="sym-614066"></a>

## UAbilitySystemGlobals::GetGameplayTagResponseTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 661 · function

```
UGameplayTagReponseTable * UAbilitySystemGlobals::GetGameplayTagResponseTable()
```

AST · строки 661–670

```
663 Объявляет — const UGameplayAbilitiesDeveloperSettings* DeveloperSettings = GetDefault<UGameplayAbilitiesDeveloperSettings>();
664 Если (GameplayTagResponseTable == nullptr && DeveloperSettings->GameplayTagResponseTableName.IsValid())
666   Записывает в GameplayTagResponseTable значение LoadObject<UGameplayTagReponseTable>(nullptr, *DeveloperSettings->GameplayTagResponseTableName.ToString(), nullptr, LOAD_None, nullptr)
669 Возвращает GameplayTagResponseTable
```

<a id="sym-614067"></a>

## UAbilitySystemGlobals::GlobalPreGameplayEffectSpecApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 672 · function

```
void UAbilitySystemGlobals::GlobalPreGameplayEffectSpecApply(FGameplayEffectSpec & Spec,UAbilitySystemComponent * AbilitySystemComponent)
```

AST · строки 672–675

```
673 Пустое тело функции.
```

<a id="sym-614068"></a>

## UAbilitySystemGlobals::ShouldIgnoreCooldowns

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 677 · function

```
bool UAbilitySystemGlobals::ShouldIgnoreCooldowns() const
```

AST · строки 677–680

```
679 Возвращает UE::AbilitySystemGlobals::bIgnoreAbilitySystemCooldowns
```

<a id="sym-614069"></a>

## UAbilitySystemGlobals::ShouldIgnoreCosts

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 682 · function

```
bool UAbilitySystemGlobals::ShouldIgnoreCosts() const
```

AST · строки 682–685

```
684 Возвращает UE::AbilitySystemGlobals::bIgnoreAbilitySystemCosts
```

<a id="sym-614070"></a>

## UAbilitySystemGlobals::OnPreBeginPIE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 688 · function

```
void UAbilitySystemGlobals::OnPreBeginPIE(const bool bIsSimulatingInEditor)
```

Передаёт управление ResetCachedData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 688–691

```
690 Вызывает ResetCachedData()
```

<a id="sym-614071"></a>

## UAbilitySystemGlobals::ResetCachedData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 694 · function

```
void UAbilitySystemGlobals::ResetCachedData()
```

Передаёт управление IGameplayCueInterface::ClearTagToFunctionMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 694–697

```
696 Вызывает IGameplayCueInterface::ClearTagToFunctionMap()
```

<a id="sym-614072"></a>

## UAbilitySystemGlobals::HandlePreLoadMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 699 · function

```
void UAbilitySystemGlobals::HandlePreLoadMap(const FWorldContext & WorldContext,const FString & MapName)
```

AST · строки 699–723

```
702 Если (WorldContext.PIEInstance > 0)
704   Завершает вызов без значения
709 Если (const UWorld* InWorld = WorldContext.World())
711   Вызывает FWorldDelegates::OnPostWorldCleanup.AddWeakLambda(InWorld, [InWorld](UWorld* WorldParam, bool bSessionEnded, bool bCleanupResources) { if (WorldParam == InWorld) { ResetCachedData(); } })
719   Завершает вызов без значения
722 Вызывает ResetCachedData()
```

<a id="sym-614073"></a>

## UAbilitySystemGlobals::HandlePreLoadMap::__anon60472ec50502

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 712 · function

```
UAbilitySystemGlobals::HandlePreLoadMap::__anon60472ec50502(UWorld* WorldParam, bool bSessionEnded, bool bCleanupResources)
```

Лямбда AST · строки 712–717

```
711 Захват лямбды — [InWorld]
713 Если (WorldParam == InWorld)
715   Вызывает ResetCachedData()
```

<a id="sym-614074"></a>

## UAbilitySystemGlobals::Notify_OpenAssetInEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 725 · function

```
void UAbilitySystemGlobals::Notify_OpenAssetInEditor(FString AssetName,int AssetType)
```

Передаёт управление AbilityOpenAssetInEditorCallbacks.Broadcast с аргументами AssetName, AssetType. Сам вызов записан как отдельная инструкция.

AST · строки 725–728

```
727 Вызывает AbilityOpenAssetInEditorCallbacks.Broadcast(AssetName, AssetType)
```

<a id="sym-614075"></a>

## UAbilitySystemGlobals::Notify_FindAssetInEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 730 · function

```
void UAbilitySystemGlobals::Notify_FindAssetInEditor(FString AssetName,int AssetType)
```

Передаёт управление AbilityFindAssetInEditorCallbacks.Broadcast с аргументами AssetName, AssetType. Сам вызов записан как отдельная инструкция.

AST · строки 730–733

```
732 Вызывает AbilityFindAssetInEditorCallbacks.Broadcast(AssetName, AssetType)
```

<a id="sym-614076"></a>

## UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Rate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 735 · function

```
void UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Rate(float & Rate)
```

AST · строки 735–740

```
737 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
738   Обновляет Rate операцией *= с UE::AbilitySystemGlobals::AbilitySystemGlobalScaler
```

<a id="sym-614077"></a>

## UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Duration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 742 · function

```
void UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Duration(float & Duration)
```

AST · строки 742–750

```
744 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
745   Если (UE::AbilitySystemGlobals::AbilitySystemGlobalScaler > 0.f)
747     Обновляет Duration операцией /= с UE::AbilitySystemGlobals::AbilitySystemGlobalScaler
```

<a id="sym-614078"></a>

## FNetSerializeScriptStructCache::InitForType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 752 · function

```
void FNetSerializeScriptStructCache::InitForType(UScriptStruct * InScriptStruct)
```

AST · строки 752–774

```
754 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNetSerializeScriptStructCache::InitForType)
756 Вызывает ScriptStructs.Reset()
757 Записывает в BaseStructType значение InScriptStruct
761 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
763   Если (It->IsChildOf(InScriptStruct) && IsValid(*It))
765     Вызывает UE_LOGF(LogAbilitySystem, Verbose, "FNetSerializeScriptStructCache::InitForType: found struct type %ls", *It->GetName())
767     Вызывает ScriptStructs.Add(*It)
771 Вызывает ScriptStructs.Sort([](const UScriptStruct& A, const UScriptStruct& B) { return A.GetName().ToLower() > B.GetName().ToLower(); })
773 Записывает в bIsInitDirty значение false
```

<a id="sym-614079"></a>

## FNetSerializeScriptStructCache::InitForType::__anon60472ec50602

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 771 · function

```
FNetSerializeScriptStructCache::InitForType::__anon60472ec50602(const UScriptStruct& A, const UScriptStruct& B)
```

Лямбда AST · строки 771–771

```
771 Захват лямбды — []
771 Возвращает A.GetName().ToLower() > B.GetName().ToLower()
```

<a id="sym-614080"></a>

## FNetSerializeScriptStructCache::RemoveInPackages

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 776 · function

```
void FNetSerializeScriptStructCache::RemoveInPackages(TConstArrayView<UPackage * > Packages)
```

AST · строки 776–788

```
778 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNetSerializeScriptStructCache::RemoveInPackages)
780 Цикл — for (auto It = ScriptStructs.CreateIterator(); It; ++It)
782   Если (Packages.Contains(It->GetPackage()))
784     Вызывает ABILITY_LOG(Verbose, TEXT("FNetSerializeScriptStructCache::RemoveInPackages: removed %s"), *It->GetName())
785     Вызывает It.RemoveCurrent()
```

<a id="sym-614081"></a>

## FNetSerializeScriptStructCache::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemGlobals.cpp, строка 790 · function

```
bool FNetSerializeScriptStructCache::NetSerialize(FArchive & Ar,UScriptStruct * & Struct)
```

AST · строки 790–823

```
792 Если (bIsInitDirty)
794   Вызывает InitForType(BaseStructType)
797 Если (Ar.IsSaving())
799   Объявляет — int32 idx;
800   Если (ScriptStructs.Find(Struct, idx))
802     Вызывает check(idx < (1 << 8))
803     Объявляет — uint8 b = idx;
804     Вызывает Ar.SerializeBits(&b, 8)
805     Возвращает true
807   Вызывает ABILITY_LOG(Error, TEXT("Could not find %s in ScriptStructCache"), *GetNameSafe(Struct))
808   Возвращает false
810 Иначе
812   Объявляет — uint8 b = 0;
813   Вызывает Ar.SerializeBits(&b, 8)
814   Если (ScriptStructs.IsValidIndex(b))
816     Записывает в Struct значение ScriptStructs[b]
817     Возвращает true
820   Вызывает ABILITY_LOG(Error, TEXT("Could not find script struct at idx %d"), b)
821   Возвращает false
```

<a id="sym-614082"></a>

## UAbilitySystemInterface::UAbilitySystemInterface

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemInterface.cpp, строка 8 · function

```
UAbilitySystemInterface::UAbilitySystemInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-614083"></a>

## UAbilitySystemReplicationProxyInterface::UAbilitySystemReplicationProxyInterface

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemInterface.cpp, строка 13 · function

```
UAbilitySystemReplicationProxyInterface::UAbilitySystemReplicationProxyInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-614084"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemLog.cpp, строка 4 · prototype

```
DEFINE_LOG_CATEGORY(LogAbilitySystem)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-614085"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(VLogAbilitySystem)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-614086"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogGameplayEffects)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-614087"></a>

## UE::AbilitySystem::Private::ENUM_CLASS_FLAGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemPrivate.h, строка 18 · prototype

```
UE::AbilitySystem::Private::ENUM_CLASS_FLAGS(EAllowPredictiveGEFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-614088"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueExecuted_FromSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemReplicationProxyInterface.cpp, строка 11 · function

```
void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueExecuted_FromSpec(const FGameplayEffectSpecForRPC Spec,FPredictionKey PredictionKey)
```

Передаёт управление NetMulticast_InvokeGameplayCueExecuted_FromSpec с аргументами Spec, PredictionKey. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает NetMulticast_InvokeGameplayCueExecuted_FromSpec(Spec, PredictionKey)
```

<a id="sym-614089"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemReplicationProxyInterface.cpp, строка 16 · function

```
void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueExecuted(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

Передаёт управление NetMulticast_InvokeGameplayCueExecuted с аргументами GameplayCueTag, PredictionKey, EffectContext. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает NetMulticast_InvokeGameplayCueExecuted(GameplayCueTag, PredictionKey, EffectContext)
```

<a id="sym-614090"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCuesExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemReplicationProxyInterface.cpp, строка 21 · function

```
void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCuesExecuted(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

Передаёт управление NetMulticast_InvokeGameplayCuesExecuted с аргументами GameplayCueTags, PredictionKey, EffectContext. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает NetMulticast_InvokeGameplayCuesExecuted(GameplayCueTags, PredictionKey, EffectContext)
```

<a id="sym-614091"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueExecuted_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemReplicationProxyInterface.cpp, строка 26 · function

```
void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueExecuted_WithParams(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

Передаёт управление NetMulticast_InvokeGameplayCueExecuted_WithParams с аргументами GameplayCueTag, PredictionKey, GameplayCueParameters. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает NetMulticast_InvokeGameplayCueExecuted_WithParams(GameplayCueTag, PredictionKey, GameplayCueParameters)
```

<a id="sym-614092"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCuesExecuted_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemReplicationProxyInterface.cpp, строка 31 · function

```
void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCuesExecuted_WithParams(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

Передаёт управление NetMulticast_InvokeGameplayCuesExecuted_WithParams с аргументами GameplayCueTags, PredictionKey, GameplayCueParameters. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает NetMulticast_InvokeGameplayCuesExecuted_WithParams(GameplayCueTags, PredictionKey, GameplayCueParameters)
```

<a id="sym-614093"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemReplicationProxyInterface.cpp, строка 36 · function

```
void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAdded(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

Передаёт управление NetMulticast_InvokeGameplayCueAdded с аргументами GameplayCueTag, PredictionKey, EffectContext. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает NetMulticast_InvokeGameplayCueAdded(GameplayCueTag, PredictionKey, EffectContext)
```

<a id="sym-614094"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAdded_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemReplicationProxyInterface.cpp, строка 41 · function

```
void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAdded_WithParams(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters Parameters)
```

Передаёт управление NetMulticast_InvokeGameplayCueAdded_WithParams с аргументами GameplayCueTag, PredictionKey, Parameters. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает NetMulticast_InvokeGameplayCueAdded_WithParams(GameplayCueTag, PredictionKey, Parameters)
```

<a id="sym-614095"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAddedAndWhileActive_FromSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemReplicationProxyInterface.cpp, строка 46 · function

```
void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAddedAndWhileActive_FromSpec(const FGameplayEffectSpecForRPC & Spec,FPredictionKey PredictionKey)
```

Передаёт управление NetMulticast_InvokeGameplayCueAddedAndWhileActive_FromSpec с аргументами Spec, PredictionKey. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает NetMulticast_InvokeGameplayCueAddedAndWhileActive_FromSpec(Spec, PredictionKey)
```

<a id="sym-614096"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAddedAndWhileActive_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemReplicationProxyInterface.cpp, строка 51 · function

```
void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAddedAndWhileActive_WithParams(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

Передаёт управление NetMulticast_InvokeGameplayCueAddedAndWhileActive_WithParams с аргументами GameplayCueTag, PredictionKey, GameplayCueParameters. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает NetMulticast_InvokeGameplayCueAddedAndWhileActive_WithParams(GameplayCueTag, PredictionKey, GameplayCueParameters)
```

<a id="sym-614097"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCuesAddedAndWhileActive_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemReplicationProxyInterface.cpp, строка 56 · function

```
void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCuesAddedAndWhileActive_WithParams(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

Передаёт управление NetMulticast_InvokeGameplayCuesAddedAndWhileActive_WithParams с аргументами GameplayCueTags, PredictionKey, GameplayCueParameters. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает NetMulticast_InvokeGameplayCuesAddedAndWhileActive_WithParams(GameplayCueTags, PredictionKey, GameplayCueParameters)
```

<a id="sym-614098"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 5 · prototype

```
DEFINE_STAT(STAT_GameplayEffectsGetOwnedTags)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614099"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 6 · prototype

```
DEFINE_STAT(STAT_GameplayEffectsHasAllTags)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614100"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 7 · prototype

```
DEFINE_STAT(STAT_GameplayEffectsHasAnyTag)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614101"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 8 · prototype

```
DEFINE_STAT(STAT_GameplayEffectsTick)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614102"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 9 · prototype

```
DEFINE_STAT(STAT_GameplayEffectsCanApplyAttributeModifiers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614103"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 10 · prototype

```
DEFINE_STAT(STAT_GameplayEffectsGetActiveEffectsTimeRemaining)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614104"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 11 · prototype

```
DEFINE_STAT(STAT_GameplayEffectsGetActiveEffectsDuration)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614105"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 12 · prototype

```
DEFINE_STAT(STAT_GameplayEffectsGetActiveEffectsTimeRemainingAndDuration)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614106"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 13 · prototype

```
DEFINE_STAT(STAT_GameplayEffectsGetActiveEffects)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614107"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 14 · prototype

```
DEFINE_STAT(STAT_GameplayEffectsGetAllActiveEffectHandles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614108"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 15 · prototype

```
DEFINE_STAT(STAT_GameplayEffectsModifyActiveEffectStartTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614109"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 16 · prototype

```
DEFINE_STAT(STAT_GameplayAbilityGetCooldownTimeRemaining)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614110"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 17 · prototype

```
DEFINE_STAT(STAT_GameplayAbilityGetCooldownTimeRemainingAndDuration)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614111"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 18 · prototype

```
DEFINE_STAT(STAT_RemoveActiveGameplayEffect)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614112"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 19 · prototype

```
DEFINE_STAT(STAT_ApplyGameplayEffectSpec)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614113"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 20 · prototype

```
DEFINE_STAT(STAT_GetGameplayCueFunction)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614114"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 21 · prototype

```
DEFINE_STAT(STAT_GetOutgoingSpec)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614115"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 22 · prototype

```
DEFINE_STAT(STAT_InitAttributeSetDefaults)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614116"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 23 · prototype

```
DEFINE_STAT(STAT_TickAbilityTasks)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614117"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 24 · prototype

```
DEFINE_STAT(STAT_FindAbilitySpecFromHandle)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614118"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 25 · prototype

```
DEFINE_STAT(STAT_AggregatorEvaluate)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614119"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 26 · prototype

```
DEFINE_STAT(STAT_AggregatorBroadcastOnDirty)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614120"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 27 · prototype

```
DEFINE_STAT(STAT_HasApplicationImmunityToSpec)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614121"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 28 · prototype

```
DEFINE_STAT(STAT_HasMatchingGameplayTag)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614122"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 29 · prototype

```
DEFINE_STAT(STAT_HandleGameplayCueNotifyStatic)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614123"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 30 · prototype

```
DEFINE_STAT(STAT_HandleGameplayCueNotifyActor)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614124"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 31 · prototype

```
DEFINE_STAT(STAT_ApplyGameplayEffectToTarget)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614125"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 32 · prototype

```
DEFINE_STAT(STAT_ExecuteActiveEffectsFrom)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614126"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 33 · prototype

```
DEFINE_STAT(STAT_OnActiveGameplayEffectAdded)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614127"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 34 · prototype

```
DEFINE_STAT(STAT_OnActiveGameplayEffectRemoved)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614128"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 35 · prototype

```
DEFINE_STAT(STAT_GameplayCueInterface_HandleGameplayCue)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614129"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 36 · prototype

```
DEFINE_STAT(STAT_AbilitySystem_TaskCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614130"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 37 · prototype

```
DEFINE_STAT(STAT_InternalExecuteMod)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614131"></a>

## DEFINE_STAT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemStats.cpp, строка 38 · prototype

```
DEFINE_STAT(STAT_PostGameplayEffectExecute)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-614132"></a>

## UAbilitySystemTestAttributeSet::UAbilitySystemTestAttributeSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemTestAttributeSet.cpp, строка 13 · function

```
UAbilitySystemTestAttributeSet::UAbilitySystemTestAttributeSet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–27

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в Health значение MaxHealth = 100.f
17 Записывает в Mana значение MaxMana = 100.f
19 Записывает в Damage значение 0.f
20 Записывает в CritChance значение 0.f
21 Записывает в SpellDamage значение 0.f
22 Записывает в PhysicalDamage значение 0.f
23 Записывает в Strength значение 0.f
24 Записывает в StackingAttribute1 значение 0.f
25 Записывает в StackingAttribute2 значение 0.f
26 Записывает в NoStackAttribute значение 0.f
```

<a id="sym-614133"></a>

## UAbilitySystemTestAttributeSet::PreGameplayEffectExecute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemTestAttributeSet.cpp, строка 29 · function

```
bool UAbilitySystemTestAttributeSet::PreGameplayEffectExecute(struct FGameplayEffectModCallbackData & Data)
```

AST · строки 29–89

```
31 Ветка препроцессора — #if 0
32   Объявляет — static FProperty *HealthProperty = FindFieldChecked<FProperty>(UAbilitySystemTestAttributeSet::StaticClass(), GET_MEMBER_NAME_CHECKED(UAbilitySystemTestAttributeSet, Health));
33   Объявляет — static FProperty *DamageProperty = FindFieldChecked<FProperty>(UAbilitySystemTestAttributeSet::StaticClass(), GET_MEMBER_NAME_CHECKED(UAbilitySystemTestAttributeSet, Damage));
39   Объявляет — FProperty *ModifiedProperty = Data.ModifierSpec.Info.Attribute.GetUProperty();
42   Если (DamageProperty == ModifiedProperty)
45     Если (DodgeChance > 0.f)
47       Если (FMath::FRand() <= DodgeChance)
50         Записывает в Data.EvaluatedData.Magnitude значение 0.f
51         Вызывает Data.EvaluatedData.Tags.AddTag(FGameplayTag::RequestGameplayTag(FName(TEXT("Dodged"))))
60     Если (Data.EvaluatedData.Magnitude > 0.f)
63       Объявляет — const UAbilitySystemTestAttributeSet* SourceAttributes = Data.EffectSpec.EffectContext.GetOriginalInstigatorAbilitySystemComponent()->GetSet<UAbilitySystemTestAttributeSet>();
64       Если (SourceAttributes && SourceAttributes->CritChance > 0.f)
66         Если (FMath::FRand() <= SourceAttributes->CritChance)
69           Обновляет Data.EvaluatedData.Magnitude операцией *= с SourceAttributes->CritMultiplier
70           Вызывает Data.EvaluatedData.Tags.AddTag(FGameplayTag::RequestGameplayTag(FName(TEXT("Damage.Crit"))))
75       Если (Data.EvaluatedData.Tags.HasTag(FGameplayTag::RequestGameplayTag(FName(TEXT("Damage.Physical")))))
79         Обновляет Data.EvaluatedData.Magnitude операцией *= с (1.f - ArmorDamageReduction)
80         Вызывает Data.EvaluatedData.Tags.AddTag(FGameplayTag::RequestGameplayTag(FName(TEXT("Damage.Mitigated.Armor"))))
88 Возвращает true
```

<a id="sym-614134"></a>

## UAbilitySystemTestAttributeSet::PostGameplayEffectExecute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemTestAttributeSet.cpp, строка 91 · function

```
void UAbilitySystemTestAttributeSet::PostGameplayEffectExecute(const struct FGameplayEffectModCallbackData & Data)
```

AST · строки 91–115

```
93 Объявляет — static FProperty* HealthProperty = FindFieldChecked<FProperty>(UAbilitySystemTestAttributeSet::StaticClass(), GET_MEMBER_NAME_CHECKED(UAbilitySystemTestAttributeSet, Health));
94 Объявляет — static FProperty* DamageProperty = FindFieldChecked<FProperty>(UAbilitySystemTestAttributeSet::StaticClass(), GET_MEMBER_NAME_CHECKED(UAbilitySystemTestAttributeSet, Damage));
96 Объявляет — FProperty* ModifiedProperty = Data.EvaluatedData.Attribute.GetUProperty();
99 Если (DamageProperty == ModifiedProperty)
102   Если (Data.EffectSpec.CapturedSourceTags.GetAggregatedTags()->HasTag( FGameplayTag::RequestGameplayTag(FName(TEXT("FireDamage")))))
108   Обновляет Health операцией -= с Damage
109   Записывает в Damage значение 0.f
```

<a id="sym-614135"></a>

## UAbilitySystemTestAttributeSet::GetLifetimeReplicatedProps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemTestAttributeSet.cpp, строка 118 · function

```
void UAbilitySystemTestAttributeSet::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DISABLE_ALL_CLASS_REPLICATED_PROPERTIES с аргументами UAbilitySystemTestAttributeSet, EFieldIteratorFlags::IncludeSuper. Сам вызов записан как отдельная инструкция.

AST · строки 118–140

```
120 Вызывает DISABLE_ALL_CLASS_REPLICATED_PROPERTIES(UAbilitySystemTestAttributeSet, EFieldIteratorFlags::IncludeSuper)
```

<a id="sym-614136"></a>

## AAbilitySystemTestPawn::AAbilitySystemTestPawn

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemTestPawn.cpp, строка 11 · function

```
AAbilitySystemTestPawn::AAbilitySystemTestPawn(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–18

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в AbilitySystemComponent значение CreateDefaultSubobject<UAbilitySystemComponent>(AAbilitySystemTestPawn::AbilitySystemComponentName)
15 Вызывает AbilitySystemComponent->SetIsReplicated(true)
```

<a id="sym-614137"></a>

## AAbilitySystemTestPawn::PostInitializeComponents

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemTestPawn.cpp, строка 20 · function

```
void AAbilitySystemTestPawn::PostInitializeComponents()
```

AST · строки 20–33

```
22 Объявляет — static FProperty *DamageProperty = FindFieldChecked<FProperty>(UAbilitySystemTestAttributeSet::StaticClass(), GET_MEMBER_NAME_CHECKED(UAbilitySystemTestAttributeSet, Damage));
24 Вызывает Super::PostInitializeComponents()
25 Вызывает AbilitySystemComponent->InitStats(UAbilitySystemTestAttributeSet::StaticClass(), NULL)
```

<a id="sym-614138"></a>

## AAbilitySystemTestPawn::GetAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemTestPawn.cpp, строка 35 · function

```
UAbilitySystemComponent * AAbilitySystemTestPawn::GetAbilitySystemComponent() const
```

AST · строки 35–38

```
37 Возвращает FindComponentByClass<UAbilitySystemComponent>()
```

<a id="sym-614139"></a>

## __anon46e117130111::GetNextActiveGEHandleID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ActiveGameplayEffectHandle.cpp, строка 10 · function

```
int32 __anon46e117130111::GetNextActiveGEHandleID()
```

AST · строки 10–20

```
12 Объявляет — static int32 GHandleID = 0;
13 Объявляет — int32 NewHandleID = ++GHandleID;
14 Если (GHandleID < 1)
16   Записывает в GHandleID значение 1
19 Возвращает NewHandleID
```

<a id="sym-614140"></a>

## FActiveGameplayEffectHandle::FActiveGameplayEffectHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ActiveGameplayEffectHandle.cpp, строка 23 · function

```
FActiveGameplayEffectHandle::FActiveGameplayEffectHandle(UAbilitySystemComponent * InOwningASC)
```

AST · строки 23–28

```
24 Инициализирует — : WeakOwningASC(InOwningASC) , Handle(GetNextActiveGEHandleID()) , bPassedFiltersAndWasExecuted(true)
27 Пустое тело функции.
```

<a id="sym-614141"></a>

## FActiveGameplayEffectHandle::GetInstantExecutedHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ActiveGameplayEffectHandle.cpp, строка 30 · function

```
FActiveGameplayEffectHandle FActiveGameplayEffectHandle::GetInstantExecutedHandle()
```

AST · строки 30–36

```
32 Объявляет — FActiveGameplayEffectHandle InstantGEHandle;
33 Записывает в InstantGEHandle.bPassedFiltersAndWasExecuted значение true
35 Возвращает InstantGEHandle
```

<a id="sym-614142"></a>

## FActiveGameplayEffectHandle::GenerateNewHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ActiveGameplayEffectHandle.cpp, строка 38 · function

```
FActiveGameplayEffectHandle FActiveGameplayEffectHandle::GenerateNewHandle(UAbilitySystemComponent * OwningComponent)
```

Возвращает результат FActiveGameplayEffectHandle с аргументами OwningComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FActiveGameplayEffectHandle(OwningComponent)
```

<a id="sym-614143"></a>

## FActiveGameplayEffectHandle::GetOwningAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ActiveGameplayEffectHandle.cpp, строка 43 · function

```
UAbilitySystemComponent * FActiveGameplayEffectHandle::GetOwningAbilitySystemComponent() const
```

AST · строки 43–55

```
45 Если (UAbilitySystemComponent* OwningASC = WeakOwningASC.Get())
48   Если (const FActiveGameplayEffect* ActiveGE = OwningASC->GetActiveGameplayEffect(*this))
50     Возвращает OwningASC
54 Возвращает nullptr
```

<a id="sym-614144"></a>

## ProcessGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AnimNotify_GameplayCue.cpp, строка 16 · function

```
void ProcessGameplayCue(GameplayCueFunc Func,USkeletalMeshComponent * MeshComp,FGameplayTag GameplayCue,UAnimSequenceBase * Animation)
```

AST · строки 16–67

```
18 Если (MeshComp && GameplayCue.IsValid())
20   Объявляет — AActor* OwnerActor = MeshComp->GetOwner();
22   Ветка препроцессора — #if WITH_EDITOR
23     Если (GIsEditor && (OwnerActor == nullptr))
26       Записывает в UGameplayCueManager::PreviewComponent значение MeshComp
27       Записывает в UGameplayCueManager::PreviewWorld значение MeshComp->GetWorld()
29       Если (UGameplayCueManager* GCM = UAbilitySystemGlobals::Get().GetGameplayCueManager())
31         Вызывает GCM->LoadNotifyForEditorPreview(GameplayCue)
36   Объявляет — FGameplayCueParameters Parameters;
37   Записывает в Parameters.Instigator значение OwnerActor
41   Если (UAbilitySystemComponent* ASC = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(OwnerActor))
43     Если (ASC->GetCurrentMontage() == Animation)
45       Если (const UGameplayAbility* Ability = ASC->GetAnimatingAbility())
47         Записывает в Parameters.AbilityLevel значение Ability->GetAbilityLevel()
52     Записывает в Parameters.Instigator значение ASC->GetOwner()
55   Записывает в Parameters.TargetAttachComponent значение MeshComp
57   Вызывает (*Func)(OwnerActor, GameplayCue, Parameters)
60 Ветка препроцессора — #if WITH_EDITOR
61   Если (GIsEditor)
63     Записывает в UGameplayCueManager::PreviewComponent значение nullptr
64     Записывает в UGameplayCueManager::PreviewWorld значение nullptr
```

<a id="sym-614145"></a>

## UAnimNotify_GameplayCue::UAnimNotify_GameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AnimNotify_GameplayCue.cpp, строка 73 · function

```
UAnimNotify_GameplayCue::UAnimNotify_GameplayCue()
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-614146"></a>

## UAnimNotify_GameplayCue::Notify

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AnimNotify_GameplayCue.cpp, строка 77 · function

```
void UAnimNotify_GameplayCue::Notify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

AST · строки 77–82

```
79 Вызывает Super::Notify(MeshComp, Animation, EventReference)
81 Вызывает ProcessGameplayCue(&UGameplayCueManager::ExecuteGameplayCue_NonReplicated, MeshComp, GameplayCue.GameplayCueTag, Animation)
```

<a id="sym-614147"></a>

## UAnimNotify_GameplayCue::GetNotifyName_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AnimNotify_GameplayCue.cpp, строка 84 · function

```
FString UAnimNotify_GameplayCue::GetNotifyName_Implementation() const
```

AST · строки 84–95

```
86 Объявляет — FString DisplayName = TEXT("GameplayCue");
88 Если (GameplayCue.GameplayCueTag.IsValid())
90   Записывает в DisplayName значение GameplayCue.GameplayCueTag.ToString()
91   Обновляет DisplayName операцией += с TEXT(" (Burst)")
94 Возвращает DisplayName
```

<a id="sym-614148"></a>

## UAnimNotify_GameplayCue::CanBePlaced

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AnimNotify_GameplayCue.cpp, строка 98 · function

```
bool UAnimNotify_GameplayCue::CanBePlaced(UAnimSequenceBase * Animation) const
```

AST · строки 98–101

```
100 Возвращает (Animation && Animation->IsA(UAnimMontage::StaticClass()))
```

<a id="sym-614149"></a>

## UAnimNotify_GameplayCueState::UAnimNotify_GameplayCueState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AnimNotify_GameplayCue.cpp, строка 108 · function

```
UAnimNotify_GameplayCueState::UAnimNotify_GameplayCueState()
```

AST · строки 108–110

```
109 Пустое тело функции.
```

<a id="sym-614150"></a>

## UAnimNotify_GameplayCueState::NotifyBegin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AnimNotify_GameplayCue.cpp, строка 112 · function

```
void UAnimNotify_GameplayCueState::NotifyBegin(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,float TotalDuration,const FAnimNotifyEventReference & EventReference)
```

AST · строки 112–126

```
114 Вызывает Super::NotifyBegin(MeshComp, Animation, TotalDuration, EventReference)
116 Вызывает ProcessGameplayCue(&UGameplayCueManager::AddGameplayCue_NonReplicated, MeshComp, GameplayCue.GameplayCueTag, Animation)
118 Ветка препроцессора — #if WITH_EDITORONLY_DATA
120   Если (UGameplayCueManager::PreviewProxyTick.IsBound())
122     Записывает в PreviewProxyTick значение UGameplayCueManager::PreviewProxyTick
123     Вызывает UGameplayCueManager::PreviewProxyTick.Unbind()
```

<a id="sym-614151"></a>

## UAnimNotify_GameplayCueState::NotifyTick

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AnimNotify_GameplayCue.cpp, строка 128 · function

```
void UAnimNotify_GameplayCueState::NotifyTick(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,float FrameDeltaTime,const FAnimNotifyEventReference & EventReference)
```

AST · строки 128–154

```
130 Объявляет — AActor* OwnerActor = MeshComp->GetOwner();
132 Ветка препроцессора — #if WITH_EDITOR
133   Если (GIsEditor && OwnerActor == nullptr)
136     Записывает в UGameplayCueManager::PreviewComponent значение MeshComp
137     Записывает в UGameplayCueManager::PreviewWorld значение MeshComp->GetWorld()
139     Ветка препроцессора — #if WITH_EDITORONLY_DATA
140       Вызывает PreviewProxyTick.ExecuteIfBound(FrameDeltaTime)
145 Вызывает Super::NotifyTick(MeshComp, Animation, FrameDeltaTime, EventReference)
147 Ветка препроцессора — #if WITH_EDITOR
148   Если (GIsEditor)
150     Записывает в UGameplayCueManager::PreviewComponent значение nullptr
151     Записывает в UGameplayCueManager::PreviewWorld значение nullptr
```

<a id="sym-614152"></a>

## UAnimNotify_GameplayCueState::GetNotifyName_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AnimNotify_GameplayCue.cpp, строка 156 · function

```
FString UAnimNotify_GameplayCueState::GetNotifyName_Implementation() const
```

AST · строки 156–167

```
158 Объявляет — FString DisplayName = TEXT("GameplayCue");
160 Если (GameplayCue.GameplayCueTag.IsValid())
162   Записывает в DisplayName значение GameplayCue.GameplayCueTag.ToString()
163   Обновляет DisplayName операцией += с TEXT(" (Looping)")
166 Возвращает DisplayName
```

<a id="sym-614153"></a>

## UAnimNotify_GameplayCueState::NotifyEnd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AnimNotify_GameplayCue.cpp, строка 169 · function

```
void UAnimNotify_GameplayCueState::NotifyEnd(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

AST · строки 169–174

```
171 Вызывает Super::NotifyEnd(MeshComp, Animation, EventReference)
173 Вызывает ProcessGameplayCue(&UGameplayCueManager::RemoveGameplayCue_NonReplicated, MeshComp, GameplayCue.GameplayCueTag, Animation)
```

<a id="sym-614154"></a>

## UAnimNotify_GameplayCueState::CanBePlaced

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AnimNotify_GameplayCue.cpp, строка 177 · function

```
bool UAnimNotify_GameplayCueState::CanBePlaced(UAnimSequenceBase * Animation) const
```

AST · строки 177–180

```
179 Возвращает (Animation && Animation->IsA(UAnimMontage::StaticClass()))
```

<a id="sym-614155"></a>

## FGameplayAttributeData::GetCurrentValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 32 · function

```
float FGameplayAttributeData::GetCurrentValue() const
```

AST · строки 32–35

```
34 Возвращает CurrentValue
```

<a id="sym-614156"></a>

## FGameplayAttributeData::SetCurrentValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 37 · function

```
void FGameplayAttributeData::SetCurrentValue(float NewValue)
```

Выполняет присваивание CurrentValue из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в CurrentValue значение NewValue
```

<a id="sym-614157"></a>

## FGameplayAttributeData::GetBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 42 · function

```
float FGameplayAttributeData::GetBaseValue() const
```

AST · строки 42–45

```
44 Возвращает BaseValue
```

<a id="sym-614158"></a>

## FGameplayAttributeData::SetBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 47 · function

```
void FGameplayAttributeData::SetBaseValue(float NewValue)
```

Выполняет присваивание BaseValue из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в BaseValue значение NewValue
```

<a id="sym-614159"></a>

## FGameplayAttribute::FGameplayAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 53 · function

```
FGameplayAttribute::FGameplayAttribute(FProperty * NewProperty)
```

AST · строки 53–70

```
55 Если (FGameplayAttribute::IsSupportedProperty(NewProperty))
57   Записывает в Attribute значение NewProperty
58   Записывает в AttributeOwner значение Attribute->GetOwnerStruct()
59   Вызывает Attribute->GetName(AttributeName)
61 Иначе
64   Вызывает ensureMsgf(!NewProperty, TEXT("Tried to construct FGameplayAttribute with invalid property '%s' of type '%s'. Treating as invalid attribute."), *NewProperty->GetName(), *NewProperty->GetClass()->GetName())
66   Записывает в Attribute значение nullptr
67   Записывает в AttributeOwner значение nullptr
68   Записывает в AttributeName значение ""
```

<a id="sym-614160"></a>

## FGameplayAttribute::SetNumericValueChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 72 · function

```
void FGameplayAttribute::SetNumericValueChecked(float & NewValue,class UAttributeSet * Dest) const
```

AST · строки 72–117

```
74 Вызывает check(Dest)
76 Объявляет — FNumericProperty* NumericProperty = CastField<FNumericProperty>(Attribute.Get());
77 Объявляет — float OldValue = 0.f;
78 Если (NumericProperty)
80   Объявляет — void* ValuePtr = NumericProperty->ContainerPtrToValuePtr<void>(Dest);
81   Записывает в OldValue значение *static_cast<float*>(ValuePtr)
82   Вызывает Dest->PreAttributeChange(*this, NewValue)
83   Вызывает NumericProperty->SetFloatingPointPropertyValue(ValuePtr, NewValue)
84   Вызывает Dest->PostAttributeChange(*this, OldValue, NewValue)
86   Вызывает MARK_PROPERTY_DIRTY(Dest, NumericProperty)
88 Иначе
88   Если (IsGameplayAttributeDataProperty(Attribute.Get()))
90     Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Attribute.Get());
91     Вызывает check(StructProperty)
92     Объявляет — FGameplayAttributeData* DataPtr = StructProperty->ContainerPtrToValuePtr<FGameplayAttributeData>(Dest);
93     Вызывает check(DataPtr)
94     Записывает в OldValue значение DataPtr->GetCurrentValue()
95     Вызывает Dest->PreAttributeChange(*this, NewValue)
96     Вызывает DataPtr->SetCurrentValue(NewValue)
97     Вызывает Dest->PostAttributeChange(*this, OldValue, DataPtr->GetCurrentValue())
99     Вызывает MARK_PROPERTY_DIRTY(Dest, StructProperty)
101   Иначе
103     Вызывает check(false)
106 Ветка препроцессора — #if ENABLE_VISUAL_LOG
108   Если (bDoAttributeGraphVLogging && FVisualLogger::IsRecording())
110     Объявляет — AActor* OwnerActor = Dest->GetOwningActor();
111     Если (OwnerActor)
113       Вызывает ABILITY_VLOG_ATTRIBUTE_GRAPH(OwnerActor, Log, GetName(), OldValue, NewValue)
```

<a id="sym-614161"></a>

## FGameplayAttribute::GetNumericValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 119 · function

```
float FGameplayAttribute::GetNumericValue(const UAttributeSet * Src) const
```

AST · строки 119–139

```
121 Объявляет — const FNumericProperty* const NumericProperty = CastField<FNumericProperty>(Attribute.Get());
122 Если (NumericProperty)
124   Объявляет — const void* ValuePtr = NumericProperty->ContainerPtrToValuePtr<void>(Src);
125   Возвращает NumericProperty->GetFloatingPointPropertyValue(ValuePtr)
127 Иначе
127   Если (IsGameplayAttributeDataProperty(Attribute.Get()))
129     Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Attribute.Get());
130     Вызывает check(StructProperty)
131     Объявляет — const FGameplayAttributeData* DataPtr = StructProperty->ContainerPtrToValuePtr<FGameplayAttributeData>(Src);
132     Если (ensure(DataPtr))
134       Возвращает DataPtr->GetCurrentValue()
138 Возвращает 0.f
```

<a id="sym-614162"></a>

## FGameplayAttribute::GetNumericValueChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 141 · function

```
float FGameplayAttribute::GetNumericValueChecked(const UAttributeSet * Src) const
```

AST · строки 141–162

```
143 Объявляет — FNumericProperty* NumericProperty = CastField<FNumericProperty>(Attribute.Get());
144 Если (NumericProperty)
146   Объявляет — const void* ValuePtr = NumericProperty->ContainerPtrToValuePtr<void>(Src);
147   Возвращает NumericProperty->GetFloatingPointPropertyValue(ValuePtr)
149 Иначе
149   Если (IsGameplayAttributeDataProperty(Attribute.Get()))
151     Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Attribute.Get());
152     Вызывает check(StructProperty)
153     Объявляет — const FGameplayAttributeData* DataPtr = StructProperty->ContainerPtrToValuePtr<FGameplayAttributeData>(Src);
154     Если (ensure(DataPtr))
156       Возвращает DataPtr->GetCurrentValue()
160 Вызывает check(false)
161 Возвращает 0.f
```

<a id="sym-614163"></a>

## FGameplayAttribute::GetGameplayAttributeData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 164 · function

```
const FGameplayAttributeData * FGameplayAttribute::GetGameplayAttributeData(const UAttributeSet * Src) const
```

AST · строки 164–175

```
166 Если (Src && IsGameplayAttributeDataProperty(Attribute.Get()))
168   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Attribute.Get());
169   Вызывает check(StructProperty)
170   Вызывает MARK_PROPERTY_DIRTY(Src, StructProperty)
171   Возвращает StructProperty->ContainerPtrToValuePtr<FGameplayAttributeData>(Src)
174 Возвращает nullptr
```

<a id="sym-614164"></a>

## FGameplayAttribute::GetGameplayAttributeDataChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 177 · function

```
const FGameplayAttributeData * FGameplayAttribute::GetGameplayAttributeDataChecked(const UAttributeSet * Src) const
```

AST · строки 177–189

```
179 Если (Src && IsGameplayAttributeDataProperty(Attribute.Get()))
181   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Attribute.Get());
182   Вызывает check(StructProperty)
183   Вызывает MARK_PROPERTY_DIRTY(Src, StructProperty)
184   Возвращает StructProperty->ContainerPtrToValuePtr<FGameplayAttributeData>(Src)
187 Вызывает check(false)
188 Возвращает nullptr
```

<a id="sym-614165"></a>

## FGameplayAttribute::GetGameplayAttributeData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 191 · function

```
FGameplayAttributeData * FGameplayAttribute::GetGameplayAttributeData(UAttributeSet * Src) const
```

AST · строки 191–202

```
193 Если (Src && IsGameplayAttributeDataProperty(Attribute.Get()))
195   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Attribute.Get());
196   Вызывает check(StructProperty)
197   Вызывает MARK_PROPERTY_DIRTY(Src, StructProperty)
198   Возвращает StructProperty->ContainerPtrToValuePtr<FGameplayAttributeData>(Src)
201 Возвращает nullptr
```

<a id="sym-614166"></a>

## FGameplayAttribute::GetGameplayAttributeDataChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 204 · function

```
FGameplayAttributeData * FGameplayAttribute::GetGameplayAttributeDataChecked(UAttributeSet * Src) const
```

AST · строки 204–216

```
206 Если (Src && IsGameplayAttributeDataProperty(Attribute.Get()))
208   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Attribute.Get());
209   Вызывает check(StructProperty)
210   Вызывает MARK_PROPERTY_DIRTY(Src, StructProperty)
211   Возвращает StructProperty->ContainerPtrToValuePtr<FGameplayAttributeData>(Src)
214 Вызывает check(false)
215 Возвращает nullptr
```

<a id="sym-614167"></a>

## FGameplayAttribute::IsSystemAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 218 · function

```
bool FGameplayAttribute::IsSystemAttribute() const
```

AST · строки 218–221

```
220 Возвращает GetAttributeSetClass()->IsChildOf(UAbilitySystemComponent::StaticClass())
```

<a id="sym-614168"></a>

## FGameplayAttribute::IsSupportedProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 223 · function

```
bool FGameplayAttribute::IsSupportedProperty(const FProperty * Property)
```

AST · строки 223–228

```
227 Возвращает Property && (FGameplayAttribute::IsGameplayAttributeDataProperty(Property) || (Property->IsA<FNumericProperty>() && CastField<FNumericProperty>(Property)->IsFloatingPoint()))
```

<a id="sym-614169"></a>

## FGameplayAttribute::IsGameplayAttributeDataProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 230 · function

```
bool FGameplayAttribute::IsGameplayAttributeDataProperty(const FProperty * Property)
```

AST · строки 230–243

```
232 Объявляет — const FStructProperty* StructProp = CastField<FStructProperty>(Property);
233 Если (StructProp)
235   Объявляет — const UStruct* Struct = StructProp->Struct;
236   Если (Struct && Struct->IsChildOf(FGameplayAttributeData::StaticStruct()))
238     Возвращает true
242 Возвращает false
```

<a id="sym-614170"></a>

## FGameplayAttribute::PostSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 247 · function

```
void FGameplayAttribute::PostSerialize(const FArchive & Ar)
```

AST · строки 247–306

```
249 Если (Ar.IsLoading() && Ar.IsPersistent() && !Ar.HasAnyPortFlags(PPF_Duplicate | PPF_DuplicateForPIE))
252   Объявляет — const FString PathName = Attribute.ToString();
253   Объявляет — const FString RedirectedPathName = FFieldPathProperty::RedirectFieldPathName(PathName);
254   Если (!RedirectedPathName.Equals(PathName))
257     Объявляет — FString NewAttributeOwner;
258     Объявляет — FString NewAttributeName;
259     Если (RedirectedPathName.Split(":", &NewAttributeOwner, &NewAttributeName))
262       Объявляет — const UStruct* NewClass = FindObject<UStruct>(nullptr, *NewAttributeOwner);
263       Записывает в Attribute значение FindFProperty<FProperty>(NewClass, *NewAttributeName)
266       Объявляет — FUObjectSerializeContext* LoadContext = FUObjectThreadContext::Get().GetSerializeContext();
267       Объявляет — const FString AssetName = (LoadContext && LoadContext->SerializedObject) ? LoadContext->SerializedObject->GetPathName() : TEXT("Unknown Object");
268       Вызывает ABILITY_LOG(Verbose, TEXT("FGameplayAttribute::PostSerialize redirected an attribute '%s' -> '%s'. (Asset: %s)"), *PathName, *RedirectedPathName, *AssetName)
277   Если (Attribute.Get())
280     Записывает в AttributeOwner значение Attribute->GetOwnerStruct()
281     Вызывает Attribute->GetName(AttributeName)
283   Иначе
283     Если (!AttributeName.IsEmpty())
285       Если (AttributeOwner != nullptr)
288         Записывает в Attribute значение FindFProperty<FProperty>(AttributeOwner, *AttributeName)
292       Если (!Attribute.Get())
294         Объявляет — FUObjectSerializeContext* LoadContext = FUObjectThreadContext::Get().GetSerializeContext();
295         Объявляет — const FString AssetName = (LoadContext && LoadContext->SerializedObject) ? LoadContext->SerializedObject->GetPathName() : TEXT("Unknown Object");
296         Объявляет — const FString OwnerName = AttributeOwner ? AttributeOwner->GetName() : TEXT("NONE");
297         Вызывает ABILITY_LOG(Warning, TEXT("FGameplayAttribute::PostSerialize called on an invalid attribute with owner %s and name %s. (Asset: %s)"), *OwnerName, *AttributeName, *AssetName)
301 Если (Ar.IsSaving() && IsValid())
304   Вызывает Ar.MarkSearchableName(FGameplayAttribute::StaticStruct(), FName(FString::Printf(TEXT("%s.%s"), *GetUProperty()->GetOwnerVariant().GetName(), *GetUProperty()->GetName())))
```

<a id="sym-614171"></a>

## FGameplayAttribute::GetAllAttributeProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 309 · function

```
void FGameplayAttribute::GetAllAttributeProperties(TArray<FProperty * > & OutProperties,FString FilterMetaStr,bool UseEditorOnlyData)
```

AST с фрагментами · строки 309–385

```
312 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
314   Объявляет — UClass *Class = *ClassIt;
315   Если (Class->IsChildOf(UAttributeSet::StaticClass()) #if WITH_EDITORONLY_DATA // ClassGeneratedBy TODO: This is wrong in cooked builds && !Class->ClassGeneratedBy #endif )
322     Если (UseEditorOnlyData)
324       Ветка препроцессора — #if WITH_EDITOR
326         Если (Class->HasMetaData(TEXT("HideInDetailsView")))
328           Переходит к следующей итерации — continue;
333     Если (Class == UAbilitySystemTestAttributeSet::StaticClass())
335       Переходит к следующей итерации — continue;
339     Цикл — for (TFieldIterator<FProperty> PropertyIt(Class, EFieldIteratorFlags::ExcludeSuper); PropertyIt; ++PropertyIt)
341       Объявляет — FProperty* Property = *PropertyIt;
343       Если (UseEditorOnlyData)
345         Ветка препроцессора — #if WITH_EDITOR
346           Если (!FilterMetaStr.IsEmpty() && Property->HasMetaData(*FilterMetaStr))
348             Переходит к следующей итерации — continue;
352           Если (Property->HasMetaData(TEXT("HideInDetailsView")))
354             Переходит к следующей итерации — continue;
359       Вызывает OutProperties.Add(Property)
363   Ветка препроцессора — #if WITH_EDITOR
364     Если (UseEditorOnlyData)
367       Если (Class->IsChildOf(UAbilitySystemComponent::StaticClass()) && !Class->ClassGeneratedBy)
369         Цикл — for (TFieldIterator<FProperty> PropertyIt(Class, EFieldIteratorFlags::ExcludeSuper); PropertyIt; ++PropertyIt)
371           Объявляет — FProperty* Property = *PropertyIt;
375           Если (Property->HasMetaData(TEXT("SystemGameplayAttribute")) == false)
377             Переходит к следующей итерации — continue;
379           Вызывает OutProperties.Add(Property)
```

<a id="sym-614172"></a>

## UAttributeSet::UAttributeSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 387 · function

```
UAttributeSet::UAttributeSet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 387–391

```
388 Инициализирует — : Super(ObjectInitializer)
389 Пустое тело функции.
```

<a id="sym-614173"></a>

## UAttributeSet::IsNameStableForNetworking

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 393 · function

```
bool UAttributeSet::IsNameStableForNetworking() const
```

AST · строки 393–405

```
404 Возвращает bNetAddressable || Super::IsNameStableForNetworking()
```

<a id="sym-614174"></a>

## UAttributeSet::IsSupportedForNetworking

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 407 · function

```
bool UAttributeSet::IsSupportedForNetworking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 407–410

```
409 Возвращает true
```

<a id="sym-614175"></a>

## UAttributeSet::GetAttributesFromSetClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 412 · function

```
void UAttributeSet::GetAttributesFromSetClass(const TSubclassOf<UAttributeSet> & AttributeSetClass,TArray<FGameplayAttribute> & Attributes)
```

AST · строки 412–421

```
414 Цикл — for (TFieldIterator<FProperty> It(AttributeSetClass); It; ++It)
416   Если (FGameplayAttribute::IsSupportedProperty(*It))
418     Вызывает Attributes.Add(FGameplayAttribute(*It))
```

<a id="sym-614176"></a>

## UAttributeSet::SetNetAddressable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 423 · function

```
void UAttributeSet::SetNetAddressable()
```

Выполняет присваивание bNetAddressable из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 423–426

```
425 Записывает в bNetAddressable значение true
```

<a id="sym-614177"></a>

## UAttributeSet::RegisterReplicationFragments

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 428 · function

```
void UAttributeSet::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

AST · строки 428–434

```
430 Объявляет — using namespace UE::Net;
433 Вызывает FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-614178"></a>

## UAttributeSet::InitFromMetaDataTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 436 · function

```
void UAttributeSet::InitFromMetaDataTable(const UDataTable * DataTable)
```

AST · строки 436–474

```
438 Объявляет — static const FString Context = FString(TEXT("UAttribute::BindToMetaDataTable"));
440 Цикл — for( TFieldIterator<FProperty> It(GetClass(), EFieldIteratorFlags::IncludeSuper) ; It ; ++It )
442   Объявляет — FProperty* Property = *It;
446   Если (FGameplayAttribute::IsSupportedProperty(Property))
448     Объявляет — FString RowNameStr = FString::Printf(TEXT("%s.%s"), *Property->GetOwnerVariant().GetName(), *Property->GetName());
449     Если (FAttributeMetaData* MetaData = DataTable->FindRow<FAttributeMetaData>(FName(*RowNameStr), Context, false))
451       Объявляет — FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property);
452       Если (NumericProperty)
455         Вызывает check(NumericProperty->IsFloatingPoint())
456         Объявляет — void* Data = NumericProperty->ContainerPtrToValuePtr<void>(this);
457         Вызывает NumericProperty->SetFloatingPointPropertyValue(Data, MetaData->BaseValue)
459       Иначе
459         Если (FGameplayAttribute::IsGameplayAttributeDataProperty(Property))
461           Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
462           Вызывает check(StructProperty)
463           Объявляет — FGameplayAttributeData* DataPtr = StructProperty->ContainerPtrToValuePtr<FGameplayAttributeData>(this);
464           Вызывает check(DataPtr)
465           Вызывает DataPtr->SetBaseValue(MetaData->BaseValue)
466           Вызывает DataPtr->SetCurrentValue(MetaData->BaseValue)
473 Вызывает PrintDebug()
```

<a id="sym-614179"></a>

## UAttributeSet::GetOwningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 476 · function

```
AActor * UAttributeSet::GetOwningActor() const
```

AST · строки 476–479

```
478 Возвращает CastChecked<AActor>(GetOuter())
```

<a id="sym-614180"></a>

## UAttributeSet::GetOwningAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 481 · function

```
UAbilitySystemComponent * UAttributeSet::GetOwningAbilitySystemComponent() const
```

AST · строки 481–484

```
483 Возвращает UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(GetOwningActor())
```

<a id="sym-614181"></a>

## UAttributeSet::GetOwningAbilitySystemComponentChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 486 · function

```
UAbilitySystemComponent * UAttributeSet::GetOwningAbilitySystemComponentChecked() const
```

AST · строки 486–491

```
488 Объявляет — UAbilitySystemComponent* Result = GetOwningAbilitySystemComponent();
489 Вызывает check(Result)
490 Возвращает Result
```

<a id="sym-614182"></a>

## UAttributeSet::GetActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 493 · function

```
FGameplayAbilityActorInfo * UAttributeSet::GetActorInfo() const
```

AST · строки 493–502

```
495 Объявляет — UAbilitySystemComponent* ASC = GetOwningAbilitySystemComponent();
496 Если (ASC)
498   Возвращает ASC->AbilityActorInfo.Get()
501 Возвращает nullptr
```

<a id="sym-614183"></a>

## UAttributeSet::PrintDebug

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 504 · function

```
void UAttributeSet::PrintDebug()
```

AST · строки 504–507

```
505 Пустое тело функции.
```

<a id="sym-614184"></a>

## UAttributeSet::PreNetReceive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 509 · function

```
void UAttributeSet::PreNetReceive()
```

Передаёт управление FScopedAggregatorOnDirtyBatch::BeginNetReceiveLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 509–513

```
512 Вызывает FScopedAggregatorOnDirtyBatch::BeginNetReceiveLock()
```

<a id="sym-614185"></a>

## UAttributeSet::PostNetReceive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 515 · function

```
void UAttributeSet::PostNetReceive()
```

Передаёт управление FScopedAggregatorOnDirtyBatch::EndNetReceiveLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 515–520

```
519 Вызывает FScopedAggregatorOnDirtyBatch::EndNetReceiveLock()
```

<a id="sym-614186"></a>

## FAttributeMetaData::FAttributeMetaData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 522 · function

```
FAttributeMetaData::FAttributeMetaData()
```

AST · строки 522–529

```
523 Инициализирует — : BaseValue(0.0f) , MinValue(0.f) , MaxValue(1.f) , bCanStack(false)
527 Пустое тело функции.
```

<a id="sym-614187"></a>

## FGameplayAttribute::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 531 · function

```
bool FGameplayAttribute::operator ==(const FGameplayAttribute & Other) const
```

AST · строки 531–534

```
533 Возвращает ((Other.Attribute == Attribute))
```

<a id="sym-614188"></a>

## FGameplayAttribute::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 536 · function

```
bool FGameplayAttribute::operator !=(const FGameplayAttribute & Other) const
```

AST · строки 536–539

```
538 Возвращает ((Other.Attribute != Attribute))
```

<a id="sym-614189"></a>

## FindBestAttributeClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 544 · function

```
TSubclassOf<UAttributeSet> FindBestAttributeClass(TArray<TSubclassOf<UAttributeSet>> & ClassList,FString PartialName)
```

AST · строки 544–555

```
546 Перебор — for (auto Class : ClassList)
548   Если (Class->GetName().Contains(PartialName))
550     Возвращает Class
554 Возвращает nullptr
```

<a id="sym-614190"></a>

## FAttributeSetInitterDiscreteLevels::PreloadAttributeSetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 565 · function

```
void FAttributeSetInitterDiscreteLevels::PreloadAttributeSetData(const TArray<UCurveTable * > & CurveData)
```

AST · строки 565–672

```
567 Если (!ensure(CurveData.Num() > 0))
569   Завершает вызов без значения
576 Объявляет — TArray<TSubclassOf<UAttributeSet> > ClassList;
577 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
579   Объявляет — UClass* TestClass = *ClassIt;
580   Если (TestClass->IsChildOf(UAttributeSet::StaticClass()))
582     Вызывает ClassList.Add(TestClass)
589 Перебор — for (const UCurveTable* CurTable : CurveData)
591   Перебор — for (const TPair<FName, FRealCurve*>& CurveRow : CurTable->GetRowMap())
593     Объявляет — FString RowName = CurveRow.Key.ToString();
594     Объявляет — FString ClassName;
595     Объявляет — FString SetName;
596     Объявляет — FString AttributeName;
597     Объявляет — FString Temp;
599     Вызывает RowName.Split(TEXT("."), &ClassName, &Temp)
600     Вызывает Temp.Split(TEXT("."), &SetName, &AttributeName)
602     Если (!ensure(!ClassName.IsEmpty() && !SetName.IsEmpty() && !AttributeName.IsEmpty()))
604       Вызывает ABILITY_LOG(Verbose, TEXT("FAttributeSetInitterDiscreteLevels::PreloadAttributeSetData Unable to parse row %s in %s"), *RowName, *CurTable->GetName())
605       Переходит к следующей итерации — continue;
610     Объявляет — TSubclassOf<UAttributeSet> Set = FindBestAttributeClass(ClassList, SetName);
611     Если (!Set)
614       Вызывает ABILITY_LOG(Verbose, TEXT("FAttributeSetInitterDiscreteLevels::PreloadAttributeSetData Unable to match AttributeSet from %s (row: %s)"), *SetName, *RowName)
615       Переходит к следующей итерации — continue;
619     Объявляет — FProperty* Property = FindFProperty<FProperty>(*Set, *AttributeName);
620     Если (!Property)
622       Вызывает ABILITY_LOG(Verbose, TEXT("FAttributeSetInitterDiscreteLevels::PreloadAttributeSetData Unable to match Attribute from %s (row: %s): Property not found"), *AttributeName, *RowName)
623       Переходит к следующей итерации — continue;
625     Иначе
625       Если (!FGameplayAttribute::IsSupportedProperty(Property))
627         Вызывает ABILITY_LOG(Verbose, TEXT("FAttributeSetInitterDiscreteLevels::PreloadAttributeSetData Unable to match Attribute from %s (row: %s): Property type '%s' incompatible. Must be FGameplayAttributeData or a floating point type."), *AttributeName, *RowName, *Property->GetClass()->GetName())
628         Переходит к следующей итерации — continue;
631     Объявляет — FRealCurve* Curve = CurveRow.Value;
632     Объявляет — FName ClassFName = FName(*ClassName);
633     Объявляет — FAttributeSetDefaultsCollection& DefaultCollection = Defaults.FindOrAdd(ClassFName);
635     Объявляет — float FirstLevelFloat = 0.f;
636     Объявляет — float LastLevelFloat = 0.f;
637     Вызывает Curve->GetTimeRange(FirstLevelFloat, LastLevelFloat)
639     Объявляет — int32 FirstLevel = FMath::RoundToInt32(FirstLevelFloat);
640     Объявляет — int32 LastLevel = FMath::RoundToInt32(LastLevelFloat);
643     Если (FirstLevel != 1)
645       Вызывает ABILITY_LOG(Warning, TEXT("FAttributeSetInitterDiscreteLevels::PreloadAttributeSetData First level should be 1"))
646       Переходит к следующей итерации — continue;
649     Вызывает DefaultCollection.LevelData.SetNum(FMath::Max(LastLevel, DefaultCollection.LevelData.Num()))
651     Цикл — for (int32 Level = 1; Level <= LastLevel; ++Level)
653       Объявляет — float Value = Curve->Eval(float(Level));
655       Объявляет — FAttributeSetDefaults& SetDefaults = DefaultCollection.LevelData[Level-1];
657       Объявляет — FAttributeDefaultValueList* DefaultDataList = SetDefaults.DataMap.Find(Set);
658       Если (DefaultDataList == nullptr)
660         Вызывает ABILITY_LOG(Verbose, TEXT("Initializing new default set for %s[%d]. PropertySize: %d.. DefaultSize: %d"), *Set->GetName(), Level, Set->GetPropertiesSize(), UAttributeSet::StaticClass()->GetPropertiesSize())
662         Записывает в DefaultDataList значение &SetDefaults.DataMap.Add(Set)
667       Вызывает check(DefaultDataList)
668       Вызывает DefaultDataList->AddPair(Property, Value)
```

<a id="sym-614191"></a>

## FAttributeSetInitterDiscreteLevels::InitAttributeSetDefaults

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 674 · function

```
void FAttributeSetInitterDiscreteLevels::InitAttributeSetDefaults(UAbilitySystemComponent * AbilitySystemComponent,FName GroupName,int32 Level,bool bInitialInit) const
```

AST · строки 674–724

```
676 Вызывает SCOPE_CYCLE_COUNTER(STAT_InitAttributeSetDefaults)
677 Вызывает check(AbilitySystemComponent != nullptr)
679 Объявляет — const FAttributeSetDefaultsCollection* Collection = Defaults.Find(GroupName);
680 Если (!Collection)
682   Вызывает ABILITY_LOG(Warning, TEXT("Unable to find DefaultAttributeSet Group %s. Falling back to Defaults"), *GroupName.ToString())
683   Записывает в Collection значение Defaults.Find(FName(TEXT("Default")))
684   Если (!Collection)
686     Вызывает ABILITY_LOG(Error, TEXT("FAttributeSetInitterDiscreteLevels::InitAttributeSetDefaults Default DefaultAttributeSet not found! Skipping Initialization"))
687     Завершает вызов без значения
691 Если (!Collection->LevelData.IsValidIndex(Level - 1))
694   Вызывает ABILITY_LOG(Warning, TEXT("Attribute defaults for Level %d are not defined! Skipping"), Level)
695   Завершает вызов без значения
698 Объявляет — const FAttributeSetDefaults& SetDefaults = Collection->LevelData[Level - 1];
699 Перебор — for (const UAttributeSet* Set : AbilitySystemComponent->GetSpawnedAttributes())
701   Если (!Set)
703     Переходит к следующей итерации — continue;
705   Объявляет — const FAttributeDefaultValueList* DefaultDataList = SetDefaults.DataMap.Find(Set->GetClass());
706   Если (DefaultDataList)
708     Вызывает ABILITY_LOG(Log, TEXT("Initializing Set %s"), *Set->GetName())
710     Перебор — for (auto& DataPair : DefaultDataList->List)
712       Вызывает check(DataPair.Property)
714       Если (Set->ShouldInitProperty(bInitialInit, DataPair.Property))
716         Объявляет — FGameplayAttribute AttributeToModify(DataPair.Property);
717         Вызывает AbilitySystemComponent->SetNumericAttributeBase(AttributeToModify, DataPair.Value)
723 Вызывает AbilitySystemComponent->ForceReplication()
```

<a id="sym-614192"></a>

## FAttributeSetInitterDiscreteLevels::ApplyAttributeDefault

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 726 · function

```
void FAttributeSetInitterDiscreteLevels::ApplyAttributeDefault(UAbilitySystemComponent * AbilitySystemComponent,FGameplayAttribute & InAttribute,FName GroupName,int32 Level) const
```

AST · строки 726–776

```
728 Вызывает SCOPE_CYCLE_COUNTER(STAT_InitAttributeSetDefaults)
730 Объявляет — const FAttributeSetDefaultsCollection* Collection = Defaults.Find(GroupName);
731 Если (!Collection)
733   Вызывает ABILITY_LOG(Warning, TEXT("Unable to find DefaultAttributeSet Group %s. Falling back to Defaults"), *GroupName.ToString())
734   Записывает в Collection значение Defaults.Find(FName(TEXT("Default")))
735   Если (!Collection)
737     Вызывает ABILITY_LOG(Error, TEXT("FAttributeSetInitterDiscreteLevels::InitAttributeSetDefaults Default DefaultAttributeSet not found! Skipping Initialization"))
738     Завершает вызов без значения
742 Если (!Collection->LevelData.IsValidIndex(Level - 1))
745   Вызывает ABILITY_LOG(Warning, TEXT("Attribute defaults for Level %d are not defined! Skipping"), Level)
746   Завершает вызов без значения
749 Объявляет — const FAttributeSetDefaults& SetDefaults = Collection->LevelData[Level - 1];
750 Перебор — for (const UAttributeSet* Set : AbilitySystemComponent->GetSpawnedAttributes())
752   Если (!Set)
754     Переходит к следующей итерации — continue;
757   Объявляет — const FAttributeDefaultValueList* DefaultDataList = SetDefaults.DataMap.Find(Set->GetClass());
758   Если (DefaultDataList)
760     Вызывает ABILITY_LOG(Log, TEXT("Initializing Set %s"), *Set->GetName())
762     Перебор — for (auto& DataPair : DefaultDataList->List)
764       Вызывает check(DataPair.Property)
766       Если (DataPair.Property == InAttribute.GetUProperty())
768         Объявляет — FGameplayAttribute AttributeToModify(DataPair.Property);
769         Вызывает AbilitySystemComponent->SetNumericAttributeBase(AttributeToModify, DataPair.Value)
775 Вызывает AbilitySystemComponent->ForceReplication()
```

<a id="sym-614193"></a>

## FAttributeSetInitterDiscreteLevels::GetAttributeSetValues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AttributeSet.cpp, строка 778 · function

```
TArray<float> FAttributeSetInitterDiscreteLevels::GetAttributeSetValues(UClass * AttributeSetClass,FProperty * AttributeProperty,FName GroupName) const
```

AST · строки 778–804

```
780 Объявляет — TArray<float> AttributeSetValues;
781 Объявляет — const FAttributeSetDefaultsCollection* Collection = Defaults.Find(GroupName);
782 Если (!Collection)
784   Вызывает ABILITY_LOG(Error, TEXT("FAttributeSetInitterDiscreteLevels::InitAttributeSetDefaults Default DefaultAttributeSet not found! Skipping Initialization"))
785   Возвращает TArray<float>()
788 Перебор — for (const FAttributeSetDefaults& SetDefaults : Collection->LevelData)
790   Объявляет — const FAttributeDefaultValueList* DefaultDataList = SetDefaults.DataMap.Find(AttributeSetClass);
791   Если (DefaultDataList)
793     Перебор — for (auto& DataPair : DefaultDataList->List)
795       Вызывает check(DataPair.Property)
796       Если (DataPair.Property == AttributeProperty)
798         Вызывает AttributeSetValues.Add(DataPair.Value)
803 Возвращает AttributeSetValues
```

<a id="sym-614194"></a>

## UGameplayAbilitiesDeveloperSettings::CanEditChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilitiesDeveloperSettings.cpp, строка 8 · function

```
bool UGameplayAbilitiesDeveloperSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 8–24

```
10 Объявляет — bool bCanEdit = Super::CanEditChange(InProperty);
11 Если (InProperty->GetName() == GET_MEMBER_NAME_CHECKED(ThisClass, GlobalGameplayCueManagerClass))
13   Записывает в bCanEdit значение GlobalGameplayCueManagerName.IsNull()
15 Если (InProperty->GetName() == GET_MEMBER_NAME_CHECKED(ThisClass, DefaultGameplayModEvaluationChannel))
17   Записывает в bCanEdit значение bAllowGameplayModEvaluationChannels
19 Если (InProperty->GetName() == GET_MEMBER_NAME_CHECKED(ThisClass, GameplayModEvaluationChannelAliases))
21   Записывает в bCanEdit значение bAllowGameplayModEvaluationChannels
23 Возвращает bCanEdit
```

<a id="sym-614195"></a>

## FGameplayAbilitiesModule::StartupModule

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilitiesModule.cpp, строка 20 · prototype

```
void FGameplayAbilitiesModule::StartupModule()
```

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-614196"></a>

## FGameplayAbilitiesModule::ShutdownModule

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilitiesModule.cpp, строка 21 · prototype

```
void FGameplayAbilitiesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0615.md#sym-614201)

<a id="sym-614197"></a>

## FGameplayAbilitiesModule::GetAbilitySystemGlobals

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilitiesModule.cpp, строка 24 · function

```
UAbilitySystemGlobals * FGameplayAbilitiesModule::GetAbilitySystemGlobals()
```

AST · строки 24–44

```
27 Если (!AbilitySystemGlobals)
29   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_IGameplayAbilitiesModule_GetAbilitySystemGlobals_LoadModule)
30   Объявляет — const UGameplayAbilitiesDeveloperSettings* Settings = GetDefault<UGameplayAbilitiesDeveloperSettings>();
31   Объявляет — FSoftClassPath AbilitySystemClassName = Settings->AbilitySystemGlobalsClassName;
33   Объявляет — UClass* SingletonClass = AbilitySystemClassName.TryLoadClass<UObject>();
34   Вызывает checkf(SingletonClass != nullptr, TEXT("Ability config value AbilitySystemGlobalsClassName is not a valid class name."))
36   Записывает в AbilitySystemGlobals значение NewObject<UAbilitySystemGlobals>(GetTransientPackage(), SingletonClass, NAME_None)
37   Вызывает AbilitySystemGlobals->AddToRoot()
38   Вызывает AbilitySystemGlobals->InitGlobalData()
39   Вызывает AbilitySystemGlobalsReadyCallback.Broadcast()
42 Вызывает check(AbilitySystemGlobals)
43 Возвращает AbilitySystemGlobals
```

<a id="sym-614198"></a>

## FGameplayAbilitiesModule::IsAbilitySystemGlobalsAvailable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilitiesModule.cpp, строка 46 · function

```
bool FGameplayAbilitiesModule::IsAbilitySystemGlobalsAvailable()
```

Результат определяет оператор != для левого операнда AbilitySystemGlobals и правого операнда nullptr.

AST · строки 46–49

```
48 Возвращает AbilitySystemGlobals != nullptr
```

<a id="sym-614199"></a>

## FGameplayAbilitiesModule::CallOrRegister_OnAbilitySystemGlobalsReady

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilitiesModule.cpp, строка 51 · function

```
void FGameplayAbilitiesModule::CallOrRegister_OnAbilitySystemGlobalsReady(FSimpleMulticastDelegate::FDelegate Delegate)
```

AST · строки 51–61

```
53 Если (AbilitySystemGlobals)
55   Вызывает Delegate.Execute()
57 Иначе
59   Вызывает AbilitySystemGlobalsReadyCallback.Add(Delegate)
```

<a id="sym-614200"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilitiesModule.cpp, строка 68 · function

```
IMPLEMENT_MODULE(FGameplayAbilitiesModule,GameplayAbilities)
```

Границы Ctags · строки 68–85

```
73 Записывает в AbilitySystemGlobals значение nullptr
75 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
76   Объявляет — IGameplayDebugger& GameplayDebuggerModule = IGameplayDebugger::Get();
77   Вызывает GameplayDebuggerModule.RegisterCategory("Abilities", IGameplayDebugger::FOnGetCategory::CreateStatic(&FGameplayDebuggerCategory_Abilities::MakeInstance))
78   Вызывает GameplayDebuggerModule.NotifyCategoriesChanged()
81 Если (!IsRunningDedicatedServer())
83   Вызывает AHUD::OnShowDebugInfo.AddStatic(&UAbilitySystemComponent::OnShowDebugInfo)
```

<a id="sym-614201"></a>

## FGameplayAbilitiesModule::ShutdownModule

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilitiesModule.cpp, строка 87 · function

```
void FGameplayAbilitiesModule::ShutdownModule()
```

AST · строки 87–102

```
92 Записывает в AbilitySystemGlobals значение NULL
94 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
95   Если (IGameplayDebugger::IsAvailable())
97     Объявляет — IGameplayDebugger& GameplayDebuggerModule = IGameplayDebugger::Get();
98     Вызывает GameplayDebuggerModule.UnregisterCategory("Abilities")
99     Вызывает GameplayDebuggerModule.NotifyCategoriesChanged()
```

<a id="sym-614202"></a>

## UGameplayAbilityBlueprint::UGameplayAbilityBlueprint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityBlueprint.cpp, строка 10 · function

```
UGameplayAbilityBlueprint::UGameplayAbilityBlueprint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-614203"></a>

## UGameplayAbilityBlueprint::FindRootGameplayAbilityBlueprint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityBlueprint.cpp, строка 18 · function

```
UGameplayAbilityBlueprint * UGameplayAbilityBlueprint::FindRootGameplayAbilityBlueprint(UGameplayAbilityBlueprint * DerivedBlueprint)
```

AST · строки 18–32

```
20 Объявляет — UGameplayAbilityBlueprint* ParentBP = NULL;
23 Цикл — for (UClass* ParentClass = DerivedBlueprint->ParentClass; ParentClass != UObject::StaticClass(); ParentClass = ParentClass->GetSuperClass())
25   Если (UGameplayAbilityBlueprint* TestBP = Cast<UGameplayAbilityBlueprint>(ParentClass->ClassGeneratedBy))
27     Записывает в ParentBP значение TestBP
31 Возвращает ParentBP
```

<a id="sym-614204"></a>

## FGameplayAbilityRepAnimMontage::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityRepAnimMontage.cpp, строка 9 · function

```
bool FGameplayAbilityRepAnimMontage::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 9–101

```
11 Вызывает Ar.UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
13 Объявляет — uint8 bIsMontage = 1;
14 Если (Ar.EngineNetVer() >= FEngineNetworkCustomVersion::DynamicMontageSerialization)
16   Если (Ar.IsSaving())
18     Записывает в bIsMontage значение Animation && Animation->IsA<UAnimMontage>()
20   Вызывает Ar.SerializeBits(&bIsMontage, 1)
23 Объявляет — uint8 RepPosition = bRepPosition;
24 Вызывает Ar.SerializeBits(&RepPosition, 1)
25 Если (RepPosition)
27   Записывает в bRepPosition значение true
31   Записывает в SectionIdToPlay значение 0
32   Записывает в SkipPositionCorrection значение false
38   Операция — Ar << Position
40 Иначе
42   Записывает в bRepPosition значение false
46   Записывает в SkipPositionCorrection значение true
47   Записывает в Position значение 0.0f
48   Вызывает Ar.SerializeBits(&SectionIdToPlay, 7)
51 Объявляет — uint8 bIsStopped = IsStopped;
52 Вызывает Ar.SerializeBits(&bIsStopped, 1)
53 Записывает в IsStopped значение bIsStopped & 1
55 Если (Ar.EngineNetVer() < FEngineNetworkCustomVersion::MontagePlayInstIdSerialization)
57   Объявляет — uint8 bForcePlayBit = 0;
58   Вызывает Ar.SerializeBits(&bForcePlayBit, 1)
60   Если (Ar.IsLoading())
63     Записывает в PlayInstanceId значение (bForcePlayBit ? 1 : 0)
67 Объявляет — uint8 bSkipPositionCorrection = SkipPositionCorrection;
68 Вызывает Ar.SerializeBits(&bSkipPositionCorrection, 1)
69 Записывает в SkipPositionCorrection значение bSkipPositionCorrection & 1
71 Объявляет — uint8 SkipPlayRate = bSkipPlayRate;
72 Вызывает Ar.SerializeBits(&SkipPlayRate, 1)
73 Записывает в bSkipPlayRate значение SkipPlayRate & 1
75 Операция — Ar << Animation
76 Операция — Ar << PlayRate
77 Операция — Ar << BlendTime
78 Операция — Ar << NextSectionID
80 Если (Ar.EngineNetVer() >= FEngineNetworkCustomVersion::MontagePlayInstIdSerialization)
82   Операция — Ar << PlayInstanceId
85 Вызывает PredictionKey.NetSerialize(Ar, Map, bOutSuccess)
87 Если (!bIsMontage)
89   Вызывает ensure(Ar.EngineNetVer() >= FEngineNetworkCustomVersion::DynamicMontageSerialization)
90   Операция — Ar << BlendOutTime
91   Операция — Ar << SlotName
94 Если (Ar.EngineNetVer() >= FEngineNetworkCustomVersion::MontagePlayCountSerialization)
96   Операция — Ar << PlayCount
99 Записывает в bOutSuccess значение true
100 Возвращает true
```

<a id="sym-614205"></a>

## FGameplayAbilityRepAnimMontage::SetRepAnimPositionMethod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityRepAnimMontage.cpp, строка 103 · function

```
void FGameplayAbilityRepAnimMontage::SetRepAnimPositionMethod(ERepAnimPositionMethod InMethod)
```

AST · строки 103–114

```
105 Выбор ветви — switch (InMethod)
107   Ветка ERepAnimPositionMethod::Position
108     Записывает в bRepPosition значение true
109     Выходит из ближайшего цикла или switch — break;
110   Ветка ERepAnimPositionMethod::CurrentSectionId
111     Записывает в bRepPosition значение false
112     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-614206"></a>

## FGameplayAbilityRepAnimMontage::GetAnimMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityRepAnimMontage.cpp, строка 116 · function

```
UAnimMontage * FGameplayAbilityRepAnimMontage::GetAnimMontage() const
```

AST · строки 116–119

```
118 Возвращает Cast<UAnimMontage>(Animation)
```

<a id="sym-614207"></a>

## FGameplayAbilitySpecHandle::GenerateNewHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilitySpecHandle.cpp, строка 9 · function

```
void FGameplayAbilitySpecHandle::GenerateNewHandle()
```

AST · строки 9–14

```
12 Объявляет — static int32 GHandle = 1;
13 Записывает в Handle значение GHandle++
```

<a id="sym-614208"></a>

## FGameplayAbilityTargetData::ApplyGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTargetTypes.cpp, строка 23 · function

```
TArray<FActiveGameplayEffectHandle> FGameplayAbilityTargetData::ApplyGameplayEffect(const UGameplayEffect * GameplayEffect,const FGameplayEffectContextHandle & InEffectContext,float Level,FPredictionKey PredictionKey)
```

AST · строки 23–29

```
26 Объявляет — FGameplayEffectSpec TempSpecToApply(GameplayEffect, InEffectContext, Level);
28 Возвращает ApplyGameplayEffectSpec(TempSpecToApply, PredictionKey)
```

<a id="sym-614209"></a>

## FGameplayAbilityTargetData::ApplyGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTargetTypes.cpp, строка 31 · function

```
TArray<FActiveGameplayEffectHandle> FGameplayAbilityTargetData::ApplyGameplayEffectSpec(FGameplayEffectSpec & InSpec,FPredictionKey PredictionKey)
```

AST · строки 31–66

```
33 Объявляет — TArray<FActiveGameplayEffectHandle> AppliedHandles;
35 Если (!ensure(InSpec.GetContext().IsValid() && InSpec.GetContext().GetInstigatorAbilitySystemComponent()))
37   Возвращает AppliedHandles
40 Объявляет — TArray<TWeakObjectPtr<AActor> > Actors = GetActors();
42 Вызывает AppliedHandles.Reserve(Actors.Num())
44 Перебор — for (TWeakObjectPtr<AActor>& TargetActor : Actors)
46   Объявляет — UAbilitySystemComponent* TargetComponent = UAbilitySystemBlueprintLibrary::GetAbilitySystemComponent(TargetActor.Get());
48   Если (TargetComponent)
51     Объявляет — FGameplayEffectContextHandle EffectContext = InSpec.GetContext().Duplicate();
52     Объявляет — FGameplayEffectSpec SpecToApply(InSpec, EffectContext);
53     Если (UE::AbilitySystem::Private::CVarRecalcuateTargetDataSourceOnApply > 0)
56       Вызывает SpecToApply.SetContext(EffectContext)
59     Вызывает AddTargetDataToContext(EffectContext, false)
61     Вызывает AppliedHandles.Add(EffectContext.GetInstigatorAbilitySystemComponent()->ApplyGameplayEffectSpecToTarget(SpecToApply, TargetComponent, PredictionKey))
65 Возвращает AppliedHandles
```

<a id="sym-614210"></a>

## FGameplayAbilityTargetData::AddTargetDataToContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTargetTypes.cpp, строка 68 · function

```
void FGameplayAbilityTargetData::AddTargetDataToContext(FGameplayEffectContextHandle & Context,bool bIncludeActorArray) const
```

AST · строки 68–88

```
70 Если (bIncludeActorArray)
72   Объявляет — const TArray<TWeakObjectPtr<AActor>> WeakArray = GetActors();
73   Если (WeakArray.Num() > 0)
75     Вызывает Context.AddActors(WeakArray)
79 Если (HasHitResult() && !Context.GetHitResult())
81   Вызывает Context.AddHitResult(*GetHitResult())
84 Если (HasOrigin())
86   Вызывает Context.AddOrigin(GetOrigin().GetLocation())
```

<a id="sym-614211"></a>

## FGameplayAbilityTargetData::ToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTargetTypes.cpp, строка 90 · function

```
FString FGameplayAbilityTargetData::ToString() const
```

Возвращает результат TEXT с аргументами "BASE CLASS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает TEXT("BASE CLASS")
```

<a id="sym-614212"></a>

## FGameplayAbilityTargetingLocationInfo::GetTargetingTransform

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTargetTypes.cpp, строка 95 · function

```
FTransform FGameplayAbilityTargetingLocationInfo::GetTargetingTransform() const
```

AST · строки 95–122

```
98 Выбор ветви — switch (LocationType)
100   Ветка EGameplayAbilityTargetingLocationType::ActorTransform
101     Если (SourceActor)
103       Возвращает SourceActor->GetTransform()
105     Выходит из ближайшего цикла или switch — break;
106   Ветка EGameplayAbilityTargetingLocationType::SocketTransform
107     Если (SourceComponent)
110       Возвращает SourceComponent->GetSocketTransform(SourceSocketName)
112     Выходит из ближайшего цикла или switch — break;
113   Ветка EGameplayAbilityTargetingLocationType::LiteralTransform
114     Возвращает LiteralTransform
115   Ветка default
116     Вызывает check(false)
117     Выходит из ближайшего цикла или switch — break;
121 Возвращает FTransform::Identity
```

<a id="sym-614213"></a>

## FGameplayAbilityTargetingLocationInfo::MakeTargetDataHandleFromHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTargetTypes.cpp, строка 124 · function

```
FGameplayAbilityTargetDataHandle FGameplayAbilityTargetingLocationInfo::MakeTargetDataHandleFromHitResult(TWeakObjectPtr<UGameplayAbility> Ability,const FHitResult & HitResult) const
```

AST · строки 124–129

```
126 Объявляет — TArray<FHitResult> HitResults;
127 Вызывает HitResults.Add(HitResult)
128 Возвращает MakeTargetDataHandleFromHitResults(Ability, HitResults)
```

<a id="sym-614214"></a>

## FGameplayAbilityTargetingLocationInfo::MakeTargetDataHandleFromHitResults

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTargetTypes.cpp, строка 131 · function

```
FGameplayAbilityTargetDataHandle FGameplayAbilityTargetingLocationInfo::MakeTargetDataHandleFromHitResults(TWeakObjectPtr<UGameplayAbility> Ability,const TArray<FHitResult> & HitResults) const
```

AST · строки 131–144

```
133 Объявляет — FGameplayAbilityTargetDataHandle ReturnDataHandle;
135 Цикл — for (int32 i = 0; i < HitResults.Num(); i++)
138   Объявляет — FGameplayAbilityTargetData_SingleTargetHit* ReturnData = new FGameplayAbilityTargetData_SingleTargetHit();
139   Записывает в ReturnData->HitResult значение HitResults[i]
140   Вызывает ReturnDataHandle.Add(ReturnData)
143 Возвращает ReturnDataHandle
```

<a id="sym-614215"></a>

## FGameplayAbilityTargetingLocationInfo::MakeTargetDataHandleFromActors

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTargetTypes.cpp, строка 146 · function

```
FGameplayAbilityTargetDataHandle FGameplayAbilityTargetingLocationInfo::MakeTargetDataHandleFromActors(const TArray<TWeakObjectPtr<AActor>> & TargetActors,bool OneActorPerHandle) const
```

AST · строки 146–178

```
149 Объявляет — FGameplayAbilityTargetData_ActorArray* ReturnData = new FGameplayAbilityTargetData_ActorArray();
150 Объявляет — FGameplayAbilityTargetDataHandle ReturnDataHandle = FGameplayAbilityTargetDataHandle(ReturnData);
151 Записывает в ReturnData->SourceLocation значение *this
152 Если (OneActorPerHandle)
154   Если (TargetActors.Num() > 0)
156     Если (AActor* TargetActor = TargetActors[0].Get())
158       Вызывает ReturnData->TargetActorArray.Add(TargetActor)
161     Цикл — for (int32 i = 1; i < TargetActors.Num(); ++i)
163       Если (AActor* TargetActor = TargetActors[i].Get())
165         Объявляет — FGameplayAbilityTargetData_ActorArray* CurrentData = new FGameplayAbilityTargetData_ActorArray();
166         Записывает в CurrentData->SourceLocation значение *this
167         Вызывает CurrentData->TargetActorArray.Add(TargetActor)
168         Вызывает ReturnDataHandle.Add(CurrentData)
173 Иначе
175   Записывает в ReturnData->TargetActorArray значение TargetActors
177 Возвращает ReturnDataHandle
```

<a id="sym-614216"></a>

## FGameplayAbilityTargetDataDeleter::operator ()

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTargetTypes.cpp, строка 186 · function

```
void FGameplayAbilityTargetDataDeleter::operator ()(FGameplayAbilityTargetData * Object) const
```

AST · строки 186–193

```
188 Вызывает check(Object)
189 Объявляет — UScriptStruct* ScriptStruct = Object->GetScriptStruct();
190 Вызывает check(ScriptStruct)
191 Вызывает ScriptStruct->DestroyStruct(Object)
192 Вызывает FMemory::Free(Object)
```

<a id="sym-614217"></a>

## FGameplayAbilityTargetDataHandle::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTargetTypes.cpp, строка 195 · function

```
bool FGameplayAbilityTargetDataHandle::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 195–291

```
197 Операция — Ar << UniqueId
199 Объявляет — uint8 DataNum;
200 Если (Ar.IsSaving())
202   Вызывает UE_CLOGF(Data.Num() > MAX_uint8, LogAbilitySystem, Warning, "Too many TargetData sources (%d!) to net serialize. Clamping to %d", Data.Num(), MAX_uint8)
203   Записывает в DataNum значение FMath::Min<int32>( Data.Num(), MAX_uint8 )
205 Операция — Ar << DataNum
206 Если (Ar.IsLoading())
208   Вызывает Data.SetNum(DataNum)
209   Если (DataNum > 32)
211     Вызывает ABILITY_LOG(Warning, TEXT("FGameplayAbilityTargetDataHandle::NetSerialize received with large DataNum: %d"), DataNum)
215 Цикл — for (int32 i = 0; i < DataNum && !Ar.IsError(); ++i)
217   Объявляет — TCheckedObjPtr<UScriptStruct> ScriptStruct = Data[i].IsValid() ? Data[i]->GetScriptStruct() : NULL;
219   Ветка препроцессора — #if TARGETDATAHANDLE_SAFE_NET_SERIALIZE
220     Вызывает UAbilitySystemGlobals::Get().TargetDataStructCache.NetSerialize(Ar, ScriptStruct.Get())
221     Ветка препроцессора — #else
222       Операция — Ar << ScriptStruct
225   Если (ScriptStruct.IsValid())
227     Если (Ar.IsLoading())
232       Вызывает check(!Data[i].IsValid())
234       Объявляет — FGameplayAbilityTargetData * NewData = (FGameplayAbilityTargetData*)FMemory::Malloc(ScriptStruct->GetStructureSize());
235       Вызывает ScriptStruct->InitializeStruct(NewData)
237       Записывает в Data[i] значение TSharedPtr<FGameplayAbilityTargetData>(NewData, FGameplayAbilityTargetDataDeleter())
240     Объявляет — void* ContainerPtr = Data[i].Get();
242     Если (ScriptStruct->StructFlags & STRUCT_NetSerializeNative)
244       Вызывает ScriptStruct->GetCppStructOps()->NetSerialize(Ar, Map, bOutSuccess, Data[i].Get())
246     Иначе
252       Вызывает ABILITY_LOG(Fatal, TEXT("FGameplayAbilityTargetDataHandle::NetSerialize called on data struct %s without a native NetSerialize"), *ScriptStruct->GetName())
254       Цикл — for (TFieldIterator<FProperty> It(ScriptStruct.Get()); It; ++It)
256         Если (It->PropertyFlags & CPF_RepSkip)
258           Переходит к следующей итерации — continue;
261         Объявляет — void* PropertyData = It->ContainerPtrToValuePtr<void*>(ContainerPtr);
263         Вызывает It->NetSerializeItem(Ar, Map, PropertyData)
267   Иначе
267     Если (ScriptStruct.IsError())
269       Вызывает ABILITY_LOG(Error, TEXT("FGameplayAbilityTargetDataHandle::NetSerialize: Bad ScriptStruct serialized, can't recover."))
270       Вызывает Ar.SetError()
271       Выходит из ближайшего цикла или switch — break;
275 Если (Ar.IsError())
278   Цикл — for (int32 i=Data.Num()-1; i >= 0; --i)
280     Если (Data[i].IsValid() == false)
282       Вызывает Data.RemoveAt(i)
285   Записывает в bOutSuccess значение false
286   Возвращает false
289 Записывает в bOutSuccess значение true
290 Возвращает true
```

<a id="sym-614218"></a>

## FGameplayAbilityTargetingLocationInfo::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTargetTypes.cpp, строка 292 · function

```
bool FGameplayAbilityTargetingLocationInfo::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 292–315

```
294 Операция — Ar << LocationType
296 Выбор ветви — switch (LocationType)
298   Ветка EGameplayAbilityTargetingLocationType::ActorTransform
299     Операция — Ar << SourceActor
300     Выходит из ближайшего цикла или switch — break;
301   Ветка EGameplayAbilityTargetingLocationType::SocketTransform
302     Операция — Ar << SourceComponent
303     Операция — Ar << SourceSocketName
304     Выходит из ближайшего цикла или switch — break;
305   Ветка EGameplayAbilityTargetingLocationType::LiteralTransform
306     Операция — Ar << LiteralTransform
307     Выходит из ближайшего цикла или switch — break;
308   Ветка default
309     Вызывает check(false)
310     Выходит из ближайшего цикла или switch — break;
313 Записывает в bOutSuccess значение true
314 Возвращает true
```

<a id="sym-614219"></a>

## FGameplayAbilityTargetData_LocationInfo::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTargetTypes.cpp, строка 317 · function

```
bool FGameplayAbilityTargetData_LocationInfo::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 317–324

```
319 Вызывает SourceLocation.NetSerialize(Ar, Map, bOutSuccess)
320 Вызывает TargetLocation.NetSerialize(Ar, Map, bOutSuccess)
322 Записывает в bOutSuccess значение true
323 Возвращает true
```

<a id="sym-614220"></a>

## FGameplayAbilityTargetData_ActorArray::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTargetTypes.cpp, строка 326 · function

```
bool FGameplayAbilityTargetData_ActorArray::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 326–333

```
328 Вызывает SourceLocation.NetSerialize(Ar, Map, bOutSuccess)
329 Вызывает SafeNetSerializeTArray_Default<31>(Ar, TargetActorArray)
331 Записывает в bOutSuccess значение true
332 Возвращает true
```

<a id="sym-614221"></a>

## FGameplayAbilityTargetData_SingleTargetHit::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTargetTypes.cpp, строка 335 · function

```
bool FGameplayAbilityTargetData_SingleTargetHit::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 335–340

```
337 Вызывает HitResult.NetSerialize(Ar, Map, bOutSuccess)
339 Возвращает true
```

<a id="sym-614222"></a>

## FGameplayAbilityActorInfo::InitFromActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 23 · function

```
void FGameplayAbilityActorInfo::InitFromActor(AActor * InOwnerActor,AActor * InAvatarActor,UAbilitySystemComponent * InAbilitySystemComponent)
```

AST · строки 23–71

```
25 Вызывает check(InOwnerActor)
26 Вызывает check(InAbilitySystemComponent)
28 Записывает в OwnerActor значение InOwnerActor
29 Записывает в AvatarActor значение InAvatarActor
30 Записывает в AbilitySystemComponent значение InAbilitySystemComponent
31 Записывает в AffectedAnimInstanceTag значение InAbilitySystemComponent->AffectedAnimInstanceTag
33 Объявляет — APlayerController* OldPC = PlayerController.Get();
36 Объявляет — AActor *TestActor = InOwnerActor;
37 Цикл с условием — while (TestActor)
39   Если (APlayerController * CastPC = Cast<APlayerController>(TestActor))
41     Записывает в PlayerController значение CastPC
42     Выходит из ближайшего цикла или switch — break;
45   Если (APawn * Pawn = Cast<APawn>(TestActor))
47     Записывает в PlayerController значение Cast<APlayerController>(Pawn->GetController())
48     Выходит из ближайшего цикла или switch — break;
51   Записывает в TestActor значение TestActor->GetOwner()
55 Если (OldPC == nullptr && PlayerController.IsValid())
57   Вызывает InAbilitySystemComponent->OnPlayerControllerSet()
60 Если (AActor* const AvatarActorPtr = AvatarActor.Get())
63   Записывает в SkeletalMeshComponent значение AvatarActorPtr->FindComponentByClass<USkeletalMeshComponent>()
64   Записывает в MovementComponent значение AvatarActorPtr->FindComponentByClass<UMovementComponent>()
66 Иначе
68   Записывает в SkeletalMeshComponent значение nullptr
69   Записывает в MovementComponent значение nullptr
```

<a id="sym-614223"></a>

## FGameplayAbilityActorInfo::SetAvatarActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 73 · function

```
void FGameplayAbilityActorInfo::SetAvatarActor(AActor * InAvatarActor)
```

AST · строки 73–76

```
75 Вызывает InitFromActor(OwnerActor.Get(), InAvatarActor, AbilitySystemComponent.Get())
```

<a id="sym-614224"></a>

## FGameplayAbilityActorInfo::ClearActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 78 · function

```
void FGameplayAbilityActorInfo::ClearActorInfo()
```

AST · строки 78–85

```
80 Записывает в OwnerActor значение nullptr
81 Записывает в AvatarActor значение nullptr
82 Записывает в PlayerController значение nullptr
83 Записывает в SkeletalMeshComponent значение nullptr
84 Записывает в MovementComponent значение nullptr
```

<a id="sym-614225"></a>

## FGameplayAbilityActorInfo::GetAnimInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 87 · function

```
UAnimInstance * FGameplayAbilityActorInfo::GetAnimInstance() const
```

AST · строки 87–105

```
89 Объявляет — const USkeletalMeshComponent* SKMC = SkeletalMeshComponent.Get();
91 Если (SKMC)
93   Если (AffectedAnimInstanceTag != NAME_None)
95     Если (UAnimInstance* Instance = SKMC->GetAnimInstance())
97       Возвращает Instance->GetLinkedAnimGraphInstanceByTag(AffectedAnimInstanceTag)
101   Возвращает SKMC->GetAnimInstance()
104 Возвращает nullptr
```

<a id="sym-614226"></a>

## FGameplayAbilityActorInfo::IsLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 107 · function

```
bool FGameplayAbilityActorInfo::IsLocallyControlled() const
```

AST · строки 107–127

```
109 Если (const APlayerController* PC = PlayerController.Get())
111   Возвращает PC->IsLocalController()
113 Иначе
113   Если (const APawn* OwnerPawn = Cast<APawn>(OwnerActor))
115     Если (OwnerPawn->IsLocallyControlled())
117       Возвращает true
119     Иначе
119       Если (OwnerPawn->GetController())
122         Возвращает false
126 Возвращает IsNetAuthority()
```

<a id="sym-614227"></a>

## FGameplayAbilityActorInfo::IsLocallyControlledPlayer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 129 · function

```
bool FGameplayAbilityActorInfo::IsLocallyControlledPlayer() const
```

AST · строки 129–137

```
131 Если (const APlayerController* PC = PlayerController.Get())
133   Возвращает PC->IsLocalController()
136 Возвращает false
```

<a id="sym-614228"></a>

## FGameplayAbilityActorInfo::IsNetAuthority

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 139 · function

```
bool FGameplayAbilityActorInfo::IsNetAuthority() const
```

AST · строки 139–151

```
142 Объявляет — AActor* const OwnerActorPtr = OwnerActor.Get(/*bEvenIfPendingKill=*/ true);
143 Если (OwnerActorPtr)
145   Возвращает (OwnerActorPtr->GetLocalRole() == ROLE_Authority)
149 Вызывает ABILITY_LOG(Warning, TEXT("IsNetAuthority called when OwnerActor was invalid. Returning false. AbilitySystemComponent: %s"), *GetNameSafe(AbilitySystemComponent.Get()))
150 Возвращает false
```

<a id="sym-614229"></a>

## FGameplayAbilityActivationInfo::FGameplayAbilityActivationInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 153 · function

```
FGameplayAbilityActivationInfo::FGameplayAbilityActivationInfo(AActor * InActor)
```

AST · строки 153–159

```
154 Инициализирует — : bCanBeEndedByOtherInstance(false)
158 Записывает в ActivationMode значение ((InActor && InActor->GetLocalRole() == ROLE_Authority) ? EGameplayAbilityActivationMode::Authority : EGameplayAbilityActivationMode::NonAuthority)
```

<a id="sym-614230"></a>

## FGameplayAbilityActivationInfo::SetPredicting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 161 · function

```
void FGameplayAbilityActivationInfo::SetPredicting(FPredictionKey PredictionKey)
```

AST · строки 161–169

```
163 Записывает в ActivationMode значение EGameplayAbilityActivationMode::Predicting
164 Записывает в PredictionKeyWhenActivated значение PredictionKey
168 Записывает в bCanBeEndedByOtherInstance значение true
```

<a id="sym-614231"></a>

## FGameplayAbilityActivationInfo::ServerSetActivationPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 171 · function

```
void FGameplayAbilityActivationInfo::ServerSetActivationPredictionKey(FPredictionKey PredictionKey)
```

Выполняет присваивание PredictionKeyWhenActivated из PredictionKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–174

```
173 Записывает в PredictionKeyWhenActivated значение PredictionKey
```

<a id="sym-614232"></a>

## FGameplayAbilityActivationInfo::SetActivationConfirmed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 176 · function

```
void FGameplayAbilityActivationInfo::SetActivationConfirmed()
```

AST · строки 176–181

```
178 Записывает в ActivationMode значение EGameplayAbilityActivationMode::Confirmed
180 Записывает в bCanBeEndedByOtherInstance значение true
```

<a id="sym-614233"></a>

## FGameplayAbilityActivationInfo::SetActivationRejected

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 183 · function

```
void FGameplayAbilityActivationInfo::SetActivationRejected()
```

Выполняет присваивание ActivationMode из EGameplayAbilityActivationMode::Rejected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–186

```
185 Записывает в ActivationMode значение EGameplayAbilityActivationMode::Rejected
```

<a id="sym-614234"></a>

## FGameplayAbilitySpecDef::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 188 · function

```
bool FGameplayAbilitySpecDef::operator ==(const FGameplayAbilitySpecDef & Other) const
```

AST · строки 188–194

```
190 Возвращает Ability == Other.Ability && LevelScalableFloat == Other.LevelScalableFloat && InputID == Other.InputID && RemovalPolicy == Other.RemovalPolicy
```

<a id="sym-614235"></a>

## FGameplayAbilitySpecDef::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 196 · function

```
bool FGameplayAbilitySpecDef::operator !=(const FGameplayAbilitySpecDef & Other) const
```

AST · строки 196–199

```
198 Возвращает !(*this == Other)
```

<a id="sym-614236"></a>

## FGameplayAbilitySpec::IsActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 201 · function

```
bool FGameplayAbilitySpec::IsActive() const
```

AST · строки 201–205

```
204 Возвращает Ability != nullptr && ActiveCount > 0
```

<a id="sym-614237"></a>

## FGameplayAbilitySpec::GetPrimaryInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 207 · function

```
UGameplayAbility * FGameplayAbilitySpec::GetPrimaryInstance() const
```

AST · строки 207–221

```
209 Если (Ability && Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerActor)
211   Если (NonReplicatedInstances.Num() > 0)
213     Возвращает NonReplicatedInstances[0]
215   Если (ReplicatedInstances.Num() > 0)
217     Возвращает ReplicatedInstances[0]
220 Возвращает nullptr
```

<a id="sym-614238"></a>

## FGameplayAbilitySpec::ShouldReplicateAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 223 · function

```
bool FGameplayAbilitySpec::ShouldReplicateAbilitySpec() const
```

AST · строки 223–231

```
225 Если (Ability && Ability->ShouldReplicateAbilitySpec(*this))
227   Возвращает true
230 Возвращает false
```

<a id="sym-614239"></a>

## FGameplayAbilitySpec::PreReplicatedRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 233 · function

```
void FGameplayAbilitySpec::PreReplicatedRemove(const struct FGameplayAbilitySpecContainer & InArraySerializer)
```

AST с фрагментами · строки 233–255

```
235 Если (InArraySerializer.Owner)
237   Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%ls: OnRemoveAbility (Non-Auth): [%ls] %ls. Level: %d", *GetNameSafe(InArraySerializer.Owner->GetOwner()), *Handle.ToString(), *GetNameSafe(Ability), Level)
238   Вызывает UE_VLOG(InArraySerializer.Owner->GetOwner(), VLogAbilitySystem, Verbose, TEXT("OnRemoveAbility (Non-Auth): [%s] %s. Level: %d"), *Handle.ToString(), *GetNameSafe(Ability), Level)
240   Объявляет — FScopedAbilityListLock AblityListLock(*InArraySerializer.Owner);
242   Если (CVarRecordAbilityInstancesOnClientSpecUpdates.GetValueOnGameThread())
244     Перебор — for (UGameplayAbility* AbilityInstance : ReplicatedInstances)
246       Если (AbilityInstance)
248         Вызывает InArraySerializer.Owner->RemoveReplicatedInstancedAbility(AbilityInstance)
253   Вызывает InArraySerializer.Owner->OnRemoveAbility(*this)
```

<a id="sym-614240"></a>

## FGameplayAbilitySpec::PostReplicatedChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 257 · function

```
void FGameplayAbilitySpec::PostReplicatedChange(const struct FGameplayAbilitySpecContainer & InArraySerializer)
```

AST с фрагментами · строки 257–275

```
259 Если (InArraySerializer.Owner)
261   Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%ls: AbilitySpecChanged (Non-Auth): [%ls] %ls. Level: %d", *GetNameSafe(InArraySerializer.Owner->GetOwner()), *Handle.ToString(), *GetNameSafe(Ability), Level)
262   Вызывает UE_VLOG(InArraySerializer.Owner->GetOwner(), VLogAbilitySystem, Verbose, TEXT("AbilitySpecChanged (Non-Auth): [%s] %s. Level: %d"), *Handle.ToString(), *GetNameSafe(Ability), Level)
264   Если (CVarRecordAbilityInstancesOnClientSpecUpdates.GetValueOnGameThread())
266     Перебор — for (UGameplayAbility* AbilityInstance : ReplicatedInstances)
268       Если (AbilityInstance)
270         Вызывает InArraySerializer.Owner->AddReplicatedInstancedAbility(AbilityInstance)
```

<a id="sym-614241"></a>

## FGameplayAbilitySpec::PostReplicatedAdd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 277 · function

```
void FGameplayAbilitySpec::PostReplicatedAdd(const struct FGameplayAbilitySpecContainer & InArraySerializer)
```

AST с фрагментами · строки 277–297

```
279 Если (InArraySerializer.Owner)
281   Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%ls: OnGiveAbility (Non-Auth): [%ls] %ls. Level: %d", *GetNameSafe(InArraySerializer.Owner->GetOwner()), *Handle.ToString(), *GetNameSafe(Ability), Level)
282   Вызывает UE_VLOG(InArraySerializer.Owner->GetOwner(), VLogAbilitySystem, Verbose, TEXT("OnGiveAbility (Non-Auth): [%s] %s. Level: %d"), *Handle.ToString(), *GetNameSafe(Ability), Level)
284   Если (CVarRecordAbilityInstancesOnClientSpecUpdates.GetValueOnGameThread())
286     Перебор — for (UGameplayAbility* AbilityInstance : ReplicatedInstances)
288       Если (AbilityInstance)
290         Вызывает InArraySerializer.Owner->AddReplicatedInstancedAbility(AbilityInstance)
295   Вызывает InArraySerializer.Owner->OnGiveAbility(*this)
```

<a id="sym-614242"></a>

## FGameplayAbilitySpec::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 299 · function

```
FString FGameplayAbilitySpec::GetDebugString()
```

AST · строки 299–302

```
301 Возвращает FString::Printf(TEXT("(%s)"), *GetNameSafe(Ability))
```

<a id="sym-614243"></a>

## FGameplayAbilitySpecContainer::RegisterWithOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 304 · function

```
void FGameplayAbilitySpecContainer::RegisterWithOwner(UAbilitySystemComponent * InOwner)
```

Выполняет присваивание Owner из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 304–307

```
306 Записывает в Owner значение InOwner
```

<a id="sym-614244"></a>

## FGameplayAbilitySpecContainer::NetDeltaSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 309 · function

```
bool FGameplayAbilitySpecContainer::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms)
```

AST · строки 309–312

```
311 Возвращает FFastArraySerializer::FastArrayDeltaSerialize<FGameplayAbilitySpec, FGameplayAbilitySpecContainer>(Items, DeltaParms, *this)
```

<a id="sym-614245"></a>

## FGameplayAbilitySpec::FGameplayAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 316 · function

```
FGameplayAbilitySpec::FGameplayAbilitySpec(UGameplayAbility * InAbility,int32 InLevel,int32 InInputID,UObject * InSourceObject)
```

AST · строки 316–328

```
317 Инициализирует — : Ability(InAbility) , Level(InLevel) , InputID(InInputID) , SourceObject(InSourceObject) , ActiveCount(0) , InputPressed(false) , RemoveAfterActivation(false) , PendingRemove(false) , bActivateOnce(false)
327 Вызывает Handle.GenerateNewHandle()
```

<a id="sym-614246"></a>

## FGameplayAbilitySpec::FGameplayAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 330 · function

```
FGameplayAbilitySpec::FGameplayAbilitySpec(TSubclassOf<UGameplayAbility> InAbilityClass,int32 InLevel,int32 InInputID,UObject * InSourceObject)
```

AST · строки 330–342

```
331 Инициализирует — : Ability(InAbilityClass ? InAbilityClass.GetDefaultObject() : nullptr) , Level(InLevel) , InputID(InInputID) , SourceObject(InSourceObject) , ActiveCount(0) , InputPressed(false) , RemoveAfterActivation(false) , PendingRemove(false) , bActivateOnce(false)
341 Вызывает Handle.GenerateNewHandle()
```

<a id="sym-614247"></a>

## FGameplayAbilitySpec::FGameplayAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 344 · function

```
FGameplayAbilitySpec::FGameplayAbilitySpec(FGameplayAbilitySpecDef & InDef,int32 InGameplayEffectLevel,FActiveGameplayEffectHandle InGameplayEffectHandle)
```

AST · строки 344–366

```
345 Инициализирует — : Ability(InDef.Ability ? InDef.Ability->GetDefaultObject<UGameplayAbility>() : nullptr) , InputID(InDef.InputID) , SourceObject(InDef.SourceObject.Get()) , ActiveCount(0) , InputPressed(false) , RemoveAfterActivation(false) , PendingRemove(false) , bActivateOnce(false)
354 Вызывает Handle.GenerateNewHandle()
355 Записывает в InDef.AssignedHandle значение Handle
356 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GameplayEffectHandle = InGameplayEffectHandle;
358 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS SetByCallerTagMagnitudes = InDef.SetByCallerTagMagnitudes;
362 Объявляет — FString ContextString = FString::Printf(TEXT("FGameplayAbilitySpec::FGameplayAbilitySpec for %s from %s"), (InDef.Ability ? *InDef.Ability->GetName() : TEXT("INVALID ABILITY")), (InDef.SourceObject.IsValid() ? *InDef.SourceObject->GetName() : TEXT("INVALID ABILITY")));
365 Записывает в Level значение InDef.LevelScalableFloat.GetValueAtLevel(InGameplayEffectLevel, &ContextString)
```

<a id="sym-614248"></a>

## FScopedAbilityListLock::FScopedAbilityListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 371 · function

```
FScopedAbilityListLock::FScopedAbilityListLock(UAbilitySystemComponent & InAbilitySystemComponent)
```

AST · строки 371–375

```
372 Инициализирует — : AbilitySystemComponent(InAbilitySystemComponent)
374 Вызывает AbilitySystemComponent.IncrementAbilityListLock()
```

<a id="sym-614249"></a>

## FScopedAbilityListLock::~FScopedAbilityListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 377 · function

```
FScopedAbilityListLock::~FScopedAbilityListLock()
```

Передаёт управление AbilitySystemComponent.DecrementAbilityListLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает AbilitySystemComponent.DecrementAbilityListLock()
```

<a id="sym-614250"></a>

## FScopedTargetListLock::FScopedTargetListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 384 · function

```
FScopedTargetListLock::FScopedTargetListLock(UAbilitySystemComponent & InAbilitySystemComponent,const UGameplayAbility & InAbility)
```

AST · строки 384–389

```
385 Инициализирует — : GameplayAbility(InAbility) , AbilityLock(InAbilitySystemComponent)
388 Вызывает GameplayAbility.IncrementListLock()
```

<a id="sym-614251"></a>

## FScopedTargetListLock::~FScopedTargetListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 391 · function

```
FScopedTargetListLock::~FScopedTargetListLock()
```

Передаёт управление GameplayAbility.DecrementListLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает GameplayAbility.DecrementListLock()
```

<a id="sym-614252"></a>

## FGameplayAbilityReplicatedDataContainer::Find

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 400 · function

```
TSharedPtr<FAbilityReplicatedDataCache> FGameplayAbilityReplicatedDataContainer::Find(const FGameplayAbilitySpecHandleAndPredictionKey & Key) const
```

AST · строки 400–411

```
402 Перебор — for (const FKeyDataPair& Pair : InUseData)
404   Если (Pair.Key == Key)
406     Возвращает Pair.Value
410 Возвращает TSharedPtr<FAbilityReplicatedDataCache>()
```

<a id="sym-614253"></a>

## FGameplayAbilityReplicatedDataContainer::FindOrAdd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 413 · function

```
TSharedRef<FAbilityReplicatedDataCache> FGameplayAbilityReplicatedDataContainer::FindOrAdd(const FGameplayAbilitySpecHandleAndPredictionKey & Key)
```

AST · строки 413–453

```
416 Перебор — for (const FKeyDataPair& Pair : InUseData)
418   Если (Pair.Key == Key)
420     Возвращает Pair.Value
425 Объявляет — TSharedPtr<FAbilityReplicatedDataCache> SharedPtr;
428 Цикл — for (int32 i=FreeData.Num()-1; i>=0; --i)
430   Объявляет — TSharedRef<FAbilityReplicatedDataCache>& FreeRef = FreeData[i];
431   Если (FreeRef.IsUnique())
433     Записывает в SharedPtr значение FreeRef
436     Вызывает SharedPtr->ResetAll()
438     Вызывает FreeData.RemoveAtSwap(i, EAllowShrinking::No)
439     Выходит из ближайшего цикла или switch — break;
444 Если (SharedPtr.IsValid() == false)
446   Записывает в SharedPtr значение TSharedPtr<FAbilityReplicatedDataCache>(new FAbilityReplicatedDataCache())
450 Объявляет — TSharedRef<FAbilityReplicatedDataCache> SharedRef = SharedPtr.ToSharedRef();
451 Вызывает InUseData.Emplace(Key, SharedRef)
452 Возвращает SharedRef
```

<a id="sym-614254"></a>

## FGameplayAbilityReplicatedDataContainer::Remove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 455 · function

```
void FGameplayAbilityReplicatedDataContainer::Remove(const FGameplayAbilitySpecHandleAndPredictionKey & Key)
```

AST · строки 455–470

```
457 Цикл — for (int32 i=InUseData.Num()-1; i >= 0; --i)
459   Если (Key == InUseData[i].Key)
461     Объявляет — TSharedRef<FAbilityReplicatedDataCache>& RemovedElement = InUseData[i].Value;
464     Вызывает FreeData.Add(RemovedElement)
466     Вызывает InUseData.RemoveAtSwap(i, EAllowShrinking::No)
467     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-614255"></a>

## FGameplayAbilityReplicatedDataContainer::PrintDebug

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayAbilityTypes.cpp, строка 472 · function

```
void FGameplayAbilityReplicatedDataContainer::PrintDebug()
```

AST · строки 472–482

```
474 Вызывает ABILITY_LOG(Warning, TEXT("============================="))
475 Перебор — for (auto& Pair : InUseData)
477   Вызывает ABILITY_LOG(Warning, TEXT("  %s. %d"), *Pair.Key.AbilityHandle.ToString(), Pair.Key.PredictionKeyAtCreation)
480 Вызывает ABILITY_LOG(Warning, TEXT("In Use Size: %d Free Size: %d"), InUseData.Num(), FreeData.Num())
481 Вызывает ABILITY_LOG(Warning, TEXT("============================="))
```

<a id="sym-614256"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueFunctionLibrary.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGameplayCueFunctionLibrary,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-614257"></a>

## UGameplayCueFunctionLibrary::MakeGameplayCueParametersFromHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueFunctionLibrary.cpp, строка 15 · function

```
FGameplayCueParameters UGameplayCueFunctionLibrary::MakeGameplayCueParametersFromHitResult(const FHitResult & HitResult)
```

AST · строки 15–24

```
17 Объявляет — FGameplayCueParameters CueParameters;
19 Записывает в CueParameters.Location значение (HitResult.bBlockingHit ? HitResult.ImpactPoint : HitResult.TraceEnd)
20 Записывает в CueParameters.Normal значение HitResult.ImpactNormal
21 Записывает в CueParameters.PhysicalMaterial значение HitResult.PhysMaterial
23 Возвращает CueParameters
```

<a id="sym-614258"></a>

## UGameplayCueFunctionLibrary::ExecuteGameplayCueOnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueFunctionLibrary.cpp, строка 26 · function

```
void UGameplayCueFunctionLibrary::ExecuteGameplayCueOnActor(AActor * Target,const FGameplayTag GameplayCueTag,const FGameplayCueParameters & Parameters)
```

AST · строки 26–48

```
28 Если (!Target)
30   Завершает вызов без значения
33 Объявляет — UAbilitySystemComponent* ASC = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(Target);
35 Если (ASC)
38   Если (Target->GetLocalRole() == ROLE_Authority)
40     Вызывает ASC->ExecuteGameplayCue(GameplayCueTag, Parameters)
43 Иначе
46   Вызывает UGameplayCueManager::ExecuteGameplayCue_NonReplicated(Target, GameplayCueTag, Parameters)
```

<a id="sym-614259"></a>

## UGameplayCueFunctionLibrary::AddGameplayCueOnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueFunctionLibrary.cpp, строка 50 · function

```
void UGameplayCueFunctionLibrary::AddGameplayCueOnActor(AActor * Target,const FGameplayTag GameplayCueTag,const FGameplayCueParameters & Parameters)
```

AST · строки 50–72

```
52 Если (!Target)
54   Завершает вызов без значения
57 Объявляет — UAbilitySystemComponent* ASC = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(Target);
59 Если (ASC)
62   Если (Target->GetLocalRole() == ROLE_Authority)
64     Вызывает ASC->AddGameplayCue(GameplayCueTag, Parameters)
67 Иначе
70   Вызывает UGameplayCueManager::AddGameplayCue_NonReplicated(Target, GameplayCueTag, Parameters)
```

<a id="sym-614260"></a>

## UGameplayCueFunctionLibrary::RemoveGameplayCueOnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueFunctionLibrary.cpp, строка 74 · function

```
void UGameplayCueFunctionLibrary::RemoveGameplayCueOnActor(AActor * Target,const FGameplayTag GameplayCueTag,const FGameplayCueParameters & Parameters)
```

AST · строки 74–96

```
76 Если (!Target)
78   Завершает вызов без значения
81 Объявляет — UAbilitySystemComponent* ASC = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(Target);
83 Если (ASC)
86   Если (Target->GetLocalRole() == ROLE_Authority)
88     Вызывает ASC->RemoveGameplayCue(GameplayCueTag)
91 Иначе
94   Вызывает UGameplayCueManager::RemoveGameplayCue_NonReplicated(Target, GameplayCueTag, Parameters)
```

<a id="sym-614261"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGameplayCues,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-614262"></a>

## GameplayCueInterfacePrivate::FindNameOfProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 46 · function

```
FString GameplayCueInterfacePrivate::FindNameOfProperty(const void * PointerToProperty,const UObject * PropertyOwner)
```

AST · строки 46–74

```
48 Если (!PropertyOwner)
50   Возвращает TEXT("(Null Owner)")
54 Объявляет — ptrdiff_t ThisOffsetFromOwner = (intptr_t(PointerToProperty) - intptr_t(PropertyOwner));
56 Объявляет — const UClass* OwnerClass = PropertyOwner->GetClass();
57 Если (ThisOffsetFromOwner < 0 || ThisOffsetFromOwner >= OwnerClass->GetStructureSize())
60   Возвращает TEXT("(Bad Offset)")
64 Цикл — for (FProperty* Property = PropertyOwner->GetClass()->PropertyLink; Property; Property = Property->PropertyLinkNext)
66   Объявляет — int32 PropertyOffset = Property->GetOffset_ForDebug();
67   Если (PropertyOffset == ThisOffsetFromOwner)
69     Возвращает Property->GetName()
73 Возвращает TEXT("(No UProperty)")
```

<a id="sym-614263"></a>

## GameplayCueInterfacePrivate::GetPropertyOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 77 · function

```
const UObject * GameplayCueInterfacePrivate::GetPropertyOwner(const FActiveGameplayCueContainer & InArray)
```

AST · строки 77–84

```
79 Ветка препроцессора — #if WITH_PUSH_MODEL
80   Возвращает (InArray.OwningObject ? InArray.OwningObject : InArray.GetOwner())
81   Ветка препроцессора — #else
82     Возвращает InArray.GetOwner()
```

<a id="sym-614264"></a>

## UGameplayCueInterface::UGameplayCueInterface

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 88 · function

```
UGameplayCueInterface::UGameplayCueInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 88–91

```
89 Инициализирует — : Super(ObjectInitializer)
90 Пустое тело функции.
```

<a id="sym-614265"></a>

## IGameplayCueInterface::DispatchBlueprintCustomHandler

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 93 · function

```
void IGameplayCueInterface::DispatchBlueprintCustomHandler(UObject * Object,UFunction * Func,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

AST · строки 93–100

```
95 Объявляет — GameplayCueInterface_eventBlueprintCustomHandler_Parms Params;
96 Записывает в Params.EventType значение EventType
97 Записывает в Params.Parameters значение Parameters
99 Вызывает Object->ProcessEvent(Func, &Params)
```

<a id="sym-614266"></a>

## IGameplayCueInterface::ClearTagToFunctionMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 102 · function

```
void IGameplayCueInterface::ClearTagToFunctionMap()
```

Передаёт управление GameplayCueInterfacePrivate::PerClassGameplayTagToFunctionMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает GameplayCueInterfacePrivate::PerClassGameplayTagToFunctionMap.Empty()
```

<a id="sym-614267"></a>

## IGameplayCueInterface::HandleGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 107 · function

```
void IGameplayCueInterface::HandleGameplayCues(AActor * Self,const FGameplayTagContainer & GameplayCueTags,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

AST · строки 107–110

```
109 Вызывает HandleGameplayCues((UObject*)Self, GameplayCueTags, EventType, Parameters)
```

<a id="sym-614268"></a>

## IGameplayCueInterface::HandleGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 112 · function

```
void IGameplayCueInterface::HandleGameplayCues(UObject * Self,const FGameplayTagContainer & GameplayCueTags,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

AST · строки 112–118

```
114 Перебор — for (FGameplayTag CueTag : GameplayCueTags)
116   Вызывает HandleGameplayCue(Self, CueTag, EventType, Parameters)
```

<a id="sym-614269"></a>

## IGameplayCueInterface::ShouldAcceptGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 120 · function

```
bool IGameplayCueInterface::ShouldAcceptGameplayCue(AActor * Self,FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

AST · строки 120–123

```
122 Возвращает ShouldAcceptGameplayCue((UObject*)Self, GameplayCueTag, EventType, Parameters)
```

<a id="sym-614270"></a>

## IGameplayCueInterface::ShouldAcceptGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 125 · function

```
bool IGameplayCueInterface::ShouldAcceptGameplayCue(UObject * Self,FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–128

```
127 Возвращает true
```

<a id="sym-614271"></a>

## IGameplayCueInterface::HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 130 · function

```
void IGameplayCueInterface::HandleGameplayCue(AActor * Self,FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

AST · строки 130–133

```
132 Вызывает HandleGameplayCue((UObject*)Self, GameplayCueTag, EventType, Parameters)
```

<a id="sym-614272"></a>

## IGameplayCueInterface::HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 135 · function

```
void IGameplayCueInterface::HandleGameplayCue(UObject * Self,FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

AST · строки 135–244

```
137 Вызывает SCOPE_CYCLE_COUNTER(STAT_GameplayCueInterface_HandleGameplayCue)
139 Если (!Self)
141   Завершает вызов без значения
144 Если (UE_LOG_ACTIVE(LogGameplayCues, Verbose))
146   Вызывает UE_LOGF(LogGameplayCues, Verbose, "%ls::%s %ls %ls", *GetNameSafe(Self), __func__, *GameplayCueTag.ToString(), *UEnum::GetValueAsString(EventType))
147   Вызывает UE_VLOG(Self, LogGameplayCues, Verbose, TEXT("%hs %s %s"), __func__, *GameplayCueTag.ToString(), *UEnum::GetValueAsString(EventType))
151 Объявляет — UClass* Class = Self->GetClass();
152 Объявляет — FGameplayTagContainer TagAndParentsContainer = GameplayCueTag.GetGameplayTagParents();
154 Записывает в Parameters.OriginalTag значение GameplayCueTag
157 Объявляет — FObjectKey ClassObjectKey(Class);
158 Объявляет — GameplayCueInterfacePrivate::FGameplayCueTagFunctionList& GameplayTagFunctionList = GameplayCueInterfacePrivate::PerClassGameplayTagToFunctionMap.FindOrAdd(ClassObjectKey);
159 Объявляет — TArray<GameplayCueInterfacePrivate::FCueNameAndUFunction>* FunctionList = GameplayTagFunctionList.Find(GameplayCueTag);
160 Если (FunctionList == NULL)
163   Записывает в FunctionList значение &GameplayTagFunctionList.Add(GameplayCueTag)
165   Цикл — for (auto InnerTagIt = TagAndParentsContainer.CreateConstIterator(); InnerTagIt; ++InnerTagIt)
167     Объявляет — UFunction* Func = NULL;
168     Объявляет — FName CueName = InnerTagIt->GetTagName();
170     Записывает в Func значение Class->FindFunctionByName(CueName, EIncludeSuperFlag::IncludeSuper)
172     Цикл с условием — while (Func)
174       Объявляет — GameplayCueInterfacePrivate::FCueNameAndUFunction NewCueFunctionPair;
175       Записывает в NewCueFunctionPair.Tag значение *InnerTagIt
176       Записывает в NewCueFunctionPair.Func значение Func
177       Вызывает FunctionList->Add(NewCueFunctionPair)
179       Записывает в Func значение Func->GetSuperFunction()
183     Объявляет — FString NativeCueFuncName = CueName.ToString().Replace(TEXT("."), TEXT("_"));
184     Объявляет — FName NativeCueFuncFName(NativeCueFuncName, FNAME_Find);
188     Если (!NativeCueFuncFName.IsNone())
190       Записывает в Func значение Class->FindFunctionByName(NativeCueFuncFName, EIncludeSuperFlag::IncludeSuper)
192       Цикл с условием — while (Func)
194         Объявляет — GameplayCueInterfacePrivate::FCueNameAndUFunction NewCueFunctionPair;
195         Записывает в NewCueFunctionPair.Tag значение *InnerTagIt
196         Записывает в NewCueFunctionPair.Func значение Func
197         Вызывает FunctionList->Add(NewCueFunctionPair)
199         Записывает в Func значение Func->GetSuperFunction()
206 Вызывает check(FunctionList)
208 Объявляет — bool bShouldContinue = true;
209 Цикл — for (int32 FunctionIndex = 0; bShouldContinue && (FunctionIndex < FunctionList->Num()); ++FunctionIndex)
211   Объявляет — const GameplayCueInterfacePrivate::FCueNameAndUFunction& CueFunctionPair = (*FunctionList)[FunctionIndex];
212   Объявляет — UFunction* Func = CueFunctionPair.Func;
213   Записывает в Parameters.MatchedTagName значение CueFunctionPair.Tag
216   Записывает в bForwardToParent значение false
217   Вызывает IGameplayCueInterface::DispatchBlueprintCustomHandler(Self, Func, EventType, Parameters)
219   Записывает в bShouldContinue значение bForwardToParent
222 Если (bShouldContinue)
224   Если (AActor* SelfActor = Cast<AActor>(Self))
226     Объявляет — TArray<UGameplayCueSet*> Sets;
227     Вызывает GetGameplayCueSets(Sets)
228     Перебор — for (UGameplayCueSet* Set : Sets)
230       Записывает в bShouldContinue значение Set->HandleGameplayCue(SelfActor, GameplayCueTag, EventType, Parameters)
231       Если (!bShouldContinue)
233         Выходит из ближайшего цикла или switch — break;
239 Если (bShouldContinue)
241   Записывает в Parameters.MatchedTagName значение GameplayCueTag
242   Вызывает GameplayCueDefaultHandler(EventType, Parameters)
```

<a id="sym-614273"></a>

## IGameplayCueInterface::GameplayCueDefaultHandler

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 246 · function

```
void IGameplayCueInterface::GameplayCueDefaultHandler(EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

AST · строки 246–249

```
247 Пустое тело функции.
```

<a id="sym-614274"></a>

## IGameplayCueInterface::ForwardGameplayCueToParent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 251 · function

```
void IGameplayCueInterface::ForwardGameplayCueToParent()
```

Выполняет присваивание bForwardToParent из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–255

```
254 Записывает в bForwardToParent значение true
```

<a id="sym-614275"></a>

## FActiveGameplayCue::PreReplicatedRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 257 · function

```
void FActiveGameplayCue::PreReplicatedRemove(const struct FActiveGameplayCueContainer & InArray)
```

AST · строки 257–280

```
259 Если (!InArray.Owner)
261   Завершает вызов без значения
264 Если (UE_LOG_ACTIVE(LogGameplayCues, VeryVerbose))
266   Объявляет — const UObject* PropertyOwner = GameplayCueInterfacePrivate::GetPropertyOwner(InArray);
267   Объявляет — const FString PropertyName = GameplayCueInterfacePrivate::FindNameOfProperty(&InArray, PropertyOwner);
268   Вызывает UE_LOGF(LogGameplayCues, VeryVerbose, "%ls.%ls::%s %ls %ls", *GetNameSafe(PropertyOwner), *PropertyName, __func__, *GameplayCueTag.ToString(), *PredictionKey.ToString())
269   Вызывает UE_VLOG(PropertyOwner, LogGameplayCues, VeryVerbose, TEXT("%s::%hs %s %s"), *PropertyName, __func__, *GameplayCueTag.ToString(), *PredictionKey.ToString())
274 Если (bPredictivelyRemoved == false)
277   Вызывает InArray.Owner->UpdateTagMap(GameplayCueTag, -1, EGameplayTagReplicationState::None)
278   Вызывает InArray.Owner->InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::Removed, Parameters)
```

<a id="sym-614276"></a>

## FActiveGameplayCue::PostReplicatedAdd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 282 · function

```
void FActiveGameplayCue::PostReplicatedAdd(const struct FActiveGameplayCueContainer & InArray)
```

AST · строки 282–304

```
284 Если (!InArray.Owner)
286   Завершает вызов без значения
289 Если (UE_LOG_ACTIVE(LogGameplayCues, VeryVerbose))
291   Объявляет — const UObject* PropertyOwner = GameplayCueInterfacePrivate::GetPropertyOwner(InArray);
292   Объявляет — const FString PropertyName = GameplayCueInterfacePrivate::FindNameOfProperty(&InArray, PropertyOwner);
293   Вызывает UE_LOGF(LogGameplayCues, VeryVerbose, "%ls.%ls::%s %ls %ls", *GetNameSafe(PropertyOwner), *PropertyName, __func__, *GameplayCueTag.ToString(), *PredictionKey.ToString())
294   Вызывает UE_VLOG(PropertyOwner, LogGameplayCues, VeryVerbose, TEXT("%s::%hs %s %s"), *PropertyName, __func__, *GameplayCueTag.ToString(), *PredictionKey.ToString())
297 Вызывает InArray.Owner->UpdateTagMap(GameplayCueTag, 1, EGameplayTagReplicationState::None)
299 Если (PredictionKey.IsLocalClientKey() == false)
302   Вызывает InArray.Owner->InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::WhileActive, Parameters)
```

<a id="sym-614277"></a>

## FActiveGameplayCue::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 306 · function

```
FString FActiveGameplayCue::GetDebugString()
```

AST · строки 306–309

```
308 Возвращает FString::Printf(TEXT("(%s / %s)"), *GameplayCueTag.ToString(), *PredictionKey.ToString())
```

<a id="sym-614278"></a>

## FActiveGameplayCueContainer::AddCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 311 · function

```
void FActiveGameplayCueContainer::AddCue(const FGameplayTag & Tag,const FPredictionKey & PredictionKey,const FGameplayCueParameters & Parameters)
```

AST · строки 311–334

```
313 Если (!Owner)
315   Завершает вызов без значения
318 Если (UE_LOG_ACTIVE(LogGameplayCues, VeryVerbose))
320   Объявляет — const UObject* PropertyOwner = GameplayCueInterfacePrivate::GetPropertyOwner(*this);
321   Объявляет — const FString PropertyName = GameplayCueInterfacePrivate::FindNameOfProperty(this, PropertyOwner);
322   Вызывает UE_LOGF(LogGameplayCues, VeryVerbose, "%ls.%ls::%s %ls %ls", *GetNameSafe(PropertyOwner), *PropertyName, __func__, *Tag.ToString(), *PredictionKey.ToString())
323   Вызывает UE_VLOG(PropertyOwner, LogGameplayCues, VeryVerbose, TEXT("%s::%hs %s %s"), *PropertyName, __func__, *Tag.ToString(), *PredictionKey.ToString())
327 Объявляет — FActiveGameplayCue& NewCue = GameplayCues[GameplayCues.AddDefaulted()];
328 Записывает в NewCue.GameplayCueTag значение Tag
329 Записывает в NewCue.PredictionKey значение PredictionKey
330 Записывает в NewCue.Parameters значение Parameters
331 Вызывает MarkItemDirty(NewCue)
333 Вызывает Owner->UpdateTagMap(Tag, 1, EGameplayTagReplicationState::None)
```

<a id="sym-614279"></a>

## FActiveGameplayCueContainer::RemoveCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 336 · function

```
void FActiveGameplayCueContainer::RemoveCue(const FGameplayTag & Tag)
```

AST · строки 336–391

```
338 Если (!Owner)
340   Завершает вызов без значения
343 Если (UE_LOG_ACTIVE(LogGameplayCues, VeryVerbose))
345   Объявляет — const UObject* PropertyOwner = GameplayCueInterfacePrivate::GetPropertyOwner(*this);
346   Объявляет — const FString PropertyName = GameplayCueInterfacePrivate::FindNameOfProperty(this, PropertyOwner);
347   Вызывает UE_LOGF(LogGameplayCues, VeryVerbose, "%ls.%ls::%s %ls", *GetNameSafe(PropertyOwner), *PropertyName, __func__, *Tag.ToString())
348   Вызывает UE_VLOG(PropertyOwner, LogGameplayCues, VeryVerbose, TEXT("%s::%hs %s"), *PropertyName, __func__, *Tag.ToString())
352 Объявляет — int32 CountDelta = 0;
355 Если (!GameplayCueInterfacePrivate::bUseEqualTagCountAndRemovalCallbacks)
357   Перебор — for (const FActiveGameplayCue& GameplayCue : GameplayCues)
359     Обновляет CountDelta операцией += с (GameplayCue.GameplayCueTag == Tag)
362   Если (CountDelta > 0)
364     Вызывает Owner->UpdateTagMap(Tag, -CountDelta, EGameplayTagReplicationState::None)
369 Цикл — for (int32 idx=GameplayCues.Num()-1; idx >= 0; --idx)
371   Объявляет — FActiveGameplayCue& Cue = GameplayCues[idx];
373   Если (Cue.GameplayCueTag == Tag)
375     Если (GameplayCueInterfacePrivate::bUseEqualTagCountAndRemovalCallbacks)
377       Операция — ++CountDelta
378       Вызывает Owner->UpdateTagMap(Tag, -1, EGameplayTagReplicationState::None)
381     Вызывает Owner->InvokeGameplayCueEvent(Tag, EGameplayCueEvent::Removed, Cue.Parameters)
382     Вызывает GameplayCues.RemoveAt(idx)
386 Если (CountDelta > 0)
388   Вызывает MarkArrayDirty()
389   Вызывает Owner->ForceReplication()
```

<a id="sym-614280"></a>

## FActiveGameplayCueContainer::RemoveAllCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 393 · function

```
void FActiveGameplayCueContainer::RemoveAllCues()
```

AST · строки 393–406

```
395 Если (!Owner)
397   Завершает вызов без значения
400 Цикл — for (int32 idx=0; idx < GameplayCues.Num(); ++idx)
402   Объявляет — FActiveGameplayCue& Cue = GameplayCues[idx];
403   Вызывает Owner->UpdateTagMap(Cue.GameplayCueTag, -1, EGameplayTagReplicationState::None)
404   Вызывает Owner->InvokeGameplayCueEvent(Cue.GameplayCueTag, EGameplayCueEvent::Removed, Cue.Parameters)
```

<a id="sym-614281"></a>

## FActiveGameplayCueContainer::PredictiveRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 408 · function

```
void FActiveGameplayCueContainer::PredictiveRemove(const FGameplayTag & Tag)
```

AST · строки 408–431

```
410 Если (!Owner)
412   Завершает вызов без значения
418 Цикл — for (int32 idx=0; idx < GameplayCues.Num(); ++idx)
422   Объявляет — FActiveGameplayCue& Cue = GameplayCues[idx];
423   Если (Cue.GameplayCueTag == Tag && !Cue.bPredictivelyRemoved)
425     Записывает в Cue.bPredictivelyRemoved значение true
426     Вызывает Owner->UpdateTagMap(Tag, -1, EGameplayTagReplicationState::None)
427     Вызывает Owner->InvokeGameplayCueEvent(Tag, EGameplayCueEvent::Removed, Cue.Parameters)
428     Завершает вызов без значения
```

<a id="sym-614282"></a>

## FActiveGameplayCueContainer::PredictiveAdd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 433 · function

```
void FActiveGameplayCueContainer::PredictiveAdd(const FGameplayTag & Tag,FPredictionKey & PredictionKey)
```

AST · строки 433–442

```
435 Если (!Owner)
437   Завершает вызов без значения
440 Вызывает Owner->UpdateTagMap(Tag, 1, EGameplayTagReplicationState::None)
441 Вызывает PredictionKey.NewRejectOrCaughtUpDelegate(FPredictionKeyEvent::CreateUObject(ToRawPtr(Owner), &UAbilitySystemComponent::OnPredictiveGameplayCueCatchup, Tag))
```

<a id="sym-614283"></a>

## FActiveGameplayCueContainer::HasCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 444 · function

```
bool FActiveGameplayCueContainer::HasCue(const FGameplayTag & Tag) const
```

AST · строки 444–456

```
446 Цикл — for (int32 idx=0; idx < GameplayCues.Num(); ++idx)
448   Объявляет — const FActiveGameplayCue& Cue = GameplayCues[idx];
449   Если (Cue.GameplayCueTag == Tag)
451     Возвращает true
455 Возвращает false
```

<a id="sym-614284"></a>

## FActiveGameplayCueContainer::ShouldReplicate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 458 · function

```
bool FActiveGameplayCueContainer::ShouldReplicate() const
```

AST · строки 458–466

```
460 Если (bMinimalReplication && (Owner && Owner->ReplicationMode == EGameplayEffectReplicationMode::Full))
462   Возвращает false
465 Возвращает true
```

<a id="sym-614285"></a>

## FActiveGameplayCueContainer::NetDeltaSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 468 · function

```
bool FActiveGameplayCueContainer::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms)
```

AST · строки 468–476

```
470 Если (!ShouldReplicate())
472   Возвращает false
475 Возвращает FastArrayDeltaSerialize<FActiveGameplayCue>(GameplayCues, DeltaParms, *this)
```

<a id="sym-614286"></a>

## FActiveGameplayCueContainer::SetOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 478 · function

```
void FActiveGameplayCueContainer::SetOwner(UAbilitySystemComponent * InOwner)
```

AST · строки 478–487

```
480 Записывает в Owner значение InOwner
483 Перебор — for (FActiveGameplayCue& Cue : GameplayCues)
485   Вызывает Cue.PostReplicatedAdd(*this)
```

<a id="sym-614287"></a>

## FActiveGameplayCueContainer::GetOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 489 · function

```
UAbilitySystemComponent * FActiveGameplayCueContainer::GetOwner() const
```

AST · строки 489–492

```
491 Возвращает Owner
```

<a id="sym-614288"></a>

## FMinimalGameplayCueReplicationProxy::FMinimalGameplayCueReplicationProxy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 497 · function

```
FMinimalGameplayCueReplicationProxy::FMinimalGameplayCueReplicationProxy()
```

AST · строки 497–506

```
499 Записывает в InitGameplayCueParametersFunc значение [](FGameplayCueParameters& GameplayCueParameters, UAbilitySystemComponent* InOwner) { if (InOwner) { InOwner->InitDefaultGameplayCueParameters(GameplayCueParameters); } }
```

<a id="sym-614289"></a>

## FMinimalGameplayCueReplicationProxy::FMinimalGameplayCueReplicationProxy::__anon980aad2c0102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 500 · function

```
FMinimalGameplayCueReplicationProxy::FMinimalGameplayCueReplicationProxy::__anon980aad2c0102(FGameplayCueParameters& GameplayCueParameters, UAbilitySystemComponent* InOwner)
```

Лямбда AST · строки 500–505

```
499 Захват лямбды — []
501 Если (InOwner)
503   Вызывает InOwner->InitDefaultGameplayCueParameters(GameplayCueParameters)
```

<a id="sym-614290"></a>

## FMinimalGameplayCueReplicationProxy::SetOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 508 · function

```
void FMinimalGameplayCueReplicationProxy::SetOwner(UAbilitySystemComponent * ASC)
```

AST · строки 508–531

```
510 Записывает в Owner значение ASC
511 Если (Owner && ReplicatedTags.Num() > 0)
513   Объявляет — const bool bLocationsValid = ensure(ReplicatedLocations.Num() >= ReplicatedTags.Num());
516   Объявляет — FGameplayCueParameters Parameters;
517   Вызывает InitGameplayCueParametersFunc(Parameters, Owner)
519   Объявляет — const FVector OriginalLocationParameter = Parameters.Location;
521   Цикл — for (int32 idx=0; idx < ReplicatedTags.Num(); ++idx)
523     Если (bLocationsValid)
525       Записывает в Parameters.Location значение ReplicatedLocations[idx].IsZero() ? OriginalLocationParameter : ReplicatedLocations[idx]
527     Вызывает Owner->SetTagMapCount(ReplicatedTags[idx], 1)
528     Вызывает Owner->InvokeGameplayCueEvent(ReplicatedTags[idx], EGameplayCueEvent::WhileActive, Parameters)
```

<a id="sym-614291"></a>

## FMinimalGameplayCueReplicationProxy::PreReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 533 · function

```
void FMinimalGameplayCueReplicationProxy::PreReplication(const FActiveGameplayCueContainer & SourceContainer)
```

AST · строки 533–595

```
535 Если (LastSourceArrayReplicationKey != SourceContainer.ArrayReplicationKey)
537   Записывает в LastSourceArrayReplicationKey значение SourceContainer.ArrayReplicationKey
539   Если (UE_LOG_ACTIVE(LogGameplayCues, CANTREPLICATEPARAMS_SEVERITY))
542     Объявляет — FGameplayCueParameters ParamsThatCanReplicate;
543     Перебор — for (const FActiveGameplayCue& Cue : SourceContainer.GameplayCues)
546       Если (!ReplicatedTags.Contains(Cue.GameplayCueTag))
548         Записывает в ParamsThatCanReplicate.bReplicateLocationWhenUsingMinimalRepProxy значение Cue.Parameters.bReplicateLocationWhenUsingMinimalRepProxy
549         Записывает в ParamsThatCanReplicate.Location значение ParamsThatCanReplicate.bReplicateLocationWhenUsingMinimalRepProxy ? Cue.Parameters.Location : FVector::ZeroVector
552         Записывает в ParamsThatCanReplicate.MatchedTagName значение Cue.Parameters.MatchedTagName
553         Записывает в ParamsThatCanReplicate.OriginalTag значение Cue.Parameters.OriginalTag
556         Записывает в ParamsThatCanReplicate.EffectContext значение Cue.Parameters.EffectContext
558         Если (Cue.Parameters != ParamsThatCanReplicate)
560           Объявляет — TPropertyValueIterator<const FProperty> CueParams(FGameplayCueParameters::StaticStruct(), &Cue.Parameters);
561           Объявляет — TPropertyValueIterator<const FProperty> ReplicatedParams(FGameplayCueParameters::StaticStruct(), &ParamsThatCanReplicate);
563           Цикл — for (; CueParams && ReplicatedParams; ++CueParams, ++ReplicatedParams)
565             Если (!ensure(CueParams->Key != nullptr))
567               Переходит к следующей итерации — continue;
570             Если (!CueParams->Key->Identical(CueParams->Value, ReplicatedParams->Value))
572               Вызывает UE_LOGF(LogGameplayCues, CANTREPLICATEPARAMS_SEVERITY, "%s: Parameter %ls on gameplay cue %ls is set but cannot be replicated", __FUNCTION__, *CueParams->Key->GetName(), *Cue.GameplayCueTag.ToString())
580   Вызывает ReplicatedTags.SetNum(SourceContainer.GameplayCues.Num(), EAllowShrinking::No)
581   Вызывает ReplicatedLocations.SetNum(SourceContainer.GameplayCues.Num(), EAllowShrinking::No)
582   Цикл — for (int32 idx=0; idx < SourceContainer.GameplayCues.Num(); ++idx)
584     Записывает в ReplicatedTags[idx] значение SourceContainer.GameplayCues[idx].GameplayCueTag
585     Если (SourceContainer.GameplayCues[idx].Parameters.bReplicateLocationWhenUsingMinimalRepProxy)
587       Записывает в ReplicatedLocations[idx] значение SourceContainer.GameplayCues[idx].Parameters.Location
589     Иначе
591       Записывает в ReplicatedLocations[idx] значение FVector::ZeroVector
```

<a id="sym-614292"></a>

## FMinimalGameplayCueReplicationProxy::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 597 · function

```
bool FMinimalGameplayCueReplicationProxy::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 597–729

```
599 Операция — enum { NumBits = 5 }
600 Операция — enum { MaxNum = (1 << NumBits) -1 }
602 Объявляет — uint8 NumElements;
604 Если (Ar.IsSaving())
606   Записывает в NumElements значение ReplicatedTags.Num()
607   Если (NumElements > MaxNum)
609     Объявляет — FString Str;
610     Перебор — for (const FGameplayTag& Tag : ReplicatedTags)
612       Обновляет Str операцией += с Tag.ToString() + TEXT(" ")
614     Вызывает ABILITY_LOG(Warning, TEXT("Too many tags in ReplicatedTags on %s. %d total: %s. Dropping"), *GetPathNameSafe(Owner), NumElements, *Str)
615     Записывает в NumElements значение MaxNum
616     Вызывает ReplicatedTags.SetNum(NumElements)
619   Вызывает Ar.SerializeBits(&NumElements, NumBits)
621   Цикл — for (uint8 i=0; i < NumElements; ++i)
623     Вызывает ReplicatedTags[i].NetSerialize(Ar, Map, bOutSuccess)
624     Если (ReplicatedLocations[i].IsZero())
626       Объявляет — bool bHasLocation = false;
627       Операция — Ar << bHasLocation
629     Иначе
631       Объявляет — bool bHasLocation = true;
632       Операция — Ar << bHasLocation
633       Вызывает ReplicatedLocations[i].NetSerialize(Ar, Map, bOutSuccess)
637 Иначе
640   Объявляет — bool UpdateOwnerTagMap = Owner != nullptr;
641   Если (bRequireNonOwningNetConnection && Owner)
643     Если (AActor* OwningActor = Owner->GetOwner())
646       Если (UNetConnection* OwnerNetConnection = OwningActor->GetNetConnection())
648         Если (OwnerNetConnection == CastChecked<UPackageMapClient>(Map)->GetConnection())
650           Записывает в UpdateOwnerTagMap значение false
657   Записывает в NumElements значение 0
658   Вызывает Ar.SerializeBits(&NumElements, NumBits)
660   Записывает в LocalTags значение MoveTemp(ReplicatedTags)
661   Вызывает LocalBitMask.Init(true, LocalTags.Num())
663   Вызывает ReplicatedTags.SetNumUninitialized(NumElements, EAllowShrinking::No)
664   Вызывает ReplicatedLocations.SetNum(NumElements, EAllowShrinking::No)
667   Объявляет — FGameplayCueParameters Parameters;
668   Вызывает InitGameplayCueParametersFunc(Parameters, Owner)
669   Объявляет — FVector OriginalLocationParameter = Parameters.Location;
671   Цикл — for (uint8 i=0; i < NumElements; ++i)
673     Объявляет — FGameplayTag& ReplicatedTag = ReplicatedTags[i];
675     Вызывает ReplicatedTag.NetSerialize(Ar, Map, bOutSuccess)
677     Объявляет — bool bHasReplicatedLocation = false;
678     Операция — Ar << bHasReplicatedLocation
679     Если (bHasReplicatedLocation)
681       Объявляет — FVector_NetQuantize& ReplicatedLocation = ReplicatedLocations[i];
682       Вызывает ReplicatedLocation.NetSerialize(Ar, Map, bOutSuccess)
683       Записывает в Parameters.Location значение ReplicatedLocation
685     Иначе
687       Записывает в Parameters.Location значение OriginalLocationParameter
690     Объявляет — int32 LocalIdx = LocalTags.IndexOfByKey(ReplicatedTag);
691     Если (LocalIdx != INDEX_NONE)
694       Записывает в LocalBitMask[LocalIdx] значение false
696     Иначе
696       Если (UpdateOwnerTagMap)
698         Записывает в bCachedModifiedOwnerTags значение true
700         Вызывает Owner->SetTagMapCount(ReplicatedTag, 1)
701         Вызывает Owner->InvokeGameplayCueEvent(ReplicatedTag, EGameplayCueEvent::WhileActive, Parameters)
704         Операция — LastSourceArrayReplicationKey++
709   Записывает в Parameters.Location значение OriginalLocationParameter
711   Если (UpdateOwnerTagMap)
713     Записывает в bCachedModifiedOwnerTags значение true
714     Цикл — for (TConstSetBitIterator<TInlineAllocator<NumInlineTags>> It(LocalBitMask); It; ++It)
716       Объявляет — FGameplayTag& RemovedTag = LocalTags[It.GetIndex()];
717       Вызывает Owner->SetTagMapCount(RemovedTag, 0)
718       Вызывает Owner->InvokeGameplayCueEvent(RemovedTag, EGameplayCueEvent::Removed, Parameters)
721       Операция — LastSourceArrayReplicationKey++
727 Записывает в bOutSuccess значение true
728 Возвращает true
```

<a id="sym-614293"></a>

## FMinimalGameplayCueReplicationProxy::RemoveAllCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueInterface.cpp, строка 731 · function

```
void FMinimalGameplayCueReplicationProxy::RemoveAllCues()
```

AST · строки 731–747

```
733 Если (!Owner || !bCachedModifiedOwnerTags)
735   Завершает вызов без значения
738 Объявляет — FGameplayCueParameters Parameters;
739 Вызывает InitGameplayCueParametersFunc(Parameters, Owner)
741 Цикл — for (int32 idx=0; idx < ReplicatedTags.Num(); ++idx)
743   Объявляет — const FGameplayTag& GameplayCueTag = ReplicatedTags[idx];
744   Вызывает Owner->SetTagMapCount(GameplayCueTag, 0)
745   Вызывает Owner->InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::Removed, Parameters)
```

<a id="sym-614294"></a>

## UGameplayCueManager::UGameplayCueManager

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 64 · function

```
UGameplayCueManager::UGameplayCueManager(const FObjectInitializer & PCIP)
```

AST · строки 64–71

```
65 Инициализирует — : Super(PCIP)
67 Ветка препроцессора — #if WITH_EDITOR
68   Записывает в bAccelerationMapOutdated значение true
69   Записывает в EditorObjectLibraryFullyInitialized значение false
```

<a id="sym-614295"></a>

## UGameplayCueManager::OnCreated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 73 · function

```
void UGameplayCueManager::OnCreated()
```

AST · строки 73–89

```
75 Вызывает FWorldDelegates::OnPostWorldCleanup.AddUObject(this, &UGameplayCueManager::OnPostWorldCleanup)
76 Вызывает FNetworkReplayDelegates::OnPreScrub.AddUObject(this, &UGameplayCueManager::OnPreReplayScrub)
78 Ветка препроцессора — #if WITH_EDITOR
79   Если (GIsRunning)
82     Вызывает OnEngineInitComplete()
84   Иначе
86     Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddUObject(this, &UGameplayCueManager::OnEngineInitComplete)
```

<a id="sym-614296"></a>

## UGameplayCueManager::OnEngineInitComplete

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 91 · function

```
void UGameplayCueManager::OnEngineInitComplete()
```

AST · строки 91–106

```
93 Ветка препроцессора — #if WITH_EDITOR
94   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddUObject(this, &UGameplayCueManager::OnEngineInitComplete)
95   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
96   Вызывает AssetRegistryModule.Get().OnInMemoryAssetCreated().AddUObject(this, &UGameplayCueManager::HandleAssetAdded)
97   Вызывает AssetRegistryModule.Get().OnInMemoryAssetDeleted().AddUObject(this, &UGameplayCueManager::HandleAssetDeleted)
98   Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddUObject(this, &UGameplayCueManager::HandleAssetRenamed)
99   Вызывает FWorldDelegates::OnPreWorldInitialization.AddUObject(this, &UGameplayCueManager::ReloadObjectLibrary)
101   Если (GIsEditor)
103     Вызывает InitializeEditorObjectLibrary()
```

<a id="sym-614297"></a>

## IsDedicatedServerForGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 108 · function

```
bool IsDedicatedServerForGameplayCue()
```

AST · строки 108–117

```
110 Ветка препроцессора — #if WITH_EDITOR
112   Возвращает GEngine->ShouldAbsorbCosmeticOnlyEvent()
113   Ветка препроцессора — #else
115     Возвращает IsRunningDedicatedServer()
```

<a id="sym-614298"></a>

## UGameplayCueManager::HandleGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 120 · function

```
void UGameplayCueManager::HandleGameplayCues(AActor * TargetActor,const FGameplayTagContainer & GameplayCueTags,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters,EGameplayCueExecutionOptions Options)
```

AST · строки 120–139

```
122 Ветка препроцессора — #if WITH_EDITOR
123   Если (GIsEditor && TargetActor == nullptr && UGameplayCueManager::PreviewComponent)
125     Записывает в TargetActor значение GetMutableDefault<AActor>()
129 Если (!(Options & EGameplayCueExecutionOptions::IgnoreSuppression) && ShouldSuppressGameplayCues(TargetActor))
131   Завершает вызов без значения
134 Цикл — for (auto It = GameplayCueTags.CreateConstIterator(); It; ++It)
136   Записывает в Parameters.OriginalTag значение *It
137   Вызывает HandleGameplayCue(TargetActor, *It, EventType, Parameters, Options)
```

<a id="sym-614299"></a>

## UGameplayCueManager::HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 141 · function

```
void UGameplayCueManager::HandleGameplayCue(AActor * TargetActor,FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters,EGameplayCueExecutionOptions Options)
```

AST · строки 141–176

```
143 Ветка препроцессора — #if WITH_SERVER_CODE
144   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GameplayCueManager_HandleGameplayCue)
147 Ветка препроцессора — #if WITH_EDITOR
148   Если (RuntimeGameplayCueObjectLibrary.bHasBeenInitialized == false && ShouldDeferScanningRuntimeLibraries())
150     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
151     Если (AssetRegistryModule.Get().IsGathering())
153       Вызывает ABILITY_LOG(Warning, TEXT("Waiting for AR scan in HandleGameplayCue..."))
155       Вызывает AssetRegistryModule.Get().WaitForCompletion()
159   Если (GIsEditor && TargetActor == nullptr && UGameplayCueManager::PreviewComponent)
161     Записывает в TargetActor значение Cast<AActor>(AActor::StaticClass()->GetDefaultObject())
165 Если (!(Options & EGameplayCueExecutionOptions::IgnoreSuppression) && ShouldSuppressGameplayCues(TargetActor))
167   Завершает вызов без значения
170 Если (!(Options & EGameplayCueExecutionOptions::IgnoreTranslation))
172   Вызывает TranslateGameplayCue(GameplayCueTag, TargetActor, Parameters)
175 Вызывает RouteGameplayCue(TargetActor, GameplayCueTag, EventType, Parameters, Options)
```

<a id="sym-614300"></a>

## UGameplayCueManager::ShouldSuppressGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 178 · function

```
bool UGameplayCueManager::ShouldSuppressGameplayCues(AActor * TargetActor)
```

AST · строки 178–189

```
180 Если (DisableGameplayCues || !TargetActor || (GameplayCueRunOnDedicatedServer == 0 && IsDedicatedServerForGameplayCue()))
184   Возвращает true
187 Возвращает false
```

<a id="sym-614301"></a>

## UGameplayCueManager::RouteGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 191 · function

```
void UGameplayCueManager::RouteGameplayCue(AActor * TargetActor,FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters,EGameplayCueExecutionOptions Options)
```

AST · строки 191–251

```
193 Ветка препроцессора — #if WITH_SERVER_CODE
194   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GameplayCueManager_RouteGameplayCue)
197 Если (!Parameters.OriginalTag.IsValid())
199   Записывает в Parameters.OriginalTag значение GameplayCueTag
203 Объявляет — IGameplayCueInterface* GameplayCueInterface = !(Options & EGameplayCueExecutionOptions::IgnoreInterfaces) ? Cast<IGameplayCueInterface>(TargetActor) : nullptr;
204 Объявляет — bool bAcceptsCue = true;
205 Если (GameplayCueInterface)
207   Записывает в bAcceptsCue значение GameplayCueInterface->ShouldAcceptGameplayCue(TargetActor, GameplayCueTag, EventType, Parameters)
210 Ветка препроцессора — #if !UE_BUILD_SHIPPING
211   Если (OnRouteGameplayCue.IsBound())
213     Вызывает OnRouteGameplayCue.Broadcast(TargetActor, GameplayCueTag, EventType, Parameters, Options)
217 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
218   Если (DisplayGameplayCues && !(Options & EGameplayCueExecutionOptions::IgnoreDebug))
220     Объявляет — FString DebugStr = FString::Printf(TEXT("[%s] %s - %s"), *GetNameSafe(TargetActor), *GameplayCueTag.ToString(), *EGameplayCueEventToString(EventType) );
221     Объявляет — FColor DebugColor = EventType == EGameplayCueEvent::Removed ? FColor::Red : FColor::Green;
222     Вызывает DrawDebugString(TargetActor->GetWorld(), FVector(0.f, 0.f, -10.0f * static_cast<int>(EventType)), DebugStr, TargetActor, DebugColor, DisplayGameplayCueDuration)
223     Вызывает ABILITY_LOG(Display, TEXT("%s"), *DebugStr)
227 Записывает в CurrentWorld значение TargetActor->GetWorld()
230 Если (!GetWorld() || GetWorld()->bIsTearingDown)
232   Завершает вызов без значения
236 Если (bAcceptsCue && !(Options & EGameplayCueExecutionOptions::IgnoreNotifies))
238   Вызывает RuntimeGameplayCueObjectLibrary.CueSet->HandleGameplayCue(TargetActor, GameplayCueTag, EventType, Parameters)
242 Если (GameplayCueInterface && bAcceptsCue)
244   Вызывает GameplayCueInterface->HandleGameplayCue(TargetActor, GameplayCueTag, EventType, Parameters)
248 Вызывает TargetActor->ForceNetUpdate()
250 Записывает в CurrentWorld значение nullptr
```

<a id="sym-614302"></a>

## UGameplayCueManager::TranslateGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 253 · function

```
void UGameplayCueManager::TranslateGameplayCue(FGameplayTag & Tag,AActor * TargetActor,const FGameplayCueParameters & Parameters)
```

AST · строки 253–260

```
255 Ветка препроцессора — #if WITH_SERVER_CODE
256   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GameplayCueManager_TranslateGameplayCue)
259 Вызывает TranslationManager.TranslateTag(Tag, TargetActor, Parameters)
```

<a id="sym-614303"></a>

## UGameplayCueManager::AddGameplayCue_NonReplicated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 262 · function

```
void UGameplayCueManager::AddGameplayCue_NonReplicated(AActor * Target,const FGameplayTag GameplayCueTag,const FGameplayCueParameters & Parameters)
```

AST · строки 262–274

```
264 Если (UAbilitySystemComponent* ASC = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(Target))
266   Вызывает ASC->AddLooseGameplayTag(GameplayCueTag)
269 Если (UGameplayCueManager* GCM = UAbilitySystemGlobals::Get().GetGameplayCueManager())
271   Вызывает GCM->HandleGameplayCue(Target, GameplayCueTag, EGameplayCueEvent::OnActive, Parameters)
272   Вызывает GCM->HandleGameplayCue(Target, GameplayCueTag, EGameplayCueEvent::WhileActive, Parameters)
```

<a id="sym-614304"></a>

## UGameplayCueManager::RemoveGameplayCue_NonReplicated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 276 · function

```
void UGameplayCueManager::RemoveGameplayCue_NonReplicated(AActor * Target,const FGameplayTag GameplayCueTag,const FGameplayCueParameters & Parameters)
```

AST · строки 276–287

```
278 Если (UAbilitySystemComponent* ASC = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(Target))
280   Вызывает ASC->RemoveLooseGameplayTag(GameplayCueTag)
283 Если (UGameplayCueManager* GCM = UAbilitySystemGlobals::Get().GetGameplayCueManager())
285   Вызывает GCM->HandleGameplayCue(Target, GameplayCueTag, EGameplayCueEvent::Removed, Parameters)
```

<a id="sym-614305"></a>

## UGameplayCueManager::ExecuteGameplayCue_NonReplicated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 289 · function

```
void UGameplayCueManager::ExecuteGameplayCue_NonReplicated(AActor * Target,const FGameplayTag GameplayCueTag,const FGameplayCueParameters & Parameters)
```

AST · строки 289–295

```
291 Если (UGameplayCueManager* GCM = UAbilitySystemGlobals::Get().GetGameplayCueManager())
293   Вызывает GCM->HandleGameplayCue(Target, GameplayCueTag, EGameplayCueEvent::Executed, Parameters)
```

<a id="sym-614306"></a>

## UGameplayCueManager::EndGameplayCuesFor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 297 · function

```
void UGameplayCueManager::EndGameplayCuesFor(AActor * TargetActor)
```

AST · строки 297–309

```
300 Объявляет — TArray<TObjectPtr<AActor>> Children = TargetActor->Children;
301 Перебор — for (AActor* Child : Children)
303   Объявляет — AGameplayCueNotify_Actor* NotifyActor = Cast<AGameplayCueNotify_Actor>(Child);
304   Если (NotifyActor)
306     Вызывает NotifyActor->OnOwnerDestroyed(TargetActor)
```

<a id="sym-614307"></a>

## UGameplayCueManager::IsGameplayCueRecylingEnabled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 317 · function

```
bool UGameplayCueManager::IsGameplayCueRecylingEnabled()
```

Результат определяет оператор > для левого операнда GameplayCueActorRecycle и правого операнда 0.

AST · строки 317–320

```
319 Возвращает GameplayCueActorRecycle > 0
```

<a id="sym-614308"></a>

## UGameplayCueManager::ShouldSyncLoadMissingGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 322 · function

```
bool UGameplayCueManager::ShouldSyncLoadMissingGameplayCues() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 322–325

```
324 Возвращает false
```

<a id="sym-614309"></a>

## UGameplayCueManager::ShouldAsyncLoadMissingGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 327 · function

```
bool UGameplayCueManager::ShouldAsyncLoadMissingGameplayCues() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 327–330

```
329 Возвращает true
```

<a id="sym-614310"></a>

## UGameplayCueManager::IsAsyncLoadingGameplayCueNotifyClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 332 · function

```
bool UGameplayCueManager::IsAsyncLoadingGameplayCueNotifyClass(const FSoftObjectPath & CueNotifyClass) const
```

Возвращает результат AsyncLoadPendingGameplayCues.Contains с аргументами CueNotifyClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает AsyncLoadPendingGameplayCues.Contains(CueNotifyClass)
```

<a id="sym-614311"></a>

## UGameplayCueManager::HandleMissingGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 337 · function

```
bool UGameplayCueManager::HandleMissingGameplayCue(UGameplayCueSet * OwningSet,struct FGameplayCueNotifyData & CueData,AActor * TargetActor,EGameplayCueEvent::Type EventType,FGameplayCueParameters & Parameters)
```

AST · строки 337–377

```
339 Если (ShouldSyncLoadMissingGameplayCues())
341   Записывает в CueData.LoadedGameplayCueClass значение Cast<UClass>(StreamableManager.LoadSynchronous(CueData.GameplayCueNotifyObj, false))
343   Если (CueData.LoadedGameplayCueClass)
345     Вызывает ABILITY_LOG(Display, TEXT("GameplayCueNotify %s was not loaded when GameplayCue was invoked, did synchronous load."), *CueData.GameplayCueNotifyObj.ToString())
346     Возвращает true
348   Иначе
350     Вызывает ABILITY_LOG(Warning, TEXT("Late load of GameplayCueNotify %s failed!"), *CueData.GameplayCueNotifyObj.ToString())
353 Иначе
353   Если (ShouldAsyncLoadMissingGameplayCues())
355     Объявляет — const bool bStartAsyncLoad = !IsAsyncLoadingGameplayCueNotifyClass(CueData.GameplayCueNotifyObj);
356     Объявляет — const FAsyncLoadPendingGameplayCue PendingCue(TWeakObjectPtr<UGameplayCueSet>(OwningSet), CueData.GameplayCueTag, MakeWeakObjectPtr(TargetActor), EventType, Parameters);
357     Если (bStartAsyncLoad)
359       Вызывает ABILITY_LOG(Display, TEXT("Deferred gameplay cue with tag '%s' and event type '%d' until GCN class '%s' is loaded (started async loading)."), *CueData.GameplayCueTag.ToString(), int32(EventType), *CueData.GameplayCueNotifyObj.ToString())
362       Объявляет — TArray<FAsyncLoadPendingGameplayCue>& PendingEvents = AsyncLoadPendingGameplayCues.Add(CueData.GameplayCueNotifyObj);
363       Вызывает PendingEvents.Add(PendingCue)
366       Вызывает StreamableManager.RequestAsyncLoad(CueData.GameplayCueNotifyObj, FStreamableDelegate::CreateUObject(this, &UGameplayCueManager::OnMissingCueAsyncLoadComplete, CueData.GameplayCueNotifyObj))
368     Иначе
370       Вызывает ABILITY_LOG(Display, TEXT("Deferred gameplay cue with tag '%s' and event type '%d' until GCN class '%s' finishes async loading (already loading)."), *CueData.GameplayCueTag.ToString(), int32(EventType), *CueData.GameplayCueNotifyObj.ToString())
373       Вызывает AsyncLoadPendingGameplayCues[CueData.GameplayCueNotifyObj].Add(PendingCue)
376 Возвращает false
```

<a id="sym-614312"></a>

## UGameplayCueManager::OnMissingCueAsyncLoadComplete

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 379 · function

```
void UGameplayCueManager::OnMissingCueAsyncLoadComplete(FSoftObjectPath LoadedNotifyClass)
```

AST · строки 379–431

```
381 Если (!LoadedNotifyClass.ResolveObject())
384   Вызывает ABILITY_LOG(Warning, TEXT("Late load of GameplayCueNotify %s failed!"), *LoadedNotifyClass.ToString())
385   Завершает вызов без значения
388 Если (ensureMsgf(AsyncLoadPendingGameplayCues.Contains(LoadedNotifyClass), TEXT("Expected an entry for '%s' that was created when async loading for it started"), *LoadedNotifyClass.ToString()))
392   Объявляет — TArray<FAsyncLoadPendingGameplayCue> PendingEventsCopy = MoveTemp(AsyncLoadPendingGameplayCues[LoadedNotifyClass]);
393   Вызывает AsyncLoadPendingGameplayCues.Remove(LoadedNotifyClass)
395   Вызывает ABILITY_LOG(Display, TEXT("Finished async loading GameplayCueNotify class '%s'. Executing %d deferred gameplay cues."), *LoadedNotifyClass.ToString(), PendingEventsCopy.Num())
398   Перебор — for (const FAsyncLoadPendingGameplayCue& PendingEvent : PendingEventsCopy)
401     Если (PendingEvent.OwningSet.IsValid())
403       Записывает в CurrentWorld значение PendingEvent.TargetActor.IsValid() ? PendingEvent.TargetActor->GetWorld() : nullptr
404       Если (!CurrentWorld)
407         Объявляет — const AActor* CueInstigator = PendingEvent.Parameters.GetInstigator();
408         Записывает в CurrentWorld значение CueInstigator ? CueInstigator->GetWorld() : nullptr
409         Если (!CurrentWorld)
411           Объявляет — const AActor* EffectCauser = PendingEvent.Parameters.GetEffectCauser();
412           Записывает в CurrentWorld значение EffectCauser ? EffectCauser->GetWorld() : nullptr
417       Если (!GetWorld() || GetWorld()->bIsTearingDown)
419         Вызывает ABILITY_LOG(Verbose, TEXT("Skipping deferred gameplay cue due to invalid world. GCN class: %s | GameplayCueTag: %s | EventType: %d"), *LoadedNotifyClass.ToString(), *PendingEvent.GameplayCueTag.ToString(), int32(PendingEvent.EventType))
420         Переходит к следующей итерации — continue;
424       Вызывает ABILITY_LOG(Verbose, TEXT("Executing deferred gameplay cue. GCN class: %s | GameplayCueTag: %s | EventType: %d"), *LoadedNotifyClass.ToString(), *PendingEvent.GameplayCueTag.ToString(), int32(PendingEvent.EventType))
425       Вызывает PendingEvent.OwningSet->HandleGameplayCue(PendingEvent.TargetActor.Get(), PendingEvent.GameplayCueTag, PendingEvent.EventType, PendingEvent.Parameters)
427       Записывает в CurrentWorld значение nullptr
```

<a id="sym-614313"></a>

## UGameplayCueManager::FindExistingCueOnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 433 · function

```
AGameplayCueNotify_Actor * UGameplayCueManager::FindExistingCueOnActor(const AActor & TargetActor,const TSubclassOf<AGameplayCueNotify_Actor> & CueClass,const FGameplayCueParameters & Parameters) const
```

AST · строки 433–458

```
435 Перебор — for (AActor* Child : TargetActor.Children)
437   Если (IsValid(Child) && Child->IsA(CueClass))
439     Объявляет — AGameplayCueNotify_Actor* ChildNotify = CastChecked<AGameplayCueNotify_Actor>(Child);
442     Если (ChildNotify->GameplayCuePendingRemove())
444       Вызывает UE_LOGF(LogAbilitySystem, Verbose, "FindExistingCueActor considered %ls, but it was pending remove", *GetNameSafe(ChildNotify))
445       Переходит к следующей итерации — continue;
448     Объявляет — const bool bInstigatorMatches = !ChildNotify->bUniqueInstancePerInstigator || ChildNotify->CueInstigator == Parameters.GetInstigator();
449     Объявляет — const bool bSourceMatches = !ChildNotify->bUniqueInstancePerSourceObject || ChildNotify->CueSourceObject == Parameters.GetSourceObject();
450     Если (bInstigatorMatches && bSourceMatches)
452       Возвращает ChildNotify
457 Возвращает nullptr
```

<a id="sym-614314"></a>

## UGameplayCueManager::GetInstancedCueActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 460 · function

```
AGameplayCueNotify_Actor * UGameplayCueManager::GetInstancedCueActor(AActor * TargetActor,UClass * GameplayCueNotifyActorClass,const FGameplayCueParameters & Parameters)
```

AST · строки 460–537

```
462 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GameplayCueManager_GetInstancedCueActor)
464 Объявляет — const TSubclassOf<AGameplayCueNotify_Actor> CueClass = GameplayCueNotifyActorClass;
465 Если (!ensure(TargetActor) || !ensure(CueClass))
467   Вызывает UE_LOGF(LogAbilitySystem, Error, "GetInstancedCueActor called with invalid parameters (TargetActor = %ls, CueClass = %ls)", *GetNameSafe(TargetActor), *GetNameSafe(GameplayCueNotifyActorClass))
468   Возвращает nullptr
471 Если (TargetActor && TargetActor->GetActorTransform().ContainsNaN())
473   Вызывает UE_LOGF(LogAbilitySystem, Error, "GetInstancedCueActor called with invalid target actor transform (TargetActor = %ls)", *GetNameSafe(TargetActor))
474   Возвращает nullptr
481 Вызывает UE_CLOGF(WITH_EDITOR && TargetActor->HasAnyFlags(RF_ClassDefaultObject), LogAbilitySystem, Warning, "Adding %ls to CDO %ls. This used to be explicitly disallowed.", *GetNameSafe(CueClass), *GetNameSafe(TargetActor))
483 Объявляет — UWorld* World = TargetActor->GetWorld();
484 Если (!World)
486   Вызывает UE_LOGF(LogAbilitySystem, Warning, "GetInstancedCueActor called on TargetActor %ls which did not belong to a world (is it a CDO or being destroyed?)", *GetNameSafe(TargetActor))
487   Возвращает nullptr
489 Вызывает UE_CLOGF(CurrentWorld != World, LogAbilitySystem, Error, "GetInstancedCueActor had CurrentWorld set to %ls but TargetActor is in World %ls", *GetNameSafe(CurrentWorld), *GetNameSafe(World))
492 Объявляет — AGameplayCueNotify_Actor* ExistingCueOnActor = FindExistingCueOnActor(*TargetActor, CueClass, Parameters);
493 Если (ExistingCueOnActor)
495   Записывает в ExistingCueOnActor->CueInstigator значение Parameters.GetInstigator()
496   Записывает в ExistingCueOnActor->CueSourceObject значение Parameters.GetSourceObject()
497   Возвращает ExistingCueOnActor
500 Объявляет — const bool bUseActorRecycling = (GameplayCueActorRecycle > 0);
501 Если (bUseActorRecycling)
503   Если (AGameplayCueNotify_Actor* RecycledCue = FindRecycledCue(CueClass, *World))
505     Записывает в RecycledCue->bInRecycleQueue значение false
506     Вызывает RecycledCue->SetOwner(TargetActor)
507     Вызывает RecycledCue->SetActorLocationAndRotation(TargetActor->GetActorLocation(), TargetActor->GetActorRotation())
508     Вызывает RecycledCue->ReuseAfterRecycle()
509     Записывает в RecycledCue->CueInstigator значение Parameters.GetInstigator()
510     Записывает в RecycledCue->CueSourceObject значение Parameters.GetSourceObject()
512     Вызывает UE_CLOGF((GameplayCueActorRecycleDebug > 0), LogAbilitySystem, Display, "GetInstancedCueActor reusing Recycled CueActor: %ls", *GetNameSafe(RecycledCue))
514     Ветка препроцессора — #if WITH_EDITOR
516       Объявляет — ISequenceRecorder& SequenceRecorder = FModuleManager::LoadModuleChecked<ISequenceRecorder>("SequenceRecorder");
517       Вызывает SequenceRecorder.NotifyActorStartRecording(RecycledCue)
520     Возвращает RecycledCue
525 Объявляет — FActorSpawnParameters SpawnParams;
526 Записывает в SpawnParams.Owner значение TargetActor
527 Записывает в SpawnParams.OverrideLevel значение World->PersistentLevel
528 Объявляет — AGameplayCueNotify_Actor* SpawnedCue = World->SpawnActor<AGameplayCueNotify_Actor>(CueClass, TargetActor->GetActorLocation(), TargetActor->GetActorRotation(), SpawnParams);
529 Если (ensureMsgf(SpawnedCue != nullptr, TEXT("[%s] - Failed to spawn the cue actor! Check the log for a potential reason spawn actor failed!"), ANSI_TO_TCHAR(__FUNCTION__)))
531   Записывает в SpawnedCue->CueInstigator значение Parameters.GetInstigator()
532   Записывает в SpawnedCue->CueSourceObject значение Parameters.GetSourceObject()
535 Вызывает UE_CLOGF(LogGameplayCueActorSpawning > 0, LogAbilitySystem, Warning, "Spawned Gameplay Cue Notify Actor: %ls (instance %ls)", *CueClass->GetName(), *GetNameSafe(SpawnedCue))
536 Возвращает SpawnedCue
```

<a id="sym-614315"></a>

## UGameplayCueManager::FindRecycledCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 539 · function

```
AGameplayCueNotify_Actor * UGameplayCueManager::FindRecycledCue(const TSubclassOf<AGameplayCueNotify_Actor> & CueClass,const UWorld & FindInWorld)
```

AST · строки 539–564

```
541 Объявляет — FPreallocationInfo& Info = GetPreallocationInfo(&FindInWorld);
542 Объявляет — FGameplayCueNotifyActorArray* PreallocatedList = Info.PreallocatedInstances.Find(CueClass);
543 Если (!PreallocatedList)
546   Возвращает nullptr
549 Цикл с условием — while (PreallocatedList->Actors.Num() > 0)
551   Объявляет — AGameplayCueNotify_Actor* RecycledCue = PreallocatedList->Actors.Pop(EAllowShrinking::No);
554   Если (IsValid(RecycledCue))
556     Возвращает RecycledCue
560   Вызывает ensureMsgf(FindInWorld.IsPlayingReplay(), TEXT("RecycledCue is pending kill, garbage or null: %s."), *GetNameSafe(RecycledCue))
563 Возвращает nullptr
```

<a id="sym-614316"></a>

## UGameplayCueManager::NotifyGameplayCueActorFinished

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 566 · function

```
void UGameplayCueManager::NotifyGameplayCueActorFinished(AGameplayCueNotify_Actor * Actor)
```

AST · строки 566–622

```
568 Если (!IsValid(Actor))
570   Вызывает ensureMsgf(GetWorld() && GetWorld()->IsPlayingReplay(), TEXT("GameplayCueNotify %s is pending kill or garbage in ::NotifyGameplayCueActorFinished (and not in network demo)"), *GetNameSafe(Actor))
571   Завершает вызов без значения
574 Объявляет — bool bUseActorRecycling = (GameplayCueActorRecycle > 0);
576 Ветка препроцессора — #if WITH_EDITOR
578   Если (Actor->GetWorld()->IsPreviewWorld())
580     Записывает в bUseActorRecycling значение false
584 Если (bUseActorRecycling)
586   Если (Actor->bInRecycleQueue)
590     Завершает вызов без значения
593   Вызывает UE_CLOGF((GameplayCueActorRecycleDebug > 0), LogAbilitySystem, Warning, "Recycling CueActor %ls", *GetNameSafe(Actor))
595   Если (Actor->Recycle())
598     Записывает в Actor->bInRecycleQueue значение true
600     Объявляет — FPreallocationInfo& Info = GetPreallocationInfo(Actor->GetWorld());
601     Объявляет — FGameplayCueNotifyActorArray& PreAllocatedList = Info.PreallocatedInstances.FindOrAdd(Actor->GetClass());
604     Если (ensureMsgf(PreAllocatedList.Actors.Contains(Actor)==false, TEXT("GC Actor PreallocationList already contains Actor %s"), *GetNameSafe(Actor)))
606       Вызывает PreAllocatedList.Actors.Push(Actor)
609     Ветка препроцессора — #if WITH_EDITOR
611       Объявляет — ISequenceRecorder& SequenceRecorder = FModuleManager::LoadModuleChecked<ISequenceRecorder>("SequenceRecorder");
612       Вызывает SequenceRecorder.NotifyActorStopRecording(Actor)
614     Завершает вызов без значения
617   Вызывает UE_CLOGF((GameplayCueActorRecycleDebug > 0), LogAbilitySystem, Error, "Could not Recycle CueActor %ls, Destroying", *GetNameSafe(Actor))
621 Вызывает Actor->Destroy()
```

<a id="sym-614317"></a>

## UGameplayCueManager::NotifyGameplayCueActorEndPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 624 · function

```
void UGameplayCueManager::NotifyGameplayCueActorEndPlay(AGameplayCueNotify_Actor * Actor)
```

AST · строки 624–632

```
626 Если (Actor && Actor->bInRecycleQueue)
628   Объявляет — FPreallocationInfo& Info = GetPreallocationInfo(Actor->GetWorld());
629   Объявляет — FGameplayCueNotifyActorArray& PreAllocatedList = Info.PreallocatedInstances.FindOrAdd(Actor->GetClass());
630   Вызывает PreAllocatedList.Actors.Remove(Actor)
```

<a id="sym-614318"></a>

## UGameplayCueManager::ShouldSyncScanRuntimeObjectLibraries

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 636 · function

```
bool UGameplayCueManager::ShouldSyncScanRuntimeObjectLibraries() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 636–640

```
639 Возвращает true
```

<a id="sym-614319"></a>

## UGameplayCueManager::ShouldSyncLoadRuntimeObjectLibraries

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 641 · function

```
bool UGameplayCueManager::ShouldSyncLoadRuntimeObjectLibraries() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 641–645

```
644 Возвращает false
```

<a id="sym-614320"></a>

## UGameplayCueManager::ShouldAsyncLoadRuntimeObjectLibraries

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 646 · function

```
bool UGameplayCueManager::ShouldAsyncLoadRuntimeObjectLibraries() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 646–650

```
649 Возвращает true
```

<a id="sym-614321"></a>

## UGameplayCueManager::ShouldDeferScanningRuntimeLibraries

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 652 · function

```
bool UGameplayCueManager::ShouldDeferScanningRuntimeLibraries() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 652–655

```
654 Возвращает false
```

<a id="sym-614322"></a>

## UGameplayCueManager::InitializeRuntimeObjectLibrary

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 657 · function

```
void UGameplayCueManager::InitializeRuntimeObjectLibrary()
```

AST с фрагментами · строки 657–690

```
659 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
660 Если (AssetRegistryModule.Get().IsGathering() && ShouldDeferScanningRuntimeLibraries())
662   Вызывает ABILITY_LOG(Display, TEXT("Asset registry still gathering. Deferring InitializeRuntimeObjectLibrary."))
663   Если (!AssetRegistryModule.Get().OnKnownGathersComplete().IsBoundToObject(this))
665     Вызывает AssetRegistryModule.Get().OnKnownGathersComplete().AddUObject(this, &UGameplayCueManager::InitializeRuntimeObjectLibrary)
667   Завершает вызов без значения
670 Вызывает ABILITY_LOG(Display, TEXT("Processing InitializeRuntimeObjectLibrary."))
672 Вызывает AssetRegistryModule.Get().OnKnownGathersComplete().RemoveAll(this)
674 Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Initializing GameplayCueManager Runtime Object Library"))
676 Записывает в RuntimeGameplayCueObjectLibrary.Paths значение GetAlwaysLoadedGameplayCuePaths()
677 Если (RuntimeGameplayCueObjectLibrary.CueSet == nullptr)
679   Записывает в RuntimeGameplayCueObjectLibrary.CueSet значение NewObject<UGameplayCueSet>(this, TEXT("GlobalGameplayCueSet"))
682 Вызывает RuntimeGameplayCueObjectLibrary.CueSet->Empty()
683 Записывает в RuntimeGameplayCueObjectLibrary.bHasBeenInitialized значение true
685 Записывает в RuntimeGameplayCueObjectLibrary.bShouldSyncScan значение ShouldSyncScanRuntimeObjectLibraries()
686 Записывает в RuntimeGameplayCueObjectLibrary.bShouldSyncLoad значение ShouldSyncLoadRuntimeObjectLibraries()
687 Записывает в RuntimeGameplayCueObjectLibrary.bShouldAsyncLoad значение ShouldAsyncLoadRuntimeObjectLibraries()
689 Вызывает InitObjectLibrary(RuntimeGameplayCueObjectLibrary)
```

<a id="sym-614323"></a>

## UGameplayCueManager::InitializeEditorObjectLibrary

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 693 · function

```
void UGameplayCueManager::InitializeEditorObjectLibrary()
```

AST с фрагментами · строки 693–731

```
695 Вызывает SCOPE_LOG_TIME_IN_SECONDS(*FString::Printf(TEXT("UGameplayCueManager::InitializeEditorObjectLibrary")), nullptr)
697 Записывает в EditorGameplayCueObjectLibrary.Paths значение GetValidGameplayCuePaths()
698 Если (EditorGameplayCueObjectLibrary.CueSet == nullptr)
700   Записывает в EditorGameplayCueObjectLibrary.CueSet значение NewObject<UGameplayCueSet>(this, TEXT("EditorGameplayCueSet"))
703 Вызывает EditorGameplayCueObjectLibrary.CueSet->Empty()
704 Записывает в EditorGameplayCueObjectLibrary.bHasBeenInitialized значение true
707 Записывает в EditorGameplayCueObjectLibrary.bShouldSyncScan значение IsRunningCommandlet()
708 Записывает в EditorGameplayCueObjectLibrary.bShouldAsyncLoad значение false
709 Записывает в EditorGameplayCueObjectLibrary.bShouldSyncLoad значение false
711 Вызывает InitObjectLibrary(EditorGameplayCueObjectLibrary)
713 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
714 Если ( AssetRegistryModule.Get().IsLoadingAssets() )
717   Объявляет — static FDelegateHandle DoOnce = AssetRegistryModule.Get().OnFilesLoaded().AddUObject(this, &UGameplayCueManager::InitializeEditorObjectLibrary);
720 Иначе
722   Записывает в EditorObjectLibraryFullyInitialized значение true
723   Если (EditorPeriodicUpdateHandle.IsValid())
725     Вызывает GEditor->GetTimerManager()->ClearTimer(EditorPeriodicUpdateHandle)
726     Вызывает EditorPeriodicUpdateHandle.Invalidate()
730 Вызывает OnEditorObjectLibraryUpdated.Broadcast()
```

<a id="sym-614324"></a>

## UGameplayCueManager::RequestPeriodicUpdateOfEditorObjectLibraryWhileWaitingOnAssetRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 733 · function

```
void UGameplayCueManager::RequestPeriodicUpdateOfEditorObjectLibraryWhileWaitingOnAssetRegistry()
```

AST · строки 733–740

```
736 Если (!EditorObjectLibraryFullyInitialized && !EditorPeriodicUpdateHandle.IsValid())
738   Вызывает GEditor->GetTimerManager()->SetTimer( EditorPeriodicUpdateHandle, FTimerDelegate::CreateUObject(this, &UGameplayCueManager::InitializeEditorObjectLibrary), 15.f, true)
```

<a id="sym-614325"></a>

## UGameplayCueManager::ReloadObjectLibrary

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 742 · function

```
void UGameplayCueManager::ReloadObjectLibrary(UWorld * World,const UWorld::InitializationValues IVS)
```

AST · строки 742–748

```
744 Если (bAccelerationMapOutdated)
746   Вызывает RefreshObjectLibraries()
```

<a id="sym-614326"></a>

## UGameplayCueManager::GetEditorObjectLibraryGameplayCueNotifyFilenames

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 750 · function

```
void UGameplayCueManager::GetEditorObjectLibraryGameplayCueNotifyFilenames(TArray<FString> & Filenames) const
```

AST · строки 750–756

```
752 Если (ensure(EditorGameplayCueObjectLibrary.CueSet))
754   Вызывает EditorGameplayCueObjectLibrary.CueSet->GetFilenames(Filenames)
```

<a id="sym-614327"></a>

## UGameplayCueManager::LoadNotifyForEditorPreview

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 758 · function

```
void UGameplayCueManager::LoadNotifyForEditorPreview(FGameplayTag GameplayCueTag)
```

AST · строки 758–764

```
760 Если (ensure(EditorGameplayCueObjectLibrary.CueSet) && ensure(RuntimeGameplayCueObjectLibrary.CueSet))
762   Вызывает EditorGameplayCueObjectLibrary.CueSet->CopyCueDataToSetForEditorPreview(GameplayCueTag, RuntimeGameplayCueObjectLibrary.CueSet)
```

<a id="sym-614328"></a>

## UGameplayCueManager::GetAlwaysLoadedGameplayCuePaths

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 768 · function

```
TArray<FString> UGameplayCueManager::GetAlwaysLoadedGameplayCuePaths()
```

AST · строки 768–771

```
770 Возвращает UAbilitySystemGlobals::Get().GetGameplayCueNotifyPaths()
```

<a id="sym-614329"></a>

## UGameplayCueManager::AddGameplayCueNotifyPath

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 773 · function

```
void UGameplayCueManager::AddGameplayCueNotifyPath(const FString & InPath,const bool bShouldRescanCueAssets)
```

AST · строки 773–786

```
775 Вызывает UAbilitySystemGlobals::Get().AddGameplayCueNotifyPath(InPath)
776 Объявляет — const bool bAlreadyExists = RuntimeGameplayCueObjectLibrary.Paths.Find(InPath) != INDEX_NONE;
777 Если (!bAlreadyExists)
779   Вызывает RuntimeGameplayCueObjectLibrary.Paths.Add(InPath)
781   Если (bShouldRescanCueAssets)
783     Вызывает InitializeRuntimeObjectLibrary()
```

<a id="sym-614330"></a>

## UGameplayCueManager::RemoveGameplayCueNotifyPath

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 788 · function

```
int32 UGameplayCueManager::RemoveGameplayCueNotifyPath(const FString & InPath,const bool bShouldRescanCueAssets)
```

AST · строки 788–801

```
790 Объявляет — int32 NumRemovedGlobal = UAbilitySystemGlobals::Get().RemoveGameplayCueNotifyPath(InPath);
791 Объявляет — int32 NumRemovedRuntime = RuntimeGameplayCueObjectLibrary.Paths.Remove(InPath);
793 Вызывает ensureMsgf(NumRemovedGlobal == NumRemovedRuntime, TEXT("Unexpected number of cue paths removed for '%s'"), *InPath)
795 Если (bShouldRescanCueAssets && NumRemovedGlobal > 0)
797   Вызывает InitializeRuntimeObjectLibrary()
800 Возвращает NumRemovedRuntime
```

<a id="sym-614331"></a>

## UGameplayCueManager::RefreshObjectLibraries

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 803 · function

```
void UGameplayCueManager::RefreshObjectLibraries()
```

AST · строки 803–818

```
805 Если (RuntimeGameplayCueObjectLibrary.bHasBeenInitialized)
807   Вызывает check(RuntimeGameplayCueObjectLibrary.CueSet)
808   Вызывает RuntimeGameplayCueObjectLibrary.CueSet->Empty()
809   Вызывает InitObjectLibrary(RuntimeGameplayCueObjectLibrary)
812 Если (EditorGameplayCueObjectLibrary.bHasBeenInitialized)
814   Вызывает check(EditorGameplayCueObjectLibrary.CueSet)
815   Вызывает EditorGameplayCueObjectLibrary.CueSet->Empty()
816   Вызывает InitObjectLibrary(EditorGameplayCueObjectLibrary)
```

<a id="sym-614332"></a>

## UGameplayCueManager::InitObjectLibrary

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 820 · function

```
TSharedPtr<FStreamableHandle> UGameplayCueManager::InitObjectLibrary(FGameplayCueObjectLibrary & Lib)
```

AST с фрагментами · строки 820–938

```
822 Объявляет — TSharedPtr<FStreamableHandle> RetVal;
824 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Loading Library"), STAT_ObjectLibrary, STATGROUP_LoadTime)
828 Если (!Lib.StaticObjectLibrary)
830   Записывает в Lib.StaticObjectLibrary значение UObjectLibrary::CreateLibrary(UGameplayCueNotify_Static::StaticClass(), true, GIsEditor && !IsRunningCommandlet())
831   Если (GIsEditor)
833     Записывает в Lib.StaticObjectLibrary->bIncludeOnlyOnDiskAssets значение IsRunningCookCommandlet()
836 Если (!Lib.ActorObjectLibrary)
838   Записывает в Lib.ActorObjectLibrary значение UObjectLibrary::CreateLibrary(AGameplayCueNotify_Actor::StaticClass(), true, GIsEditor && !IsRunningCommandlet())
839   Если (GIsEditor)
841     Записывает в Lib.ActorObjectLibrary->bIncludeOnlyOnDiskAssets значение IsRunningCookCommandlet()
845 Записывает в Lib.bHasBeenInitialized значение true
847 Ветка препроцессора — #if WITH_EDITOR
848   Записывает в bAccelerationMapOutdated значение false
851 Объявляет — FScopeCycleCounterUObject PreloadScopeActor(Lib.ActorObjectLibrary);
859 Вызывает Lib.ActorObjectLibrary->LoadBlueprintAssetDataFromPaths(Lib.Paths, Lib.bShouldSyncScan)
863 Вызывает Lib.StaticObjectLibrary->LoadBlueprintAssetDataFromPaths(Lib.Paths, Lib.bShouldSyncScan)
869 Если (Lib.bShouldSyncLoad)
871   Ветка препроцессора — #if STATS
872     Объявляет — FString PerfMessage = FString::Printf(TEXT("Fully Loaded GameplayCueNotify object library"));
873     Вызывает SCOPE_LOG_TIME_IN_SECONDS(*PerfMessage, nullptr)
875   Вызывает Lib.ActorObjectLibrary->LoadAssetsFromAssetData()
876   Вызывает Lib.StaticObjectLibrary->LoadAssetsFromAssetData()
883 Объявляет — TArray<FAssetData> ActorAssetDatas;
884 Вызывает Lib.ActorObjectLibrary->GetAssetDataList(ActorAssetDatas)
886 Объявляет — TArray<FAssetData> StaticAssetDatas;
887 Вызывает Lib.StaticObjectLibrary->GetAssetDataList(StaticAssetDatas)
889 Объявляет — TArray<FGameplayCueReferencePair> CuesToAdd;
890 Объявляет — TArray<FSoftObjectPath> AssetsToLoad;
895 Вызывает BuildCuesToAddToGlobalSet(ActorAssetDatas, GET_MEMBER_NAME_CHECKED(AGameplayCueNotify_Actor, GameplayCueName), CuesToAdd, AssetsToLoad, Lib.ShouldLoad)
896 Вызывает BuildCuesToAddToGlobalSet(StaticAssetDatas, GET_MEMBER_NAME_CHECKED(UGameplayCueNotify_Static, GameplayCueName), CuesToAdd, AssetsToLoad, Lib.ShouldLoad)
898 Объявляет — const FName PropertyName = GET_MEMBER_NAME_CHECKED(AGameplayCueNotify_Actor, GameplayCueName);
899 Вызывает check(PropertyName == GET_MEMBER_NAME_CHECKED(UGameplayCueNotify_Static, GameplayCueName))
904 Объявляет — UGameplayCueSet* SetToAddTo = Lib.CueSet;
905 Если (!SetToAddTo)
907   Записывает в SetToAddTo значение RuntimeGameplayCueObjectLibrary.CueSet
909 Вызывает check(SetToAddTo)
910 Вызывает SetToAddTo->AddCues(CuesToAdd)
915 Если (Lib.bShouldAsyncLoad)
917   Объявляет — auto ForwardLambda = [](TArray<FSoftObjectPath> AssetList, FOnGameplayCueNotifySetLoaded OnLoadedDelegate) { OnLoadedDelegate.ExecuteIfBound(AssetList); };
922   Если (AssetsToLoad.Num() > 0)
924     Объявляет — FStreamableDelegate Del = FStreamableDelegate::CreateStatic(ForwardLambda, AssetsToLoad, Lib.OnLoaded);
925     Записывает в GameplayCueAssetHandle значение StreamableManager.RequestAsyncLoad(MoveTemp(AssetsToLoad), MoveTemp(Del), Lib.AsyncPriority)
926     Записывает в RetVal значение GameplayCueAssetHandle
928   Иначе
931     Вызывает Lib.OnLoaded.ExecuteIfBound(MoveTemp(AssetsToLoad))
936 Вызывает TranslationManager.BuildTagTranslationTable()
937 Возвращает RetVal
```

<a id="sym-614333"></a>

## UGameplayCueManager::InitObjectLibrary::__anone4eee3b60102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 918 · function

```
UGameplayCueManager::InitObjectLibrary::__anone4eee3b60102(TArray<FSoftObjectPath> AssetList, FOnGameplayCueNotifySetLoaded OnLoadedDelegate)
```

Лямбда AST · строки 918–920

```
917 Захват лямбды — []
919 Вызывает OnLoadedDelegate.ExecuteIfBound(AssetList)
```

<a id="sym-614334"></a>

## UGameplayCueManager::BuildCuesToAddToGlobalSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 942 · function

```
void UGameplayCueManager::BuildCuesToAddToGlobalSet(TConstArrayView<FAssetData> AssetDataList,FName TagPropertyName,TArray<FGameplayCueReferencePair> & OutCuesToAdd,TArray<FSoftObjectPath> & OutAssetsToLoad,FShouldLoadGCNotifyDelegate ShouldLoad)
```

AST · строки 942–1011

```
944 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
946 Вызывает OutAssetsToLoad.Reserve(OutAssetsToLoad.Num() + AssetDataList.Num())
948 Перебор — for (const FAssetData& Data: AssetDataList)
950   Объявляет — const FName FoundGameplayTag = Data.GetTagValueRef<FName>(TagPropertyName);
951   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
952     Если (CVarGameplyCueAddToGlobalSetDebug->GetString().IsEmpty() == false && FoundGameplayTag.ToString().Contains(CVarGameplyCueAddToGlobalSetDebug->GetString()))
954       Вызывает ABILITY_LOG(Display, TEXT("Adding Tag %s to GlobalSet"), *FoundGameplayTag.ToString())
959   Если (ShouldLoad.IsBound() && (ShouldLoad.Execute(Data, FoundGameplayTag) == false))
961     Переходит к следующей итерации — continue;
964   Если (ShouldLoadGameplayCueAssetData(Data) == false)
966     Переходит к следующей итерации — continue;
969   Если (!FoundGameplayTag.IsNone())
971     Объявляет — const FString GeneratedClassTag = Data.GetTagValueRef<FString>(FBlueprintTags::GeneratedClassPath);
972     Если (GeneratedClassTag.IsEmpty())
974       Вызывает ABILITY_LOG(Warning, TEXT("Unable to find GeneratedClass value for AssetData %s"), *Data.GetObjectPathString())
975       Переходит к следующей итерации — continue;
978     Вызывает ABILITY_LOG(Log, TEXT("GameplayCueManager Found: %s / %s"), *FoundGameplayTag.ToString(), *GeneratedClassTag)
980     Объявляет — FGameplayTag GameplayCueTag = Manager.RequestGameplayTag(FoundGameplayTag, false);
981     Если (GameplayCueTag.IsValid())
984       Объявляет — FSoftObjectPath StringRef;
985       Вызывает StringRef.SetPath(FPackageName::ExportTextPathToObjectPath(GeneratedClassTag))
986       Объявляет — bool bFixedUpRef = StringRef.FixupCoreRedirects();
987       Если (bFixedUpRef)
989         Вызывает ABILITY_LOG(Log, TEXT("GameplayCueManager Redirected: %s -> %s"), *GeneratedClassTag, *StringRef.ToString())
992       Вызывает OutCuesToAdd.Add(FGameplayCueReferencePair(GameplayCueTag, StringRef))
994       Вызывает OutAssetsToLoad.Add(StringRef)
997       Вызывает StringRef.PostLoadPath(GetLinker())
999     Иначе
1002       Объявляет — static TSet<FName> WarnedTags;
1003       Если (WarnedTags.Contains(FoundGameplayTag) == false)
1005         Вызывает ABILITY_LOG(Warning, TEXT("Found GameplayCue tag %s in asset %s but there is no corresponding tag in the GameplayTagManager."), *FoundGameplayTag.ToString(), *Data.PackageName.ToString())
1006         Вызывает WarnedTags.Add(FoundGameplayTag)
```

<a id="sym-614335"></a>

## UGameplayCueManager::CheckForTooManyRPCs

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1016 · function

```
void UGameplayCueManager::CheckForTooManyRPCs(FName FuncName,const FGameplayCuePendingExecute & PendingCue,const FString & CueID,const FGameplayEffectContext * EffectContext)
```

AST · строки 1016–1060

```
1018 Если (GameplayCueCheckForTooManyRPCs)
1020   Объявляет — static IConsoleVariable* MaxRPCPerNetUpdateCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("net.MaxRPCPerNetUpdate"));
1021   Если (MaxRPCPerNetUpdateCVar)
1023     Объявляет — AActor* Owner = PendingCue.OwningComponent ? PendingCue.OwningComponent->GetOwner() : nullptr;
1024     Объявляет — UWorld* World = Owner ? Owner->GetWorld() : nullptr;
1025     Объявляет — UNetDriver* NetDriver = World ? World->GetNetDriver() : nullptr;
1026     Если (NetDriver)
1028       Объявляет — const int32 MaxRPCs = MaxRPCPerNetUpdateCVar->GetInt();
1029       Перебор — for (UNetConnection* ClientConnection : NetDriver->ClientConnections)
1031         Если (ClientConnection)
1033           Объявляет — UActorChannel** OwningActorChannelPtr = ClientConnection->FindActorChannel(Owner);
1034           Объявляет — TSharedRef<FObjectReplicator>* ComponentReplicatorPtr = (OwningActorChannelPtr && *OwningActorChannelPtr) ? (*OwningActorChannelPtr)->ReplicationMap.Find(PendingCue.OwningComponent) : nullptr;
1035           Если (ComponentReplicatorPtr)
1037             Объявляет — const TArray<FObjectReplicator::FRPCCallInfo>& RemoteFuncInfo = (*ComponentReplicatorPtr)->RemoteFuncInfo;
1038             Перебор — for (const FObjectReplicator::FRPCCallInfo& CallInfo : RemoteFuncInfo)
1040               Если (CallInfo.FuncName == FuncName)
1042                 Если (CallInfo.Calls > MaxRPCs)
1044                   Объявляет — const FString Instigator = EffectContext ? EffectContext->ToString() : TEXT("None");
1045                   Вызывает ABILITY_LOG(Warning, TEXT("Attempted to fire %s when no more RPCs are allowed this net update. Max:%d Cue:%s Instigator:%s Component:%s"), *FuncName.ToString(), MaxRPCs, *CueID, *Instigator, *GetPathNameSafe(PendingCue.OwningComponent))
1048                   Завершает вызов без значения
1051                 Выходит из ближайшего цикла или switch — break;
```

<a id="sym-614336"></a>

## UGameplayCueManager::OnGameplayCueNotifyAsyncLoadComplete

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1062 · function

```
void UGameplayCueManager::OnGameplayCueNotifyAsyncLoadComplete(TArray<FSoftObjectPath> AssetList)
```

AST · строки 1062–1073

```
1064 Перебор — for (FSoftObjectPath StringRef : AssetList)
1066   Объявляет — UClass* GCClass = FindObject<UClass>(nullptr, *StringRef.ToString());
1067   Если (ensure(GCClass))
1069     Вызывает LoadedGameplayCueNotifyClasses.Add(GCClass)
1070     Вызывает CheckForPreallocation(GCClass)
```

<a id="sym-614337"></a>

## UGameplayCueManager::FinishLoadingGameplayCueNotifies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1075 · function

```
int32 UGameplayCueManager::FinishLoadingGameplayCueNotifies()
```

AST · строки 1075–1079

```
1077 Объявляет — int32 NumLoadeded = 0;
1078 Возвращает NumLoadeded
```

<a id="sym-614338"></a>

## UGameplayCueManager::GetRuntimeCueSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1081 · function

```
UGameplayCueSet * UGameplayCueManager::GetRuntimeCueSet()
```

AST · строки 1081–1084

```
1083 Возвращает RuntimeGameplayCueObjectLibrary.CueSet
```

<a id="sym-614339"></a>

## UGameplayCueManager::GetGlobalCueSets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1086 · function

```
TArray<UGameplayCueSet * > UGameplayCueManager::GetGlobalCueSets()
```

AST · строки 1086–1098

```
1088 Объявляет — TArray<UGameplayCueSet*> Set;
1089 Если (RuntimeGameplayCueObjectLibrary.CueSet)
1091   Вызывает Set.Add(RuntimeGameplayCueObjectLibrary.CueSet)
1093 Если (EditorGameplayCueObjectLibrary.CueSet)
1095   Вызывает Set.Add(EditorGameplayCueObjectLibrary.CueSet)
1097 Возвращает Set
```

<a id="sym-614340"></a>

## UGameplayCueManager::GetEditorCueSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1102 · function

```
UGameplayCueSet * UGameplayCueManager::GetEditorCueSet()
```

AST · строки 1102–1105

```
1104 Возвращает EditorGameplayCueObjectLibrary.CueSet
```

<a id="sym-614341"></a>

## UGameplayCueManager::HandleAssetAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1107 · function

```
void UGameplayCueManager::HandleAssetAdded(UObject * Object)
```

AST · строки 1107–1144

```
1109 Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Object);
1110 Если (Blueprint && Blueprint->GeneratedClass)
1112   Объявляет — UGameplayCueNotify_Static* StaticCDO = Cast<UGameplayCueNotify_Static>(Blueprint->GeneratedClass->GetDefaultObject(false));
1113   Объявляет — AGameplayCueNotify_Actor* ActorCDO = Cast<AGameplayCueNotify_Actor>(Blueprint->GeneratedClass->GetDefaultObject(false));
1115   Если (StaticCDO || ActorCDO)
1117     Если (!Blueprint->GetOutermost()->HasAnyPackageFlags(PKG_ForDiffing) && VerifyNotifyAssetIsInValidPath(Blueprint->GetOuter()->GetPathName()))
1119       Объявляет — FSoftObjectPath StringRef;
1120       Вызывает StringRef.SetPath(Blueprint->GeneratedClass->GetPathName())
1122       Объявляет — TArray<FGameplayCueReferencePair> CuesToAdd;
1123       Если (StaticCDO)
1125         Вызывает CuesToAdd.Add(FGameplayCueReferencePair(StaticCDO->GameplayCueTag, StringRef))
1127       Иначе
1127         Если (ActorCDO)
1129           Вызывает CuesToAdd.Add(FGameplayCueReferencePair(ActorCDO->GameplayCueTag, StringRef))
1133       Вызывает StringRef.PostLoadPath(Object->GetLinker())
1135       Перебор — for (UGameplayCueSet* Set : GetGlobalCueSets())
1137         Вызывает Set->AddCues(CuesToAdd)
1140       Вызывает OnGameplayCueNotifyAddOrRemove.Broadcast()
```

<a id="sym-614342"></a>

## UGameplayCueManager::HandleAssetDeleted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1147 · function

```
void UGameplayCueManager::HandleAssetDeleted(UObject * Object)
```

AST · строки 1147–1175

```
1149 Объявляет — FSoftObjectPath StringRefToRemove;
1150 Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Object);
1151 Если (Blueprint && Blueprint->GeneratedClass)
1153   Объявляет — UGameplayCueNotify_Static* StaticCDO = Cast<UGameplayCueNotify_Static>(Blueprint->GeneratedClass->GetDefaultObject(false));
1154   Объявляет — AGameplayCueNotify_Actor* ActorCDO = Cast<AGameplayCueNotify_Actor>(Blueprint->GeneratedClass->GetDefaultObject(false));
1156   Если (StaticCDO || ActorCDO)
1158     Вызывает StringRefToRemove.SetPath(Blueprint->GeneratedClass->GetPathName())
1162 Если (StringRefToRemove.IsValid())
1164   Объявляет — TArray<FSoftObjectPath> StringRefs;
1165   Вызывает StringRefs.Add(StringRefToRemove)
1168   Перебор — for (UGameplayCueSet* Set : GetGlobalCueSets())
1170     Вызывает Set->RemoveCuesByStringRefs(StringRefs)
1173   Вызывает OnGameplayCueNotifyAddOrRemove.Broadcast()
```

<a id="sym-614343"></a>

## UGameplayCueManager::HandleAssetRenamed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1178 · function

```
void UGameplayCueManager::HandleAssetRenamed(const FAssetData & Data,const FString & String)
```

AST · строки 1178–1200

```
1180 Объявляет — const FString ParentClassName = Data.GetTagValueRef<FString>(FBlueprintTags::ParentClassPath);
1181 Если (!ParentClassName.IsEmpty())
1183   Объявляет — UClass* DataClass = FindObject<UClass>(nullptr, *ParentClassName);
1184   Если (DataClass)
1186     Объявляет — UGameplayCueNotify_Static* StaticCDO = Cast<UGameplayCueNotify_Static>(DataClass->GetDefaultObject(false));
1187     Объявляет — AGameplayCueNotify_Actor* ActorCDO = Cast<AGameplayCueNotify_Actor>(DataClass->GetDefaultObject(false));
1188     Если (StaticCDO || ActorCDO)
1190       Вызывает VerifyNotifyAssetIsInValidPath(Data.PackagePath.ToString())
1192       Перебор — for (UGameplayCueSet* Set : GetGlobalCueSets())
1194         Вызывает Set->UpdateCueByStringRefs(String + TEXT("_C"), Data.GetObjectPathString() + TEXT("_C"))
1196       Вызывает OnGameplayCueNotifyAddOrRemove.Broadcast()
```

<a id="sym-614344"></a>

## UGameplayCueManager::VerifyNotifyAssetIsInValidPath

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1202 · function

```
bool UGameplayCueManager::VerifyNotifyAssetIsInValidPath(FString Path)
```

AST · строки 1202–1234

```
1204 Объявляет — bool ValidPath = false;
1205 Перебор — for (FString& str: GetValidGameplayCuePaths())
1207   Если (Path.Contains(str))
1209     Записывает в ValidPath значение true
1213 Если (!ValidPath)
1215   Объявляет — FString MessageTry = FString::Printf(TEXT("Warning: Invalid GameplayCue Path %s"), *Path);
1216   Обновляет MessageTry операцией += с TEXT("\n\nGameplayCue Notifies should only be saved in the following folders:")
1218   Вызывает ABILITY_LOG(Warning, TEXT("Warning: Invalid GameplayCuePath: %s"), *Path)
1219   Вызывает ABILITY_LOG(Warning, TEXT("Valid Paths: "))
1220   Перебор — for (FString& str: GetValidGameplayCuePaths())
1222     Вызывает ABILITY_LOG(Warning, TEXT("  %s"), *str)
1223     Обновляет MessageTry операцией += с FString::Printf(TEXT("\n  %s"), *str)
1226   Обновляет MessageTry операцией += с FString::Printf(TEXT("\n\nThis asset must be moved to a valid location to work in game."))
1228   Объявляет — const FText MessageText = FText::FromString(MessageTry);
1229   Объявляет — const FText TitleText = NSLOCTEXT("GameplayCuePathWarning", "GameplayCuePathWarningTitle", "Invalid GameplayCue Path");
1230   Вызывает FMessageDialog::Open(EAppMsgType::Ok, MessageText, TitleText)
1233 Возвращает ValidPath
```

<a id="sym-614345"></a>

## UGameplayCueManager::GetWorld

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1239 · function

```
UWorld * UGameplayCueManager::GetWorld() const
```

Возвращает результат GetCachedWorldForGameplayCueNotifies без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1239–1242

```
1241 Возвращает GetCachedWorldForGameplayCueNotifies()
```

<a id="sym-614346"></a>

## UGameplayCueManager::GetCachedWorldForGameplayCueNotifies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1244 · function

```
UWorld * UGameplayCueManager::GetCachedWorldForGameplayCueNotifies()
```

AST · строки 1244–1252

```
1246 Ветка препроцессора — #if WITH_EDITOR
1247   Если (PreviewWorld)
1248     Возвращает PreviewWorld
1251 Возвращает CurrentWorld
```

<a id="sym-614347"></a>

## UGameplayCueManager::PrintGameplayCueNotifyMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1254 · function

```
void UGameplayCueManager::PrintGameplayCueNotifyMap()
```

AST · строки 1254–1260

```
1256 Если (ensure(RuntimeGameplayCueObjectLibrary.CueSet))
1258   Вызывает RuntimeGameplayCueObjectLibrary.CueSet->PrintCues()
```

<a id="sym-614348"></a>

## UGameplayCueManager::PrintLoadedGameplayCueNotifyClasses

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1262 · function

```
void UGameplayCueManager::PrintLoadedGameplayCueNotifyClasses()
```

AST · строки 1262–1269

```
1264 Перебор — for (UClass* NotifyClass : LoadedGameplayCueNotifyClasses)
1266   Вызывает ABILITY_LOG(Display, TEXT("%s"), *GetNameSafe(NotifyClass))
1268 Вызывает ABILITY_LOG(Display, TEXT("%d total classes"), LoadedGameplayCueNotifyClasses.Num())
```

<a id="sym-614349"></a>

## PrintGameplayCueNotifyMapConsoleCommandFunc

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1271 · function

```
void PrintGameplayCueNotifyMapConsoleCommandFunc(UWorld * InWorld)
```

AST · строки 1271–1274

```
1273 Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->PrintGameplayCueNotifyMap()
```

<a id="sym-614350"></a>

## PrintLoadedGameplayCueNotifyClasses

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1282 · function

```
void PrintLoadedGameplayCueNotifyClasses(UWorld * InWorld)
```

AST · строки 1282–1285

```
1284 Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->PrintLoadedGameplayCueNotifyClasses()
```

<a id="sym-614351"></a>

## FScopedGameplayCueSendContext::FScopedGameplayCueSendContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1293 · function

```
FScopedGameplayCueSendContext::FScopedGameplayCueSendContext()
```

AST · строки 1293–1296

```
1295 Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->StartGameplayCueSendContext()
```

<a id="sym-614352"></a>

## FScopedGameplayCueSendContext::~FScopedGameplayCueSendContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1297 · function

```
FScopedGameplayCueSendContext::~FScopedGameplayCueSendContext()
```

AST · строки 1297–1300

```
1299 Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->EndGameplayCueSendContext()
```

<a id="sym-614353"></a>

## PullGameplayCueTagsFromSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1303 · function

```
void PullGameplayCueTagsFromSpec(const FGameplayEffectSpec & Spec,TArray<FGameplayTag,AllocatorType> & OutArray)
```

AST · строки 1303–1316

```
1306 Перебор — for (const FGameplayEffectCue& EffectCue : Spec.Def->GameplayCues)
1308   Перебор — for (const FGameplayTag& Tag: EffectCue.GameplayCueTags)
1310     Если (Tag.IsValid())
1312       Вызывает OutArray.Add(Tag)
```

<a id="sym-614354"></a>

## UGameplayCueManager::InvokeGameplayCueAddedAndWhileActive_FromSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1326 · function

```
void UGameplayCueManager::InvokeGameplayCueAddedAndWhileActive_FromSpec(UAbilitySystemComponent * OwningComponent,const FGameplayEffectSpec & Spec,FPredictionKey PredictionKey)
```

AST · строки 1326–1377

```
1328 Если (Spec.Def->GameplayCues.Num() == 0)
1330   Завершает вызов без значения
1333 Если (EnableSuppressCuesOnGameplayCueManager && OwningComponent && OwningComponent->bSuppressGameplayCues)
1335   Завершает вызов без значения
1338 Объявляет — IAbilitySystemReplicationProxyInterface* ReplicationInterface = OwningComponent->GetReplicationInterface();
1339 Если (ReplicationInterface == nullptr)
1342   Завершает вызов без значения
1345 Если (AbilitySystemAlwaysConvertGESpecToGCParams)
1349   Объявляет — FGameplayCueParameters Parameters;
1350   Вызывает UAbilitySystemGlobals::Get().InitGameplayCueParameters_GESpec(Parameters, Spec)
1352   Объявляет — static TArray<FGameplayTag, TInlineAllocator<4> > Tags;
1353   Вызывает Tags.Reset()
1355   Вызывает PullGameplayCueTagsFromSpec(Spec, Tags)
1357   Если (Tags.Num() == 1)
1359     Вызывает ReplicationInterface->Call_InvokeGameplayCueAddedAndWhileActive_WithParams(Tags[0], PredictionKey, Parameters)
1362   Иначе
1362     Если (Tags.Num() > 1)
1364       Вызывает ReplicationInterface->Call_InvokeGameplayCuesAddedAndWhileActive_WithParams(FGameplayTagContainer::CreateFromArray(Tags), PredictionKey, Parameters)
1366     Иначе
1368       Вызывает ABILITY_LOG(Warning, TEXT("No actual gameplay cue tags found in GameplayEffect %s (despite it having entries in its gameplay cue list!"), *Spec.Def->GetName())
1372 Иначе
1374   Вызывает ReplicationInterface->Call_InvokeGameplayCueAddedAndWhileActive_FromSpec(Spec, PredictionKey)
```

<a id="sym-614355"></a>

## UGameplayCueManager::InvokeGameplayCueExecuted_FromSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1379 · function

```
void UGameplayCueManager::InvokeGameplayCueExecuted_FromSpec(UAbilitySystemComponent * OwningComponent,const FGameplayEffectSpec & Spec,FPredictionKey PredictionKey)
```

AST · строки 1379–1421

```
1381 Если (Spec.Def->GameplayCues.Num() == 0)
1384   Вызывает ABILITY_LOG(Verbose, TEXT("No GCs in this Spec, so early out: %s"), *Spec.Def->GetName())
1385   Завершает вызов без значения
1388 Если (EnableSuppressCuesOnGameplayCueManager && OwningComponent && OwningComponent->bSuppressGameplayCues)
1390   Завершает вызов без значения
1393 Объявляет — FGameplayCuePendingExecute PendingCue;
1395 Если (AbilitySystemAlwaysConvertGESpecToGCParams)
1398   Записывает в PendingCue.PayloadType значение EGameplayCuePayloadType::CueParameters
1399   Записывает в PendingCue.OwningComponent значение OwningComponent
1400   Записывает в PendingCue.PredictionKey значение PredictionKey
1402   Вызывает PullGameplayCueTagsFromSpec(Spec, PendingCue.GameplayCueTags)
1403   Если (PendingCue.GameplayCueTags.Num() == 0)
1405     Вызывает ABILITY_LOG(Warning, TEXT("GE %s has GameplayCues but not valid GameplayCue tag."), *Spec.Def->GetName())
1406     Завершает вызов без значения
1409   Вызывает UAbilitySystemGlobals::Get().InitGameplayCueParameters_GESpec(PendingCue.CueParameters, Spec)
1411 Иначе
1414   Записывает в PendingCue.PayloadType значение EGameplayCuePayloadType::FromSpec
1415   Записывает в PendingCue.OwningComponent значение OwningComponent
1416   Записывает в PendingCue.FromSpec значение FGameplayEffectSpecForRPC(Spec)
1417   Записывает в PendingCue.PredictionKey значение PredictionKey
1420 Вызывает AddPendingCueExecuteInternal(PendingCue)
```

<a id="sym-614356"></a>

## UGameplayCueManager::InvokeGameplayCueExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1423 · function

```
void UGameplayCueManager::InvokeGameplayCueExecuted(UAbilitySystemComponent * OwningComponent,const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

AST · строки 1423–1446

```
1425 Если (!GameplayCueTag.IsValid())
1427   Завершает вызов без значения
1430 Если (EnableSuppressCuesOnGameplayCueManager && OwningComponent && OwningComponent->bSuppressGameplayCues)
1432   Завершает вызов без значения
1435 Если (OwningComponent)
1437   Объявляет — FGameplayCuePendingExecute PendingCue;
1438   Записывает в PendingCue.PayloadType значение EGameplayCuePayloadType::CueParameters
1439   Вызывает PendingCue.GameplayCueTags.Add(GameplayCueTag)
1440   Записывает в PendingCue.OwningComponent значение OwningComponent
1441   Вызывает UAbilitySystemGlobals::Get().InitGameplayCueParameters(PendingCue.CueParameters, EffectContext)
1442   Записывает в PendingCue.PredictionKey значение PredictionKey
1444   Вызывает AddPendingCueExecuteInternal(PendingCue)
```

<a id="sym-614357"></a>

## UGameplayCueManager::InvokeGameplayCueExecuted_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1448 · function

```
void UGameplayCueManager::InvokeGameplayCueExecuted_WithParams(UAbilitySystemComponent * OwningComponent,const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

AST · строки 1448–1471

```
1450 Если (!GameplayCueTag.IsValid())
1452   Завершает вызов без значения
1455 Если (EnableSuppressCuesOnGameplayCueManager && OwningComponent && OwningComponent->bSuppressGameplayCues)
1457   Завершает вызов без значения
1460 Если (OwningComponent)
1462   Объявляет — FGameplayCuePendingExecute PendingCue;
1463   Записывает в PendingCue.PayloadType значение EGameplayCuePayloadType::CueParameters
1464   Вызывает PendingCue.GameplayCueTags.Add(GameplayCueTag)
1465   Записывает в PendingCue.OwningComponent значение OwningComponent
1466   Записывает в PendingCue.CueParameters значение GameplayCueParameters
1467   Записывает в PendingCue.PredictionKey значение PredictionKey
1469   Вызывает AddPendingCueExecuteInternal(PendingCue)
```

<a id="sym-614358"></a>

## UGameplayCueManager::AddPendingCueExecuteInternal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1473 · function

```
void UGameplayCueManager::AddPendingCueExecuteInternal(FGameplayCuePendingExecute & PendingCue)
```

AST · строки 1473–1485

```
1475 Если (ProcessPendingCueExecute(PendingCue))
1477   Вызывает PendingExecuteCues.Add(PendingCue)
1480 Если (GameplayCueSendContextCount == 0)
1483   Вызывает FlushPendingCues()
```

<a id="sym-614359"></a>

## UGameplayCueManager::StartGameplayCueSendContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1487 · function

```
void UGameplayCueManager::StartGameplayCueSendContext()
```

AST · строки 1487–1490

```
1489 Операция — GameplayCueSendContextCount++
```

<a id="sym-614360"></a>

## UGameplayCueManager::EndGameplayCueSendContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1492 · function

```
void UGameplayCueManager::EndGameplayCueSendContext()
```

AST · строки 1492–1504

```
1494 Операция — GameplayCueSendContextCount--
1496 Если (GameplayCueSendContextCount == 0)
1498   Вызывает FlushPendingCues()
1500 Иначе
1500   Если (GameplayCueSendContextCount < 0)
1502     Вызывает ABILITY_LOG(Warning, TEXT("UGameplayCueManager::EndGameplayCueSendContext called too many times! Negative context count"))
```

<a id="sym-614361"></a>

## UGameplayCueManager::FlushPendingCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1506 · function

```
void UGameplayCueManager::FlushPendingCues()
```

AST · строки 1506–1575

```
1508 Вызывает OnFlushPendingCues.Broadcast()
1510 Объявляет — TArray<FGameplayCuePendingExecute> LocalPendingExecuteCues = PendingExecuteCues;
1511 Вызывает PendingExecuteCues.Empty()
1512 Цикл — for (int32 i = 0; i < LocalPendingExecuteCues.Num(); i++)
1514   Объявляет — FGameplayCuePendingExecute& PendingCue = LocalPendingExecuteCues[i];
1517   Если (PendingCue.OwningComponent)
1519     Объявляет — bool bHasAuthority = PendingCue.OwningComponent->IsOwnerActorAuthoritative();
1520     Объявляет — bool bLocalPredictionKey = PendingCue.PredictionKey.IsLocalClientKey();
1522     Объявляет — IAbilitySystemReplicationProxyInterface* RepInterface = PendingCue.OwningComponent->GetReplicationInterface();
1523     Если (RepInterface == nullptr)
1526       Переходит к следующей итерации — continue;
1530     Если (PendingCue.PayloadType == EGameplayCuePayloadType::CueParameters)
1532       Если (ensure(PendingCue.GameplayCueTags.Num() >= 1))
1534         Если (bHasAuthority)
1536           Вызывает RepInterface->ForceReplication()
1537           Если (PendingCue.GameplayCueTags.Num() > 1)
1539             Вызывает RepInterface->Call_InvokeGameplayCuesExecuted_WithParams(FGameplayTagContainer::CreateFromArray(PendingCue.GameplayCueTags), PendingCue.PredictionKey, PendingCue.CueParameters)
1541           Иначе
1543             Вызывает RepInterface->Call_InvokeGameplayCueExecuted_WithParams(PendingCue.GameplayCueTags[0], PendingCue.PredictionKey, PendingCue.CueParameters)
1545             Объявляет — static FName NetMulticast_InvokeGameplayCueExecuted_WithParamsName = TEXT("NetMulticast_InvokeGameplayCueExecuted_WithParams");
1546             Вызывает CheckForTooManyRPCs(NetMulticast_InvokeGameplayCueExecuted_WithParamsName, PendingCue, PendingCue.GameplayCueTags[0].ToString(), nullptr)
1549         Иначе
1549           Если (bLocalPredictionKey)
1551             Перебор — for (const FGameplayTag& Tag : PendingCue.GameplayCueTags)
1553               Вызывает PendingCue.OwningComponent->InvokeGameplayCueEvent(Tag, EGameplayCueEvent::Executed, PendingCue.CueParameters)
1558     Иначе
1558       Если (PendingCue.PayloadType == EGameplayCuePayloadType::FromSpec)
1560         Если (bHasAuthority)
1562           Вызывает RepInterface->ForceReplication()
1563           Вызывает RepInterface->Call_InvokeGameplayCueExecuted_FromSpec(PendingCue.FromSpec, PendingCue.PredictionKey)
1565           Объявляет — static FName NetMulticast_InvokeGameplayCueExecuted_FromSpecName = TEXT("NetMulticast_InvokeGameplayCueExecuted_FromSpec");
1566           Вызывает CheckForTooManyRPCs(NetMulticast_InvokeGameplayCueExecuted_FromSpecName, PendingCue, PendingCue.FromSpec.Def ? PendingCue.FromSpec.ToSimpleString() : TEXT("FromSpecWithNoDef"), PendingCue.FromSpec.EffectContext.Get())
1568         Иначе
1568           Если (bLocalPredictionKey)
1570             Вызывает PendingCue.OwningComponent->InvokeGameplayCueEvent(PendingCue.FromSpec, EGameplayCueEvent::Executed)
```

<a id="sym-614362"></a>

## UGameplayCueManager::ProcessPendingCueExecute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1577 · function

```
bool UGameplayCueManager::ProcessPendingCueExecute(FGameplayCuePendingExecute & PendingCue)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1577–1581

```
1580 Возвращает true
```

<a id="sym-614363"></a>

## UGameplayCueManager::DoesPendingCueExecuteMatch

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1583 · function

```
bool UGameplayCueManager::DoesPendingCueExecuteMatch(FGameplayCuePendingExecute & PendingCue,FGameplayCuePendingExecute & ExistingCue)
```

AST · строки 1583–1625

```
1585 Объявляет — const FHitResult* PendingHitResult = NULL;
1586 Объявляет — const FHitResult* ExistingHitResult = NULL;
1588 Если (PendingCue.PayloadType != ExistingCue.PayloadType)
1590   Возвращает false
1593 Если (PendingCue.OwningComponent != ExistingCue.OwningComponent)
1595   Возвращает false
1598 Если (PendingCue.PredictionKey.GetPredictiveConnectionKey() != ExistingCue.PredictionKey.GetPredictiveConnectionKey())
1601   Возвращает false
1604 Если (PendingCue.PayloadType == EGameplayCuePayloadType::FromSpec)
1606   Если (PendingCue.FromSpec.Def != ExistingCue.FromSpec.Def)
1608     Возвращает false
1611   Если (PendingCue.FromSpec.Level != ExistingCue.FromSpec.Level)
1613     Возвращает false
1616 Иначе
1618   Если (PendingCue.GameplayCueTags != ExistingCue.GameplayCueTags)
1620     Возвращает false
1624 Возвращает true
```

<a id="sym-614364"></a>

## UGameplayCueManager::CheckForPreallocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1627 · function

```
void UGameplayCueManager::CheckForPreallocation(UClass * GCClass)
```

AST · строки 1627–1644

```
1629 Если (AGameplayCueNotify_Actor* InstancedCue = Cast<AGameplayCueNotify_Actor>(GCClass->GetDefaultObject(false)))
1631   Если (InstancedCue->NumPreallocatedInstances > 0 && GameplayCueClassesForPreallocation.Contains(GCClass) == false)
1634     Вызывает GameplayCueClassesForPreallocation.Add(GCClass)
1637     Перебор — for (FPreallocationInfo& Info : PreallocationInfoList_Internal)
1639       Вызывает ensure(Info.ClassesNeedingPreallocation.Contains(GCClass)==false)
1640       Вызывает Info.ClassesNeedingPreallocation.Push(GCClass)
```

<a id="sym-614365"></a>

## UGameplayCueManager::ResetPreallocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1648 · function

```
void UGameplayCueManager::ResetPreallocation(UWorld * World)
```

AST · строки 1648–1654

```
1650 Объявляет — FPreallocationInfo& Info = GetPreallocationInfo(World);
1652 Вызывает Info.PreallocatedInstances.Reset()
1653 Записывает в Info.ClassesNeedingPreallocation значение GameplayCueClassesForPreallocation
```

<a id="sym-614366"></a>

## UGameplayCueManager::UpdatePreallocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1656 · function

```
void UGameplayCueManager::UpdatePreallocation(UWorld * World)
```

AST · строки 1656–1694

```
1658 Ветка препроцессора — #if WITH_EDITOR
1660   Если (World->IsPreviewWorld())
1662     Завершает вызов без значения
1666 Объявляет — FPreallocationInfo& Info = GetPreallocationInfo(World);
1668 Если (Info.ClassesNeedingPreallocation.Num() > 0)
1670   Объявляет — TSubclassOf<AGameplayCueNotify_Actor> GCClass = Info.ClassesNeedingPreallocation.Last();
1671   Объявляет — AGameplayCueNotify_Actor* CDO = GCClass->GetDefaultObject<AGameplayCueNotify_Actor>();
1672   Объявляет — FGameplayCueNotifyActorArray& PreallocatedList = Info.PreallocatedInstances.FindOrAdd(CDO->GetClass());
1674   Объявляет — AGameplayCueNotify_Actor* PrespawnedInstance = Cast<AGameplayCueNotify_Actor>(World->SpawnActor(CDO->GetClass()));
1675   Если (ensureMsgf(PrespawnedInstance, TEXT("Failed to prespawn GC notify for: %s"), *GetNameSafe(CDO)))
1677     Вызывает ensureMsgf(IsValid(PrespawnedInstance) == true, TEXT("Newly spawned GC is invalid: %s"), *GetNameSafe(CDO))
1679     Если (LogGameplayCueActorSpawning)
1681       Вызывает ABILITY_LOG(Warning, TEXT("Prespawning GC %s"), *GetNameSafe(CDO))
1684     Записывает в PrespawnedInstance->bInRecycleQueue значение true
1685     Вызывает PreallocatedList.Actors.Push(PrespawnedInstance)
1686     Вызывает PrespawnedInstance->SetActorHiddenInGame(true)
1688     Если (PreallocatedList.Actors.Num() >= CDO->NumPreallocatedInstances)
1690       Вызывает Info.ClassesNeedingPreallocation.Pop(EAllowShrinking::No)
```

<a id="sym-614367"></a>

## UGameplayCueManager::GetPreallocationInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1696 · function

```
FPreallocationInfo & UGameplayCueManager::GetPreallocationInfo(const UWorld * World)
```

Границы Ctags · строки 1696–1713

```
1698 Объявляет — FObjectKey ObjKey(World);
1700 Перебор — for (FPreallocationInfo& Info : PreallocationInfoList_Internal)
1702   Если (ObjKey == Info.OwningWorldKey)
1704     Возвращает Info
1708 Объявляет — FPreallocationInfo NewInfo;
1709 Записывает в NewInfo.OwningWorldKey значение ObjKey
1711 Вызывает PreallocationInfoList_Internal.Add(NewInfo)
1712 Возвращает PreallocationInfoList_Internal.Last()
```

<a id="sym-614368"></a>

## UGameplayCueManager::OnPostWorldCleanup

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1715 · function

```
void UGameplayCueManager::OnPostWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 1715–1739

```
1717 Объявляет — const FObjectKey WorldObjectKey(World);
1719 Цикл — for (int32 idx=0; idx < PreallocationInfoList_Internal.Num(); ++idx)
1721   Объявляет — FPreallocationInfo& PreallocationInfo = PreallocationInfoList_Internal[idx];
1722   Если (PreallocationInfo.OwningWorldKey != WorldObjectKey)
1724     Переходит к следующей итерации — continue;
1727   Вызывает ABILITY_LOG(Verbose, TEXT("UGameplayCueManager::OnPostWorldCleanup %s Removing PreallocationInfoList_Internal element %d"), *GetNameSafe(World), idx)
1730   Объявляет — constexpr bool bWarnOnActiveActors = true;
1731   Вызывает DumpPreallocationStats(PreallocationInfo, bWarnOnActiveActors)
1734   Вызывает PreallocationInfoList_Internal.RemoveAtSwap(idx, EAllowShrinking::No)
1735   Операция — idx--
1738 Вызывает IGameplayCueInterface::ClearTagToFunctionMap()
```

<a id="sym-614369"></a>

## UGameplayCueManager::DumpPreallocationStats

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1741 · function

```
void UGameplayCueManager::DumpPreallocationStats(const FPreallocationInfo & PreallocationInfo,bool bWarnOnActiveActors)
```

AST · строки 1741–1775

```
1743 Объявляет — constexpr bool bAllowLoggingInBuild = !(UE_BUILD_SHIPPING || UE_BUILD_TEST);
1744 Если (!bAllowLoggingInBuild || !UE_LOG_ACTIVE(LogAbilitySystem, Display))
1746   Завершает вызов без значения
1749 Перебор — for (auto& It : PreallocationInfo.PreallocatedInstances)
1751   Если (const UClass* ThisClass = It.Key)
1753     Если (const AGameplayCueNotify_Actor* CDO = ThisClass->GetDefaultObject<AGameplayCueNotify_Actor>())
1755       Объявляет — const TArray<AGameplayCueNotify_Actor*>& List = It.Value.Actors;
1756       Если (List.Num() > CDO->NumPreallocatedInstances)
1758         Вызывает ABILITY_LOG(Display, TEXT("  GameplayCueNotify Class '%s' was used simultaneously %d times. The CDO default is only %d preallocated instances."), *ThisClass->GetName(), List.Num(), CDO->NumPreallocatedInstances)
1761       Если (bWarnOnActiveActors)
1763         Объявляет — int StillActive = 0;
1764         Перебор — for (const AGameplayCueNotify_Actor* Actor : List)
1766           Обновляет StillActive операцией += с (!Actor->bInRecycleQueue)
1770         Вызывает UE_CLOGF(StillActive > 0, LogAbilitySystem, Error, "  GameplayCueNotify Class '%ls' had %d instances still active.  This shouldn't happen.", *ThisClass->GetName(), StillActive)
```

<a id="sym-614370"></a>

## UGameplayCueManager::OnPreReplayScrub

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1777 · function

```
void UGameplayCueManager::OnPreReplayScrub(UWorld * World)
```

AST · строки 1777–1791

```
1783 Объявляет — const FLevelCollection* const DuplicateLevelCollection = World ? World->FindCollectionByType(ELevelCollectionType::DynamicDuplicatedLevels) : nullptr;
1784 Если (DuplicateLevelCollection && DuplicateLevelCollection->GetDemoNetDriver() == World->GetDemoNetDriver())
1786   Завершает вызов без значения
1789 Объявляет — FPreallocationInfo& Info = GetPreallocationInfo(World);
1790 Вызывает Info.PreallocatedInstances.Reset()
```

<a id="sym-614371"></a>

## UGameplayCueManager::GetDebugInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1794 · function

```
FGameplayCueDebugInfo * UGameplayCueManager::GetDebugInfo(int32 Handle,bool Reset)
```

AST · строки 1794–1810

```
1796 Объявляет — static const int32 MaxDebugEntries = 256;
1797 Объявляет — int32 Index = Handle % MaxDebugEntries;
1799 Объявляет — static TArray<FGameplayCueDebugInfo> DebugArray;
1800 Если (DebugArray.Num() == 0)
1802   Вызывает DebugArray.AddDefaulted(MaxDebugEntries)
1804 Если (Reset)
1806   Записывает в DebugArray[Index] значение FGameplayCueDebugInfo()
1809 Возвращает &DebugArray[Index]
```

<a id="sym-614372"></a>

## RunGameplayCueTranslator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1815 · function

```
void RunGameplayCueTranslator(UWorld * InWorld)
```

AST · строки 1815–1818

```
1817 Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->TranslationManager.BuildTagTranslationTable()
```

<a id="sym-614373"></a>

## PrintGameplayCueTranslator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueManager.cpp, строка 1828 · function

```
void PrintGameplayCueTranslator(UWorld * InWorld)
```

AST · строки 1828–1831

```
1830 Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->TranslationManager.PrintTranslationTable()
```

<a id="sym-614374"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogGameplayCueNotify)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-614375"></a>

## FindPlayerControllerFromActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 35 · function

```
APlayerController * FindPlayerControllerFromActor(AActor * Actor)
```

AST · строки 35–72

```
37 Если (!Actor)
39   Возвращает nullptr
43 Объявляет — APlayerController* PC = Cast<APlayerController>(Actor);
44 Если (PC)
46   Возвращает PC
50 Объявляет — APawn* Pawn = Cast<APawn>(Actor);
51 Если (!Pawn)
53   Записывает в Pawn значение Actor->GetInstigator<APawn>()
56 Записывает в PC значение (Pawn ? Cast<APlayerController>(Pawn->GetController()) : nullptr)
57 Если (PC)
59   Возвращает PC
63 Объявляет — APlayerState* PS = Cast<APlayerState>(Actor);
65 Записывает в PC значение (PS ? Cast<APlayerController>(PS->GetOwner()) : nullptr)
66 Если (PC)
68   Возвращает PC
71 Возвращает nullptr
```

<a id="sym-614376"></a>

## CalculateFalloffIntensity

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 74 · function

```
float CalculateFalloffIntensity(const FVector & SourceLocation,const FVector & TargetLocation,float InnerRadius,float OuterRadius,float FalloffExponent)
```

AST · строки 74–93

```
76 Если ((InnerRadius <= 0.0f) && (OuterRadius <= 0.0f))
78   Возвращает 1.0f
81 Объявляет — const float DistanceSqr = FVector::DistSquared(SourceLocation, TargetLocation);
83 Если (InnerRadius < OuterRadius)
85   Объявляет — const float Distance = FMath::Sqrt(DistanceSqr);
86   Объявляет — const float Percent = 1.0f - FMath::Clamp(((Distance - InnerRadius) / (OuterRadius - InnerRadius)), 0.0f, 1.0f);
88   Возвращает FMath::Pow(Percent, FalloffExponent)
92 Возвращает (DistanceSqr < FMath::Square(InnerRadius)) ? 1.0f : 0.0f
```

<a id="sym-614377"></a>

## GetAttachLocationTypeFromRule

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 95 · function

```
EAttachLocation::Type GetAttachLocationTypeFromRule(EAttachmentRule AttachmentRule)
```

AST · строки 95–113

```
97 Выбор ветви — switch (AttachmentRule)
99   Ветка EAttachmentRule::KeepRelative
100     Возвращает EAttachLocation::KeepRelativeOffset
102   Ветка EAttachmentRule::KeepWorld
103     Возвращает EAttachLocation::KeepWorldPosition
105   Ветка EAttachmentRule::SnapToTarget
106     Возвращает EAttachLocation::SnapToTarget
108   Ветка default
109     Вызывает checkf(false, TEXT("GameplayCueNotify: Invalid attachment rule [%d]\n"), (uint8)AttachmentRule)
112 Возвращает EAttachLocation::KeepWorldPosition
```

<a id="sym-614378"></a>

## GetCameraShakePlaySpace

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 115 · function

```
ECameraShakePlaySpace GetCameraShakePlaySpace(EGameplayCueNotify_EffectPlaySpace EffectPlaySpace)
```

AST · строки 115–130

```
117 Выбор ветви — switch (EffectPlaySpace)
119   Ветка EGameplayCueNotify_EffectPlaySpace::WorldSpace
120     Возвращает ECameraShakePlaySpace::World
122   Ветка EGameplayCueNotify_EffectPlaySpace::CameraSpace
123     Возвращает ECameraShakePlaySpace::CameraLocal
125   Ветка default
126     Вызывает checkf(false, TEXT("GameplayCueNotify: Invalid effect play space [%d]\n"), (uint8)EffectPlaySpace)
129 Возвращает ECameraShakePlaySpace::World
```

<a id="sym-614379"></a>

## FGameplayCueNotify_SpawnCondition::FGameplayCueNotify_SpawnCondition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 136 · function

```
FGameplayCueNotify_SpawnCondition::FGameplayCueNotify_SpawnCondition()
```

AST · строки 136–148

```
138 Записывает в LocallyControlledSource значение EGameplayCueNotify_LocallyControlledSource::InstigatorActor
139 Записывает в LocallyControlledPolicy значение EGameplayCueNotify_LocallyControlledPolicy::Always
141 Записывает в ChanceToPlay значение 1.0f
143 Вызывает AllowedSurfaceTypes.Reset()
144 Записывает в AllowedSurfaceMask значение 0x0
146 Вызывает RejectedSurfaceTypes.Reset()
147 Записывает в RejectedSurfaceMask значение 0x0
```

<a id="sym-614380"></a>

## FGameplayCueNotify_SpawnCondition::ShouldSpawn

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 150 · function

```
bool FGameplayCueNotify_SpawnCondition::ShouldSpawn(const FGameplayCueNotify_SpawnContext & SpawnContext) const
```

AST · строки 150–207

```
152 Объявляет — const APlayerController* PC = SpawnContext.FindLocalPlayerController(LocallyControlledSource);
154 Объявляет — const bool bIsLocallyControlledSource = (PC != nullptr);
156 Если ((LocallyControlledPolicy == EGameplayCueNotify_LocallyControlledPolicy::LocalOnly) && !bIsLocallyControlledSource)
158   Возвращает false
160 Иначе
160   Если ((LocallyControlledPolicy == EGameplayCueNotify_LocallyControlledPolicy::NotLocal) && bIsLocallyControlledSource)
162     Возвращает false
165 Если ((ChanceToPlay < 1.0f) && (ChanceToPlay < FMath::FRand()))
167   Возвращает false
170 Объявляет — const FGameplayCueNotify_SurfaceMask SpawnContextSurfaceMask = (1ULL << SpawnContext.SurfaceType);
172 Если (AllowedSurfaceTypes.Num() > 0)
175   Если (AllowedSurfaceMask == 0x0)
177     Перебор — for (EPhysicalSurface SurfaceType : AllowedSurfaceTypes)
179       Обновляет AllowedSurfaceMask операцией |= с (1ULL << SurfaceType)
183   Если ((AllowedSurfaceMask & SpawnContextSurfaceMask) == 0x0)
185     Возвращает false
189 Если (RejectedSurfaceTypes.Num() > 0)
192   Если (RejectedSurfaceMask == 0x0)
194     Перебор — for (EPhysicalSurface SurfaceType : RejectedSurfaceTypes)
196       Обновляет RejectedSurfaceMask операцией |= с (1ULL << SurfaceType)
200   Если ((RejectedSurfaceMask & SpawnContextSurfaceMask) != 0x0)
202     Возвращает false
206 Возвращает true
```

<a id="sym-614381"></a>

## FGameplayCueNotify_PlacementInfo::FGameplayCueNotify_PlacementInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 213 · function

```
FGameplayCueNotify_PlacementInfo::FGameplayCueNotify_PlacementInfo()
```

AST · строки 213–223

```
215 Записывает в SocketName значение NAME_None
216 Записывает в AttachPolicy значение EGameplayCueNotify_AttachPolicy::DoNotAttach
217 Записывает в AttachmentRule значение EAttachmentRule::KeepWorld
219 Записывает в bOverrideRotation значение false
220 Записывает в bOverrideScale значение true
221 Записывает в RotationOverride значение FRotator::ZeroRotator
222 Записывает в ScaleOverride значение FVector::OneVector
```

<a id="sym-614382"></a>

## FGameplayCueNotify_PlacementInfo::FindSpawnTransform

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 225 · function

```
bool FGameplayCueNotify_PlacementInfo::FindSpawnTransform(const FGameplayCueNotify_SpawnContext & SpawnContext,FTransform & OutTransform) const
```

AST · строки 225–271

```
227 Объявляет — const FGameplayCueParameters& CueParameters = SpawnContext.CueParameters;
229 Объявляет — bool bSetTransform = false;
234 Если (SpawnContext.HitResult && SpawnContext.HitResult->bBlockingHit)
236   Записывает в OutTransform значение FTransform(SpawnContext.HitResult->ImpactNormal.Rotation(), SpawnContext.HitResult->ImpactPoint)
237   Записывает в bSetTransform значение true
239 Иначе
239   Если (!CueParameters.Location.IsZero())
241     Записывает в OutTransform значение FTransform(CueParameters.Normal.Rotation(), CueParameters.Location)
242     Записывает в bSetTransform значение true
244   Иначе
244     Если (SpawnContext.TargetComponent)
246       Записывает в OutTransform значение SpawnContext.TargetComponent->GetSocketTransform(SocketName)
247       Записывает в bSetTransform значение true
250 Если (bSetTransform)
252   Если (bOverrideRotation)
254     Вызывает OutTransform.SetRotation(RotationOverride.Quaternion())
257   Если (bOverrideScale)
259     Вызывает OutTransform.SetScale3D(ScaleOverride)
262 Иначе
267   Вызывает UE_LOGF(LogGameplayCueNotify, Log, "GameplayCueNotify: Failed to find spawn transform for gameplay cue notify [%ls].", *CueParameters.MatchedTagName.ToString())
270 Возвращает bSetTransform
```

<a id="sym-614383"></a>

## FGameplayCueNotify_PlacementInfo::SetComponentTransform

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 273 · function

```
void FGameplayCueNotify_PlacementInfo::SetComponentTransform(USceneComponent * Component,const FTransform & Transform) const
```

AST · строки 273–279

```
275 Вызывает check(Component)
277 Вызывает Component->SetAbsolute(Component->IsUsingAbsoluteLocation(), bOverrideRotation, bOverrideScale)
278 Вызывает Component->SetWorldTransform(Transform)
```

<a id="sym-614384"></a>

## FGameplayCueNotify_PlacementInfo::TryComponentAttachment

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 281 · function

```
void FGameplayCueNotify_PlacementInfo::TryComponentAttachment(USceneComponent * Component,USceneComponent * AttachComponent) const
```

AST · строки 281–291

```
283 Вызывает check(Component)
285 Если (AttachComponent && (AttachPolicy == EGameplayCueNotify_AttachPolicy::AttachToTarget))
287   Объявляет — FAttachmentTransformRules AttachmentRules(AttachmentRule, true);
289   Вызывает Component->AttachToComponent(AttachComponent, AttachmentRules, SocketName)
```

<a id="sym-614385"></a>

## FGameplayCueNotify_SpawnContext::FGameplayCueNotify_SpawnContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 297 · function

```
FGameplayCueNotify_SpawnContext::FGameplayCueNotify_SpawnContext(UWorld * InWorld,AActor * InTargetActor,const FGameplayCueParameters & InCueParameters)
```

AST · строки 297–310

```
298 Инициализирует — : World(InWorld) , TargetActor(InTargetActor) , CueParameters(InCueParameters)
302 Записывает в HitResult значение nullptr
303 Записывает в TargetComponent значение nullptr
304 Записывает в SurfaceType значение EPhysicalSurface::SurfaceType_Default
306 Записывает в DefaultSpawnCondition значение nullptr
307 Записывает в DefaultPlacementInfo значение nullptr
309 Вызывает InitializeContext()
```

<a id="sym-614386"></a>

## FGameplayCueNotify_SpawnContext::InitializeContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 312 · function

```
void FGameplayCueNotify_SpawnContext::InitializeContext()
```

AST · строки 312–356

```
320 Если (!ensure(TargetActor))
322   Завершает вызов без значения
325 Если (CueParameters.EffectContext.IsValid())
327   Записывает в HitResult значение CueParameters.EffectContext.GetHitResult()
331 Записывает в TargetComponent значение CueParameters.TargetAttachComponent.Get()
332 Если (!TargetComponent)
334   Объявляет — const ACharacter* TargetCharacter = Cast<ACharacter>(TargetActor);
337   Записывает в TargetComponent значение (TargetCharacter ? TargetCharacter->GetMesh() : TargetActor->GetRootComponent())
341 Объявляет — const UPhysicalMaterial* PhysicalMaterial = nullptr;
343 Если (HitResult && HitResult->PhysMaterial.IsValid())
345   Записывает в PhysicalMaterial значение HitResult->PhysMaterial.Get()
347 Иначе
349   Записывает в PhysicalMaterial значение CueParameters.PhysicalMaterial.Get()
352 Если (PhysicalMaterial)
354   Записывает в SurfaceType значение PhysicalMaterial->SurfaceType
```

<a id="sym-614387"></a>

## FGameplayCueNotify_SpawnContext::FindLocalPlayerController

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 358 · function

```
APlayerController * FGameplayCueNotify_SpawnContext::FindLocalPlayerController(EGameplayCueNotify_LocallyControlledSource Source) const
```

AST · строки 358–379

```
360 Объявляет — AActor* ActorToSearch = nullptr;
362 Выбор ветви — switch (Source)
364   Ветка EGameplayCueNotify_LocallyControlledSource::InstigatorActor
365     Записывает в ActorToSearch значение CueParameters.Instigator.Get()
366     Выходит из ближайшего цикла или switch — break;
368   Ветка EGameplayCueNotify_LocallyControlledSource::TargetActor
369     Записывает в ActorToSearch значение TargetActor
370     Выходит из ближайшего цикла или switch — break;
372   Ветка default
373     Выходит из ближайшего цикла или switch — break;
376 Объявляет — APlayerController* PC = FindPlayerControllerFromActor(ActorToSearch);
378 Возвращает (PC && PC->IsLocalController()) ? PC : nullptr
```

<a id="sym-614388"></a>

## FGameplayCueNotify_SpawnResult::FGameplayCueNotify_SpawnResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 385 · function

```
FGameplayCueNotify_SpawnResult::FGameplayCueNotify_SpawnResult()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает Reset()
```

<a id="sym-614389"></a>

## FGameplayCueNotify_SpawnResult::Reset

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 390 · function

```
void FGameplayCueNotify_SpawnResult::Reset()
```

AST · строки 390–399

```
392 Вызывает FxSystemComponents.Reset()
393 Вызывает AudioComponents.Reset()
394 Вызывает CameraShakes.Reset()
395 Вызывает CameraLensEffects.Reset()
396 Записывает в ForceFeedbackComponent значение nullptr
397 Записывает в ForceFeedbackTargetPC значение nullptr
398 Записывает в DecalComponent значение nullptr
```

<a id="sym-614390"></a>

## FGameplayCueNotify_ParticleInfo::FGameplayCueNotify_ParticleInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 405 · function

```
FGameplayCueNotify_ParticleInfo::FGameplayCueNotify_ParticleInfo()
```

AST · строки 405–411

```
407 Записывает в NiagaraSystem значение nullptr
408 Записывает в bOverrideSpawnCondition значение false
409 Записывает в bOverridePlacementInfo значение false
410 Записывает в bCastShadow значение false
```

<a id="sym-614391"></a>

## FGameplayCueNotify_ParticleInfo::PlayParticleEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 413 · function

```
bool FGameplayCueNotify_ParticleInfo::PlayParticleEffect(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

AST · строки 413–461

```
415 Объявляет — UFXSystemComponent* SpawnedFXSC = nullptr;
417 Если (NiagaraSystem != nullptr)
419   Объявляет — const FGameplayCueNotify_SpawnCondition& SpawnCondition = SpawnContext.GetSpawnCondition(bOverrideSpawnCondition, SpawnConditionOverride);
420   Объявляет — const FGameplayCueNotify_PlacementInfo& PlacementInfo = SpawnContext.GetPlacementInfo(bOverridePlacementInfo, PlacementInfoOverride);
422   Если (SpawnCondition.ShouldSpawn(SpawnContext))
424     Объявляет — FTransform SpawnTransform;
426     Если (PlacementInfo.FindSpawnTransform(SpawnContext, SpawnTransform))
428       Вызывает check(SpawnContext.World)
430       Объявляет — const FVector SpawnLocation = SpawnTransform.GetLocation();
431       Объявляет — const FRotator SpawnRotation = SpawnTransform.Rotator();
432       Объявляет — const FVector SpawnScale = SpawnTransform.GetScale3D();
433       Объявляет — const bool bAutoDestroy = false;
434       Объявляет — const bool bAutoActivate = true;
436       Если (SpawnContext.TargetComponent && (PlacementInfo.AttachPolicy == EGameplayCueNotify_AttachPolicy::AttachToTarget))
438         Объявляет — const EAttachLocation::Type AttachLocationType = GetAttachLocationTypeFromRule(PlacementInfo.AttachmentRule);
440         Записывает в SpawnedFXSC значение UNiagaraFunctionLibrary::SpawnSystemAttached(NiagaraSystem, SpawnContext.TargetComponent, PlacementInfo.SocketName, SpawnLocation, SpawnRotation, SpawnScale, AttachLocationType, bAutoDestroy, ENCPoolMethod::AutoRelease, bAutoActivate)
443       Иначе
445         Записывает в SpawnedFXSC значение UNiagaraFunctionLibrary::SpawnSystemAtLocation(SpawnContext.World, NiagaraSystem, SpawnLocation, SpawnRotation, SpawnScale, bAutoDestroy, bAutoActivate, ENCPoolMethod::AutoRelease)
449       Если (SpawnedFXSC)
451         Вызывает SpawnedFXSC->SetCastShadow(bCastShadow)
458 Вызывает OutSpawnResult.FxSystemComponents.Add(SpawnedFXSC)
460 Возвращает (SpawnedFXSC != nullptr)
```

<a id="sym-614392"></a>

## FGameplayCueNotify_ParticleInfo::ValidateBurstAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 463 · function

```
void FGameplayCueNotify_ParticleInfo::ValidateBurstAssets(const UObject * ContainingAsset,const FString & Context,FDataValidationContext & ValidationContext) const
```

AST · строки 463–478

```
465 Ветка препроцессора — #if WITH_EDITORONLY_DATA
466   Если (NiagaraSystem != nullptr)
468     Если (NiagaraSystem->IsLooping())
470       Вызывает ValidationContext.AddError(FText::Format( LOCTEXT("NiagaraSystem_ShouldNotLoop", "Niagara system [{0}] used in slot [{1}] for asset [{2}] is set to looping, but the slot is a one-shot (the instance will leak)."), FText::AsCultureInvariant(NiagaraSystem->GetPathName()), FText::AsCultureInvariant(Context), FText::AsCultureInvariant(ContainingAsset->GetPathName())))
```

<a id="sym-614393"></a>

## FGameplayCueNotify_SoundParameterInterfaceInfo::FGameplayCueNotify_SoundParameterInterfaceInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 485 · function

```
FGameplayCueNotify_SoundParameterInterfaceInfo::FGameplayCueNotify_SoundParameterInterfaceInfo()
```

AST · строки 485–488

```
487 Записывает в StopTriggerName значение TEXT("OnStop")
```

<a id="sym-614394"></a>

## FGameplayCueNotify_SoundInfo::FGameplayCueNotify_SoundInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 490 · function

```
FGameplayCueNotify_SoundInfo::FGameplayCueNotify_SoundInfo()
```

AST · строки 490–499

```
492 Записывает в Sound значение nullptr
493 Записывает в SoundCue значение nullptr
494 Записывает в LoopingFadeOutDuration значение 0.5f
495 Записывает в LoopingFadeVolumeLevel значение 0.0f
496 Записывает в bOverrideSpawnCondition значение false
497 Записывает в bOverridePlacementInfo значение false
498 Записывает в bUseSoundParameterInterface значение false
```

<a id="sym-614395"></a>

## FGameplayCueNotify_SoundInfo::PlaySound

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 501 · function

```
bool FGameplayCueNotify_SoundInfo::PlaySound(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

AST · строки 501–556

```
503 Объявляет — UAudioComponent* AudioComponent = nullptr;
504 Объявляет — bool bSoundPlayed = false;
506 Если (Sound != nullptr)
508   Объявляет — const FGameplayCueNotify_SpawnCondition& SpawnCondition = SpawnContext.GetSpawnCondition(bOverrideSpawnCondition, SpawnConditionOverride);
509   Объявляет — const FGameplayCueNotify_PlacementInfo& PlacementInfo = SpawnContext.GetPlacementInfo(bOverridePlacementInfo, PlacementInfoOverride);
511   Если (SpawnCondition.ShouldSpawn(SpawnContext))
513     Объявляет — FTransform SpawnTransform;
515     Если (PlacementInfo.FindSpawnTransform(SpawnContext, SpawnTransform))
517       Объявляет — const bool bStopWhenAttachedToDestroyed = false;
518       Объявляет — const bool bAutoDestroy = true;
519       Объявляет — const float VolumeMultiplier = 1.0f;
520       Объявляет — const float PitchMultiplier = 1.0f;
521       Объявляет — const float StartTime = 0.0f;
522       Объявляет — USoundAttenuation* AttenuationSettings = nullptr;
523       Объявляет — USoundConcurrency* ConcurrencySettings = nullptr;
525       Объявляет — const FVector SpawnLocation = SpawnTransform.GetLocation();
526       Объявляет — const FRotator SpawnRotation = SpawnTransform.Rotator();
528       Если (SpawnContext.TargetComponent && (PlacementInfo.AttachPolicy == EGameplayCueNotify_AttachPolicy::AttachToTarget))
530         Объявляет — const EAttachLocation::Type AttachLocationType = GetAttachLocationTypeFromRule(PlacementInfo.AttachmentRule);
532         Записывает в AudioComponent значение UGameplayStatics::SpawnSoundAttached(Sound, SpawnContext.TargetComponent, PlacementInfo.SocketName, SpawnLocation, SpawnRotation, AttachLocationType, bStopWhenAttachedToDestroyed, VolumeMultiplier, PitchMultiplier, StartTime, AttenuationSettings, ConcurrencySettings, bAutoDestroy)
536       Иначе
536         Если (Sound->IsLooping())
538           Записывает в AudioComponent значение UGameplayStatics::SpawnSoundAtLocation(SpawnContext.World, Sound, SpawnLocation, SpawnRotation, VolumeMultiplier, PitchMultiplier, StartTime, AttenuationSettings, ConcurrencySettings, bAutoDestroy)
541         Иначе
543           Вызывает UGameplayStatics::PlaySoundAtLocation(SpawnContext.World, Sound, SpawnLocation, SpawnRotation, VolumeMultiplier, PitchMultiplier, StartTime, AttenuationSettings, ConcurrencySettings, SpawnContext.TargetActor)
547       Записывает в bSoundPlayed значение true
553 Вызывает OutSpawnResult.AudioComponents.Add(AudioComponent)
555 Возвращает bSoundPlayed
```

<a id="sym-614396"></a>

## FGameplayCueNotify_SoundInfo::ValidateBurstAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 558 · function

```
void FGameplayCueNotify_SoundInfo::ValidateBurstAssets(const UObject * ContainingAsset,const FString & Context,FDataValidationContext & ValidationContext) const
```

AST · строки 558–573

```
560 Ветка препроцессора — #if WITH_EDITORONLY_DATA
561   Если (Sound != nullptr)
563     Если (!Sound->IsOneShot())
565       Вызывает ValidationContext.AddError(FText::Format( LOCTEXT("SoundCue_ShouldNotLoop", "Sound [{0}] used in slot [{1}] for asset [{2}] is not a one-shot, but the slot is a one-shot (the instance will be orphaned)."), FText::AsCultureInvariant(Sound->GetPathName()), FText::AsCultureInvariant(Context), FText::AsCultureInvariant(ContainingAsset->GetPathName())))
```

<a id="sym-614397"></a>

## FGameplayCueNotify_CameraShakeInfo::FGameplayCueNotify_CameraShakeInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 578 · function

```
FGameplayCueNotify_CameraShakeInfo::FGameplayCueNotify_CameraShakeInfo()
```

AST · строки 578–592

```
580 Записывает в CameraShake значение nullptr
581 Записывает в ShakeScale значение 1.0f
583 Записывает в PlaySpace значение EGameplayCueNotify_EffectPlaySpace::CameraSpace
585 Записывает в bOverrideSpawnCondition значение false
586 Записывает в bOverridePlacementInfo значение false
588 Записывает в bPlayInWorld значение false
589 Записывает в WorldInnerRadius значение 0.0f
590 Записывает в WorldOuterRadius значение 0.0f
591 Записывает в WorldFalloffExponent значение 1.0f
```

<a id="sym-614398"></a>

## FGameplayCueNotify_CameraShakeInfo::PlayCameraShake

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 594 · function

```
bool FGameplayCueNotify_CameraShakeInfo::PlayCameraShake(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

AST · строки 594–662

```
596 Если (!CameraShake || (ShakeScale <= 0.0f))
598   Возвращает false
601 Объявляет — const FGameplayCueNotify_SpawnCondition& SpawnCondition = SpawnContext.GetSpawnCondition(bOverrideSpawnCondition, SpawnConditionOverride);
602 Объявляет — const FGameplayCueNotify_PlacementInfo& PlacementInfo = SpawnContext.GetPlacementInfo(bOverridePlacementInfo, PlacementInfoOverride);
604 Если (!SpawnCondition.ShouldSpawn(SpawnContext))
606   Возвращает false
609 Объявляет — const ECameraShakePlaySpace CameraShakePlaySpace = GetCameraShakePlaySpace(PlaySpace);
612 Если (bPlayInWorld)
614   Объявляет — FTransform SpawnTransform;
615   Если (!PlacementInfo.FindSpawnTransform(SpawnContext, SpawnTransform))
617     Возвращает false
620   Объявляет — const FVector SpawnLocation = SpawnTransform.GetLocation();
622   Вызывает check(SpawnContext.World)
623   Цикл — for (FConstPlayerControllerIterator Iterator = SpawnContext.World->GetPlayerControllerIterator(); Iterator; ++Iterator)
625     Объявляет — APlayerController* PC = Iterator->Get();
626     Если (!PC || !PC->PlayerCameraManager || !PC->IsLocalController())
628       Переходит к следующей итерации — continue;
631     Объявляет — const APawn* Pawn = PC->GetPawn();
632     Если (!Pawn)
634       Переходит к следующей итерации — continue;
637     Объявляет — const FVector PawnLocation = Pawn->GetActorLocation();
638     Объявляет — const float FalloffIntensity = CalculateFalloffIntensity(SpawnLocation, PawnLocation, WorldInnerRadius, WorldOuterRadius, WorldFalloffExponent);
640     Если (FalloffIntensity <= 0.0f)
642       Переходит к следующей итерации — continue;
645     Объявляет — UCameraShakeBase* CameraShakeInstance = PC->PlayerCameraManager->StartCameraShake(CameraShake, (ShakeScale * FalloffIntensity), CameraShakePlaySpace, FRotator::ZeroRotator);
646     Вызывает OutSpawnResult.CameraShakes.Add(CameraShakeInstance)
649 Иначе
652   Объявляет — APlayerController* TargetPC = SpawnContext.FindLocalPlayerController(EGameplayCueNotify_LocallyControlledSource::TargetActor);
654   Если (TargetPC && TargetPC->PlayerCameraManager)
656     Объявляет — UCameraShakeBase* CameraShakeInstance = TargetPC->PlayerCameraManager->StartCameraShake(CameraShake, ShakeScale, CameraShakePlaySpace, FRotator::ZeroRotator);
657     Вызывает OutSpawnResult.CameraShakes.Add(CameraShakeInstance)
661 Возвращает (OutSpawnResult.CameraShakes.Num() > 0)
```

<a id="sym-614399"></a>

## FGameplayCueNotify_CameraShakeInfo::ValidateBurstAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 664 · function

```
void FGameplayCueNotify_CameraShakeInfo::ValidateBurstAssets(const UObject * ContainingAsset,const FString & Context,FDataValidationContext & ValidationContext) const
```

AST · строки 664–682

```
666 Ветка препроцессора — #if WITH_EDITORONLY_DATA
667   Если (CameraShake != nullptr)
669     Объявляет — UCameraShakeBase* CameraShakeCDO = CameraShake->GetDefaultObject<UCameraShakeBase>();
670     Объявляет — FCameraShakeInfo CameraShakeInfo;
671     Вызывает CameraShakeCDO->GetShakeInfo(CameraShakeInfo)
672     Если (CameraShakeInfo.Duration.IsInfinite())
674       Вызывает ValidationContext.AddError(FText::Format( LOCTEXT("CameraShake_ShouldNotLoop", "Camera shake [{0}] used in slot [{1}] for asset [{2}] will oscillate forever, but the slot is a one-shot (the instance will leak)."), FText::AsCultureInvariant(CameraShake->GetPathName()), FText::AsCultureInvariant(Context), FText::AsCultureInvariant(ContainingAsset->GetPathName())))
```

<a id="sym-614400"></a>

## FGameplayCueNotify_CameraLensEffectInfo::FGameplayCueNotify_CameraLensEffectInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 688 · function

```
FGameplayCueNotify_CameraLensEffectInfo::FGameplayCueNotify_CameraLensEffectInfo()
```

AST · строки 688–698

```
690 Записывает в CameraLensEffect значение nullptr
692 Записывает в bOverrideSpawnCondition значение false
693 Записывает в bOverridePlacementInfo значение false
695 Записывает в bPlayInWorld значение false
696 Записывает в WorldInnerRadius значение 0.0f
697 Записывает в WorldOuterRadius значение 0.0f
```

<a id="sym-614401"></a>

## FGameplayCueNotify_CameraLensEffectInfo::PlayCameraLensEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 700 · function

```
bool FGameplayCueNotify_CameraLensEffectInfo::PlayCameraLensEffect(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

AST · строки 700–766

```
702 Если (!CameraLensEffect)
704   Возвращает false
707 Объявляет — const FGameplayCueNotify_SpawnCondition& SpawnCondition = SpawnContext.GetSpawnCondition(bOverrideSpawnCondition, SpawnConditionOverride);
708 Объявляет — const FGameplayCueNotify_PlacementInfo& PlacementInfo = SpawnContext.GetPlacementInfo(bOverridePlacementInfo, PlacementInfoOverride);
710 Если (!SpawnCondition.ShouldSpawn(SpawnContext))
712   Возвращает false
716 Если (bPlayInWorld)
718   Объявляет — FTransform SpawnTransform;
719   Если (!PlacementInfo.FindSpawnTransform(SpawnContext, SpawnTransform))
721     Возвращает false
724   Объявляет — const FVector SpawnLocation = SpawnTransform.GetLocation();
726   Вызывает check(SpawnContext.World)
727   Цикл — for (FConstPlayerControllerIterator Iterator = SpawnContext.World->GetPlayerControllerIterator(); Iterator; ++Iterator)
729     Объявляет — APlayerController* PC = Iterator->Get();
730     Если (!PC || !PC->PlayerCameraManager || !PC->IsLocalController())
732       Переходит к следующей итерации — continue;
735     Объявляет — const APawn* Pawn = PC->GetPawn();
736     Если (!Pawn)
738       Переходит к следующей итерации — continue;
741     Объявляет — const FVector PawnLocation = Pawn->GetActorLocation();
742     Объявляет — const float FalloffIntensity = CalculateFalloffIntensity(SpawnLocation, PawnLocation, WorldInnerRadius, WorldOuterRadius, 1.0f);
744     Если (FalloffIntensity <= 0.0f)
746       Переходит к следующей итерации — continue;
749     Объявляет — TScriptInterface<ICameraLensEffectInterface> CameraLensEffectInstance = PC->PlayerCameraManager->AddGenericCameraLensEffect(CameraLensEffect);
750     Вызывает OutSpawnResult.CameraLensEffects.Add(CameraLensEffectInstance)
753 Иначе
756   Объявляет — APlayerController* TargetPC = SpawnContext.FindLocalPlayerController(EGameplayCueNotify_LocallyControlledSource::TargetActor);
758   Если (TargetPC && TargetPC->PlayerCameraManager)
760     Объявляет — TScriptInterface<ICameraLensEffectInterface> CameraLensEffectInstance = TargetPC->PlayerCameraManager->AddGenericCameraLensEffect(CameraLensEffect);
761     Вызывает OutSpawnResult.CameraLensEffects.Add(CameraLensEffectInstance)
765 Возвращает (OutSpawnResult.CameraLensEffects.Num() > 0)
```

<a id="sym-614402"></a>

## FGameplayCueNotify_CameraLensEffectInfo::ValidateBurstAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 768 · function

```
void FGameplayCueNotify_CameraLensEffectInfo::ValidateBurstAssets(const UObject * ContainingAsset,const FString & Context,FDataValidationContext & ValidationContext) const
```

AST · строки 768–786

```
770 Ветка препроцессора — #if WITH_EDITORONLY_DATA
771   Если (CameraLensEffect != nullptr)
773     Если (ICameraLensEffectInterface* CameraLensEffectCDO = Cast<ICameraLensEffectInterface>(CameraLensEffect->GetDefaultObject<AActor>()))
775       Если (CameraLensEffectCDO->IsLooping())
777         Вызывает ValidationContext.AddError(FText::Format( LOCTEXT("CameraLensEffect_ShouldNotLoop", "Camera lens effect [{0}] used in slot [{1}] for asset [{2}] is set to looping, but the slot is a one-shot (the instance will leak)."), FText::AsCultureInvariant(CameraLensEffect->GetPathName()), FText::AsCultureInvariant(Context), FText::AsCultureInvariant(ContainingAsset->GetPathName())))
```

<a id="sym-614403"></a>

## FGameplayCueNotify_ForceFeedbackInfo::FGameplayCueNotify_ForceFeedbackInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 792 · function

```
FGameplayCueNotify_ForceFeedbackInfo::FGameplayCueNotify_ForceFeedbackInfo()
```

AST · строки 792–804

```
794 Записывает в ForceFeedbackEffect значение nullptr
795 Записывает в ForceFeedbackTag значение NAME_None
797 Записывает в bIsLooping значение false
798 Записывает в bOverrideSpawnCondition значение false
799 Записывает в bOverridePlacementInfo значение false
801 Записывает в bPlayInWorld значение false
802 Записывает в WorldIntensity значение 1.0f
803 Записывает в WorldAttenuation значение nullptr
```

<a id="sym-614404"></a>

## FGameplayCueNotify_ForceFeedbackInfo::PlayForceFeedback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 806 · function

```
bool FGameplayCueNotify_ForceFeedbackInfo::PlayForceFeedback(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

AST · строки 806–870

```
808 Если (!ForceFeedbackEffect)
810   Возвращает false
813 Объявляет — const FGameplayCueNotify_SpawnCondition& SpawnCondition = SpawnContext.GetSpawnCondition(bOverrideSpawnCondition, SpawnConditionOverride);
814 Объявляет — const FGameplayCueNotify_PlacementInfo& PlacementInfo = SpawnContext.GetPlacementInfo(bOverridePlacementInfo, PlacementInfoOverride);
816 Если (!SpawnCondition.ShouldSpawn(SpawnContext))
818   Возвращает false
822 Если (bPlayInWorld)
824   Объявляет — FTransform SpawnTransform;
825   Если (!PlacementInfo.FindSpawnTransform(SpawnContext, SpawnTransform))
827     Возвращает false
830   Объявляет — const FVector SpawnLocation = SpawnTransform.GetLocation();
831   Объявляет — const FRotator SpawnRotation = SpawnTransform.Rotator();
832   Объявляет — const bool bStopWhenAttachedToDestroyed = false;
833   Объявляет — const bool bAutoDestroy = true;
834   Объявляет — const float StartTime = 0.0f;
836   Если (SpawnContext.TargetComponent && (PlacementInfo.AttachPolicy == EGameplayCueNotify_AttachPolicy::AttachToTarget))
838     Объявляет — const EAttachLocation::Type AttachLocationType = GetAttachLocationTypeFromRule(PlacementInfo.AttachmentRule);
840     Записывает в OutSpawnResult.ForceFeedbackComponent значение UGameplayStatics::SpawnForceFeedbackAttached(ForceFeedbackEffect, SpawnContext.TargetComponent, PlacementInfo.SocketName, SpawnLocation, SpawnRotation, AttachLocationType, bStopWhenAttachedToDestroyed, bIsLooping, WorldIntensity, StartTime, WorldAttenuation, bAutoDestroy)
844   Иначе
846     Записывает в OutSpawnResult.ForceFeedbackComponent значение UGameplayStatics::SpawnForceFeedbackAtLocation(SpawnContext.World, ForceFeedbackEffect, SpawnLocation, SpawnRotation, bIsLooping, WorldIntensity, StartTime, WorldAttenuation, bAutoDestroy)
850   Возвращает (OutSpawnResult.ForceFeedbackComponent != nullptr)
854 Объявляет — APlayerController* TargetPC = SpawnContext.FindLocalPlayerController(EGameplayCueNotify_LocallyControlledSource::TargetActor);
855 Если (TargetPC)
857   Объявляет — FForceFeedbackParameters ForceFeedbackParameters;
858   Записывает в ForceFeedbackParameters.Tag значение ForceFeedbackTag
859   Записывает в ForceFeedbackParameters.bLooping значение bIsLooping
860   Записывает в ForceFeedbackParameters.bIgnoreTimeDilation значение false
861   Записывает в ForceFeedbackParameters.bPlayWhilePaused значение false
863   Вызывает TargetPC->ClientPlayForceFeedback(ForceFeedbackEffect, ForceFeedbackParameters)
865   Записывает в OutSpawnResult.ForceFeedbackTargetPC значение TargetPC
866   Возвращает true
869 Возвращает false
```

<a id="sym-614405"></a>

## FGameplayCueNotify_InputDevicePropertyInfo::SetDeviceProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 872 · function

```
bool FGameplayCueNotify_InputDevicePropertyInfo::SetDeviceProperties(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

AST · строки 872–900

```
874 Если (DeviceProperties.IsEmpty())
876   Возвращает false
879 Если (APlayerController* TargetPC = SpawnContext.FindLocalPlayerController(EGameplayCueNotify_LocallyControlledSource::TargetActor))
882   Если (UInputDeviceSubsystem* System = UInputDeviceSubsystem::Get())
884     Объявляет — FActivateDevicePropertyParams Params = {};
885     Записывает в Params.UserId значение TargetPC->GetPlatformUserId()
887     Если (ensure(Params.UserId.IsValid()))
889       Перебор — for (TSubclassOf<UInputDeviceProperty> PropClass : DeviceProperties)
891         Объявляет — FInputDevicePropertyHandle Handle = System->ActivateDevicePropertyOfClass(PropClass, Params);
892         Вызывает ensure(Handle.IsValid())
894       Возвращает true
899 Возвращает false
```

<a id="sym-614406"></a>

## FGameplayCueNotify_InputDevicePropertyInfo::ValidateBurstAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 902 · function

```
void FGameplayCueNotify_InputDevicePropertyInfo::ValidateBurstAssets(const UObject * ContainingAsset,const FString & Context,FDataValidationContext & ValidationContext) const
```

AST · строки 902–916

```
904 Ветка препроцессора — #if WITH_EDITORONLY_DATA
905   Перебор — for (const TSubclassOf<UInputDeviceProperty>& PropClass : DeviceProperties)
907     Если (!PropClass)
909       Вызывает ValidationContext.AddError(FText::Format( LOCTEXT("InputDeviceProperty_ShouldNotBeNull", "There is a null device property class used in slot [{0}] for asset [{1}]."), FText::AsCultureInvariant(Context), FText::AsCultureInvariant(ContainingAsset->GetPathName())))
```

<a id="sym-614407"></a>

## FGameplayCueNotify_ForceFeedbackInfo::ValidateBurstAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 918 · function

```
void FGameplayCueNotify_ForceFeedbackInfo::ValidateBurstAssets(const UObject * ContainingAsset,const FString & Context,FDataValidationContext & ValidationContext) const
```

AST · строки 918–933

```
920 Ветка препроцессора — #if WITH_EDITORONLY_DATA
921   Если (ForceFeedbackEffect)
923     Если (bIsLooping)
925       Вызывает ValidationContext.AddError(FText::Format( LOCTEXT("ForceFeedback_ShouldNotLoop", "Force feedback effect [{0}] used in slot [{1}] for asset [{2}] is set to looping, but the slot is a one-shot (the instance will leak)."), FText::AsCultureInvariant(ForceFeedbackEffect->GetPathName()), FText::AsCultureInvariant(Context), FText::AsCultureInvariant(ContainingAsset->GetPathName())))
```

<a id="sym-614408"></a>

## FGameplayCueNotify_DecalInfo::FGameplayCueNotify_DecalInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 939 · function

```
FGameplayCueNotify_DecalInfo::FGameplayCueNotify_DecalInfo()
```

AST · строки 939–950

```
941 Записывает в DecalMaterial значение nullptr
942 Записывает в DecalSize значение FVector(128.0f, 256.0f, 256.0f)
944 Записывает в bOverrideSpawnCondition значение false
945 Записывает в bOverridePlacementInfo значение false
947 Записывает в bOverrideFadeOut значение false
948 Записывает в FadeOutStartDelay значение 0.0f
949 Записывает в FadeOutDuration значение 0.0f
```

<a id="sym-614409"></a>

## FGameplayCueNotify_DecalInfo::SpawnDecal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 952 · function

```
bool FGameplayCueNotify_DecalInfo::SpawnDecal(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

AST · строки 952–1010

```
954 Если (!DecalMaterial)
956   Возвращает false
959 Объявляет — const FGameplayCueNotify_SpawnCondition& SpawnCondition = SpawnContext.GetSpawnCondition(bOverrideSpawnCondition, SpawnConditionOverride);
960 Объявляет — const FGameplayCueNotify_PlacementInfo& PlacementInfo = SpawnContext.GetPlacementInfo(bOverridePlacementInfo, PlacementInfoOverride);
962 Если (!SpawnCondition.ShouldSpawn(SpawnContext))
964   Возвращает false
967 Объявляет — FTransform SpawnTransform;
968 Если (!PlacementInfo.FindSpawnTransform(SpawnContext, SpawnTransform))
970   Возвращает false
974 Если (!PlacementInfo.bOverrideRotation)
976   Объявляет — const FQuat InverseRotation = SpawnTransform.GetRotation().Inverse();
977   Вызывает SpawnTransform.SetRotation(InverseRotation)
980 Объявляет — UDecalComponent* SpawnedDecalComponent = nullptr;
982 Объявляет — const FVector SpawnLocation = SpawnTransform.GetLocation();
983 Объявляет — const FRotator SpawnRotation = SpawnTransform.Rotator();
984 Объявляет — const float LifeSpan = 0.0f;
986 Если (SpawnContext.TargetComponent && (PlacementInfo.AttachPolicy == EGameplayCueNotify_AttachPolicy::AttachToTarget))
988   Объявляет — const EAttachLocation::Type AttachLocationType = GetAttachLocationTypeFromRule(PlacementInfo.AttachmentRule);
990   Записывает в SpawnedDecalComponent значение UGameplayStatics::SpawnDecalAttached(DecalMaterial, DecalSize, SpawnContext.TargetComponent, PlacementInfo.SocketName, SpawnLocation, SpawnRotation, AttachLocationType, LifeSpan)
993 Иначе
995   Записывает в SpawnedDecalComponent значение UGameplayStatics::SpawnDecalAtLocation(SpawnContext.World, DecalMaterial, DecalSize, SpawnLocation, SpawnRotation, LifeSpan)
998 Если (ensure(SpawnedDecalComponent))
1000   Если (bOverrideFadeOut)
1002     Объявляет — constexpr bool bDestroyOwnerAfterFade = false;
1003     Вызывает SpawnedDecalComponent->SetFadeOut(FadeOutStartDelay, FadeOutDuration, bDestroyOwnerAfterFade)
1007 Записывает в OutSpawnResult.DecalComponent значение SpawnedDecalComponent
1009 Возвращает (OutSpawnResult.DecalComponent != nullptr)
```

<a id="sym-614410"></a>

## FGameplayCueNotify_BurstEffects::FGameplayCueNotify_BurstEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 1016 · function

```
FGameplayCueNotify_BurstEffects::FGameplayCueNotify_BurstEffects()
```

AST · строки 1016–1018

```
1017 Пустое тело функции.
```

<a id="sym-614411"></a>

## FGameplayCueNotify_BurstEffects::ExecuteEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 1020 · function

```
void FGameplayCueNotify_BurstEffects::ExecuteEffects(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

AST · строки 1020–1043

```
1022 Если (!SpawnContext.World)
1024   Вызывает UE_LOGF(LogGameplayCueNotify, Error, "GameplayCueNotify: Trying to execute Burst effects with a NULL world.")
1025   Завершает вызов без значения
1028 Перебор — for (const FGameplayCueNotify_ParticleInfo& ParticleInfo : BurstParticles)
1030   Вызывает ParticleInfo.PlayParticleEffect(SpawnContext, OutSpawnResult)
1033 Перебор — for (const FGameplayCueNotify_SoundInfo& SoundInfo : BurstSounds)
1035   Вызывает SoundInfo.PlaySound(SpawnContext, OutSpawnResult)
1038 Вызывает BurstCameraShake.PlayCameraShake(SpawnContext, OutSpawnResult)
1039 Вызывает BurstCameraLensEffect.PlayCameraLensEffect(SpawnContext, OutSpawnResult)
1040 Вызывает BurstForceFeedback.PlayForceFeedback(SpawnContext, OutSpawnResult)
1041 Вызывает BurstDevicePropertyEffect.SetDeviceProperties(SpawnContext, OutSpawnResult)
1042 Вызывает BurstDecal.SpawnDecal(SpawnContext, OutSpawnResult)
```

<a id="sym-614412"></a>

## FGameplayCueNotify_BurstEffects::ValidateAssociatedAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 1045 · function

```
void FGameplayCueNotify_BurstEffects::ValidateAssociatedAssets(const UObject * ContainingAsset,const FString & Context,FDataValidationContext & ValidationContext) const
```

AST · строки 1045–1061

```
1047 Перебор — for (const FGameplayCueNotify_ParticleInfo& ParticleInfo : BurstParticles)
1049   Вызывает ParticleInfo.ValidateBurstAssets(ContainingAsset, Context + TEXT(".BurstParticles"), ValidationContext)
1052 Перебор — for (const FGameplayCueNotify_SoundInfo& SoundInfo : BurstSounds)
1054   Вызывает SoundInfo.ValidateBurstAssets(ContainingAsset, Context + TEXT(".BurstSounds"), ValidationContext)
1057 Вызывает BurstCameraShake.ValidateBurstAssets(ContainingAsset, Context + TEXT(".BurstCameraShake"), ValidationContext)
1058 Вызывает BurstCameraLensEffect.ValidateBurstAssets(ContainingAsset, Context + TEXT(".BurstCameraLensEffect"), ValidationContext)
1059 Вызывает BurstForceFeedback.ValidateBurstAssets(ContainingAsset, Context + TEXT(".BurstForceFeedback"), ValidationContext)
1060 Вызывает BurstDevicePropertyEffect.ValidateBurstAssets(ContainingAsset, Context + TEXT(".BurstDevicePropertyEffect"), ValidationContext)
```

<a id="sym-614413"></a>

## FGameplayCueNotify_LoopingEffects::FGameplayCueNotify_LoopingEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 1067 · function

```
FGameplayCueNotify_LoopingEffects::FGameplayCueNotify_LoopingEffects()
```

AST · строки 1067–1069

```
1068 Пустое тело функции.
```

<a id="sym-614414"></a>

## FGameplayCueNotify_LoopingEffects::StartEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 1071 · function

```
void FGameplayCueNotify_LoopingEffects::StartEffects(const FGameplayCueNotify_SpawnContext & SpawnContext,FGameplayCueNotify_SpawnResult & OutSpawnResult) const
```

AST · строки 1071–1093

```
1073 Если (!SpawnContext.World)
1075   Вызывает UE_LOGF(LogGameplayCueNotify, Error, "GameplayCueNotify: Trying to start Looping effects with a NULL world.")
1076   Завершает вызов без значения
1079 Перебор — for (const FGameplayCueNotify_ParticleInfo& ParticleInfo : LoopingParticles)
1081   Вызывает ParticleInfo.PlayParticleEffect(SpawnContext, OutSpawnResult)
1084 Перебор — for (const FGameplayCueNotify_SoundInfo& SoundInfo : LoopingSounds)
1086   Вызывает SoundInfo.PlaySound(SpawnContext, OutSpawnResult)
1089 Вызывает LoopingCameraShake.PlayCameraShake(SpawnContext, OutSpawnResult)
1090 Вызывает LoopingCameraLensEffect.PlayCameraLensEffect(SpawnContext, OutSpawnResult)
1091 Вызывает LoopingForceFeedback.PlayForceFeedback(SpawnContext, OutSpawnResult)
1092 Вызывает LoopingInputDevicePropertyEffect.SetDeviceProperties(SpawnContext, OutSpawnResult)
```

<a id="sym-614415"></a>

## FGameplayCueNotify_LoopingEffects::StopEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 1095 · function

```
void FGameplayCueNotify_LoopingEffects::StopEffects(FGameplayCueNotify_SpawnResult & SpawnResult) const
```

AST · строки 1095–1171

```
1098 Перебор — for (UFXSystemComponent* FXSC : SpawnResult.FxSystemComponents)
1100   Если (FXSC)
1102     Вызывает FXSC->Deactivate()
1107 Вызывает ensure(LoopingSounds.Num() == SpawnResult.AudioComponents.Num())
1109 Цикл — for (int32 SoundIndex = 0; SoundIndex < SpawnResult.AudioComponents.Num(); ++SoundIndex)
1111   Объявляет — UAudioComponent* AudioComponent = SpawnResult.AudioComponents[SoundIndex];
1112   Если (AudioComponent)
1114     Объявляет — const FGameplayCueNotify_SoundInfo* SoundInfo = &LoopingSounds[SoundIndex];
1116     Если (SoundInfo->bUseSoundParameterInterface)
1119       Вызывает AudioComponent->SetTriggerParameter(SoundInfo->SoundParameterInterfaceInfo.StopTriggerName)
1122     Если (LoopingSounds.IsValidIndex(SoundIndex))
1124       Если (SoundInfo->LoopingFadeOutDuration > 0.0f)
1126         Вызывает AudioComponent->FadeOut(SoundInfo->LoopingFadeOutDuration, SoundInfo->LoopingFadeVolumeLevel)
1127         Переходит к следующей итерации — continue;
1131     Вызывает AudioComponent->Stop()
1136 Перебор — for (UCameraShakeBase* CameraShake : SpawnResult.CameraShakes)
1138   Если (CameraShake)
1140     Объявляет — const bool bStopImmediately = false;
1141     Вызывает CameraShake->StopShake(bStopImmediately)
1146 Перебор — for (TScriptInterface<ICameraLensEffectInterface> CameraLensEffect : SpawnResult.CameraLensEffects)
1148   Если (CameraLensEffect)
1150     Вызывает CameraLensEffect->DeactivateLensEffect()
1156 Если (SpawnResult.ForceFeedbackComponent)
1158   Вызывает SpawnResult.ForceFeedbackComponent->Stop()
1161 Если (SpawnResult.ForceFeedbackTargetPC)
1163   Вызывает SpawnResult.ForceFeedbackTargetPC->ClientStopForceFeedback(LoopingForceFeedback.ForceFeedbackEffect, LoopingForceFeedback.ForceFeedbackTag)
1167 Вызывает ensure(SpawnResult.DecalComponent == nullptr)
1170 Вызывает SpawnResult.Reset()
```

<a id="sym-614416"></a>

## FGameplayCueNotify_LoopingEffects::ValidateAssociatedAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotifyTypes.cpp, строка 1173 · function

```
void FGameplayCueNotify_LoopingEffects::ValidateAssociatedAssets(const UObject * ContainingAsset,const FString & Context,class FDataValidationContext & ValidationErrors) const
```

AST · строки 1173–1175

```
1174 Пустое тело функции.
```

<a id="sym-614417"></a>

## AGameplayCueNotify_Actor::AGameplayCueNotify_Actor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 36 · function

```
AGameplayCueNotify_Actor::AGameplayCueNotify_Actor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 36–59

```
37 Инициализирует — : Super(ObjectInitializer)
39 Записывает в IsOverride значение true
40 Записывает в PrimaryActorTick.bCanEverTick значение true
41 Записывает в PrimaryActorTick.bStartWithTickEnabled значение false
42 Записывает в bAutoDestroyOnRemove значение false
43 Записывает в AutoDestroyDelay значение 0.f
44 Записывает в bUniqueInstancePerSourceObject значение false
45 Записывает в bUniqueInstancePerInstigator значение false
46 Записывает в bAllowMultipleOnActiveEvents значение true
47 Записывает в bAllowMultipleWhileActiveEvents значение true
48 Записывает в bHasHandledOnRemoveEvent значение false
50 Записывает в NumPreallocatedInstances значение 0
52 Записывает в bHasHandledOnActiveEvent значение false
53 Записывает в bHasHandledWhileActiveEvent значение false
54 Записывает в bInRecycleQueue значение false
55 Записывает в bAutoAttachToOwner значение false
57 Записывает в WarnIfLatentActionIsStillRunning значение true
58 Записывает в WarnIfTimelineIsStillRunning значение true
```

<a id="sym-614418"></a>

## AGameplayCueNotify_Actor::EndPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 61 · function

```
void AGameplayCueNotify_Actor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 61–78

```
63 Если (UGameplayCueManager::IsGameplayCueRecylingEnabled() && (EndPlayReason == EEndPlayReason::Destroyed))
65   Объявляет — UWorld* World = GetWorld();
66   Если (World && !World->IsPlayingReplay() && (World->WorldType == EWorldType::Game))
68     Вызывает UE_LOGF(LogGameplayCueNotify, Error, "GameplayCueNotify [%ls] is calling EndPlay(). This should not happen since they are recycled through the GameplayCueManager.", *GetName())
72 Если (EndPlayReason == EEndPlayReason::Destroyed)
74   Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->NotifyGameplayCueActorEndPlay(this)
77 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-614419"></a>

## AGameplayCueNotify_Actor::K2_DestroyActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 80 · function

```
void AGameplayCueNotify_Actor::K2_DestroyActor()
```

AST · строки 80–90

```
82 Если (UGameplayCueManager::IsGameplayCueRecylingEnabled())
84   Вызывает UE_LOGF(LogGameplayCueNotify, Warning, "GameplayCueNotify [%ls] is calling DesotryActor(). This is not necessary as GCs will be cleaned up and recycled automatically.", *GetName())
86 Иначе
88   Вызывает Super::K2_DestroyActor()
```

<a id="sym-614420"></a>

## AGameplayCueNotify_Actor::Destroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 92 · function

```
void AGameplayCueNotify_Actor::Destroyed()
```

AST · строки 92–104

```
94 Если (UGameplayCueManager::IsGameplayCueRecylingEnabled())
96   Объявляет — UWorld* World = GetWorld();
97   Если (World && !World->IsPlayingReplay() && (World->WorldType == EWorldType::Game))
99     Вызывает UE_LOGF(LogGameplayCueNotify, Error, "GameplayCueNotify [%ls] is calling Destroyed(). This should not happen since they are recycled through the GameplayCueManager.", *GetName())
103 Вызывает Super::Destroyed()
```

<a id="sym-614421"></a>

## AGameplayCueNotify_Actor::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 107 · function

```
EDataValidationResult AGameplayCueNotify_Actor::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 107–128

```
109 Объявляет — EDataValidationResult ReturnValue = Super::IsDataValid(Context);
111 Объявляет — auto IsBlueprintOverride = [&](const FName& FuncName) -> bool { const UFunction* Func = GetClass()->FindFunctionByName(FuncName); return Func && ensure(Func->GetOuter()) && Func->GetOuter()->IsA(UBlueprintGeneratedClass::StaticClass()); };
118 Объявляет — bool bHasOnActiveInBP = IsBlueprintOverride(GET_FUNCTION_NAME_CHECKED(AGameplayCueNotify_Actor, OnActive));
119 Объявляет — bool bHasWhileActiveInBP = IsBlueprintOverride(GET_FUNCTION_NAME_CHECKED(AGameplayCueNotify_Actor, WhileActive));
120 Объявляет — bool bHasOnRemoveInBP = IsBlueprintOverride(GET_FUNCTION_NAME_CHECKED(AGameplayCueNotify_Actor, OnRemove));
122 Если (bHasOnActiveInBP && bHasOnRemoveInBP && !bHasWhileActiveInBP)
124   Вызывает Context.AddWarning(LOCTEXT("OnActiveAndOnRemove", "OnCeaseRelevant implemented without OnBecomeRelevant. OnBurst is likely a mistake (if not, implement a blank OnBecomeRelevant)."))
127 Возвращает ReturnValue
```

<a id="sym-614422"></a>

## AGameplayCueNotify_Actor::IsDataValid::__anonfa527c4c0102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 112 · function

```
bool AGameplayCueNotify_Actor::IsDataValid::__anonfa527c4c0102(const FName& FuncName)
```

Лямбда AST · строки 112–116

```
111 Захват лямбды — [&]
113 Объявляет — const UFunction* Func = GetClass()->FindFunctionByName(FuncName);
114 Возвращает Func && ensure(Func->GetOuter()) && Func->GetOuter()->IsA(UBlueprintGeneratedClass::StaticClass())
```

<a id="sym-614423"></a>

## AGameplayCueNotify_Actor::PostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 130 · function

```
void AGameplayCueNotify_Actor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 130–141

```
132 Объявляет — const FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
133 Объявляет — UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(GetClass());
135 Если (PropertyThatChanged && PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(AGameplayCueNotify_Actor, GameplayCueTag))
137   Вызывает DeriveGameplayCueTagFromAssetName()
138   Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->HandleAssetDeleted(Blueprint)
139   Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->HandleAssetAdded(Blueprint)
```

<a id="sym-614424"></a>

## AGameplayCueNotify_Actor::DeriveGameplayCueTagFromAssetName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 144 · function

```
void AGameplayCueNotify_Actor::DeriveGameplayCueTagFromAssetName()
```

AST · строки 144–147

```
146 Вызывает UAbilitySystemGlobals::DeriveGameplayCueTagFromClass<AGameplayCueNotify_Actor>(this)
```

<a id="sym-614425"></a>

## AGameplayCueNotify_Actor::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 149 · function

```
void AGameplayCueNotify_Actor::Serialize(FArchive & Ar)
```

AST · строки 149–162

```
151 Если (Ar.IsSaving())
153   Вызывает DeriveGameplayCueTagFromAssetName()
156 Вызывает Super::Serialize(Ar)
158 Если (Ar.IsLoading())
160   Вызывает DeriveGameplayCueTagFromAssetName()
```

<a id="sym-614426"></a>

## AGameplayCueNotify_Actor::BeginPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 164 · function

```
void AGameplayCueNotify_Actor::BeginPlay()
```

AST · строки 164–168

```
166 Вызывает Super::BeginPlay()
167 Вызывает AttachToOwnerIfNecessary()
```

<a id="sym-614427"></a>

## AGameplayCueNotify_Actor::SetOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 170 · function

```
void AGameplayCueNotify_Actor::SetOwner(AActor * InNewOwner)
```

AST · строки 170–181

```
173 Вызывает ClearOwnerDestroyedDelegate()
175 Вызывает Super::SetOwner(InNewOwner)
176 Если (AActor* NewOwner = GetOwner())
178   Вызывает NewOwner->OnDestroyed.AddDynamic(this, &AGameplayCueNotify_Actor::OnOwnerDestroyed)
179   Вызывает AttachToOwnerIfNecessary()
```

<a id="sym-614428"></a>

## AGameplayCueNotify_Actor::AttachToOwnerIfNecessary

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 183 · function

```
void AGameplayCueNotify_Actor::AttachToOwnerIfNecessary()
```

AST · строки 183–192

```
185 Если (AActor* MyOwner = GetOwner())
187   Если (bAutoAttachToOwner)
189     Вызывает AttachToActor(MyOwner, FAttachmentTransformRules::SnapToTargetNotIncludingScale)
```

<a id="sym-614429"></a>

## AGameplayCueNotify_Actor::ClearOwnerDestroyedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 194 · function

```
void AGameplayCueNotify_Actor::ClearOwnerDestroyedDelegate()
```

AST · строки 194–201

```
196 Объявляет — AActor* OldOwner = GetOwner();
197 Если (OldOwner)
199   Вызывает OldOwner->OnDestroyed.RemoveDynamic(this, &AGameplayCueNotify_Actor::OnOwnerDestroyed)
```

<a id="sym-614430"></a>

## AGameplayCueNotify_Actor::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 203 · function

```
void AGameplayCueNotify_Actor::PostInitProperties()
```

AST · строки 203–207

```
205 Вызывает Super::PostInitProperties()
206 Вызывает DeriveGameplayCueTagFromAssetName()
```

<a id="sym-614431"></a>

## AGameplayCueNotify_Actor::HandlesEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 209 · function

```
bool AGameplayCueNotify_Actor::HandlesEvent(EGameplayCueEvent::Type EventType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 209–212

```
211 Возвращает true
```

<a id="sym-614432"></a>

## AGameplayCueNotify_Actor::K2_EndGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 214 · function

```
void AGameplayCueNotify_Actor::K2_EndGameplayCue()
```

Передаёт управление GameplayCueFinishedCallback без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает GameplayCueFinishedCallback()
```

<a id="sym-614433"></a>

## AGameplayCueNotify_Actor::HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 222 · function

```
void AGameplayCueNotify_Actor::HandleGameplayCue(AActor * MyTarget,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

AST · строки 222–317

```
224 Вызывает SCOPE_CYCLE_COUNTER(STAT_HandleGameplayCueNotifyActor)
226 Если (Parameters.MatchedTagName.IsValid() == false)
228   Вызывает ABILITY_LOG(Warning, TEXT("GameplayCue parameter is none for %s"), *GetNameSafe(this))
233 Если (EventType == EGameplayCueEvent::OnActive && !bAllowMultipleOnActiveEvents && bHasHandledOnActiveEvent)
235   Завершает вызов без значения
238 Если (EventType == EGameplayCueEvent::WhileActive && !bAllowMultipleWhileActiveEvents && bHasHandledWhileActiveEvent)
240   Вызывает ABILITY_LOG(Log, TEXT("GameplayCue Notify %s WhileActive already handled, skipping this one."), *GetName())
241   Завершает вызов без значения
244 Если (EventType == EGameplayCueEvent::Removed && bHasHandledOnRemoveEvent)
246   Завершает вызов без значения
251 Если (GameplayCueNotifyTagCheckOnRemove > 0 && EventType == EGameplayCueEvent::Removed)
253   Если (IGameplayTagAssetInterface* TagInterface = Cast<IGameplayTagAssetInterface>(MyTarget))
255     Если (TagInterface->HasMatchingGameplayTag(Parameters.MatchedTagName))
257       Завершает вызов без значения
262 Если (IsValid(MyTarget))
264   Вызывает K2_HandleGameplayCue(MyTarget, EventType, Parameters)
267   Вызывает SetLifeSpan(0.f)
269   Выбор ветви — switch (EventType)
271     Ветка EGameplayCueEvent::OnActive
272       Вызывает OnActive(MyTarget, Parameters)
273       Записывает в bHasHandledOnActiveEvent значение true
274       Выходит из ближайшего цикла или switch — break;
276     Ветка EGameplayCueEvent::WhileActive
277       Вызывает WhileActive(MyTarget, Parameters)
278       Записывает в bHasHandledWhileActiveEvent значение true
279       Если (CVarGameplayCueNotifyMultipleRemoveEvents.GetValueOnGameThread())
281         Записывает в bHasHandledOnRemoveEvent значение false
283       Выходит из ближайшего цикла или switch — break;
285     Ветка EGameplayCueEvent::Executed
286       Вызывает OnExecute(MyTarget, Parameters)
287       Выходит из ближайшего цикла или switch — break;
289     Ветка EGameplayCueEvent::Removed
290       Записывает в bHasHandledOnRemoveEvent значение true
291       Вызывает OnRemove(MyTarget, Parameters)
293       Если (bAutoDestroyOnRemove)
295         Если (AutoDestroyDelay > 0.f)
297           Объявляет — FTimerDelegate Delegate = FTimerDelegate::CreateUObject(this, &AGameplayCueNotify_Actor::GameplayCueFinishedCallback);
298           Вызывает GetWorld()->GetTimerManager().SetTimer(FinishTimerHandle, Delegate, AutoDestroyDelay, false)
300         Иначе
302           Вызывает GameplayCueFinishedCallback()
305       Выходит из ближайшего цикла или switch — break;
306   Операция — ;
308 Иначе
310   Вызывает ABILITY_LOG(Warning, TEXT("Null Target called for event %d on GameplayCueNotifyActor %s"), (int32)EventType, *GetName() )
311   Если (EventType == EGameplayCueEvent::Removed)
314     Вызывает GameplayCueFinishedCallback()
```

<a id="sym-614434"></a>

## AGameplayCueNotify_Actor::OnOwnerDestroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 319 · function

```
void AGameplayCueNotify_Actor::OnOwnerDestroyed(AActor * DestroyedActor)
```

AST · строки 319–329

```
321 Если (bInRecycleQueue)
324   Завершает вызов без значения
328 Вызывает GameplayCueFinishedCallback()
```

<a id="sym-614435"></a>

## AGameplayCueNotify_Actor::OnExecute_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 331 · function

```
bool AGameplayCueNotify_Actor::OnExecute_Implementation(AActor * MyTarget,const FGameplayCueParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 331–334

```
333 Возвращает false
```

<a id="sym-614436"></a>

## AGameplayCueNotify_Actor::OnActive_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 336 · function

```
bool AGameplayCueNotify_Actor::OnActive_Implementation(AActor * MyTarget,const FGameplayCueParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 336–339

```
338 Возвращает false
```

<a id="sym-614437"></a>

## AGameplayCueNotify_Actor::WhileActive_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 341 · function

```
bool AGameplayCueNotify_Actor::WhileActive_Implementation(AActor * MyTarget,const FGameplayCueParameters & Parameters)
```

AST · строки 341–349

```
343 Если (IsHidden())
345   Вызывает SetActorHiddenInGame(false)
348 Возвращает false
```

<a id="sym-614438"></a>

## AGameplayCueNotify_Actor::OnRemove_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 351 · function

```
bool AGameplayCueNotify_Actor::OnRemove_Implementation(AActor * MyTarget,const FGameplayCueParameters & Parameters)
```

AST · строки 351–359

```
353 Если (!IsHidden())
355   Вызывает SetActorHiddenInGame(true)
358 Возвращает false
```

<a id="sym-614439"></a>

## AGameplayCueNotify_Actor::GameplayCueFinishedCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 361 · function

```
void AGameplayCueNotify_Actor::GameplayCueFinishedCallback()
```

AST · строки 361–382

```
363 Объявляет — UWorld* MyWorld = GetWorld();
364 Если (MyWorld)
366   Если (FinishTimerHandle.IsValid())
368     Вызывает MyWorld->GetTimerManager().ClearTimer(FinishTimerHandle)
369     Вызывает FinishTimerHandle.Invalidate()
373   Если (bHasHandledWhileActiveEvent && !bHasHandledOnRemoveEvent)
376     Записывает в bHasHandledOnRemoveEvent значение true
377     Вызывает OnRemove(nullptr, FGameplayCueParameters())
381 Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->NotifyGameplayCueActorFinished(this)
```

<a id="sym-614440"></a>

## AGameplayCueNotify_Actor::GameplayCuePendingRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 384 · function

```
bool AGameplayCueNotify_Actor::GameplayCuePendingRemove()
```

AST · строки 384–387

```
386 Возвращает GetLifeSpan() > 0.f || FinishTimerHandle.IsValid() || !IsValidChecked(this)
```

<a id="sym-614441"></a>

## AGameplayCueNotify_Actor::Recycle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 389 · function

```
bool AGameplayCueNotify_Actor::Recycle()
```

AST · строки 389–447

```
391 Записывает в bHasHandledOnActiveEvent значение false
392 Записывает в bHasHandledWhileActiveEvent значение false
393 Записывает в bHasHandledOnRemoveEvent значение false
394 Записывает в CueInstigator значение nullptr
395 Записывает в CueSourceObject значение nullptr
397 Вызывает ClearOwnerDestroyedDelegate()
398 Если (FinishTimerHandle.IsValid())
400   Вызывает FinishTimerHandle.Invalidate()
404 Объявляет — TInlineComponentArray<UTimelineComponent*> TimelineComponents(this);
405 Перебор — for (UTimelineComponent* Timeline : TimelineComponents)
407   Если (Timeline)
410     Если (Timeline->IsPlaying() && WarnIfTimelineIsStillRunning)
412       Вызывает ABILITY_LOG(Warning, TEXT("GameplayCueNotify_Actor %s had active timelines when it was recycled."), *GetName())
415     Вызывает Timeline->SetPlaybackPosition(0.f, false, false)
416     Вызывает Timeline->Stop()
420 Объявляет — UWorld* MyWorld = GetWorld();
421 Если (MyWorld)
425   Если (MyWorld->GetLatentActionManager().GetNumActionsForObject(this) && WarnIfLatentActionIsStillRunning)
428     Вызывает ABILITY_LOG(Warning, TEXT("GameplayCueNotify_Actor %s has active latent actions (Delays, etc) when it was recycled."), *GetName())
432   Вызывает MyWorld->GetLatentActionManager().RemoveActionsForObject(this)
434   Если (FAbilitySystemTweaks::ClearCueNotifyTimers)
437     Вызывает MyWorld->GetTimerManager().ClearAllTimersForObject(this)
442 Вызывает SetOwner(nullptr)
443 Вызывает SetActorHiddenInGame(true)
444 Вызывает DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
446 Возвращает true
```

<a id="sym-614442"></a>

## AGameplayCueNotify_Actor::ReuseAfterRecycle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Actor.cpp, строка 449 · function

```
void AGameplayCueNotify_Actor::ReuseAfterRecycle()
```

Передаёт управление SetActorHiddenInGame с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 449–452

```
451 Вызывает SetActorHiddenInGame(false)
```

<a id="sym-614443"></a>

## UGameplayCueNotify_Burst::UGameplayCueNotify_Burst

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Burst.cpp, строка 15 · function

```
UGameplayCueNotify_Burst::UGameplayCueNotify_Burst()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-614444"></a>

## UGameplayCueNotify_Burst::OnExecute_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Burst.cpp, строка 19 · function

```
bool UGameplayCueNotify_Burst::OnExecute_Implementation(AActor * Target,const FGameplayCueParameters & Parameters) const
```

AST · строки 19–37

```
21 Объявляет — UWorld* World = (Target ? Target->GetWorld() : GetWorld());
23 Объявляет — FGameplayCueNotify_SpawnContext SpawnContext(World, Target, Parameters);
24 Вызывает SpawnContext.SetDefaultSpawnCondition(&DefaultSpawnCondition)
25 Вызывает SpawnContext.SetDefaultPlacementInfo(&DefaultPlacementInfo)
27 Если (DefaultSpawnCondition.ShouldSpawn(SpawnContext))
29   Объявляет — FGameplayCueNotify_SpawnResult SpawnResult;
31   Вызывает BurstEffects.ExecuteEffects(SpawnContext, SpawnResult)
33   Вызывает OnBurst(Target, Parameters, SpawnResult)
36 Возвращает false
```

<a id="sym-614445"></a>

## UGameplayCueNotify_Burst::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Burst.cpp, строка 40 · function

```
EDataValidationResult UGameplayCueNotify_Burst::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 40–45

```
42 Вызывает BurstEffects.ValidateAssociatedAssets(this, TEXT("BurstEffects"), Context)
44 Возвращает ((Context.GetNumErrors() > 0) ? EDataValidationResult::Invalid : EDataValidationResult::Valid)
```

<a id="sym-614446"></a>

## AGameplayCueNotify_BurstLatent::AGameplayCueNotify_BurstLatent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_BurstLatent.cpp, строка 20 · function

```
AGameplayCueNotify_BurstLatent::AGameplayCueNotify_BurstLatent()
```

AST · строки 20–29

```
22 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("RootComponent"))
24 Записывает в PrimaryActorTick.bStartWithTickEnabled значение false
25 Записывает в bAutoDestroyOnRemove значение true
26 Записывает в NumPreallocatedInstances значение 3
28 Вызывает Recycle()
```

<a id="sym-614447"></a>

## AGameplayCueNotify_BurstLatent::Recycle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_BurstLatent.cpp, строка 31 · function

```
bool AGameplayCueNotify_BurstLatent::Recycle()
```

AST · строки 31–38

```
33 Вызывает Super::Recycle()
35 Вызывает BurstSpawnResults.Reset()
37 Возвращает true
```

<a id="sym-614448"></a>

## AGameplayCueNotify_BurstLatent::OnExecute_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_BurstLatent.cpp, строка 40 · function

```
bool AGameplayCueNotify_BurstLatent::OnExecute_Implementation(AActor * Target,const FGameplayCueParameters & Parameters)
```

AST · строки 40–65

```
42 Объявляет — UWorld* World = GetWorld();
44 Объявляет — FGameplayCueNotify_SpawnContext SpawnContext(World, Target, Parameters);
45 Вызывает SpawnContext.SetDefaultSpawnCondition(&DefaultSpawnCondition)
46 Вызывает SpawnContext.SetDefaultPlacementInfo(&DefaultPlacementInfo)
48 Если (DefaultSpawnCondition.ShouldSpawn(SpawnContext))
50   Вызывает BurstEffects.ExecuteEffects(SpawnContext, BurstSpawnResults)
52   Вызывает OnBurst(Target, Parameters, BurstSpawnResults)
58 Если (World)
60   Объявляет — const float Lifetime = FMath::Max<float>(AutoDestroyDelay, DefaultBurstLatentLifetime);
61   Вызывает World->GetTimerManager().SetTimer(FinishTimerHandle, this, &AGameplayCueNotify_Actor::GameplayCueFinishedCallback, Lifetime)
64 Возвращает false
```

<a id="sym-614449"></a>

## AGameplayCueNotify_BurstLatent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_BurstLatent.cpp, строка 68 · function

```
EDataValidationResult AGameplayCueNotify_BurstLatent::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 68–73

```
70 Вызывает BurstEffects.ValidateAssociatedAssets(this, TEXT("BurstEffects"), Context)
72 Возвращает ((Context.GetNumErrors() > 0) ? EDataValidationResult::Invalid : EDataValidationResult::Valid)
```

<a id="sym-614450"></a>

## UGameplayCueNotify_HitImpact::UGameplayCueNotify_HitImpact

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_HitImpact.cpp, строка 10 · function

```
UGameplayCueNotify_HitImpact::UGameplayCueNotify_HitImpact(const FObjectInitializer & PCIP)
```

AST · строки 10–14

```
11 Инициализирует — : Super(PCIP)
12 Пустое тело функции.
```

<a id="sym-614451"></a>

## UGameplayCueNotify_HitImpact::HandlesEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_HitImpact.cpp, строка 16 · function

```
bool UGameplayCueNotify_HitImpact::HandlesEvent(EGameplayCueEvent::Type EventType) const
```

AST · строки 16–19

```
18 Возвращает (EventType == EGameplayCueEvent::Executed)
```

<a id="sym-614452"></a>

## UGameplayCueNotify_HitImpact::HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_HitImpact.cpp, строка 21 · function

```
void UGameplayCueNotify_HitImpact::HandleGameplayCue(AActor * Self,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

AST · строки 21–55

```
23 Вызывает check(EventType == EGameplayCueEvent::Executed)
25 Объявляет — const UObject* WorldContextObject = Self;
26 Если (!WorldContextObject)
28   Записывает в WorldContextObject значение UAbilitySystemGlobals::Get().GetGameplayCueManager()
31 Если (ParticleSystem && WorldContextObject)
33   Объявляет — const FHitResult* HitResult = Parameters.EffectContext.GetHitResult();
34   Если (HitResult)
36     Вызывает UGameplayStatics::SpawnEmitterAtLocation(WorldContextObject, ParticleSystem, HitResult->ImpactPoint, HitResult->ImpactNormal.Rotation(), true)
38   Иначе
40     Объявляет — FVector Location = FVector::ZeroVector;
41     Объявляет — FRotator Rotation = FRotator::ZeroRotator;
42     Если (Self)
44       Записывает в Location значение Self->GetActorLocation()
45       Записывает в Rotation значение Self->GetActorRotation()
47     Иначе
49       Записывает в Location значение Parameters.Location
50       Записывает в Rotation значение Parameters.Normal.Rotation()
52     Вызывает UGameplayStatics::SpawnEmitterAtLocation(WorldContextObject, ParticleSystem, Location, Rotation, true)
```

<a id="sym-614453"></a>

## AGameplayCueNotify_Looping::AGameplayCueNotify_Looping

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Looping.cpp, строка 11 · function

```
AGameplayCueNotify_Looping::AGameplayCueNotify_Looping()
```

AST · строки 11–23

```
13 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("RootComponent"))
15 Записывает в PrimaryActorTick.bStartWithTickEnabled значение false
16 Записывает в bAutoDestroyOnRemove значение true
17 Записывает в bAllowMultipleWhileActiveEvents значение false
18 Записывает в NumPreallocatedInstances значение 3
20 Записывает в DefaultPlacementInfo.AttachPolicy значение EGameplayCueNotify_AttachPolicy::AttachToTarget
22 Вызывает Recycle()
```

<a id="sym-614454"></a>

## AGameplayCueNotify_Looping::EndPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Looping.cpp, строка 25 · function

```
void AGameplayCueNotify_Looping::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 25–33

```
27 Если (EndPlayReason == EEndPlayReason::Destroyed)
29   Вызывает RemoveLoopingEffects()
32 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-614455"></a>

## AGameplayCueNotify_Looping::Recycle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Looping.cpp, строка 35 · function

```
bool AGameplayCueNotify_Looping::Recycle()
```

AST · строки 35–50

```
37 Вызывает Super::Recycle()
40 Вызывает RemoveLoopingEffects()
42 Вызывает ApplicationSpawnResults.Reset()
43 Вызывает LoopingSpawnResults.Reset()
44 Вызывает RecurringSpawnResults.Reset()
45 Вызывает RemovalSpawnResults.Reset()
47 Записывает в bLoopingEffectsRemoved значение true
49 Возвращает true
```

<a id="sym-614456"></a>

## AGameplayCueNotify_Looping::OnActive_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Looping.cpp, строка 52 · function

```
bool AGameplayCueNotify_Looping::OnActive_Implementation(AActor * Target,const FGameplayCueParameters & Parameters)
```

AST · строки 52–68

```
54 Объявляет — UWorld* World = GetWorld();
56 Объявляет — FGameplayCueNotify_SpawnContext SpawnContext(World, Target, Parameters);
57 Вызывает SpawnContext.SetDefaultSpawnCondition(&DefaultSpawnCondition)
58 Вызывает SpawnContext.SetDefaultPlacementInfo(&DefaultPlacementInfo)
60 Если (DefaultSpawnCondition.ShouldSpawn(SpawnContext))
62   Вызывает ApplicationEffects.ExecuteEffects(SpawnContext, ApplicationSpawnResults)
64   Вызывает OnApplication(Target, Parameters, ApplicationSpawnResults)
67 Возвращает false
```

<a id="sym-614457"></a>

## AGameplayCueNotify_Looping::WhileActive_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Looping.cpp, строка 70 · function

```
bool AGameplayCueNotify_Looping::WhileActive_Implementation(AActor * Target,const FGameplayCueParameters & Parameters)
```

AST · строки 70–88

```
72 Объявляет — UWorld* World = GetWorld();
74 Объявляет — FGameplayCueNotify_SpawnContext SpawnContext(World, Target, Parameters);
75 Вызывает SpawnContext.SetDefaultSpawnCondition(&DefaultSpawnCondition)
76 Вызывает SpawnContext.SetDefaultPlacementInfo(&DefaultPlacementInfo)
78 Если (DefaultSpawnCondition.ShouldSpawn(SpawnContext))
80   Записывает в bLoopingEffectsRemoved значение false
82   Вызывает LoopingEffects.StartEffects(SpawnContext, LoopingSpawnResults)
84   Вызывает OnLoopingStart(Target, Parameters, LoopingSpawnResults)
87 Возвращает false
```

<a id="sym-614458"></a>

## AGameplayCueNotify_Looping::OnExecute_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Looping.cpp, строка 90 · function

```
bool AGameplayCueNotify_Looping::OnExecute_Implementation(AActor * Target,const FGameplayCueParameters & Parameters)
```

AST · строки 90–106

```
92 Объявляет — UWorld* World = GetWorld();
94 Объявляет — FGameplayCueNotify_SpawnContext SpawnContext(World, Target, Parameters);
95 Вызывает SpawnContext.SetDefaultSpawnCondition(&DefaultSpawnCondition)
96 Вызывает SpawnContext.SetDefaultPlacementInfo(&DefaultPlacementInfo)
98 Если (DefaultSpawnCondition.ShouldSpawn(SpawnContext))
100   Вызывает RecurringEffects.ExecuteEffects(SpawnContext, RecurringSpawnResults)
102   Вызывает OnRecurring(Target, Parameters, RecurringSpawnResults)
105 Возвращает false
```

<a id="sym-614459"></a>

## AGameplayCueNotify_Looping::OnRemove_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Looping.cpp, строка 108 · function

```
bool AGameplayCueNotify_Looping::OnRemove_Implementation(AActor * Target,const FGameplayCueParameters & Parameters)
```

AST · строки 108–131

```
110 Вызывает RemoveLoopingEffects()
113 Если (Target)
115   Объявляет — UWorld* World = GetWorld();
117   Объявляет — FGameplayCueNotify_SpawnContext SpawnContext(World, Target, Parameters);
118   Вызывает SpawnContext.SetDefaultSpawnCondition(&DefaultSpawnCondition)
119   Вызывает SpawnContext.SetDefaultPlacementInfo(&DefaultPlacementInfo)
121   Если (DefaultSpawnCondition.ShouldSpawn(SpawnContext))
123     Вызывает RemovalEffects.ExecuteEffects(SpawnContext, RemovalSpawnResults)
128 Вызывает OnRemoval(Target, Parameters, RemovalSpawnResults)
130 Возвращает false
```

<a id="sym-614460"></a>

## AGameplayCueNotify_Looping::RemoveLoopingEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Looping.cpp, строка 133 · function

```
void AGameplayCueNotify_Looping::RemoveLoopingEffects()
```

AST · строки 133–143

```
135 Если (bLoopingEffectsRemoved)
137   Завершает вызов без значения
140 Записывает в bLoopingEffectsRemoved значение true
142 Вызывает LoopingEffects.StopEffects(LoopingSpawnResults)
```

<a id="sym-614461"></a>

## AGameplayCueNotify_Looping::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Looping.cpp, строка 146 · function

```
EDataValidationResult AGameplayCueNotify_Looping::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 146–155

```
148 Объявляет — TArray<FText> ValidationErrors;
149 Вызывает ApplicationEffects.ValidateAssociatedAssets(this, TEXT("ApplicationEffects"), Context)
150 Вызывает LoopingEffects.ValidateAssociatedAssets(this, TEXT("LoopingEffects"), Context)
151 Вызывает RecurringEffects.ValidateAssociatedAssets(this, TEXT("RecurringEffects"), Context)
152 Вызывает RemovalEffects.ValidateAssociatedAssets(this, TEXT("RemovalEffects"), Context)
154 Возвращает ((ValidationErrors.Num() > 0) ? EDataValidationResult::Invalid : EDataValidationResult::Valid)
```

<a id="sym-614462"></a>

## UGameplayCueNotify_Static::UGameplayCueNotify_Static

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Static.cpp, строка 13 · function

```
UGameplayCueNotify_Static::UGameplayCueNotify_Static(const FObjectInitializer & PCIP)
```

AST · строки 13–17

```
14 Инициализирует — : Super(PCIP)
16 Записывает в IsOverride значение true
```

<a id="sym-614463"></a>

## UGameplayCueNotify_Static::PostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Static.cpp, строка 20 · function

```
void UGameplayCueNotify_Static::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 20–31

```
22 Объявляет — const FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
23 Объявляет — UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(GetClass());
25 Если (PropertyThatChanged && PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(UGameplayCueNotify_Static, GameplayCueTag))
27   Вызывает DeriveGameplayCueTagFromAssetName()
28   Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->HandleAssetDeleted(Blueprint)
29   Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->HandleAssetAdded(Blueprint)
```

<a id="sym-614464"></a>

## UGameplayCueNotify_Static::DeriveGameplayCueTagFromAssetName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Static.cpp, строка 34 · function

```
void UGameplayCueNotify_Static::DeriveGameplayCueTagFromAssetName()
```

AST · строки 34–37

```
36 Вызывает UAbilitySystemGlobals::DeriveGameplayCueTagFromClass<UGameplayCueNotify_Static>(this)
```

<a id="sym-614465"></a>

## UGameplayCueNotify_Static::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Static.cpp, строка 39 · function

```
void UGameplayCueNotify_Static::Serialize(FArchive & Ar)
```

AST · строки 39–52

```
41 Если (Ar.IsSaving())
43   Вызывает DeriveGameplayCueTagFromAssetName()
46 Вызывает Super::Serialize(Ar)
48 Если (Ar.IsLoading())
50   Вызывает DeriveGameplayCueTagFromAssetName()
```

<a id="sym-614466"></a>

## UGameplayCueNotify_Static::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Static.cpp, строка 54 · function

```
void UGameplayCueNotify_Static::PostInitProperties()
```

AST · строки 54–58

```
56 Вызывает Super::PostInitProperties()
57 Вызывает DeriveGameplayCueTagFromAssetName()
```

<a id="sym-614467"></a>

## UGameplayCueNotify_Static::HandlesEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Static.cpp, строка 60 · function

```
bool UGameplayCueNotify_Static::HandlesEvent(EGameplayCueEvent::Type EventType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–63

```
62 Возвращает true
```

<a id="sym-614468"></a>

## UGameplayCueNotify_Static::HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Static.cpp, строка 65 · function

```
void UGameplayCueNotify_Static::HandleGameplayCue(AActor * MyTarget,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

AST · строки 65–96

```
67 Вызывает SCOPE_CYCLE_COUNTER(STAT_HandleGameplayCueNotifyStatic)
69 Если (IsValid(MyTarget))
71   Вызывает K2_HandleGameplayCue(MyTarget, EventType, Parameters)
73   Выбор ветви — switch (EventType)
75     Ветка EGameplayCueEvent::OnActive
76       Вызывает OnActive(MyTarget, Parameters)
77       Выходит из ближайшего цикла или switch — break;
79     Ветка EGameplayCueEvent::WhileActive
80       Вызывает WhileActive(MyTarget, Parameters)
81       Выходит из ближайшего цикла или switch — break;
83     Ветка EGameplayCueEvent::Executed
84       Вызывает OnExecute(MyTarget, Parameters)
85       Выходит из ближайшего цикла или switch — break;
87     Ветка EGameplayCueEvent::Removed
88       Вызывает OnRemove(MyTarget, Parameters)
89       Выходит из ближайшего цикла или switch — break;
90   Операция — ;
92 Иначе
94   Вызывает ABILITY_LOG(Warning, TEXT("Null Target"))
```

<a id="sym-614469"></a>

## UGameplayCueNotify_Static::OnOwnerDestroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Static.cpp, строка 98 · function

```
void UGameplayCueNotify_Static::OnOwnerDestroyed()
```

AST · строки 98–100

```
99 Пустое тело функции.
```

<a id="sym-614470"></a>

## UGameplayCueNotify_Static::OnExecute_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Static.cpp, строка 102 · function

```
bool UGameplayCueNotify_Static::OnExecute_Implementation(AActor * MyTarget,const FGameplayCueParameters & Parameters) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–105

```
104 Возвращает false
```

<a id="sym-614471"></a>

## UGameplayCueNotify_Static::OnActive_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Static.cpp, строка 107 · function

```
bool UGameplayCueNotify_Static::OnActive_Implementation(AActor * MyTarget,const FGameplayCueParameters & Parameters) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–110

```
109 Возвращает false
```

<a id="sym-614472"></a>

## UGameplayCueNotify_Static::WhileActive_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Static.cpp, строка 112 · function

```
bool UGameplayCueNotify_Static::WhileActive_Implementation(AActor * MyTarget,const FGameplayCueParameters & Parameters) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–115

```
114 Возвращает false
```

<a id="sym-614473"></a>

## UGameplayCueNotify_Static::OnRemove_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Static.cpp, строка 117 · function

```
bool UGameplayCueNotify_Static::OnRemove_Implementation(AActor * MyTarget,const FGameplayCueParameters & Parameters) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–120

```
119 Возвращает false
```

<a id="sym-614474"></a>

## UGameplayCueNotify_Static::GetWorld

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueNotify_Static.cpp, строка 122 · function

```
UWorld * UGameplayCueNotify_Static::GetWorld() const
```

Возвращает результат UGameplayCueManager::GetCachedWorldForGameplayCueNotifies без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает UGameplayCueManager::GetCachedWorldForGameplayCueNotifies()
```

<a id="sym-614475"></a>

## GameplayCueDebug::__anon591436e70102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 26 · function

```
GameplayCueDebug::__anon591436e70102(const TArray<FString>& Args)
```

Лямбда AST · строки 26–44

```
25 Захват лямбды — []
27 Перебор — for (const FString& TagToFilter : Args)
29   Объявляет — const FGameplayTag ExistingTag = FGameplayTag::RequestGameplayTag(FName(TagToFilter));
30   Если (!ExistingTag.IsValid())
32     Переходит к следующей итерации — continue;
35   Если (DebugGameplayCueFilter.HasTagExact(ExistingTag))
37     Вызывает DebugGameplayCueFilter.RemoveTag(ExistingTag)
39   Иначе
41     Вызывает DebugGameplayCueFilter.AddTagFast(ExistingTag)
```

<a id="sym-614476"></a>

## UGameplayCueSet::UGameplayCueSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 58 · function

```
UGameplayCueSet::UGameplayCueSet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 58–62

```
59 Инициализирует — : Super(ObjectInitializer)
60 Пустое тело функции.
```

<a id="sym-614477"></a>

## UGameplayCueSet::HandleGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 64 · function

```
bool UGameplayCueSet::HandleGameplayCue(AActor * TargetActor,FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & Parameters)
```

AST · строки 64–93

```
66 Ветка препроцессора — #if WITH_SERVER_CODE
67   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GameplayCueSet_HandleGameplayCue)
70 Ветка препроцессора — #if !UE_BUILD_SHIPPING
71   Если (!GameplayCueDebug::DebugGameplayCueFilter.IsEmpty())
73     Если (!GameplayCueDebug::DebugGameplayCueFilter.HasTagExact(GameplayCueTag))
75       Возвращает false
82 Объявляет — int32* Ptr = GameplayCueDataMap.Find(GameplayCueTag);
83 Если (Ptr && *Ptr != INDEX_NONE)
85   Объявляет — int32 DataIdx = *Ptr;
88   Объявляет — FGameplayCueParameters writableParameters = Parameters;
89   Возвращает HandleGameplayCueNotify_Internal(TargetActor, DataIdx, EventType, writableParameters)
92 Возвращает false
```

<a id="sym-614478"></a>

## UGameplayCueSet::AddCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 95 · function

```
void UGameplayCueSet::AddCues(const TArray<FGameplayCueReferencePair> & CuesToAdd)
```

AST с фрагментами · строки 95–145

```
97 Если (CuesToAdd.Num() > 0)
99   Вызывает GameplayCueData.Reserve(GameplayCueData.Num() + CuesToAdd.Num())
100   Вызывает GameplayCueDataMap.Reserve(GameplayCueDataMap.Num() + CuesToAdd.Num())
101   Перебор — for (const FGameplayCueReferencePair& CueRefPair : CuesToAdd)
103     Объявляет — const FGameplayTag& GameplayCueTag = CueRefPair.GameplayCueTag;
104     Объявляет — const FSoftObjectPath& StringRef = CueRefPair.StringRef;
106     Объявляет — const int32* ExistingId = GameplayCueDataMap.Find(GameplayCueTag);
107     Если (ExistingId && *ExistingId != INDEX_NONE)
109       Объявляет — const FGameplayCueNotifyData& ExistingData = GameplayCueData[*ExistingId];
111       Если (ExistingData.GameplayCueTag == GameplayCueTag)
113         Объявляет — TStringBuilder<256> AddingCueName;
114         Объявляет — TStringBuilder<256> ExistingCueName;
115         Вызывает StringRef.ToString(AddingCueName)
116         Вызывает ExistingData.GameplayCueNotifyObj.ToString(ExistingCueName)
117         Если (AddingCueName.ToView() != ExistingCueName.ToView())
119           Вызывает ABILITY_LOG(Warning, TEXT("Multiple gameplay cues are triggered using tag '%s'. ") TEXT("No two gameplay cues may be triggered by the same tag. ") TEXT("Cue '%s' and '%s' are triggered on this tag. Skipping."), *GameplayCueTag.ToString(), *ExistingCueName, *AddingCueName)
127         Переходит к следующей итерации — continue;
131     Объявляет — FGameplayCueNotifyData NewData;
132     Записывает в NewData.GameplayCueNotifyObj значение StringRef
133     Записывает в NewData.GameplayCueTag значение GameplayCueTag
135     Вызывает GameplayCueData.Add(NewData)
140     Вызывает GameplayCueDataMap.Add(GameplayCueTag, GameplayCueData.Num() - 1)
143   Вызывает BuildAccelerationMap_Internal()
```

<a id="sym-614479"></a>

## UGameplayCueSet::RemoveCuesByTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 147 · function

```
void UGameplayCueSet::RemoveCuesByTags(const FGameplayTagContainer & TagsToRemove)
```

AST · строки 147–162

```
149 Объявляет — bool bAnyRemoved = false;
150 Цикл — for (auto It = GameplayCueData.CreateIterator(); It; ++It)
152   Если (TagsToRemove.HasAnyExact(FGameplayTagContainer{It->GameplayCueTag}))
154     Записывает в bAnyRemoved значение true
155     Вызывает It.RemoveCurrentSwap()
158 Если (bAnyRemoved)
160   Вызывает BuildAccelerationMap_Internal()
```

<a id="sym-614480"></a>

## UGameplayCueSet::RemoveCuesByStringRefs

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 164 · function

```
void UGameplayCueSet::RemoveCuesByStringRefs(const TArray<FSoftObjectPath> & CuesToRemove)
```

AST · строки 164–178

```
166 Перебор — for (const FSoftObjectPath& StringRefToRemove : CuesToRemove)
168   Цикл — for (int32 idx = 0; idx < GameplayCueData.Num(); ++idx)
170     Если (GameplayCueData[idx].GameplayCueNotifyObj == StringRefToRemove)
172       Вызывает GameplayCueData.RemoveAt(idx)
173       Вызывает BuildAccelerationMap_Internal()
174       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-614481"></a>

## UGameplayCueSet::RemoveLoadedClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 180 · function

```
void UGameplayCueSet::RemoveLoadedClass(UClass * Class)
```

AST · строки 180–189

```
182 Цикл — for (int32 idx = 0; idx < GameplayCueData.Num(); ++idx)
184   Если (GameplayCueData[idx].LoadedGameplayCueClass == Class)
186     Записывает в GameplayCueData[idx].LoadedGameplayCueClass значение nullptr
```

<a id="sym-614482"></a>

## UGameplayCueSet::GetFilenames

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 191 · function

```
void UGameplayCueSet::GetFilenames(TArray<FString> & Filenames) const
```

AST · строки 191–198

```
193 Вызывает Filenames.Reserve(GameplayCueData.Num())
194 Перебор — for (const FGameplayCueNotifyData& Data : GameplayCueData)
196   Вызывает Filenames.Add(Data.GameplayCueNotifyObj.GetLongPackageName())
```

<a id="sym-614483"></a>

## UGameplayCueSet::GetSoftObjectPaths

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 200 · function

```
void UGameplayCueSet::GetSoftObjectPaths(TArray<FSoftObjectPath> & List) const
```

AST · строки 200–207

```
202 Вызывает List.Reserve(GameplayCueData.Num())
203 Перебор — for (const FGameplayCueNotifyData& Data : GameplayCueData)
205   Вызывает List.Add(Data.GameplayCueNotifyObj)
```

<a id="sym-614484"></a>

## UGameplayCueSet::UpdateCueByStringRefs

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 210 · function

```
void UGameplayCueSet::UpdateCueByStringRefs(const FSoftObjectPath & CueToRemove,FString NewPath)
```

AST · строки 210–221

```
212 Цикл — for (int32 idx = 0; idx < GameplayCueData.Num(); ++idx)
214   Если (GameplayCueData[idx].GameplayCueNotifyObj == CueToRemove)
216     Записывает в GameplayCueData[idx].GameplayCueNotifyObj значение NewPath
217     Вызывает BuildAccelerationMap_Internal()
218     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-614485"></a>

## UGameplayCueSet::CopyCueDataToSetForEditorPreview

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 223 · function

```
void UGameplayCueSet::CopyCueDataToSetForEditorPreview(FGameplayTag Tag,UGameplayCueSet * DestinationSet)
```

AST · строки 223–258

```
225 Объявляет — const int32 SourceIdx = GameplayCueData.IndexOfByPredicate([&Tag](const FGameplayCueNotifyData& Data) { return Data.GameplayCueTag == Tag; });
226 Если (SourceIdx == INDEX_NONE)
229   Завершает вызов без значения
232 Объявляет — int32 DestIdx = DestinationSet->GameplayCueData.IndexOfByPredicate([&Tag](const FGameplayCueNotifyData& Data) { return Data.GameplayCueTag == Tag; });
233 Если (DestIdx == INDEX_NONE)
236   Записывает в DestIdx значение DestinationSet->GameplayCueData.Num()
237   Вызывает DestinationSet->GameplayCueData.Add(GameplayCueData[SourceIdx])
239   Вызывает DestinationSet->BuildAccelerationMap_Internal()
241 Иначе
244   Если (DestinationSet->GameplayCueData[DestIdx].GameplayCueNotifyObj.IsValid() == false)
246     Записывает в DestinationSet->GameplayCueData[DestIdx].GameplayCueNotifyObj значение GameplayCueData[SourceIdx].GameplayCueNotifyObj
247     Записывает в DestinationSet->GameplayCueData[DestIdx].LoadedGameplayCueClass значение GameplayCueData[SourceIdx].LoadedGameplayCueClass
253 Объявляет — UGameplayCueManager* CueManager = UAbilitySystemGlobals::Get().GetGameplayCueManager();
254 Если (ensure(CueManager))
256   Вызывает CueManager->StreamableManager.RequestAsyncLoad(DestinationSet->GameplayCueData[DestIdx].GameplayCueNotifyObj)
```

<a id="sym-614486"></a>

## UGameplayCueSet::CopyCueDataToSetForEditorPreview::__anon591436e70202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 225 · function

```
UGameplayCueSet::CopyCueDataToSetForEditorPreview::__anon591436e70202(const FGameplayCueNotifyData& Data)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — [&Tag]
225 Возвращает Data.GameplayCueTag == Tag
```

<a id="sym-614487"></a>

## UGameplayCueSet::CopyCueDataToSetForEditorPreview::__anon591436e70302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 232 · function

```
UGameplayCueSet::CopyCueDataToSetForEditorPreview::__anon591436e70302(const FGameplayCueNotifyData& Data)
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — [&Tag]
232 Возвращает Data.GameplayCueTag == Tag
```

<a id="sym-614488"></a>

## UGameplayCueSet::Empty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 262 · function

```
void UGameplayCueSet::Empty()
```

AST · строки 262–266

```
264 Вызывает GameplayCueData.Empty()
265 Вызывает GameplayCueDataMap.Empty()
```

<a id="sym-614489"></a>

## UGameplayCueSet::PrintCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 268 · function

```
void UGameplayCueSet::PrintCues() const
```

AST · строки 268–288

```
270 Объявляет — FGameplayTagContainer AllGameplayCueTags = UGameplayTagsManager::Get().RequestGameplayTagChildren(BaseGameplayCueTag());
272 Перебор — for (FGameplayTag ThisGameplayCueTag : AllGameplayCueTags)
274   Объявляет — const int32* idx = GameplayCueDataMap.Find(ThisGameplayCueTag);
275   Если (!idx)
277     Вызывает ABILITY_LOG(Warning, TEXT("   %s -> index not found"), *ThisGameplayCueTag.ToString())
279   Иначе
279     Если (*idx != INDEX_NONE)
281       Вызывает ABILITY_LOG(Warning, TEXT("   %s -> %d"), *ThisGameplayCueTag.ToString(), *idx)
283     Иначе
285       Вызывает ABILITY_LOG(Warning, TEXT("   %s -> unmapped"), *ThisGameplayCueTag.ToString())
```

<a id="sym-614490"></a>

## UGameplayCueSet::HandleGameplayCueNotify_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 290 · function

```
bool UGameplayCueSet::HandleGameplayCueNotify_Internal(AActor * TargetActor,int32 DataIdx,EGameplayCueEvent::Type EventType,FGameplayCueParameters & Parameters)
```

AST · строки 290–395

```
292 Объявляет — bool bReturnVal = false;
294 Объявляет — UGameplayCueManager* CueManager = UAbilitySystemGlobals::Get().GetGameplayCueManager();
295 Если (!ensure(CueManager))
297   Возвращает false
300 Если (DataIdx != INDEX_NONE)
302   Вызывает check(GameplayCueData.IsValidIndex(DataIdx))
304   Объявляет — FGameplayCueNotifyData& CueData = GameplayCueData[DataIdx];
306   Записывает в Parameters.MatchedTagName значение CueData.GameplayCueTag
308   Объявляет — const bool bDebugFailLoads = CVarGameplayCueFailLoads.GetValueOnGameThread();
311   Если (CueData.LoadedGameplayCueClass == nullptr || bDebugFailLoads)
320     Если (!CueManager->IsAsyncLoadingGameplayCueNotifyClass(CueData.GameplayCueNotifyObj))
322       Записывает в CueData.LoadedGameplayCueClass значение Cast<UClass>(CueData.GameplayCueNotifyObj.ResolveObject())
325     Если (CueData.LoadedGameplayCueClass == nullptr || bDebugFailLoads)
327       Если (!CueManager->HandleMissingGameplayCue(this, CueData, TargetActor, EventType, Parameters))
329         Возвращает false
334   Вызывает check(CueData.LoadedGameplayCueClass)
337   Если (UGameplayCueNotify_Static* NonInstancedCue = Cast<UGameplayCueNotify_Static>(CueData.LoadedGameplayCueClass->GetDefaultObject(false)))
339     Если (NonInstancedCue->HandlesEvent(EventType))
341       Вызывает NonInstancedCue->HandleGameplayCue(TargetActor, EventType, Parameters)
342       Записывает в bReturnVal значение true
343       Если (!NonInstancedCue->IsOverride)
345         Вызывает HandleGameplayCueNotify_Internal(TargetActor, CueData.ParentDataIdx, EventType, Parameters)
348     Иначе
351       Вызывает HandleGameplayCueNotify_Internal(TargetActor, CueData.ParentDataIdx, EventType, Parameters)
354   Иначе
354     Если (AGameplayCueNotify_Actor* InstancedCue = Cast<AGameplayCueNotify_Actor>(CueData.LoadedGameplayCueClass->GetDefaultObject(false)))
356       Объявляет — bool bShouldDestroy = false;
357       Если (EventType == EGameplayCueEvent::Executed && !Parameters.bGameplayEffectActive && InstancedCue->bAutoDestroyOnRemove)
359         Записывает в bShouldDestroy значение true
362       Если (InstancedCue->HandlesEvent(EventType))
364         Если (TargetActor)
366           Объявляет — TSubclassOf<AGameplayCueNotify_Actor> InstancedClass = InstancedCue->GetClass();
369           Объявляет — AGameplayCueNotify_Actor* SpawnedInstancedCue = CueManager->GetInstancedCueActor(TargetActor, InstancedClass, Parameters);
370           Если (ensure(SpawnedInstancedCue))
372             Вызывает SpawnedInstancedCue->HandleGameplayCue(TargetActor, EventType, Parameters)
373             Записывает в bReturnVal значение true
374             Если (!SpawnedInstancedCue->IsOverride)
376               Вызывает HandleGameplayCueNotify_Internal(TargetActor, CueData.ParentDataIdx, EventType, Parameters)
379             Если (bShouldDestroy)
381               Вызывает SpawnedInstancedCue->HandleGameplayCue(TargetActor, EGameplayCueEvent::Removed, Parameters)
386       Иначе
389         Вызывает HandleGameplayCueNotify_Internal(TargetActor, CueData.ParentDataIdx, EventType, Parameters)
394 Возвращает bReturnVal
```

<a id="sym-614491"></a>

## UGameplayCueSet::BuildAccelerationMap_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 397 · function

```
void UGameplayCueSet::BuildAccelerationMap_Internal()
```

AST · строки 397–455

```
399 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGameplayCueSet_BuildAccelerationMap)
406 Вызывает GameplayCueDataMap.Reset()
407 Записывает в GameplayCueDataMap.Add(BaseGameplayCueTag()) значение INDEX_NONE
409 Цикл — for (int32 idx = 0; idx < GameplayCueData.Num(); ++idx)
411   Записывает в GameplayCueDataMap.FindOrAdd(GameplayCueData[idx].GameplayCueTag) значение idx
414 Объявляет — FGameplayTagContainer AllGameplayCueTags = UGameplayTagsManager::Get().RequestGameplayTagChildren(BaseGameplayCueTag());
419 Перебор — for (FGameplayTag ThisGameplayCueTag : AllGameplayCueTags)
421   Если (GameplayCueDataMap.Contains(ThisGameplayCueTag))
423     Переходит к следующей итерации — continue;
426   Объявляет — FGameplayTag Parent = ThisGameplayCueTag.RequestDirectParent();
428   Объявляет — int32 ParentValue = GameplayCueDataMap.FindChecked(Parent);
429   Вызывает GameplayCueDataMap.Add(ThisGameplayCueTag, ParentValue)
431 Вызывает GameplayCueDataMap.Shrink()
435 Перебор — for (FGameplayCueNotifyData& Data : GameplayCueData)
437   Объявляет — FGameplayTag Parent = Data.GameplayCueTag.RequestDirectParent();
438   Цикл с условием — while (Parent != BaseGameplayCueTag() && Parent.IsValid())
440     Объявляет — int32* idxPtr = GameplayCueDataMap.Find(Parent);
441     Если (idxPtr)
443       Записывает в Data.ParentDataIdx значение *idxPtr
444       Выходит из ближайшего цикла или switch — break;
446     Записывает в Parent значение Parent.RequestDirectParent()
447     Если (Parent.GetTagName() == NAME_None)
449       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-614492"></a>

## UGameplayCueSet::BaseGameplayCueTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueSet.cpp, строка 457 · function

```
FGameplayTag UGameplayCueSet::BaseGameplayCueTag()
```

Возвращает результат StaticTag_GameplayCue.GetTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–461

```
460 Возвращает StaticTag_GameplayCue.GetTag()
```

<a id="sym-614493"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGameplayCueTranslator,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-614494"></a>

## FGameplayCueTranslationManager::GetTranslationIndexForName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 20 · function

```
FGameplayCueTranslatorNodeIndex FGameplayCueTranslationManager::GetTranslationIndexForName(FName Name,bool CreateIfInvalid)
```

AST · строки 20–68

```
22 Объявляет — FGameplayCueTranslatorNodeIndex Idx;
23 Если (CreateIfInvalid)
25   Объявляет — FGameplayCueTranslatorNodeIndex& MapIndex = TranslationNameToIndexMap.FindOrAdd(Name);
26   Если (MapIndex.IsValid() == false)
28     Записывает в MapIndex значение TranslationLUT.AddDefaulted()
31   Записывает в Idx значение MapIndex
33   Если (TranslationLUT[Idx].CachedIndex.IsValid() == false)
35     Записывает в TranslationLUT[Idx].CachedIndex значение Idx
36     Записывает в TranslationLUT[Idx].CachedGameplayTag значение TagManager->RequestGameplayTag(Name, false)
37     Записывает в TranslationLUT[Idx].CachedGameplayTagName значение Name
40 Иначе
42   Если (FGameplayCueTranslatorNodeIndex* IdxPtr = TranslationNameToIndexMap.Find(Name))
44     Записывает в Idx значение *IdxPtr
48 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
49   Если (Idx.IsValid() && TranslationLUT[Idx].CachedGameplayTagName.ToString().Contains(CVarGameplyCueTranslatorDebugTag->GetString()))
51     Вызывает UE_LOGF(LogGameplayCueTranslator, Log, ".....")
56 Вызывает ensureAlways(!Idx.IsValid() || TranslationLUT[Idx].CachedGameplayTagName != NAME_None)
58 Ветка препроцессора — #if WITH_EDITOR
61   Если (Idx.IsValid() && TranslationLUT[Idx].CachedGameplayTag.IsValid() == false)
63     Записывает в TranslationLUT[Idx].CachedGameplayTag значение TagManager->RequestGameplayTag(Name, false)
67 Возвращает Idx
```

<a id="sym-614495"></a>

## FGameplayCueTranslationManager::GetTranslationNodeForName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 70 · function

```
FGameplayCueTranslatorNode * FGameplayCueTranslationManager::GetTranslationNodeForName(FName Name,bool CreateIfInvalid)
```

AST · строки 70–78

```
72 Объявляет — FGameplayCueTranslatorNodeIndex Idx = GetTranslationIndexForName(Name, CreateIfInvalid);
73 Если (TranslationLUT.IsValidIndex(Idx))
75   Возвращает &TranslationLUT[Idx]
77 Возвращает nullptr
```

<a id="sym-614496"></a>

## FGameplayCueTranslationManager::GetTranslationIndexForTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 80 · function

```
FGameplayCueTranslatorNodeIndex FGameplayCueTranslationManager::GetTranslationIndexForTag(const FGameplayTag & Tag,bool CreateIfInvalid)
```

AST · строки 80–83

```
82 Возвращает GetTranslationIndexForName(Tag.GetTagName(), CreateIfInvalid)
```

<a id="sym-614497"></a>

## FGameplayCueTranslationManager::GetTranslationNodeForTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 85 · function

```
FGameplayCueTranslatorNode * FGameplayCueTranslationManager::GetTranslationNodeForTag(const FGameplayTag & Tag,bool CreateIfInvalid)
```

AST · строки 85–93

```
87 Объявляет — FGameplayCueTranslatorNodeIndex Idx = GetTranslationIndexForTag(Tag, CreateIfInvalid);
88 Если (TranslationLUT.IsValidIndex(Idx))
90   Возвращает &TranslationLUT[Idx]
92 Возвращает nullptr
```

<a id="sym-614498"></a>

## FGameplayCueTranslatorNode::FindOrCreateLink

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 95 · function

```
FGameplayCueTranslationLink & FGameplayCueTranslatorNode::FindOrCreateLink(const UGameplayCueTranslator * RuleClassCDO,int32 LookupSize)
```

Границы Ctags · строки 95–128

```
97 Объявляет — int32 InsertIdx = 0;
98 Объявляет — int32 NewPriority = RuleClassCDO->GetPriority();
100 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
101   Если (CVarGameplyCueTranslatorDebugTag->GetString().IsEmpty() == false && this->CachedGameplayTagName.ToString().Contains(CVarGameplyCueTranslatorDebugTag->GetString()))
103     Вызывает UE_LOGF(LogGameplayCueTranslator, Log, ".....")
107 Цикл — for (int32 LinkIdx=0; LinkIdx < Links.Num(); ++LinkIdx)
109   Если (Links[LinkIdx].RulesCDO == RuleClassCDO)
112     Возвращает Links[LinkIdx]
115   Если (Links[LinkIdx].RulesCDO->GetPriority() > NewPriority)
118     Записывает в InsertIdx значение LinkIdx+1
122 Вызывает check(InsertIdx <= Links.Num())
124 Объявляет — FGameplayCueTranslationLink& NewLink = Links[Links.Insert(FGameplayCueTranslationLink(), InsertIdx)];
125 Записывает в NewLink.RulesCDO значение RuleClassCDO
126 Вызывает NewLink.NodeLookup.SetNum( LookupSize )
127 Возвращает NewLink
```

<a id="sym-614499"></a>

## FGameplayCueTranslationManager::RefreshNameSwaps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 130 · function

```
void FGameplayCueTranslationManager::RefreshNameSwaps()
```

AST · строки 130–180

```
132 Вызывает AllNameSwaps.Reset()
133 Объявляет — TArray<UGameplayCueTranslator*> CDOList;
136 Цикл — for( TObjectIterator<UClass> It ; It ; ++It )
138   Объявляет — UClass* Class = *It;
139   Если ( !Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated) )
141     Если ( Class->IsChildOf(UGameplayCueTranslator::StaticClass()) )
143       Объявляет — UGameplayCueTranslator* CDO = Class->GetDefaultObject<UGameplayCueTranslator>();
144       Если (CDO->IsEnabled())
146         Вызывает CDOList.Add(CDO)
153 Вызывает CDOList.Sort([](const UGameplayCueTranslator& A, const UGameplayCueTranslator& B) { return (A.GetPriority() > B.GetPriority()); })
155 Перебор — for (UGameplayCueTranslator* CDO : CDOList)
157   Объявляет — FNameSwapData& Data = AllNameSwaps[AllNameSwaps.AddDefaulted()];
158   Вызывает CDO->GetTranslationNameSpawns(Data.NameSwaps)
159   Если (Data.NameSwaps.Num() > 0)
161     Записывает в Data.ClassCDO значение CDO
163   Иначе
165     Вызывает AllNameSwaps.Pop(EAllowShrinking::No)
169 Ветка препроцессора — #if WITH_EDITOR
171   Объявляет — int32 ID=1;
172   Перебор — for (FNameSwapData& GroupData : AllNameSwaps)
174     Перебор — for (FGameplayCueTranslationNameSwap& SwapData : GroupData.NameSwaps)
176       Записывает в SwapData.EditorData.UniqueID значение ID++
```

<a id="sym-614500"></a>

## FGameplayCueTranslationManager::RefreshNameSwaps::__anon686975450102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 153 · function

```
FGameplayCueTranslationManager::RefreshNameSwaps::__anon686975450102(const UGameplayCueTranslator& A, const UGameplayCueTranslator& B)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — []
153 Возвращает (A.GetPriority() > B.GetPriority())
```

<a id="sym-614501"></a>

## FGameplayCueTranslationManager::ResetTranslationLUT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 182 · function

```
void FGameplayCueTranslationManager::ResetTranslationLUT()
```

AST · строки 182–186

```
184 Вызывает TranslationNameToIndexMap.Reset()
185 Вызывает TranslationLUT.Reset()
```

<a id="sym-614502"></a>

## FGameplayCueTranslationManager::BuildTagTranslationTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 188 · function

```
void FGameplayCueTranslationManager::BuildTagTranslationTable()
```

AST · строки 188–221

```
190 Ветка препроцессора — #if WITH_EDITOR
194 Записывает в TagManager значение &UGameplayTagsManager::Get()
195 Вызывает check(TagManager)
197 Объявляет — FGameplayTagContainer AllGameplayCueTags = TagManager->RequestGameplayTagChildren(UGameplayCueSet::BaseGameplayCueTag());
199 Вызывает ResetTranslationLUT()
200 Вызывает RefreshNameSwaps()
208 Объявляет — TArray<FName> SplitNames;
209 Вызывает SplitNames.Reserve(10)
212 Перебор — for (const FGameplayTag& Tag : AllGameplayCueTags)
214   Вызывает SplitNames.Reset()
215   Вызывает TagManager->SplitGameplayTagFName(Tag, SplitNames)
217   Вызывает BuildTagTranslationTable_r(Tag.GetTagName(), SplitNames)
```

<a id="sym-614503"></a>

## FGameplayCueTranslationManager::BuildTagTranslationTable_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 223 · function

```
bool FGameplayCueTranslationManager::BuildTagTranslationTable_r(const FName & TagName,const TArray<FName> & SplitNames)
```

AST · строки 223–377

```
226 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
227   Если (CVarGameplyCueTranslatorDebugTag->GetString().IsEmpty() == false && TagName.ToString().Contains(CVarGameplyCueTranslatorDebugTag->GetString()))
230     Вызывает UE_LOGF(LogGameplayCueTranslator, Log, ".....")
234 Объявляет — bool HasValidRootTag = false;
236 Объявляет — TArray<FName> SwappedNames;
237 Вызывает SwappedNames.Reserve(10)
240 Перебор — for (FNameSwapData& NameSwapData : AllNameSwaps)
244   Если (FGameplayCueTranslatorNode* ChildNode = GetTranslationNodeForName(TagName, false))
246     Если (ChildNode->UsedTranslators.Contains(NameSwapData.ClassCDO))
248       Переходит к следующей итерации — continue;
254   Цикл — for (int32 SwapRuleIdx=0; SwapRuleIdx < NameSwapData.NameSwaps.Num(); ++SwapRuleIdx)
256     Объявляет — const FGameplayCueTranslationNameSwap& SwapRule = NameSwapData.NameSwaps[SwapRuleIdx];
258     Ветка препроцессора — #if WITH_EDITOR
259       Если (SwapRule.EditorData.Enabled == false)
261         Переходит к следующей итерации — continue;
266     Цикл — for (int32 TagIdx=0; TagIdx < SplitNames.Num(); ++TagIdx)
269       Цикл — for (int32 ToNameIdx=0; ToNameIdx < SwapRule.ToNames.Num() && TagIdx < SplitNames.Num(); ++ToNameIdx)
272         Если (SwapRule.ToNames[ToNameIdx] == SplitNames[TagIdx])
275           Если (ToNameIdx == SwapRule.ToNames.Num()-1)
281             Записывает в SwappedNames значение SplitNames
285             Объявляет — int32 NumRemoves = SwapRule.ToNames.Num();
286             Объявляет — int32 RemoveAtIdx = TagIdx - (SwapRule.ToNames.Num() - 1);
287             Вызывает check(SwappedNames.IsValidIndex(RemoveAtIdx))
289             Вызывает SwappedNames.RemoveAt(RemoveAtIdx, NumRemoves, EAllowShrinking::No)
290             Вызывает SwappedNames.Insert(SwapRule.FromName, RemoveAtIdx)
293             Объявляет — FString ComposedString = SwappedNames[0].ToString();
294             Цикл — for (int32 ComposeIdx=1; ComposeIdx < SwappedNames.Num(); ++ ComposeIdx)
296               Обновляет ComposedString операцией += с FString::Printf(TEXT(".%s"), *SwappedNames[ComposeIdx].ToString())
299             Вызывает UE_LOGF(LogGameplayCueTranslator, Log, "Found possible expanded tag. Original Child Tag: %ls. Possible Parent Tag: %ls", *TagName.ToString(), *ComposedString)
300             Объявляет — FName ComposedName = FName(*ComposedString);
304             Объявляет — FGameplayTag ComposedTag = TagManager->RequestGameplayTag(ComposedName, false);
305             Если (ComposedTag.IsValid() == false)
307               Вызывает UE_LOGF(LogGameplayCueTranslator, Log, "   No tag match found, recursing...")
309               Объявляет — FGameplayCueTranslatorNodeIndex ParentIdx = GetTranslationIndexForName( ComposedName, false );
310               Если (ParentIdx.IsValid() == false)
312                 Записывает в ParentIdx значение GetTranslationIndexForName( ComposedName, true )
313                 Вызывает check(ParentIdx.IsValid())
314                 Вызывает TranslationLUT[ParentIdx].UsedTranslators.Add( NameSwapData.ClassCDO )
316                 Обновляет HasValidRootTag операцией |= с BuildTagTranslationTable_r(ComposedName, SwappedNames)
319             Иначе
321               Записывает в HasValidRootTag значение true
325             Если (HasValidRootTag)
328               Объявляет — FGameplayCueTranslatorNodeIndex ParentIdx = GetTranslationIndexForName(ComposedName, true);
329               Вызывает check(ParentIdx.IsValid())
331               Вызывает UE_LOGF(LogGameplayCueTranslator, Log, "   Matches real tags! Adding to translation tree")
333               Объявляет — FGameplayCueTranslatorNodeIndex ChildIdx = GetTranslationIndexForName(TagName, true);
334               Вызывает ensure(ChildIdx.IsValid())
337               Объявляет — FGameplayCueTranslatorNode& ParentNode = TranslationLUT[ParentIdx];
339               Объявляет — FGameplayCueTranslationLink& NewLink = ParentNode.FindOrCreateLink(NameSwapData.ClassCDO, NameSwapData.NameSwaps.Num());
342               Вызывает ensure(NewLink.NodeLookup[SwapRuleIdx] != ChildIdx)
345               Записывает в NewLink.NodeLookup[SwapRuleIdx] значение ChildIdx
348               Объявляет — FGameplayCueTranslatorNode& ChildNode = TranslationLUT[ChildIdx];
349               Вызывает ChildNode.UsedTranslators.Append( ParentNode.UsedTranslators )
350               Вызывает ChildNode.UsedTranslators.Add( NameSwapData.ClassCDO )
352             Иначе
354               Вызывает UE_LOGF(LogGameplayCueTranslator, Log, "   No tag match found after recursing. Dead end.")
357             Выходит из ближайшего цикла или switch — break;
359           Иначе
362             Операция — TagIdx++
363             Переходит к следующей итерации — continue;
366         Иначе
369           Выходит из ближайшего цикла или switch — break;
376 Возвращает HasValidRootTag
```

<a id="sym-614504"></a>

## FGameplayCueTranslationManager::BuildTagTranslationTable_Forward

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 379 · function

```
void FGameplayCueTranslationManager::BuildTagTranslationTable_Forward()
```

AST с фрагментами · строки 379–410

```
381 Ветка препроцессора — #if WITH_EDITOR
382   Вызывает SCOPE_LOG_TIME_IN_SECONDS(*FString::Printf(TEXT("FGameplayCueTranslatorManager::BuildTagTranslationTable_Forward")), nullptr)
395 Вызывает BuildTagTranslationTable()
397 Объявляет — TArray<FName> SplitNames;
398 Вызывает SplitNames.Reserve(10)
400 Объявляет — FGameplayTagContainer AllGameplayCueTags = TagManager->RequestGameplayTagChildren(UGameplayCueSet::BaseGameplayCueTag());
403 Перебор — for (const FGameplayTag& Tag : AllGameplayCueTags)
405   Вызывает SplitNames.Reset()
406   Вызывает TagManager->SplitGameplayTagFName(Tag, SplitNames)
408   Вызывает BuildTagTranslationTable_Forward_r(Tag.GetTagName(), SplitNames)
```

<a id="sym-614505"></a>

## FGameplayCueTranslationManager::BuildTagTranslationTable_Forward_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 412 · function

```
void FGameplayCueTranslationManager::BuildTagTranslationTable_Forward_r(const FName & TagName,const TArray<FName> & SplitNames)
```

AST · строки 412–499

```
414 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
415   Если (CVarGameplyCueTranslatorDebugTag->GetString().IsEmpty() == false && TagName.ToString().Contains(CVarGameplyCueTranslatorDebugTag->GetString()))
418     Вызывает UE_LOGF(LogGameplayCueTranslator, Log, ".....")
422 Объявляет — TArray<FName> SwappedNames;
423 Вызывает SwappedNames.Reserve(10)
426 Перебор — for (FNameSwapData& NameSwapData : AllNameSwaps)
430   Если (FGameplayCueTranslatorNode* ChildNode = GetTranslationNodeForName(TagName, false))
432     Если (ChildNode->UsedTranslators.Contains(NameSwapData.ClassCDO))
434       Переходит к следующей итерации — continue;
440   Цикл — for (int32 SwapRuleIdx=0; SwapRuleIdx < NameSwapData.NameSwaps.Num(); ++SwapRuleIdx)
442     Объявляет — const FGameplayCueTranslationNameSwap& SwapRule = NameSwapData.NameSwaps[SwapRuleIdx];
444     Ветка препроцессора — #if WITH_EDITOR
445       Если (SwapRule.EditorData.Enabled == false)
447         Переходит к следующей итерации — continue;
452     Цикл — for (int32 TagIdx=0; TagIdx < SplitNames.Num(); ++TagIdx)
454       Если (SplitNames[TagIdx] == SwapRule.FromName)
456         Записывает в SwappedNames значение SplitNames
460         Вызывает SwappedNames.RemoveAt(TagIdx, EAllowShrinking::No)
461         Цикл — for (int32 ToIdx=0; ToIdx < SwapRule.ToNames.Num(); ++ToIdx)
463           Вызывает SwappedNames.Insert(SwapRule.ToNames[ToIdx], TagIdx + ToIdx)
466         Объявляет — FString ComposedString = SwappedNames[0].ToString();
467         Цикл — for (int32 ComposeIdx=1; ComposeIdx < SwappedNames.Num(); ++ ComposeIdx)
469           Обновляет ComposedString операцией += с FString::Printf(TEXT(".%s"), *SwappedNames[ComposeIdx].ToString())
472         Вызывает UE_LOGF(LogGameplayCueTranslator, Log, "Found possible new expanded tag. Original: %ls. Parent: %ls", *TagName.ToString(), *ComposedString)
473         Объявляет — FName ComposedName = FName(*ComposedString);
475         Объявляет — FGameplayCueTranslatorNodeIndex ChildIdx = GetTranslationIndexForName( ComposedName, true );
476         Если ( ChildIdx.IsValid() )
478           Объявляет — FGameplayCueTranslatorNodeIndex ParentIdx = GetTranslationIndexForName( TagName, true );
479           Если (ParentIdx.IsValid())
481             Объявляет — FGameplayCueTranslatorNode& ParentNode = TranslationLUT[ParentIdx];
482             Объявляет — FGameplayCueTranslatorNode& ChildNode = TranslationLUT[ChildIdx];
485             Объявляет — FGameplayCueTranslationLink& NewLink = ParentNode.FindOrCreateLink(NameSwapData.ClassCDO, NameSwapData.NameSwaps.Num());
487             Записывает в NewLink.NodeLookup[SwapRuleIdx] значение ChildNode.CachedIndex
489             Вызывает ChildNode.UsedTranslators.Append(ParentNode.UsedTranslators)
490             Вызывает ChildNode.UsedTranslators.Add(NameSwapData.ClassCDO)
494         Вызывает BuildTagTranslationTable_Forward_r(ComposedName, SwappedNames)
```

<a id="sym-614506"></a>

## FGameplayCueTranslationManager::TranslateTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 501 · function

```
void FGameplayCueTranslationManager::TranslateTag(FGameplayTag & Tag,AActor * TargetActor,const FGameplayCueParameters & Parameters)
```

AST · строки 501–507

```
503 Если (FGameplayCueTranslatorNode* Node = GetTranslationNodeForTag(Tag))
505   Вызывает TranslateTag_Internal(*Node, Tag, Tag.GetTagName(), TargetActor, Parameters)
```

<a id="sym-614507"></a>

## FGameplayCueTranslationManager::TranslateTag_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 509 · function

```
bool FGameplayCueTranslationManager::TranslateTag_Internal(FGameplayCueTranslatorNode & Node,FGameplayTag & OutTag,const FName & TagName,AActor * TargetActor,const FGameplayCueParameters & Parameters)
```

AST · строки 509–547

```
511 Перебор — for (FGameplayCueTranslationLink& Link : Node.Links)
514   Объявляет — int32 TranslationIndex = Link.RulesCDO->GameplayCueToTranslationIndex(TagName, TargetActor, Parameters);
515   Если (TranslationIndex != INDEX_NONE)
517     Если (Link.NodeLookup.IsValidIndex(TranslationIndex) == false)
519       Вызывает UE_LOGF(LogGameplayCueTranslator, Error, "FGameplayCueTranslationManager::TranslateTag_Internal %ls invalid index %d was returned from GameplayCueToTranslationIndex. NodeLookup.Num=%d. Tag %ls", *GetNameSafe(Link.RulesCDO), TranslationIndex, Link.NodeLookup.Num(), *TagName.ToString())
520       Переходит к следующей итерации — continue;
524     Объявляет — FGameplayCueTranslatorNodeIndex NodeIndex = Link.NodeLookup[TranslationIndex];
525     Если (NodeIndex.IsValid())
527       Если (TranslationLUT.IsValidIndex(NodeIndex) == false)
529         Вызывает UE_LOGF(LogGameplayCueTranslator, Error, "FGameplayCueTranslationManager::TranslateTag_Internal %ls invalid index %d was returned from NodeLookup. NodeLookup.Num=%d. Tag %ls", *GetNameSafe(Link.RulesCDO), NodeIndex.Index, TranslationLUT.Num(), *TagName.ToString())
530         Переходит к следующей итерации — continue;
534       Объявляет — FGameplayCueTranslatorNode& InnerNode = TranslationLUT[NodeIndex];
536       Вызывает UE_LOGF(LogGameplayCueTranslator, Verbose, "Translating %ls --> %ls (via %ls)", *TagName.ToString(), *InnerNode.CachedGameplayTagName.ToString(), *GetNameSafe(Link.RulesCDO))
538       Записывает в OutTag значение InnerNode.CachedGameplayTag
540       Вызывает TranslateTag_Internal(InnerNode, OutTag, InnerNode.CachedGameplayTagName, TargetActor, Parameters)
541       Возвращает true
546 Возвращает false
```

<a id="sym-614508"></a>

## FGameplayCueTranslationManager::PrintTranslationTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 549 · function

```
void FGameplayCueTranslationManager::PrintTranslationTable()
```

AST · строки 549–563

```
551 Вызывает UE_LOGF(LogGameplayCueTranslator, Display, "Printing GameplayCue Translation Table. * means tag is not created but could be.")
553 Записывает в TotalNumTranslations значение 0
554 Записывает в TotalNumTheoreticalTranslations значение 0
555 Перебор — for (FGameplayCueTranslatorNode& Node : TranslationLUT)
557   Вызывает PrintTranslationTable_r(Node)
560 Вызывает UE_LOGF(LogGameplayCueTranslator, Display, "")
561 Вызывает UE_LOGF(LogGameplayCueTranslator, Display, "Total Number of Translations with valid tags: %d", TotalNumTranslations)
562 Вызывает UE_LOGF(LogGameplayCueTranslator, Display, "Total Number of Translations without  valid tags: %d (theoretical translations)", TotalNumTheoreticalTranslations)
```

<a id="sym-614509"></a>

## FGameplayCueTranslationManager::PrintTranslationTable_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 565 · function

```
void FGameplayCueTranslationManager::PrintTranslationTable_r(FGameplayCueTranslatorNode & Node,FString IdentStr)
```

AST · строки 565–600

```
567 Если (Node.Links.Num() > 0)
569   Если (IdentStr.IsEmpty())
571     Вызывает UE_LOGF(LogGameplayCueTranslator, Display, "%ls %ls", *Node.CachedGameplayTagName.ToString(), Node.CachedGameplayTag.IsValid() ? TEXT("") : TEXT("*"))
574   Перебор — for (FGameplayCueTranslationLink& Link : Node.Links)
576     Перебор — for (FGameplayCueTranslatorNodeIndex& Index : Link.NodeLookup)
578       Если (Index.IsValid())
580         Объявляет — FGameplayCueTranslatorNode& InnerNode = TranslationLUT[Index];
582         Если (InnerNode.CachedGameplayTag.IsValid())
584           Вызывает UE_LOGF(LogGameplayCueTranslator, Display, "%ls -> %ls [%ls]", *IdentStr, *InnerNode.CachedGameplayTag.ToString(), *GetNameSafe(Link.RulesCDO) )
585           Операция — TotalNumTranslations++
587         Иначе
589           Вызывает UE_LOGF(LogGameplayCueTranslator, Display, "%ls -> %ls [%ls] *", *IdentStr, *InnerNode.CachedGameplayTagName.ToString(), *GetNameSafe(Link.RulesCDO) )
590           Операция — TotalNumTheoreticalTranslations++
593         Вызывает PrintTranslationTable_r(InnerNode, IdentStr + TEXT("  "))
598   Вызывает UE_LOGF(LogGameplayCueTranslator, Display, "")
```

<a id="sym-614510"></a>

## FGameplayCueTranslationManager::GetTranslatedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 604 · function

```
bool FGameplayCueTranslationManager::GetTranslatedTags(const FName & ParentTag,TArray<FGameplayCueTranslationEditorInfo> & Children)
```

AST · строки 604–636

```
606 Если (const FGameplayCueTranslatorNode* Node = GetTranslationNodeForName(ParentTag))
608   Перебор — for (const FGameplayCueTranslationLink& Link : Node->Links)
610     Цикл — for (int32 LinkIdx=0; LinkIdx < Link.NodeLookup.Num(); ++LinkIdx)
612       Объявляет — const FGameplayCueTranslatorNodeIndex& Index = Link.NodeLookup[LinkIdx];
613       Если (Index.IsValid())
615         Объявляет — FGameplayCueTranslatorNode& ChildNode = TranslationLUT[Index];
618         Перебор — for (FNameSwapData& SwapData : AllNameSwaps)
620           Если (SwapData.ClassCDO == Link.RulesCDO)
622             Вызывает check(SwapData.NameSwaps.IsValidIndex(LinkIdx))
624             Объявляет — FGameplayCueTranslationEditorInfo& Info = Children[Children.AddDefaulted()];
625             Записывает в Info.GameplayTagName значение ChildNode.CachedGameplayTagName
626             Записывает в Info.GameplayTag значение ChildNode.CachedGameplayTag
627             Записывает в Info.EditorData значение SwapData.NameSwaps[LinkIdx].EditorData
628             Выходит из ближайшего цикла или switch — break;
635 Возвращает Children.Num() > 0
```

<a id="sym-614511"></a>

## FGameplayCueTranslationManager::SearchSlowForTranslationParent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 639 · function

```
FGameplayTag FGameplayCueTranslationManager::SearchSlowForTranslationParent(FGameplayTag Tag)
```

AST · строки 639–686

```
641 Объявляет — TFunction<FGameplayTag(int32)> FindParent_r = [&](int32 FindIndex) -> FGameplayTag { for (int32 idx=0; idx < TranslationLUT.Num(); ++idx) { for (FGameplayCueTranslationLink& Link : TranslationLUT[idx].Links) { for (FGameplayCueTranslatorNodeIndex& LinkIdx : Link.NodeLookup) { if (LinkIdx.Index == FindIndex) { FGameplayCueTranslatorNode& Node = TranslationLUT[idx]; //UE_LOGF(LogGameplayCueTranslator, Display, "%ls links to %ls", *Node.CachedGameplayTag.ToString(), *TranslationLUT[FindIndex].CachedGameplayTag.ToString()); FGameplayTag ParentTag = FindParent_r(idx); if (ParentTag.IsValid()) { // Found a higher level parent return ParentTag; } else { // Topmost tag return Node.CachedGameplayTag; } } } } } // Found nothing return FGameplayTag(); };
675 Цикл — for (int32 RootIdx=0; RootIdx < TranslationLUT.Num(); ++RootIdx)
677   Объявляет — FGameplayCueTranslatorNode& Node = TranslationLUT[RootIdx];
678   Если (Node.CachedGameplayTag == Tag)
680     Возвращает FindParent_r(RootIdx)
685 Возвращает FGameplayTag()
```

<a id="sym-614512"></a>

## FGameplayCueTranslationManager::SearchSlowForTranslationParent::__anon686975450202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayCueTranslator.cpp, строка 642 · function

```
FGameplayTag FGameplayCueTranslationManager::SearchSlowForTranslationParent::__anon686975450202(int32 FindIndex)
```

Лямбда AST · строки 642–673

```
641 Захват лямбды — [&]
643 Цикл — for (int32 idx=0; idx < TranslationLUT.Num(); ++idx)
645   Перебор — for (FGameplayCueTranslationLink& Link : TranslationLUT[idx].Links)
647     Перебор — for (FGameplayCueTranslatorNodeIndex& LinkIdx : Link.NodeLookup)
649       Если (LinkIdx.Index == FindIndex)
651         Объявляет — FGameplayCueTranslatorNode& Node = TranslationLUT[idx];
654         Объявляет — FGameplayTag ParentTag = FindParent_r(idx);
655         Если (ParentTag.IsValid())
658           Возвращает ParentTag
660         Иначе
663           Возвращает Node.CachedGameplayTag
671 Возвращает FGameplayTag()
```

<a id="sym-614513"></a>

## UE::AbilitySystem::Debug::ColorNetworkString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 33 · function

```
FString UE::AbilitySystem::Debug::ColorNetworkString(FGameplayDebuggerCategory_Abilities::ENetworkStatus NetworkStatus,const FStringView DisplayString)
```

AST · строки 33–41

```
35 Объявляет — const TCHAR* Colors[+FGameplayDebuggerCategory_Abilities::ENetworkStatus::MAX] = { ServerColor, LocalColor, BothColor, NonReplicatedColor };
40 Возвращает FString::Printf(TEXT("%s%.*s"), Colors[+NetworkStatus], DisplayString.Len(), DisplayString.GetData())
```

<a id="sym-614514"></a>

## FGameplayDebuggerCategory_Abilities::FGameplayDebuggerCategory_Abilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 44 · function

```
FGameplayDebuggerCategory_Abilities::FGameplayDebuggerCategory_Abilities()
```

AST · строки 44–58

```
46 Вызывает SetDataPackReplication<FRepData>(&DataPack)
49 Объявляет — const FName KeyNameOne{ "One" };
50 Объявляет — const FName KeyNameTwo{ "Two" };
51 Объявляет — const FName KeyNameThree{ "Three" };
52 Объявляет — const FName KeyNameFour{ "Four" };
54 Вызывает BindKeyPress(KeyNameOne, FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Abilities::OnShowGameplayTagsToggle, EGameplayDebuggerInputMode::Local)
55 Вызывает BindKeyPress(KeyNameTwo, FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Abilities::OnShowGameplayAbilitiesToggle, EGameplayDebuggerInputMode::Local)
56 Вызывает BindKeyPress(KeyNameThree, FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Abilities::OnShowGameplayEffectsToggle, EGameplayDebuggerInputMode::Local)
57 Вызывает BindKeyPress(KeyNameFour, FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Abilities::OnShowGameplayAttributesToggle, EGameplayDebuggerInputMode::Local)
```

<a id="sym-614515"></a>

## FGameplayDebuggerCategory_Abilities::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 60 · function

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_Abilities::MakeInstance()
```

AST · строки 60–63

```
62 Возвращает MakeShareable(new FGameplayDebuggerCategory_Abilities())
```

<a id="sym-614516"></a>

## FGameplayDebuggerCategory_Abilities::OnShowGameplayTagsToggle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 65 · function

```
void FGameplayDebuggerCategory_Abilities::OnShowGameplayTagsToggle()
```

AST · строки 65–68

```
67 Записывает в bShowGameplayTags значение !bShowGameplayTags
```

<a id="sym-614517"></a>

## FGameplayDebuggerCategory_Abilities::OnShowGameplayAbilitiesToggle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 70 · function

```
void FGameplayDebuggerCategory_Abilities::OnShowGameplayAbilitiesToggle()
```

AST · строки 70–73

```
72 Записывает в bShowGameplayAbilities значение !bShowGameplayAbilities
```

<a id="sym-614518"></a>

## FGameplayDebuggerCategory_Abilities::OnShowGameplayEffectsToggle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 75 · function

```
void FGameplayDebuggerCategory_Abilities::OnShowGameplayEffectsToggle()
```

AST · строки 75–78

```
77 Записывает в bShowGameplayEffects значение !bShowGameplayEffects
```

<a id="sym-614519"></a>

## FGameplayDebuggerCategory_Abilities::OnShowGameplayAttributesToggle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 80 · function

```
void FGameplayDebuggerCategory_Abilities::OnShowGameplayAttributesToggle()
```

AST · строки 80–83

```
82 Записывает в bShowGameplayAttributes значение !bShowGameplayAttributes
```

<a id="sym-614520"></a>

## FGameplayDebuggerCategory_Abilities::FRepData::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 85 · function

```
void FGameplayDebuggerCategory_Abilities::FRepData::Serialize(FArchive & Ar)
```

Границы Ctags · строки 85–144

```
87 Операция — Ar << TagCounts
89 Объявляет — FString StrOwnedTags = OwnedTags.ToString();
90 Операция — Ar << StrOwnedTags
91 Если (Ar.IsLoading())
93   Вызывает OwnedTags.FromExportString(StrOwnedTags)
96 Объявляет — int32 NumAbilities = Abilities.Num();
97 Операция — Ar << NumAbilities
98 Если (Ar.IsLoading())
100   Вызывает Abilities.SetNum(NumAbilities)
103 Цикл — for (int32 Idx = 0; Idx < NumAbilities; Idx++)
105   Операция — Ar << Abilities[Idx].Ability
106   Операция — Ar << Abilities[Idx].Source
107   Операция — Ar << Abilities[Idx].Level
108   Операция — Ar << Abilities[Idx].bIsActive
111 Объявляет — int32 NumGE = GameplayEffects.Num();
112 Операция — Ar << NumGE
113 Если (Ar.IsLoading())
115   Вызывает GameplayEffects.SetNum(NumGE)
118 Цикл — for (int32 Idx = 0; Idx < NumGE; Idx++)
120   Операция — Ar << GameplayEffects[Idx].ReplicationID
121   Операция — Ar << GameplayEffects[Idx].Effect
122   Операция — Ar << GameplayEffects[Idx].Context
123   Операция — Ar << GameplayEffects[Idx].Duration
124   Операция — Ar << GameplayEffects[Idx].Period
125   Операция — Ar << GameplayEffects[Idx].Stacks
126   Операция — Ar << GameplayEffects[Idx].Level
127   Операция — Ar << GameplayEffects[Idx].bInhibited
130 Объявляет — int32 NumAttrib = Attributes.Num();
131 Операция — Ar << NumAttrib
132 Если (Ar.IsLoading())
134   Вызывает Attributes.SetNum(NumAttrib)
137 Цикл — for (int32 Idx = 0; Idx < NumAttrib; ++Idx)
139   Операция — Ar << Attributes[Idx].AttributeName
140   Операция — Ar << Attributes[Idx].BaseValue
141   Операция — Ar << Attributes[Idx].CurrentValue
142   Операция — Ar << Attributes[Idx].NetworkStatus
```

<a id="sym-614521"></a>

## FGameplayDebuggerCategory_Abilities::CollectData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 146 · function

```
void FGameplayDebuggerCategory_Abilities::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

AST · строки 146–185

```
148 Если (const UAbilitySystemComponent* AbilityComp = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(DebugActor))
150   Вызывает AbilityComp->GetOwnedGameplayTags(DataPack.OwnedTags)
153   Вызывает DataPack.TagCounts.Empty()
154   Перебор — for (const FGameplayTag& Tag : DataPack.OwnedTags)
156     Вызывает DataPack.TagCounts.Add(AbilityComp->GetTagCount(Tag))
160   Объявляет — const TArray<FGameplayAbilitySpec>& AbilitySpecs = AbilityComp->GetActivatableAbilities();
161   Цикл — for (int32 Idx = 0; Idx < AbilitySpecs.Num(); Idx++)
163     Объявляет — const FGameplayAbilitySpec& AbilitySpec = AbilitySpecs[Idx];
164     Объявляет — FRepData::FGameplayAbilityDebug ItemData;
166     Записывает в ItemData.Ability значение GetNameSafe(AbilitySpec.Ability)
167     Вызывает ItemData.Ability.RemoveFromStart(DEFAULT_OBJECT_PREFIX)
168     Вызывает ItemData.Ability.RemoveFromEnd(TEXT("_C"))
170     Записывает в ItemData.Source значение GetNameSafe(AbilitySpec.SourceObject.Get())
171     Вызывает ItemData.Source.RemoveFromStart(DEFAULT_OBJECT_PREFIX)
173     Записывает в ItemData.Level значение AbilitySpec.Level
174     Записывает в ItemData.bIsActive значение AbilitySpec.IsActive()
176     Вызывает DataPack.Abilities.Add(ItemData)
180   Записывает в DataPack.GameplayEffects значение CollectEffectsData(OwnerPC, AbilityComp)
183   Записывает в DataPack.Attributes значение CollectAttributeData(OwnerPC, AbilityComp)
```

<a id="sym-614522"></a>

## FGameplayDebuggerCategory_Abilities::CollectEffectsData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 187 · function

```
TArray<FGameplayDebuggerCategory_Abilities::FRepData::FGameplayEffectDebug> FGameplayDebuggerCategory_Abilities::CollectEffectsData(const APlayerController * OwnerPC,const UAbilitySystemComponent * AbilityComp) const
```

AST · строки 187–212

```
189 Объявляет — TArray<FRepData::FGameplayEffectDebug> DebugEffects;
191 Перебор — for (const FActiveGameplayEffect& ActiveGE : &AbilityComp->GetActiveGameplayEffects())
193   Объявляет — FRepData::FGameplayEffectDebug& ItemData = DebugEffects.AddDefaulted_GetRef();
194   Записывает в ItemData.ReplicationID значение ActiveGE.ReplicationID
195   Записывает в ItemData.bInhibited значение ActiveGE.bIsInhibited
196   Записывает в ItemData.Duration значение ActiveGE.GetDuration()
197   Записывает в ItemData.Period значение ActiveGE.GetPeriod()
199   Объявляет — const FGameplayEffectSpec& EffectSpec = ActiveGE.Spec;
200   Записывает в ItemData.Effect значение EffectSpec.ToSimpleString()
201   Вызывает ItemData.Effect.RemoveFromStart(DEFAULT_OBJECT_PREFIX)
202   Вызывает ItemData.Effect.RemoveFromEnd(TEXT("_C"))
204   Записывает в ItemData.Context значение EffectSpec.GetContext().ToString()
205   Записывает в ItemData.Stacks значение EffectSpec.GetStackCount()
206   Записывает в ItemData.Level значение EffectSpec.GetLevel()
208   Записывает в ItemData.NetworkStatus значение OwnerPC != nullptr && OwnerPC->HasAuthority() ? ENetworkStatus::ServerOnly : ENetworkStatus::LocalOnly
211 Возвращает DebugEffects
```

<a id="sym-614523"></a>

## FGameplayDebuggerCategory_Abilities::CollectAttributeData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 214 · function

```
TArray<FGameplayDebuggerCategory_Abilities::FRepData::FGameplayAttributeDebug> FGameplayDebuggerCategory_Abilities::CollectAttributeData(const APlayerController * OwnerPC,const UAbilitySystemComponent * AbilityComp) const
```

AST · строки 214–299

```
216 Объявляет — TArray<FRepData::FGameplayAttributeDebug> DebugAttributes;
218 Объявляет — const AActor* Actor = AbilityComp ? AbilityComp->GetOwner() : nullptr;
219 Если (!Actor || !Actor->GetWorld())
221   Объявляет — FRepData::FGameplayAttributeDebug& DebugAttribute = DebugAttributes.AddDefaulted_GetRef();
222   Записывает в DebugAttribute.AttributeName значение TEXT("Invalid AbilitySystemComponent")
223   Возвращает DebugAttributes
227 Объявляет — const ENetRole LocalRole = Actor->GetLocalRole();
228 Объявляет — const ELifetimeCondition NetCondition = Actor->AllowActorComponentToReplicate(AbilityComp);
230 Объявляет — bool bASCReplicates = (NetCondition != ELifetimeCondition::COND_Never) && AbilityComp->IsSupportedForNetworking() && AbilityComp->IsNameStableForNetworking();
231 Если (bASCReplicates)
234   Если (const UNetworkSubsystem* NetConditionGroupSubsystem = Actor->GetWorld()->GetSubsystem<UNetworkSubsystem>())
236     Объявляет — FReplicationFlags RepFlags;
237     Записывает в RepFlags.bNetOwner значение OwnerPC != nullptr && (Actor->GetNetConnection() == OwnerPC->GetNetConnection())
238     Записывает в RepFlags.bNetSimulated значение !RepFlags.bNetOwner && Actor->GetNetConnection()
239     Записывает в RepFlags.bRolesOnly значение true
240     Объявляет — const TStaticBitArray<COND_Max> ConditionMap = UE::Net::BuildConditionMapFromRepFlags(RepFlags);
242     Записывает в bASCReplicates значение UActorChannel::CanSubObjectReplicateToClient(OwnerPC, NetCondition, AbilityComp, ConditionMap, NetConditionGroupSubsystem->GetNetConditionGroupManager())
247 Перебор — for (const UAttributeSet* AttributeSet : AbilityComp->GetSpawnedAttributes())
249   Объявляет — const TSubclassOf<UAttributeSet> AttributeSetClass = AttributeSet ? AttributeSet->GetClass() : nullptr;
250   Если (!AttributeSet || !AttributeSetClass)
252     Переходит к следующей итерации — continue;
256   Объявляет — TArray<FLifetimeProperty> LifetimeProps;
257   Вызывает AttributeSet->GetLifetimeReplicatedProps(LifetimeProps)
260   Объявляет — ENetworkStatus LocalNetworkStatus = (LocalRole == ENetRole::ROLE_Authority) ? ENetworkStatus::ServerOnly : ENetworkStatus::LocalOnly;
261   Объявляет — const bool bAttributeSetReplicates = bASCReplicates && AttributeSet->IsSupportedForNetworking();
264   Объявляет — TArray<FGameplayAttribute> LocalAttributes;
265   Вызывает UAttributeSet::GetAttributesFromSetClass(AttributeSetClass, LocalAttributes)
266   Перебор — for (const FGameplayAttribute& Attrib : LocalAttributes)
268     Объявляет — ENetworkStatus NetworkStatus = LocalNetworkStatus;
271     Если (bAttributeSetReplicates)
273       Если (const FProperty* Property = Attrib.GetUProperty())
275         Если (Property->HasAnyPropertyFlags(EPropertyFlags::CPF_Net))
277           Объявляет — FLifetimeProperty* RepProperty = LifetimeProps.FindByPredicate([RepIndex = Property->RepIndex](const FLifetimeProperty& Item) { return Item.RepIndex == RepIndex; });
278           Если (RepProperty && RepProperty->Condition != ELifetimeCondition::COND_Never)
281             Записывает в NetworkStatus значение ENetworkStatus::Networked
288     Объявляет — FRepData::FGameplayAttributeDebug& DebugAttribute = DebugAttributes.Add_GetRef( { .AttributeName = Attrib.AttributeName, .BaseValue = AbilityComp->GetNumericAttributeBase(Attrib), .CurrentValue = Attrib.GetNumericValue(AttributeSet), .NetworkStatus = NetworkStatus });
298 Возвращает DebugAttributes
```

<a id="sym-614524"></a>

## FGameplayDebuggerCategory_Abilities::CollectAttributeData::__anon78b3d9d60102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 277 · function

```
FGameplayDebuggerCategory_Abilities::CollectAttributeData::__anon78b3d9d60102(const FLifetimeProperty& Item)
```

Лямбда AST · строки 277–277

```
277 Захват лямбды — [RepIndex = Property->RepIndex]
277 Возвращает Item.RepIndex == RepIndex
```

<a id="sym-614525"></a>

## FGameplayDebuggerCategory_Abilities::WrapStringAccordingToViewport

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 301 · function

```
bool FGameplayDebuggerCategory_Abilities::WrapStringAccordingToViewport(const FString & StrIn,FString & StrOut,FGameplayDebuggerCanvasContext & CanvasContext,float ViewportWitdh) const
```

AST · строки 301–333

```
303 Если (!StrIn.IsEmpty())
306   Записывает в ViewportWitdh значение FMath::Max(ViewportWitdh, 10.0f)
308   Объявляет — float StrWidth = 0.0f, StrHeight = 0.0f;
310   Вызывает CanvasContext.MeasureString(StrIn, StrWidth, StrHeight)
312   Объявляет — int32 SubDivision = FMath::CeilToInt(StrWidth / ViewportWitdh);
313   Если (SubDivision > 1)
316     Записывает в StrOut значение StrIn
317     Объявляет — const int32 Step = StrOut.Len() / SubDivision;
319     Цикл — for (int32 i = SubDivision - 1; i > 0; --i)
322       Вызывает StrOut.InsertAt(i * Step - 1, '\n')
324     Возвращает true
326   Иначе
328     Записывает в StrOut значение StrIn
332 Возвращает false
```

<a id="sym-614526"></a>

## FGameplayDebuggerCategory_Abilities::DrawData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 335 · function

```
void FGameplayDebuggerCategory_Abilities::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

AST · строки 335–389

```
339 Обновляет CanvasContext.CursorX операцией += с 200.0f
340 Обновляет CanvasContext.CursorY операцией -= с CanvasContext.GetLineHeight()
341 Объявляет — const TCHAR* Active = TEXT("{green}");
342 Объявляет — const TCHAR* Inactive = TEXT("{grey}");
343 Вызывает CanvasContext.Printf(TEXT("Tags [%s%s{white}]\tAbilities [%s%s{white}]\tEffects [%s%s{white}]\tAttributes [%s%s{white}]"), bShowGameplayTags ? Active : Inactive, *GetInputHandlerDescription(0), bShowGameplayAbilities ? Active : Inactive, *GetInputHandlerDescription(1), bShowGameplayEffects ? Active : Inactive, *GetInputHandlerDescription(2), bShowGameplayAttributes ? Active : Inactive, *GetInputHandlerDescription(3))
350 Если (LastDrawDataEndSize <= 0.0f)
353   Записывает в LastDrawDataEndSize значение CanvasContext.Canvas->SizeY - CanvasContext.CursorY - CanvasContext.CursorX
356 Объявляет — float ThisDrawDataStartPos = CanvasContext.CursorY;
358 Объявляет — const FLinearColor BackgroundColor(0.1f, 0.1f, 0.1f, 0.8f);
359 Объявляет — const FVector2D BackgroundPos{ CanvasContext.CursorX, CanvasContext.CursorY };
360 Объявляет — const FVector2D BackgroundSize(CanvasContext.Canvas->SizeX - (2.0f * CanvasContext.CursorX), LastDrawDataEndSize);
363 Объявляет — FCanvasTileItem Background(FVector2D(0.0f), BackgroundSize, BackgroundColor);
364 Записывает в Background.BlendMode значение SE_BLEND_Translucent
366 Вызывает CanvasContext.DrawItem(Background, BackgroundPos.X, BackgroundPos.Y)
368 Если (bShowGameplayTags)
370   Вызывает DrawGameplayTags(CanvasContext, OwnerPC)
373 Если (bShowGameplayAbilities)
375   Вызывает DrawGameplayAbilities(CanvasContext, OwnerPC)
378 Если (bShowGameplayEffects)
380   Вызывает DrawGameplayEffects(CanvasContext, OwnerPC)
383 Если (bShowGameplayAttributes)
385   Вызывает DrawGameplayAttributes(CanvasContext, OwnerPC)
388 Записывает в LastDrawDataEndSize значение CanvasContext.CursorY - ThisDrawDataStartPos
```

<a id="sym-614527"></a>

## FGameplayDebuggerCategory_Abilities::DrawGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 391 · function

```
void FGameplayDebuggerCategory_Abilities::DrawGameplayTags(FGameplayDebuggerCanvasContext & CanvasContext,const APlayerController * OwnerPC) const
```

AST · строки 391–502

```
393 Объявляет — using namespace UE::AbilitySystem::Debug;
394 Объявляет — const float CanvasWidth = CanvasContext.Canvas->SizeX;
395 Объявляет — constexpr float Padding = 10.0f;
397 Объявляет — const AActor* LocalDebugActor = FindLocalDebugActor();
398 Если (const UAbilitySystemComponent* AbilityComp = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(LocalDebugActor))
400   Объявляет — FGameplayTagContainer ServerOnlyTags = DataPack.OwnedTags;
401   Объявляет — const TArray<int32>& ServerTagCounts = DataPack.TagCounts;
402   Вызывает ensureMsgf(ServerTagCounts.Num() == ServerOnlyTags.Num(), TEXT("Server's OwnedTags Array and ServerTagCounts Array did not match in size. Check FGameplayDebuggerCategory_Abilities's CollectData or NetSerialize functions."))
405   Объявляет — TMap<FGameplayTag, int32> ServerTagCountMap;
406   Цикл — for (int32 Idx = 0 ; Idx < ServerOnlyTags.Num() ; ++Idx)
408     Объявляет — const FGameplayTag& Tag = ServerOnlyTags.GetByIndex(Idx);
409     Объявляет — const int32 ServerTagCount = Idx < ServerTagCounts.Num() ? ServerTagCounts[Idx] : 0;
411     Вызывает ServerTagCountMap.Add(Tag, ServerTagCount)
414   Объявляет — auto BuildTagsString = [&](const FGameplayTagContainer& TagContainer, const TCHAR* DefaultColorName) -> FString { if (TagContainer.IsEmpty()) { return FString{}; } TStringBuilder<1024> StringBuilder; StringBuilder.Append(DefaultColorName); for (const FGameplayTag& Tag : TagContainer) { const int32 LocalTagCount = AbilityComp->GetTagCount(Tag); const int32 ServerTagCount = ServerTagCountMap.FindRef(Tag, 0); // If we're out of sync, then we should print both
					if (DefaultColorName == BothColor && LocalTagCount != ServerTagCount)
					{
						StringBuilder.Appendf(TEXT(" %s %s(x%d) %s(x%d)%s,"), *Tag.ToString(), ServerColor, ServerTagCount, LocalColor, LocalTagCount, DefaultColorName);
						continue;
					}

					// We're in sync (or only exist in one location), just print the numbers const int32 TagCount = DefaultColorName == ServerColor ? ServerTagCount : LocalTagCount; if (TagCount == 1) { StringBuilder.Appendf(TEXT(" %s,"), *Tag.ToString()); } else if (TagCount > 1) { StringBuilder.Appendf(TEXT(" %s (x%d),"), *Tag.ToString(), TagCount); } else if (TagCount <= 0) { // Special case where the count is zero. We should call this out. StringBuilder.Appendf(TEXT(" {red}%s (x%d)%s,"), *Tag.ToString(), TagCount, DefaultColorName); } } // Remove the last comma StringBuilder.RemoveSuffix(1); return StringBuilder.ToString(); };
460   Если (!AbilityComp->IsOwnerActorAuthoritative())
462     Объявляет — FGameplayTagContainer LocalOnlyTags;
463     Вызывает AbilityComp->GetOwnedGameplayTags(LocalOnlyTags)
465     Объявляет — const FGameplayTagContainer MatchingTags = ServerOnlyTags.FilterExact(LocalOnlyTags);
466     Вызывает ServerOnlyTags.RemoveTags(MatchingTags)
467     Вызывает LocalOnlyTags.RemoveTags(MatchingTags)
470     Объявляет — const FString MatchingTagsStr = BuildTagsString(MatchingTags, BothColor);
471     Объявляет — const FString ServerOnlyTagsStr = BuildTagsString(ServerOnlyTags, ServerColor);
472     Объявляет — const FString LocalOnlyTagsStr = BuildTagsString(LocalOnlyTags, LocalColor);
474     Вызывает CanvasContext.Printf(TEXT("Owned Tags [%d]:"), MatchingTags.Num() + ServerOnlyTags.Num() + LocalOnlyTags.Num())
475     Обновляет CanvasContext.CursorX операцией += с 200.0f
476     Обновляет CanvasContext.CursorY операцией -= с CanvasContext.GetLineHeight()
477     Вызывает CanvasContext.Printf(TEXT("Legend:  %sBoth [%d]    %sServer [%d]    %sLocal [%d]"), BothColor, MatchingTags.Num(), ServerColor, ServerOnlyTags.Num(), LocalColor, LocalOnlyTags.Num())
482     Объявляет — FString WrappedDebugText;
483     Вызывает WrapStringAccordingToViewport(FString::Printf(TEXT("%s%s%s"), *MatchingTagsStr, *ServerOnlyTagsStr, *LocalOnlyTagsStr), WrappedDebugText, CanvasContext, CanvasWidth)
485     Обновляет CanvasContext.CursorX операцией += с Padding
486     Вызывает CanvasContext.Print(WrappedDebugText)
488   Иначе
491     Объявляет — FString ServerOnlyTagsStr;
492     Вызывает WrapStringAccordingToViewport(BuildTagsString(ServerOnlyTags, BothColor), ServerOnlyTagsStr, CanvasContext, CanvasWidth)
493     Вызывает CanvasContext.Printf(TEXT("Owned Tags [%d]"), ServerOnlyTags.Num())
495     Обновляет CanvasContext.CursorX операцией += с Padding
496     Вызывает CanvasContext.Print(ServerOnlyTagsStr)
501 Вызывает CanvasContext.Print(TEXT(""))
```

<a id="sym-614528"></a>

## FGameplayDebuggerCategory_Abilities::DrawGameplayTags::__anon78b3d9d60202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 415 · function

```
FString FGameplayDebuggerCategory_Abilities::DrawGameplayTags::__anon78b3d9d60202(const FGameplayTagContainer& TagContainer, const TCHAR* DefaultColorName)
```

Лямбда AST · строки 415–456

```
414 Захват лямбды — [&]
416 Если (TagContainer.IsEmpty())
418   Возвращает FString{}
421 Объявляет — TStringBuilder<1024> StringBuilder;
422 Вызывает StringBuilder.Append(DefaultColorName)
424 Перебор — for (const FGameplayTag& Tag : TagContainer)
426   Объявляет — const int32 LocalTagCount = AbilityComp->GetTagCount(Tag);
427   Объявляет — const int32 ServerTagCount = ServerTagCountMap.FindRef(Tag, 0);
430   Если (DefaultColorName == BothColor && LocalTagCount != ServerTagCount)
432     Вызывает StringBuilder.Appendf(TEXT(" %s %s(x%d) %s(x%d)%s,"), *Tag.ToString(), ServerColor, ServerTagCount, LocalColor, LocalTagCount, DefaultColorName)
433     Переходит к следующей итерации — continue;
437   Объявляет — const int32 TagCount = DefaultColorName == ServerColor ? ServerTagCount : LocalTagCount;
438   Если (TagCount == 1)
440     Вызывает StringBuilder.Appendf(TEXT(" %s,"), *Tag.ToString())
442   Иначе
442     Если (TagCount > 1)
444       Вызывает StringBuilder.Appendf(TEXT(" %s (x%d),"), *Tag.ToString(), TagCount)
446     Иначе
446       Если (TagCount <= 0)
449         Вызывает StringBuilder.Appendf(TEXT(" {red}%s (x%d)%s,"), *Tag.ToString(), TagCount, DefaultColorName)
454 Вызывает StringBuilder.RemoveSuffix(1)
455 Возвращает StringBuilder.ToString()
```

<a id="sym-614529"></a>

## FGameplayDebuggerCategory_Abilities::DrawGameplayEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 504 · function

```
void FGameplayDebuggerCategory_Abilities::DrawGameplayEffects(FGameplayDebuggerCanvasContext & CanvasContext,const APlayerController * OwnerPC) const
```

AST · строки 504–618

```
506 Объявляет — using namespace UE::AbilitySystem::Debug;
507 Операция — using FGameplayEffectDebug = FRepData::FGameplayEffectDebug;
510 Объявляет — constexpr float Padding = 10.0f;
511 Объявляет — static float ObjNameSize = 0.0f, SrcNameSize = 0.0f;
512 Если (ObjNameSize <= 0.0f)
514   Объявляет — float TempSizeY = 0.0f;
515   Вызывает CanvasContext.MeasureString(*LongestDebugObjectName, ObjNameSize, TempSizeY)
516   Вызывает CanvasContext.MeasureString(FString::Printf(TEXT("source: %.30s"), *LongestDebugObjectName), SrcNameSize, TempSizeY)
517   Обновляет ObjNameSize операцией += с Padding
518   Обновляет SrcNameSize операцией += с Padding
522 Объявляет — const UAbilitySystemComponent* LocalASC = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(FindLocalDebugActor());
523 Объявляет — const bool bConsiderLocalStatus = OwnerPC != nullptr && !OwnerPC->IsNetMode(ENetMode::NM_Standalone) && LocalASC && (LocalASC->ReplicationMode != EGameplayEffectReplicationMode::Full);
524 Объявляет — const TArray<FGameplayEffectDebug>& ServerEffects = DataPack.GameplayEffects;
525 Объявляет — TArray<FGameplayEffectDebug> LocalEffects = bConsiderLocalStatus ? CollectEffectsData(OwnerPC, LocalASC) : ServerEffects;
527 Объявляет — int NumEffectCounts[+ENetworkStatus::MAX] = { 0 };
529 Объявляет — auto GetKeyHash = [](const FGameplayEffectDebug& GameplayEffectDebug, TArray<FGameplayEffectDebug> SourceArray) -> uint32 { // If we're networked, this will be the same between the client and server (assuming it's been replicated) if (GameplayEffectDebug.ReplicationID != INDEX_NONE) return GameplayEffectDebug.ReplicationID; // If we're not networked/not yet replicated, rely on the index of the item in the array & name for good measure ptrdiff_t ArrayIdx = (&GameplayEffectDebug - SourceArray.GetData()); return HashCombineFast(GetTypeHash(GameplayEffectDebug.Effect), ArrayIdx); };
540 Объявляет — TMap<uint32, FGameplayEffectDebug> Effects;
541 Перебор — for (const FGameplayEffectDebug& ServerEffect : ServerEffects)
543   Записывает в Effects.Add(GetKeyHash(ServerEffect, ServerEffects)) значение ServerEffect
546 Перебор — for (const FGameplayEffectDebug& LocalEffect : LocalEffects)
548   Объявляет — FGameplayEffectDebug& Effect = Effects.FindOrAdd(GetKeyHash(LocalEffect, LocalEffects));
549   Если (!Effect.Effect.IsEmpty())
551     Записывает в Effect.NetworkStatus значение ENetworkStatus::Networked
553   Иначе
555     Записывает в Effect значение LocalEffect
556     Записывает в Effect.NetworkStatus значение ENetworkStatus::LocalOnly
559   Операция — ++NumEffectCounts[+Effect.NetworkStatus]
563 Записывает в NumEffectCounts[+ENetworkStatus::ServerOnly] значение Effects.Num() - NumEffectCounts[+ENetworkStatus::Networked] - NumEffectCounts[+ENetworkStatus::LocalOnly]
565 Вызывает CanvasContext.Printf(TEXT("Gameplay Effects [%d]:"), Effects.Num())
566 Обновляет CanvasContext.CursorX операцией += с 200.0f
567 Обновляет CanvasContext.CursorY операцией -= с CanvasContext.GetLineHeight()
568 Вызывает CanvasContext.Printf(TEXT("Legend:  %sBoth [%d]    %sServer [%d]    %sLocal [%d]    {red}!! Inhibited"), BothColor, NumEffectCounts[+ENetworkStatus::Networked], ServerColor, NumEffectCounts[+ENetworkStatus::ServerOnly], LocalColor, NumEffectCounts[+ENetworkStatus::LocalOnly])
573 Обновляет CanvasContext.CursorX операцией += с Padding
574 Перебор — for (const auto& Pair : Effects)
576   Объявляет — const FGameplayEffectDebug& ItemData = Pair.Value;
578   Объявляет — float CursorX = CanvasContext.CursorX;
579   Объявляет — float CursorY = CanvasContext.CursorY;
581   Объявляет — const FString EffectName = ColorNetworkString(ItemData.NetworkStatus, *ItemData.Effect.Left(LongestDebugObjectName.Len()));
582   Вызывает CanvasContext.PrintfAt(CursorX, CursorY, TEXT("%s%s"), ItemData.bInhibited ? TEXT("{red}!!") : TEXT(""), *EffectName)
583   Вызывает CanvasContext.PrintfAt(CursorX + ObjNameSize, CursorY, FColor::Silver, TEXT("source: {white}%.30s"), *ItemData.Context)
585   Объявляет — TStringBuilder<1024> Desc;
586   Вызывает Desc.Appendf(TEXT(" {grey}duration: {white}"), *ItemData.Context)
587   Если (ItemData.Duration > 0.0f)
589     Вызывает Desc.Appendf(TEXT("%.3f"), ItemData.Duration)
591   Иначе
593     Вызывает Desc.Appendf(TEXT("INF"))
596   Если (ItemData.Period > 0.0f)
598     Вызывает Desc.Appendf(TEXT(" {grey}period: {white}%.3f"), ItemData.Period)
601   Если (ItemData.Stacks > 1)
603     Вызывает Desc.Appendf(TEXT(" {grey}stacks: {white}%d"), ItemData.Stacks)
606   Если (ItemData.Level > 1.0f)
608     Вызывает Desc.Appendf(TEXT(" {grey}level: {white}%.2f"), ItemData.Level)
611   Вызывает CanvasContext.PrintAt(CursorX + ObjNameSize + SrcNameSize, CursorY, *Desc)
612   Вызывает CanvasContext.MoveToNewLine()
613   Обновляет CanvasContext.CursorX операцией += с Padding
617 Вызывает CanvasContext.MoveToNewLine()
```

<a id="sym-614530"></a>

## FGameplayDebuggerCategory_Abilities::DrawGameplayEffects::__anon78b3d9d60302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 530 · function

```
uint32 FGameplayDebuggerCategory_Abilities::DrawGameplayEffects::__anon78b3d9d60302(const FGameplayEffectDebug& GameplayEffectDebug, TArray<FGameplayEffectDebug> SourceArray)
```

Лямбда AST · строки 530–538

```
529 Захват лямбды — []
532 Если (GameplayEffectDebug.ReplicationID != INDEX_NONE)
533   Возвращает GameplayEffectDebug.ReplicationID
536 Объявляет — ptrdiff_t ArrayIdx = (&GameplayEffectDebug - SourceArray.GetData());
537 Возвращает HashCombineFast(GetTypeHash(GameplayEffectDebug.Effect), ArrayIdx)
```

<a id="sym-614531"></a>

## FGameplayDebuggerCategory_Abilities::DrawGameplayAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 620 · function

```
void FGameplayDebuggerCategory_Abilities::DrawGameplayAbilities(FGameplayDebuggerCanvasContext & CanvasContext,const APlayerController * OwnerPC) const
```

AST · строки 620–686

```
622 Объявляет — using namespace UE::AbilitySystem::Debug;
624 Объявляет — const float CanvasWidth = CanvasContext.Canvas->SizeX / CanvasContext.Canvas->GetDPIScale();
625 Вызывает Algo::Sort(DataPack.Abilities, [](const FRepData::FGameplayAbilityDebug& ItemOne, const FRepData::FGameplayAbilityDebug& ItemTwo) { return ItemOne.Ability < ItemTwo.Ability; })
627 Объявляет — int32 NumActive = 0;
628 Перебор — for (const FRepData::FGameplayAbilityDebug& ItemData : DataPack.Abilities)
630   Обновляет NumActive операцией += с ItemData.bIsActive
635 Объявляет — constexpr float Padding = 10.0f;
636 Объявляет — static float ObjNameSize = 0.0f, SourceNameSize = 0.0f, LevelNameSize = 0.0f;
637 Если (ObjNameSize <= 0.0f)
639   Объявляет — float TempSizeY = 0.0f;
642   Вызывает CanvasContext.MeasureString(*LongestDebugObjectName, ObjNameSize, TempSizeY)
643   Вызывает CanvasContext.MeasureString(TEXT("source: "), SourceNameSize, TempSizeY)
644   Вызывает CanvasContext.MeasureString(TEXT("level: 00"), LevelNameSize, TempSizeY)
645   Обновляет ObjNameSize операцией += с Padding
647 Объявляет — const float ColumnWidth = ObjNameSize * 2 + SourceNameSize + LevelNameSize;
648 Объявляет — const int NumColumns = FMath::Max(1, FMath::FloorToInt(CanvasWidth / ColumnWidth));
650 Вызывает CanvasContext.Print(TEXT("Gameplay Abilities:"))
651 Обновляет CanvasContext.CursorX операцией += с 200.0f
652 Обновляет CanvasContext.CursorY операцией -= с CanvasContext.GetLineHeight()
653 Вызывает CanvasContext.Printf(TEXT("Legend:  {yellow}Granted [%d]    {cyan}Active [%d]"), DataPack.Abilities.Num(), NumActive)
655 Обновляет CanvasContext.CursorX операцией += с Padding
656 Перебор — for (const FRepData::FGameplayAbilityDebug& ItemData : DataPack.Abilities)
658   Объявляет — float CursorX = CanvasContext.CursorX;
659   Объявляет — float CursorY = CanvasContext.CursorY;
662   Вызывает CanvasContext.PrintAt(CursorX + ObjNameSize * 0, CursorY, ItemData.bIsActive ? FColor::Cyan : FColor::Yellow, ItemData.Ability.Left(35))
663   Вызывает CanvasContext.PrintAt(CursorX + ObjNameSize * 1, CursorY, FString::Printf(TEXT("{grey}source: {white}%.35s"), *ItemData.Source))
664   Вызывает CanvasContext.PrintAt(CursorX + ObjNameSize * 2 + SourceNameSize, CursorY, FString::Printf(TEXT("{grey}level: {white}%02d"), ItemData.Level))
667   Записывает в CanvasContext.CursorX значение CursorX + (CanvasWidth / NumColumns)
668   Записывает в CanvasContext.CursorY значение CursorY
671   Если (CanvasContext.CursorX + ColumnWidth >= CanvasWidth)
673     Вызывает CanvasContext.MoveToNewLine()
674     Обновляет CanvasContext.CursorX операцией += с Padding
679 Если (CanvasContext.CursorX != CanvasContext.DefaultX)
681   Вызывает CanvasContext.MoveToNewLine()
685 Вызывает CanvasContext.MoveToNewLine()
```

<a id="sym-614532"></a>

## FGameplayDebuggerCategory_Abilities::DrawGameplayAbilities::__anon78b3d9d60402

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 625 · function

```
FGameplayDebuggerCategory_Abilities::DrawGameplayAbilities::__anon78b3d9d60402(const FRepData::FGameplayAbilityDebug& ItemOne, const FRepData::FGameplayAbilityDebug& ItemTwo)
```

Лямбда AST · строки 625–625

```
625 Захват лямбды — []
625 Возвращает ItemOne.Ability < ItemTwo.Ability
```

<a id="sym-614533"></a>

## FGameplayDebuggerCategory_Abilities::DrawGameplayAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 688 · function

```
void FGameplayDebuggerCategory_Abilities::DrawGameplayAttributes(FGameplayDebuggerCanvasContext & CanvasContext,const APlayerController * OwnerPC) const
```

AST · строки 688–873

```
690 Объявляет — using namespace UE::AbilitySystem::Debug;
692 Операция — struct FDebugAttributeData { FStringView AttributeName; float ServerBaseValue = 0.0f; float ServerCurrentValue = 0.0f; float LocalBaseValue = 0.0f; float LocalCurrentValue = 0.0f; ENetworkStatus NetworkStatus = ENetworkStatus::LocalOnly; }
704 Объявляет — const bool bConsiderNetworkStatus = OwnerPC != nullptr && !OwnerPC->IsNetMode(ENetMode::NM_Standalone);
705 Объявляет — const UAbilitySystemComponent* LocalASC = bConsiderNetworkStatus ? UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(FindLocalDebugActor()) : nullptr;
706 Объявляет — const TArray<FRepData::FGameplayAttributeDebug> LocalAttributes = LocalASC ? CollectAttributeData(OwnerPC, LocalASC) : TArray<FRepData::FGameplayAttributeDebug>{};
707 Объявляет — TArray<FRepData::FGameplayAttributeDebug> ServerAttributes = DataPack.Attributes;
709 Объявляет — int NumAttributeCounts[+ENetworkStatus::MAX] = { 0 };
712 Объявляет — TArray<FDebugAttributeData> AttributeDebugData;
713 Цикл — for (int32 Index = LocalAttributes.Num() - 1 ; Index >= 0 ; --Index)
715   Объявляет — const FRepData::FGameplayAttributeDebug& LocalAttribute = LocalAttributes[Index];
717   Объявляет — FDebugAttributeData& DebugDatum = AttributeDebugData.Add_GetRef( FDebugAttributeData{ .AttributeName = LocalAttribute.AttributeName, .LocalBaseValue = LocalAttribute.BaseValue, .LocalCurrentValue = LocalAttribute.CurrentValue, .NetworkStatus = ENetworkStatus::LocalOnly });
725   Объявляет — int32 ServerIndex = ServerAttributes.FindLastByPredicate([FindName = LocalAttribute.AttributeName](const FRepData::FGameplayAttributeDebug& Item) { return FindName == Item.AttributeName; });
726   Если (ServerIndex != INDEX_NONE)
728     Объявляет — const FRepData::FGameplayAttributeDebug& ServerAttribute = ServerAttributes[ServerIndex];
730     Записывает в DebugDatum.ServerBaseValue значение ServerAttribute.BaseValue
731     Записывает в DebugDatum.ServerCurrentValue значение ServerAttribute.CurrentValue
732     Записывает в DebugDatum.NetworkStatus значение (ServerAttribute.NetworkStatus == ENetworkStatus::Networked) ? ENetworkStatus::Networked : ENetworkStatus::Detached
735     Вызывает ServerAttributes.RemoveAtSwap(ServerIndex, EAllowShrinking::No)
737   Операция — ++NumAttributeCounts[+DebugDatum.NetworkStatus]
741 Перебор — for (const FRepData::FGameplayAttributeDebug& ServerAttribute : ServerAttributes)
743   Объявляет — FDebugAttributeData& DebugDatum = AttributeDebugData.AddDefaulted_GetRef();
744   Записывает в DebugDatum.AttributeName значение ServerAttribute.AttributeName
745   Записывает в DebugDatum.ServerBaseValue значение ServerAttribute.BaseValue
746   Записывает в DebugDatum.ServerCurrentValue значение ServerAttribute.CurrentValue
747   Записывает в DebugDatum.NetworkStatus значение ENetworkStatus::ServerOnly
748   Операция — ++NumAttributeCounts[+DebugDatum.NetworkStatus]
752 Объявляет — auto SortByAttributeName = [](const FDebugAttributeData& ItemOne, const FDebugAttributeData& ItemTwo) { return ItemOne.AttributeName < ItemTwo.AttributeName; };
753 Вызывает AttributeDebugData.Sort(SortByAttributeName)
756 Объявляет — static float MaxLineSize = 0.0f;
757 Если (MaxLineSize <= 0.0f)
759   Объявляет — float TempSizeY;
760   Объявляет — const FString MaxLineString = FString::Printf(TEXT("%.35s: 0.000 [0.000]"), *UE::AbilitySystem::Debug::LongestDebugObjectName);
761   Вызывает CanvasContext.MeasureString(MaxLineString, MaxLineSize, TempSizeY)
764 Объявляет — constexpr float Padding = 10.0f;
765 Объявляет — const float ColumnWidth = MaxLineSize + Padding;
766 Объявляет — const float CanvasWidth = CanvasContext.Canvas->SizeX;
767 Объявляет — const int NumColumns = FMath::Max(1, FMath::FloorToInt(CanvasWidth / ColumnWidth));
770 Объявляет — FString LegendText;
771 Объявляет — const bool bAllAttributesNetworked = (0 == (NumAttributeCounts[+ENetworkStatus::ServerOnly] + NumAttributeCounts[+ENetworkStatus::LocalOnly] + NumAttributeCounts[+ENetworkStatus::Detached]));
772 Если (!bConsiderNetworkStatus || bAllAttributesNetworked)
776 Иначе
776   Если (!bAllAttributesNetworked)
779     Записывает в LegendText значение FString::Printf(TEXT("Legend:  %sBoth [%d]    %sServer [%d]    %sLocal [%d]    %sNonReplicated [%d]"), BothColor, NumAttributeCounts[+ENetworkStatus::Networked], ServerColor, NumAttributeCounts[+ENetworkStatus::ServerOnly], LocalColor, NumAttributeCounts[+ENetworkStatus::LocalOnly], NonReplicatedColor, NumAttributeCounts[+ENetworkStatus::Detached])
785   Иначе
788     Записывает в LegendText значение FString::Printf(TEXT("Legend:  %sServer    %sLocal"), ServerColor, LocalColor)
790 Вызывает CanvasContext.Printf(TEXT("Attributes [%d]:"), AttributeDebugData.Num())
791 Обновляет CanvasContext.CursorX операцией += с 200.0f
792 Обновляет CanvasContext.CursorY операцией -= с CanvasContext.GetLineHeight()
793 Вызывает CanvasContext.Print(LegendText)
795 Обновляет CanvasContext.CursorX операцией += с Padding
796 Перебор — for (const FDebugAttributeData& AttributeData : AttributeDebugData)
798   Объявляет — const bool bServerValueMatch = (AttributeData.ServerBaseValue == AttributeData.ServerCurrentValue);
799   Объявляет — const bool bLocalValueMatch = (AttributeData.LocalBaseValue == AttributeData.LocalCurrentValue);
800   Объявляет — const bool bModified = !bServerValueMatch || !bLocalValueMatch;
801   Объявляет — const bool bNetworkValueMatch = (AttributeData.LocalBaseValue == AttributeData.ServerBaseValue) && (AttributeData.LocalCurrentValue == AttributeData.ServerCurrentValue);
804   Объявляет — TStringBuilder<64> AttributeValueStr;
805   Если (bNetworkValueMatch && bServerValueMatch && bLocalValueMatch)
808     Вызывает AttributeValueStr.Appendf(TEXT("{white}%.4g "), AttributeData.ServerBaseValue)
810   Иначе
812     Объявляет — const bool bDisplayServerValue = (AttributeData.NetworkStatus != ENetworkStatus::LocalOnly);
813     Объявляет — const bool bDisplayClientValue = (AttributeData.NetworkStatus != ENetworkStatus::ServerOnly) && !bNetworkValueMatch;
816     Если (bDisplayServerValue)
819       Объявляет — const TCHAR* ServerValueColor = bDisplayClientValue ? ServerColor : TEXT("{white}");
820       Если (bServerValueMatch)
822         Вызывает AttributeValueStr.Appendf(TEXT("%s%.4g "), ServerValueColor, AttributeData.ServerCurrentValue)
824       Иначе
826         Вызывает AttributeValueStr.Appendf(TEXT("%s%.4g [%.4g] "), ServerValueColor, AttributeData.ServerCurrentValue, AttributeData.ServerBaseValue)
831     Если (bDisplayClientValue)
833       Если (bLocalValueMatch)
835         Вызывает AttributeValueStr.Appendf(TEXT("%s%.4g "), LocalColor, AttributeData.LocalCurrentValue)
837       Иначе
839         Вызывает AttributeValueStr.Appendf(TEXT("%s%.4g [%.4g] "), LocalColor, AttributeData.LocalCurrentValue, AttributeData.LocalBaseValue)
845   Объявляет — const float CursorX = CanvasContext.CursorX;
846   Объявляет — const float CursorY = CanvasContext.CursorY;
848   Объявляет — const ENetworkStatus NetworkStatus = bConsiderNetworkStatus ? AttributeData.NetworkStatus : ENetworkStatus::Networked;
849   Объявляет — const FString ColoredAttributeName = ColorNetworkString(NetworkStatus, AttributeData.AttributeName.Left(LongestDebugObjectName.Len()));
850   Объявляет — const FString AttributeDebugText = FString::Printf(TEXT("%s%s: %.*s"), bModified ? TEXT("*") : TEXT(""), *ColoredAttributeName, AttributeValueStr.Len(), AttributeValueStr.GetData());
851   Вызывает CanvasContext.PrintAt(CursorX, CursorY, AttributeDebugText)
854   Записывает в CanvasContext.CursorX значение CursorX + (CanvasWidth / NumColumns)
855   Записывает в CanvasContext.CursorY значение CursorY
858   Если (CanvasContext.CursorX + ColumnWidth >= CanvasWidth)
860     Вызывает CanvasContext.MoveToNewLine()
861     Обновляет CanvasContext.CursorX операцией += с Padding
866 Если (CanvasContext.CursorX != CanvasContext.DefaultX)
868   Вызывает CanvasContext.MoveToNewLine()
872 Вызывает CanvasContext.MoveToNewLine()
```

<a id="sym-614534"></a>

## FGameplayDebuggerCategory_Abilities::DrawGameplayAttributes::__anon78b3d9d60502

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 725 · function

```
FGameplayDebuggerCategory_Abilities::DrawGameplayAttributes::__anon78b3d9d60502(const FRepData::FGameplayAttributeDebug& Item)
```

Лямбда AST · строки 725–725

```
725 Захват лямбды — [FindName = LocalAttribute.AttributeName]
725 Возвращает FindName == Item.AttributeName
```

<a id="sym-614535"></a>

## FGameplayDebuggerCategory_Abilities::DrawGameplayAttributes::__anon78b3d9d60602

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayDebuggerCategory_Abilities.cpp, строка 752 · function

```
FGameplayDebuggerCategory_Abilities::DrawGameplayAttributes::__anon78b3d9d60602(const FDebugAttributeData& ItemOne, const FDebugAttributeData& ItemTwo)
```

Лямбда AST · строки 752–752

```
752 Захват лямбды — []
752 Возвращает ItemOne.AttributeName < ItemTwo.AttributeName
```

<a id="sym-614536"></a>

## UE::GameplayEffect::HasActiveGameplayEffectFix

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 77 · function

```
bool UE::GameplayEffect::HasActiveGameplayEffectFix(EActiveGameplayEffectFix Flag)
```

AST · строки 77–77

```
77 Возвращает (ActiveGameplayEffectReplicationFix & static_cast<int32>(Flag)) != 0
```

<a id="sym-614537"></a>

## UE::GameplayEffect::HasActiveGameplayEffectOverflowBehavior

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 91 · function

```
bool UE::GameplayEffect::HasActiveGameplayEffectOverflowBehavior(EActiveGameplayEffectOverflowBehavior Flag)
```

AST · строки 91–91

```
91 Возвращает (ActiveGameplayEffectOverflowBehavior & static_cast<int32>(Flag)) != 0
```

<a id="sym-614538"></a>

## UE::GameplayEffect::EditorOnly::ShouldUpgradeVersion

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 140 · function

```
bool UE::GameplayEffect::EditorOnly::ShouldUpgradeVersion(EGameplayEffectVersion FromVersion,EGameplayEffectVersion ToVersion)
```

AST · строки 140–149

```
142 Объявляет — EGameplayEffectVersion MaxVersion = static_cast<EGameplayEffectVersion>(CVarGameplayEffectMaxVersion.GetValueOnAnyThread() & 0xff);
143 Если (MaxVersion < ToVersion)
145   Возвращает false
148 Возвращает FromVersion < ToVersion
```

<a id="sym-614539"></a>

## UE::GameplayEffect::EditorOnly::ConformGameplayEffectTransactionality

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 151 · function

```
void UE::GameplayEffect::EditorOnly::ConformGameplayEffectTransactionality(TArrayView<TObjectPtr<UGameplayEffectComponent>> Components)
```

AST · строки 151–164

```
157 Перебор — for (const TObjectPtr<UGameplayEffectComponent>& GEComponent : Components)
159   Если (GEComponent)
161     Вызывает GEComponent->SetFlags(RF_Transactional)
```

<a id="sym-614540"></a>

## FGameplayEffectVersion::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 170 · function

```
bool FGameplayEffectVersion::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 170–174

```
172 Операция — Slot << CurrentVersion
173 Возвращает true
```

<a id="sym-614541"></a>

## UGameplayEffect::UGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 182 · function

```
UGameplayEffect::UGameplayEffect(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 182–197

```
183 Инициализирует — : Super(ObjectInitializer)
185 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DurationPolicy = EGameplayEffectDurationType::Instant;
187 Записывает в bExecutePeriodicEffectOnApplication значение true
188 Записывает в PeriodicInhibitionPolicy значение EGameplayEffectPeriodInhibitionRemovedPolicy::NeverReset
189 Вызывает ChanceToApplyToTarget_DEPRECATED.SetValue(1.f)
190 Записывает в StackingType значение EGameplayEffectStackingType::None
191 Записывает в StackLimitCount значение 0
192 Записывает в StackDurationRefreshPolicy значение EGameplayEffectStackingDurationPolicy::RefreshOnSuccessfulApplication
193 Записывает в StackPeriodResetPolicy значение EGameplayEffectStackingPeriodPolicy::ResetOnSuccessfulApplication
194 Записывает в bRequireModifierSuccessToTriggerCues значение true
195 Записывает в bFactorInStackCount значение true
196 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-614542"></a>

## UGameplayEffect::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 200 · function

```
void UGameplayEffect::PostInitProperties()
```

AST · строки 200–260

```
202 Вызывает Super::PostInitProperties()
204 Ветка препроцессора — #if WITH_EDITORONLY_DATA
211   Если (const UPackage* Package = GetPackage())
213     Объявляет — const bool bAlreadyExists = (Package->GetLinker() != nullptr);
214     Если (!bAlreadyExists)
216       Объявляет — constexpr bool bForceGameThreadValue = true;
217       Вызывает SetVersion(static_cast<EGameplayEffectVersion>(UE::GameplayEffect::CVarGameplayEffectMaxVersion.GetValueOnAnyThread(bForceGameThreadValue)))
219     Иначе
221       Вызывает SetVersion(EGameplayEffectVersion::Monolithic)
227   Если (!IsInBlueprint())
229     Объявляет — TArray<UObject*> PossibleComponents;
230     Вызывает GetDefaultSubobjects(PossibleComponents)
231     Перебор — for (UObject* Obj : PossibleComponents)
233       Если (UGameplayEffectComponent* GEComponent = Cast<UGameplayEffectComponent>(Obj))
235         Если (!ensureMsgf(GEComponents.Contains(GEComponent), TEXT("%s: %s should be added to GEComponents during the constructor or in PostInitProperties"), *GetName(), *GEComponent->GetName()))
237           Вызывает GEComponents.Add(GEComponent)
244     Объявляет — FDataValidationContext DataValidationContext;
245     Вызывает IsDataValid(DataValidationContext)
248     Объявляет — TArray<FText> Warnings, Errors;
249     Вызывает DataValidationContext.SplitIssues(Warnings, Errors)
250     Перебор — for (const FText& WarningText : Warnings)
252       Вызывает UE_LOGF(LogGameplayEffects, Warning, "%ls: %ls", *GetName(), *WarningText.ToString())
254     Перебор — for (const FText& ErrorText : Errors)
256       Вызывает UE_LOGF(LogGameplayEffects, Error, "%ls: %ls", *GetName(), *ErrorText.ToString())
```

<a id="sym-614543"></a>

## UGameplayEffect::GetOwnedGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 262 · function

```
void UGameplayEffect::GetOwnedGameplayTags(FGameplayTagContainer & TagContainer) const
```

AST · строки 262–283

```
264 Если (UE::GameplayEffect::ReturnAssetTagsViaGetOwnedGameplayTags == 0)
266   Вызывает TagContainer.AppendTags(GetAssetTags())
268 Иначе
271   Если (UE::GameplayEffect::ReturnAssetTagsViaGetOwnedGameplayTags == 2)
274     Вызывает ensureMsgf(false, TEXT("%hs on %s: The implementation and method name did not match.  Use GetGrantedTags() to get the tags Granted to the Actor this GameplayEffect is applied to. Change ReturnAssetTagsViaGetOwnedGameplayTags to get the Asset Tags on the GE, or to modify the behavior of this ensure"), __func__, *GetName())
276   Иначе
276     Если (UE::GameplayEffect::ReturnAssetTagsViaGetOwnedGameplayTags == 3)
278       Вызывает ensureAlwaysMsgf(false, TEXT("%hs on %s: The implementation and method name did not match.  Use GetGrantedTags() to get the tags Granted to the Actor this GameplayEffect is applied to. Change ReturnAssetTagsViaGetOwnedGameplayTags to get the Asset Tags on the GE, or to modify the behavior of this ensure"), __func__, *GetName())
281   Вызывает TagContainer.AppendTags(GetGrantedTags())
```

<a id="sym-614544"></a>

## UGameplayEffect::HasMatchingGameplayTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 285 · function

```
bool UGameplayEffect::HasMatchingGameplayTag(FGameplayTag TagToCheck) const
```

AST · строки 285–289

```
287 Вызывает UE_LOGF(LogGameplayEffects, Warning, "%s on %ls: The implementation and method name did not match.  Use GetGrantedTags().HasTag() to check against the tags this GameplayEffect will Grant to the Actor.", __func__, *GetName())
288 Возвращает IGameplayTagAssetInterface::HasMatchingGameplayTag(TagToCheck)
```

<a id="sym-614545"></a>

## UGameplayEffect::HasAllMatchingGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 291 · function

```
bool UGameplayEffect::HasAllMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

AST · строки 291–295

```
293 Вызывает UE_LOGF(LogGameplayEffects, Warning, "%s on %ls: The implementation and method name did not match.  Use GetGrantedTags().HasAll() to check against the tags this GameplayEffect will Grant to the Actor.", __func__, *GetName())
294 Возвращает IGameplayTagAssetInterface::HasAllMatchingGameplayTags(TagContainer)
```

<a id="sym-614546"></a>

## UGameplayEffect::HasAnyMatchingGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 297 · function

```
bool UGameplayEffect::HasAnyMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

AST · строки 297–301

```
299 Вызывает UE_LOGF(LogGameplayEffects, Warning, "%s on %ls: The implementation and method name did not match.  Use GetGrantedTags().HasAny() to check against the tags this GameplayEffect will Grant to the Actor.", __func__, *GetName())
300 Возвращает IGameplayTagAssetInterface::HasAnyMatchingGameplayTags(TagContainer)
```

<a id="sym-614547"></a>

## UGameplayEffect::GetBlockedAbilityTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 303 · function

```
void UGameplayEffect::GetBlockedAbilityTags(FGameplayTagContainer & OutTagContainer) const
```

Передаёт управление OutTagContainer.AppendTags с аргументами CachedBlockedAbilityTags. Сам вызов записан как отдельная инструкция.

AST · строки 303–306

```
305 Вызывает OutTagContainer.AppendTags(CachedBlockedAbilityTags)
```

<a id="sym-614548"></a>

## UGameplayEffect::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 309 · function

```
EDataValidationResult UGameplayEffect::IsDataValid(FDataValidationContext & Context) const
```

AST с фрагментами · строки 309–372

```
311 Объявляет — EDataValidationResult ValidationResult = Super::IsDataValid(Context);
315 Объявляет — FString AssetPathName = GetPathName();
317 Если (DurationPolicy == EGameplayEffectDurationType::HasDuration)
319   Записывает в ValidationResult значение CombineDataValidationResults(ValidationResult, DurationMagnitude.IsDataValid(Context, AssetPathName + TEXT(".DurationMagnitude")))
320   Записывает в ValidationResult значение CombineDataValidationResults(ValidationResult, MaxDurationMagnitude.IsDataValid(Context, AssetPathName + TEXT(".MaxDurationMagnitude")))
323 Записывает в ValidationResult значение CombineDataValidationResults(ValidationResult, Period.IsDataValid(Context, AssetPathName + TEXT(".Period")))
325 Перебор — for (const FGameplayModifierInfo& CurModInfo : Modifiers)
327   Записывает в ValidationResult значение CombineDataValidationResults(ValidationResult, CurModInfo.ModifierMagnitude.IsDataValid(Context, AssetPathName + TEXT(".") + CurModInfo.Attribute.GetName()))
330 Перебор — for (const UGameplayEffectComponent* GEComponent : GEComponents)
332   Если (GEComponent)
334     Записывает в ValidationResult значение CombineDataValidationResults(ValidationResult, GEComponent->IsDataValid(Context))
336   Иначе
338     Вызывает Context.AddWarning(LOCTEXT("GEIsNull", "Null entry in GEComponents"))
342 Если (DurationPolicy == EGameplayEffectDurationType::HasDuration && GetStackingType() != EGameplayEffectStackingType::None && StackDurationRefreshPolicy == EGameplayEffectStackingDurationPolicy::ExtendDuration && StackExpirationPolicy != EGameplayEffectStackingExpirationPolicy::ClearEntireStack)
345   Вызывает Context.AddWarning(LOCTEXT("ExtendAndRefreshDurationBehaviour", "Stack Duration and Expiration Policy: When duration is extended on new stack but GE expiration does not clear the whole stack, duration will be refreshed using the total extended duration."))
348 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (DurationPolicy == EGameplayEffectDurationType::Instant && StackingType != EGameplayEffectStackingType::None)
351 Вызывает Context.AddWarning(LOCTEXT("InstantNonStackingBehaviour", "Instant GameplayEffect's will not Stack."))
353 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<FText> Warnings, Errors;
356 Вызывает Context.SplitIssues(Warnings, Errors)
358 Если (Errors.Num() > 0)
360   Записывает в EditorStatusText значение FText::FormatOrdered(LOCTEXT("ErrorsFmt", "Error: {0}"), FText::Join(FText::FromStringView(TEXT(", ")), Errors))
362 Иначе
362   Если (Warnings.Num() > 0)
364     Записывает в EditorStatusText значение FText::FormatOrdered(LOCTEXT("WarningsFmt", "Warning: {0}"), FText::Join(FText::FromStringView(TEXT(", ")), Warnings))
366   Иначе
368     Записывает в EditorStatusText значение LOCTEXT("AllOk", "All Ok")
371 Возвращает ValidationResult
```

<a id="sym-614549"></a>

## UGameplayEffect::PostLoad

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 375 · function

```
void UGameplayEffect::PostLoad()
```

AST · строки 375–389

```
377 Вызывает Super::PostLoad()
379 Вызывает OnGameplayEffectChanged()
381 Ветка препроцессора — #if WITH_EDITOR
382   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS HasRemoveGameplayEffectsQuery = !RemoveGameplayEffectQuery.IsEmpty();
384   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // We're done loading (and therefore upgrading), boost the version. SetVersion( static_cast<EGameplayEffectVersion>(UE::GameplayEffect::CVarGameplayEffectMaxVersion.GetValueOnGameThread()) );
```

<a id="sym-614550"></a>

## UGameplayEffect::OnGameplayEffectChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 391 · function

```
void UGameplayEffect::OnGameplayEffectChanged()
```

AST · строки 391–414

```
393 Если (HasAnyFlags(RF_NeedPostLoad))
395   Вызывает ensureMsgf(false, TEXT("%s: OnGameplayEffectChanged can only be called after the GameplayEffect is fully loaded"), *GetName())
396   Завершает вызов без значения
400 Вызывает CachedAssetTags.Reset()
401 Вызывает CachedGrantedTags.Reset()
402 Вызывает CachedBlockedAbilityTags.Reset()
405 Перебор — for (UGameplayEffectComponent* GEComponent : GEComponents)
407   Если (GEComponent)
410     Вызывает GEComponent->ConditionalPostLoad()
411     Вызывает GEComponent->OnGameplayEffectChanged()
```

<a id="sym-614551"></a>

## UGameplayEffect::PostCDOCompiledFixupSubobjects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 431 · function

```
void UGameplayEffect::PostCDOCompiledFixupSubobjects()
```

AST · строки 431–483

```
433 Объявляет — const UGameplayEffect* Archetype = Cast<UGameplayEffect>(GetArchetype());
434 Если (!Archetype)
436   Завершает вызов без значения
440 Вызывает GEComponents.Remove(nullptr)
442 Перебор — for (const UGameplayEffectComponent* ParentComponent : Archetype->GEComponents)
444   Если (!ParentComponent)
446     Переходит к следующей итерации — continue;
449   Объявляет — bool bFound = false;
450   Объявляет — const FName ParentComponentName = ParentComponent->GetFName();
451   Перебор — for (const UGameplayEffectComponent* ChildComponent : GEComponents)
455     Если (ChildComponent && ChildComponent->GetFName() == ParentComponentName)
457       Записывает в bFound значение true
458       Выходит из ближайшего цикла или switch — break;
463   Если (bFound)
465     Переходит к следующей итерации — continue;
469   Объявляет — UGameplayEffectComponent* ChildComponent = FindObjectFast<UGameplayEffectComponent>(this, *ParentComponentName.ToString());
470   Если (!ChildComponent)
473     Вызывает UE_LOGF(LogGameplayEffects, Verbose, "%ls is manually duplicating Archetype %ls because they were not inherited through automatic instancing", *GetFullNameSafe(this), *GetFullNameSafe(ParentComponent))
474     Записывает в ChildComponent значение DuplicateObject(ParentComponent, this, ParentComponentName)
476   Иначе
478     Вызывает UE_LOGF(LogGameplayEffects, Verbose, "%ls is re-adding inherited copy of Archetype %ls to components array", *GetFullNameSafe(this), *GetFullNameSafe(ParentComponent))
481   Вызывает GEComponents.Add(ChildComponent)
```

<a id="sym-614552"></a>

## UGameplayEffect::PostCDOCompiled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 485 · function

```
void UGameplayEffect::PostCDOCompiled(const FPostCDOCompiledContext & Context)
```

AST · строки 485–515

```
487 Вызывает Super::PostCDOCompiled(Context)
488 Вызывает UE_LOGF(LogGameplayEffects, VeryVerbose, "%ls: Running Upgrade code. Current Version = %d", *GetName(), int(GetVersion()))
491 Вызывает PostCDOCompiledFixupSubobjects()
494 Вызывает ConvertAbilitiesComponent()
495 Вызывает ConvertRemoveOtherComponent()
496 Вызывает ConvertAdditionalEffectsComponent()
497 Вызывает ConvertAssetTagsComponent()
498 Вызывает ConvertBlockByTagsComponent()
499 Вызывает ConvertChanceToApplyComponent()
500 Вызывает ConvertCustomCanApplyComponent()
501 Вызывает ConvertImmunityComponent()
502 Вызывает ConvertTagRequirementsComponent()
503 Вызывает ConvertTargetTagsComponent()
504 Вызывает ConvertUIComponent()
505 Ветка препроцессора — #if WITH_EDITOR
506   Объявляет — using namespace UE::GameplayEffect::EditorOnly;
507   Вызывает ConformGameplayEffectTransactionality(GEComponents)
510 Объявляет — const bool bAlreadyLoaded = !HasAnyFlags(RF_NeedPostLoad);
511 Если (bAlreadyLoaded)
513   Вызывает OnGameplayEffectChanged()
```

<a id="sym-614553"></a>

## UGameplayEffect::ConvertAbilitiesComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 520 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UGameplayEffect::ConvertAbilitiesComponent()
```

AST · строки 520–557

```
523 Объявляет — const UGameplayEffect* Archetype = CastChecked<UGameplayEffect>(GetArchetype());
526 Объявляет — const bool bChanged = !(GrantedAbilities == Archetype->GrantedAbilities);
527 Если (bChanged && UE::GameplayEffect::EditorOnly::ShouldUpgradeVersion(GetVersion(), EGameplayEffectVersion::AbilitiesComponent53))
529   Объявляет — UAbilitiesGameplayEffectComponent& AbilitiesComponent = FindOrAddComponent<UAbilitiesGameplayEffectComponent>();
532   Вызывает AbilitiesComponent.GrantAbilityConfigs.Empty()
533   Перебор — for (const FGameplayAbilitySpecDef& GASpecDef : GrantedAbilities)
535     Если (!GASpecDef.Ability.Get())
537       Переходит к следующей итерации — continue;
540     Объявляет — FGameplayAbilitySpecConfig GASpecConfig;
541     Записывает в GASpecConfig.Ability значение GASpecDef.Ability
542     Записывает в GASpecConfig.InputID значение GASpecDef.InputID
543     Записывает в GASpecConfig.LevelScalableFloat значение GASpecDef.LevelScalableFloat
544     Записывает в GASpecConfig.RemovalPolicy значение GASpecDef.RemovalPolicy
547     Вызывает AbilitiesComponent.AddGrantedAbilityConfig(GASpecConfig)
552   Перебор — for (FGameplayAbilitySpecDef& Entry : GrantedAbilities)
554     Записывает в Entry.Ability значение nullptr
```

<a id="sym-614554"></a>

## UGameplayEffect::ConvertCustomCanApplyComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 559 · function

```
void UGameplayEffect::ConvertCustomCanApplyComponent()
```

AST · строки 559–577

```
562 Объявляет — const UGameplayEffect* Archetype = CastChecked<UGameplayEffect>(GetArchetype());
564 Объявляет — const bool bChanged = !(ApplicationRequirements_DEPRECATED == Archetype->ApplicationRequirements_DEPRECATED);
565 Если (bChanged && UE::GameplayEffect::EditorOnly::ShouldUpgradeVersion(GetVersion(), EGameplayEffectVersion::Modular53))
567   Объявляет — UCustomCanApplyGameplayEffectComponent& ApplicationComponent = FindOrAddComponent<UCustomCanApplyGameplayEffectComponent>();
568   Записывает в ApplicationComponent.ApplicationRequirements значение ApplicationRequirements_DEPRECATED
572 Объявляет — const UCustomCanApplyGameplayEffectComponent* ApplicationComponent = FindComponent<UCustomCanApplyGameplayEffectComponent>();
573 Если (ApplicationComponent)
575   Записывает в ApplicationRequirements_DEPRECATED значение ApplicationComponent->ApplicationRequirements
```

<a id="sym-614555"></a>

## UGameplayEffect::ConvertChanceToApplyComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 579 · function

```
void UGameplayEffect::ConvertChanceToApplyComponent()
```

AST · строки 579–599

```
582 Объявляет — const UGameplayEffect* Archetype = CastChecked<UGameplayEffect>(GetArchetype());
584 Объявляет — bool bChanged = (ChanceToApplyToTarget_DEPRECATED != Archetype->ChanceToApplyToTarget_DEPRECATED);
585 Записывает в bChanged значение bChanged || !(ApplicationRequirements_DEPRECATED == Archetype->ApplicationRequirements_DEPRECATED)
587 Если (bChanged && UE::GameplayEffect::EditorOnly::ShouldUpgradeVersion(GetVersion(), EGameplayEffectVersion::Modular53))
589   Объявляет — UChanceToApplyGameplayEffectComponent& ChanceToApplyComponent = FindOrAddComponent<UChanceToApplyGameplayEffectComponent>();
590   Вызывает ChanceToApplyComponent.SetChanceToApplyToTarget(ChanceToApplyToTarget_DEPRECATED)
594 Объявляет — const UChanceToApplyGameplayEffectComponent* ChanceToApplyComponent = FindComponent<UChanceToApplyGameplayEffectComponent>();
595 Если (ChanceToApplyComponent)
597   Записывает в ChanceToApplyToTarget_DEPRECATED значение ChanceToApplyComponent->GetChanceToApplyToTarget()
```

<a id="sym-614556"></a>

## UGameplayEffect::ConvertAssetTagsComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 601 · function

```
void UGameplayEffect::ConvertAssetTagsComponent()
```

AST · строки 601–620

```
604 Объявляет — const UGameplayEffect* Archetype = Cast<UGameplayEffect>(GetArchetype());
606 Объявляет — bool bChanged = InheritableGameplayEffectTags.CombinedTags != Archetype->InheritableGameplayEffectTags.CombinedTags;
607 Если (bChanged && UE::GameplayEffect::EditorOnly::ShouldUpgradeVersion(GetVersion(), EGameplayEffectVersion::Modular53))
609   Объявляет — UAssetTagsGameplayEffectComponent& AssetTagsComponent = FindOrAddComponent<UAssetTagsGameplayEffectComponent>();
610   Вызывает AssetTagsComponent.SetAndApplyAssetTagChanges(InheritableGameplayEffectTags)
614 Объявляет — const UAssetTagsGameplayEffectComponent* AssetTagsComponent = FindComponent<UAssetTagsGameplayEffectComponent>();
615 Если (AssetTagsComponent)
617   Записывает в InheritableGameplayEffectTags значение AssetTagsComponent->GetConfiguredAssetTagChanges()
618   Вызывает InheritableGameplayEffectTags.UpdateInheritedTagProperties(&Archetype->InheritableGameplayEffectTags)
```

<a id="sym-614557"></a>

## UGameplayEffect::ConvertAdditionalEffectsComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 622 · function

```
void UGameplayEffect::ConvertAdditionalEffectsComponent()
```

AST · строки 622–660

```
625 Объявляет — const UGameplayEffect* Archetype = Cast<UGameplayEffect>(GetArchetype());
627 Объявляет — bool bConditionalChanged = (ConditionalGameplayEffects.Num() != Archetype->ConditionalGameplayEffects.Num());
628 Объявляет — bool bPrematureChanged = (PrematureExpirationEffectClasses != Archetype->PrematureExpirationEffectClasses);
629 Объявляет — bool bRoutineChanged = (RoutineExpirationEffectClasses != Archetype->RoutineExpirationEffectClasses);
631 Объявляет — bool bChanged = bConditionalChanged || bPrematureChanged || bRoutineChanged;
632 Если (bChanged && UE::GameplayEffect::EditorOnly::ShouldUpgradeVersion(GetVersion(), EGameplayEffectVersion::Modular53))
634   Объявляет — UAdditionalEffectsGameplayEffectComponent& ConditionalEffectsComponent = FindOrAddComponent<UAdditionalEffectsGameplayEffectComponent>();
636   Если (bConditionalChanged)
638     Записывает в ConditionalEffectsComponent.OnApplicationGameplayEffects значение ConditionalGameplayEffects
641   Если (bPrematureChanged)
643     Записывает в ConditionalEffectsComponent.OnCompletePrematurely значение PrematureExpirationEffectClasses
646   Если (bRoutineChanged)
648     Записывает в ConditionalEffectsComponent.OnCompleteNormal значение RoutineExpirationEffectClasses
653 Объявляет — const UAdditionalEffectsGameplayEffectComponent* ConditionalEffectsComponent = FindComponent<UAdditionalEffectsGameplayEffectComponent>();
654 Если (ConditionalEffectsComponent)
656   Записывает в ConditionalGameplayEffects значение ConditionalEffectsComponent->OnApplicationGameplayEffects
657   Записывает в PrematureExpirationEffectClasses значение ConditionalEffectsComponent->OnCompletePrematurely
658   Записывает в RoutineExpirationEffectClasses значение ConditionalEffectsComponent->OnCompleteNormal
```

<a id="sym-614558"></a>

## UGameplayEffect::ConvertBlockByTagsComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 662 · function

```
void UGameplayEffect::ConvertBlockByTagsComponent()
```

AST · строки 662–681

```
665 Объявляет — const UGameplayEffect* Archetype = Cast<UGameplayEffect>(GetArchetype());
667 Объявляет — bool bChanged = InheritableBlockedAbilityTagsContainer.CombinedTags != Archetype->InheritableBlockedAbilityTagsContainer.CombinedTags;
668 Если (bChanged && UE::GameplayEffect::EditorOnly::ShouldUpgradeVersion(GetVersion(), EGameplayEffectVersion::Modular53))
670   Объявляет — UBlockAbilityTagsGameplayEffectComponent& BlockByTagsComponent = FindOrAddComponent<UBlockAbilityTagsGameplayEffectComponent>();
671   Вызывает BlockByTagsComponent.SetAndApplyBlockedAbilityTagChanges(InheritableBlockedAbilityTagsContainer)
675 Объявляет — const UBlockAbilityTagsGameplayEffectComponent* BlockByTagsComponent = FindComponent<UBlockAbilityTagsGameplayEffectComponent>();
676 Если (BlockByTagsComponent)
678   Записывает в InheritableBlockedAbilityTagsContainer значение BlockByTagsComponent->GetConfiguredBlockedAbilityTagChanges()
679   Вызывает InheritableBlockedAbilityTagsContainer.UpdateInheritedTagProperties(&Archetype->InheritableBlockedAbilityTagsContainer)
```

<a id="sym-614559"></a>

## UGameplayEffect::ConvertTargetTagsComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 683 · function

```
void UGameplayEffect::ConvertTargetTagsComponent()
```

AST · строки 683–702

```
686 Объявляет — const UGameplayEffect* Archetype = Cast<UGameplayEffect>(GetArchetype());
688 Объявляет — bool bChanged = InheritableOwnedTagsContainer.CombinedTags != Archetype->InheritableOwnedTagsContainer.CombinedTags;
689 Если (bChanged && UE::GameplayEffect::EditorOnly::ShouldUpgradeVersion(GetVersion(), EGameplayEffectVersion::Modular53))
691   Объявляет — UTargetTagsGameplayEffectComponent& TargetTagsComponent = FindOrAddComponent<UTargetTagsGameplayEffectComponent>();
692   Вызывает TargetTagsComponent.SetAndApplyTargetTagChanges(InheritableOwnedTagsContainer)
696 Объявляет — const UTargetTagsGameplayEffectComponent* TargetTagsComponent = FindComponent<UTargetTagsGameplayEffectComponent>();
697 Если (TargetTagsComponent)
699   Записывает в InheritableOwnedTagsContainer значение TargetTagsComponent->GetConfiguredTargetTagChanges()
700   Вызывает InheritableOwnedTagsContainer.UpdateInheritedTagProperties(&Archetype->InheritableOwnedTagsContainer)
```

<a id="sym-614560"></a>

## UGameplayEffect::ConvertImmunityComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 704 · function

```
void UGameplayEffect::ConvertImmunityComponent()
```

AST · строки 704–770

```
707 Объявляет — const UGameplayEffect* Archetype = Cast<UGameplayEffect>(GetArchetype());
709 Объявляет — const bool bTagsChanged = GrantedApplicationImmunityTags != Archetype->GrantedApplicationImmunityTags;
710 Объявляет — const bool bQueryChanged (GrantedApplicationImmunityQuery != Archetype->GrantedApplicationImmunityQuery);
712 Объявляет — const bool bChanged = bTagsChanged || bQueryChanged;
713 Если (bChanged && UE::GameplayEffect::EditorOnly::ShouldUpgradeVersion(GetVersion(), EGameplayEffectVersion::Modular53))
715   Объявляет — UImmunityGameplayEffectComponent& ImmunityComponent = FindOrAddComponent<UImmunityGameplayEffectComponent>();
719   Цикл с условием — while (ImmunityComponent.ImmunityQueries.Num() < 2)
721     Вызывает ImmunityComponent.ImmunityQueries.AddDefaulted()
724   Если (bTagsChanged)
727     Объявляет — FGameplayEffectQuery TagQuery;
729     Объявляет — const bool bHasRequireTags = !GrantedApplicationImmunityTags.RequireTags.IsEmpty();
730     Объявляет — const bool bHasIgnoreTags = !GrantedApplicationImmunityTags.IgnoreTags.IsEmpty();
731     Если (bHasRequireTags || bHasIgnoreTags)
734       Объявляет — FGameplayTagQueryExpression RequiredTagsQueryExpression = FGameplayTagQueryExpression().AllTagsMatch().AddTags(GrantedApplicationImmunityTags.RequireTags);
735       Объявляет — FGameplayTagQueryExpression IgnoreTagsQueryExpression = FGameplayTagQueryExpression().NoTagsMatch().AddTags(GrantedApplicationImmunityTags.IgnoreTags);
737       Объявляет — FGameplayTagQueryExpression RootQueryExpression;
738       Если (bHasRequireTags && bHasIgnoreTags)
740         Записывает в RootQueryExpression значение FGameplayTagQueryExpression().AllExprMatch().AddExpr(RequiredTagsQueryExpression).AddExpr(IgnoreTagsQueryExpression)
742       Иначе
742         Если (bHasRequireTags)
744           Записывает в RootQueryExpression значение RequiredTagsQueryExpression
746         Иначе
748           Записывает в RootQueryExpression значение IgnoreTagsQueryExpression
752       Вызывает TagQuery.SourceTagQuery.Build(RootQueryExpression,TEXT("GrantedApplicationImmunityTags"))
754     Записывает в ImmunityComponent.ImmunityQueries[0] значение MoveTemp(TagQuery)
757   Если (bQueryChanged)
759     Записывает в ImmunityComponent.ImmunityQueries[1] значение GrantedApplicationImmunityQuery
765 Объявляет — const UImmunityGameplayEffectComponent* ImmunityComponent = FindComponent<UImmunityGameplayEffectComponent>();
766 Если (ImmunityComponent && !ImmunityComponent->ImmunityQueries.IsEmpty())
768   Записывает в GrantedApplicationImmunityQuery значение ImmunityComponent->ImmunityQueries.Last()
```

<a id="sym-614561"></a>

## UGameplayEffect::ConvertRemoveOtherComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 772 · function

```
void UGameplayEffect::ConvertRemoveOtherComponent()
```

AST · строки 772–811

```
775 Объявляет — const UGameplayEffect* Archetype = Cast<UGameplayEffect>(GetArchetype());
777 Объявляет — const bool bTagsChanged = RemoveGameplayEffectsWithTags != Archetype->RemoveGameplayEffectsWithTags;
778 Объявляет — const bool bQueryChanged = RemoveGameplayEffectQuery != Archetype->RemoveGameplayEffectQuery;
780 Объявляет — const bool bChanged = bTagsChanged || bQueryChanged;
781 Если (bChanged && UE::GameplayEffect::EditorOnly::ShouldUpgradeVersion(GetVersion(), EGameplayEffectVersion::Modular53))
783   Объявляет — URemoveOtherGameplayEffectComponent& RemoveOtherComponent = FindOrAddComponent<URemoveOtherGameplayEffectComponent>();
787   Цикл с условием — while (RemoveOtherComponent.RemoveGameplayEffectQueries.Num() < 2)
789     Вызывает RemoveOtherComponent.RemoveGameplayEffectQueries.AddDefaulted()
792   Если (bTagsChanged)
795     Записывает в RemoveOtherComponent.RemoveGameplayEffectQueries[0] значение FGameplayEffectQuery::MakeQuery_MatchAnyOwningTags(RemoveGameplayEffectsWithTags.CombinedTags)
798   Если (bQueryChanged)
800     Записывает в RemoveOtherComponent.RemoveGameplayEffectQueries[1] значение RemoveGameplayEffectQuery
806 Объявляет — const URemoveOtherGameplayEffectComponent* RemoveOtherComponent = FindComponent<URemoveOtherGameplayEffectComponent>();
807 Если (RemoveOtherComponent && !RemoveOtherComponent->RemoveGameplayEffectQueries.IsEmpty())
809   Записывает в RemoveGameplayEffectQuery значение RemoveOtherComponent->RemoveGameplayEffectQueries.Last()
```

<a id="sym-614562"></a>

## UGameplayEffect::ConvertTagRequirementsComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 813 · function

```
void UGameplayEffect::ConvertTagRequirementsComponent()
```

AST · строки 813–851

```
816 Объявляет — const UGameplayEffect* Archetype = Cast<UGameplayEffect>(GetArchetype());
818 Объявляет — bool bApplicationChanged = ApplicationTagRequirements != Archetype->ApplicationTagRequirements;
819 Объявляет — bool bRemovalChanged = RemovalTagRequirements != Archetype->RemovalTagRequirements;
820 Объявляет — bool bOngoingChanged = OngoingTagRequirements != Archetype->OngoingTagRequirements;
822 Объявляет — const bool bChanged = bApplicationChanged || bRemovalChanged || bOngoingChanged;
823 Если (bChanged && UE::GameplayEffect::EditorOnly::ShouldUpgradeVersion(GetVersion(), EGameplayEffectVersion::Modular53))
825   Объявляет — UTargetTagRequirementsGameplayEffectComponent& TagRequirementsComponent = FindOrAddComponent<UTargetTagRequirementsGameplayEffectComponent>();
827   Если (bApplicationChanged)
829     Записывает в TagRequirementsComponent.ApplicationTagRequirements значение ApplicationTagRequirements
832   Если (bRemovalChanged)
834     Записывает в TagRequirementsComponent.RemovalTagRequirements значение RemovalTagRequirements
837   Если (bOngoingChanged)
839     Записывает в TagRequirementsComponent.OngoingTagRequirements значение OngoingTagRequirements
844 Объявляет — const UTargetTagRequirementsGameplayEffectComponent* TagRequirementsComponent = FindComponent<UTargetTagRequirementsGameplayEffectComponent>();
845 Если (TagRequirementsComponent)
847   Записывает в ApplicationTagRequirements значение TagRequirementsComponent->ApplicationTagRequirements
848   Записывает в RemovalTagRequirements значение TagRequirementsComponent->RemovalTagRequirements
849   Записывает в OngoingTagRequirements значение TagRequirementsComponent->OngoingTagRequirements
```

<a id="sym-614563"></a>

## UGameplayEffect::ConvertUIComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 853 · function

```
void UGameplayEffect::ConvertUIComponent()
```

AST · строки 853–875

```
856 Объявляет — const UGameplayEffect* Archetype = Cast<UGameplayEffect>(GetArchetype());
858 Объявляет — const bool bChanged = (UIData != Archetype->UIData);
859 Если (bChanged && UE::GameplayEffect::EditorOnly::ShouldUpgradeVersion(GetVersion(), EGameplayEffectVersion::Modular53))
861   Объявляет — const UGameplayEffectUIData* UIComponent = FindComponent<UGameplayEffectUIData>();
862   Если (!UIComponent && UIData)
864     Вызывает GEComponents.Add(MoveTemp(UIData))
865     Записывает в UIData значение nullptr
871 Если (UIData)
873   Записывает в UIData значение nullptr
```

<a id="sym-614564"></a>

## UGameplayEffect::PreSave

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 877 · function

```
void UGameplayEffect::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 877–909

```
879 Вызывает Super::PreSave(SaveContext)
882 Если (SaveContext.IsCooking())
884   Завершает вызов без значения
890 Если (GetVersion() >= EGameplayEffectVersion::Modular53)
892   Записывает в InheritableGameplayEffectTags значение FInheritedTagContainer{}
893   Записывает в InheritableOwnedTagsContainer значение FInheritedTagContainer{}
894   Записывает в InheritableBlockedAbilityTagsContainer значение FInheritedTagContainer{}
895   Записывает в OngoingTagRequirements значение FGameplayTagRequirements{}
896   Записывает в ApplicationTagRequirements значение FGameplayTagRequirements{}
897   Записывает в RemovalTagRequirements значение FGameplayTagRequirements{}
898   Записывает в RemoveGameplayEffectsWithTags значение FInheritedTagContainer{}
899   Записывает в GrantedApplicationImmunityTags значение FGameplayTagRequirements{}
900   Записывает в GrantedApplicationImmunityQuery значение FGameplayEffectQuery{}
901   Записывает в RemoveGameplayEffectQuery значение FGameplayEffectQuery{}
902   Вызывает GrantedAbilities.Empty()
906   Объявляет — FPostCDOCompiledContext PostCDOCompiledContext;
907   Вызывает PostCDOCompiled(PostCDOCompiledContext)
```

<a id="sym-614565"></a>

## UGameplayEffect::GetVersion

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 914 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS EGameplayEffectVersion UGameplayEffect::GetVersion() const
```

AST · строки 914–917

```
916 Возвращает DataVersion.CurrentVersion
```

<a id="sym-614566"></a>

## UGameplayEffect::SetVersion

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 920 · function

```
void UGameplayEffect::SetVersion(EGameplayEffectVersion Version)
```

Выполняет присваивание DataVersion.CurrentVersion из Version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 920–923

```
922 Записывает в DataVersion.CurrentVersion значение Version
```

<a id="sym-614567"></a>

## UGameplayEffect::PostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 925 · function

```
void UGameplayEffect::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 925–933

```
927 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
928 Вызывает UAbilitySystemGlobals::Get().GameplayEffectPostEditChangeProperty(this, PropertyChangedEvent)
931 Объявляет — FDataValidationContext DataValidationContext;
932 Вызывает IsDataValid(DataValidationContext)
```

<a id="sym-614568"></a>

## UGameplayEffect::GetStackingType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 937 · function

```
EGameplayEffectStackingType UGameplayEffect::GetStackingType() const
```

AST с фрагментами · строки 937–947

```
939 Если (DurationPolicy == EGameplayEffectDurationType::Instant)
941   Возвращает EGameplayEffectStackingType::None
944 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return StackingType;
946 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-614569"></a>

## UGameplayEffect::SetStackingType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 950 · function

```
void UGameplayEffect::SetStackingType(EGameplayEffectStackingType InType)
```

AST с фрагментами · строки 950–955

```
952 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS StackingType = InType;
954 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-614570"></a>

## UGameplayEffect::CanApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 958 · function

```
bool UGameplayEffect::CanApply(const FActiveGameplayEffectsContainer & ActiveGEContainer,const FGameplayEffectSpec & GESpec) const
```

AST · строки 958–970

```
960 Перебор — for (const UGameplayEffectComponent* GEComponent : GEComponents)
962   Если (GEComponent && !GEComponent->CanGameplayEffectApply(ActiveGEContainer, GESpec))
964     Вызывает UE_VLOG_UELOG(ActiveGEContainer.Owner, LogGameplayEffects, Verbose, TEXT("%s could not apply. Blocked by %s"), *GetNameSafe(GESpec.Def), *GetNameSafe(GEComponent))
965     Возвращает false
969 Возвращает true
```

<a id="sym-614571"></a>

## UGameplayEffect::OnAddedToActiveContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 972 · function

```
bool UGameplayEffect::OnAddedToActiveContainer(FActiveGameplayEffectsContainer & ActiveGEContainer,FActiveGameplayEffect & ActiveGE) const
```

AST · строки 972–986

```
974 Объявляет — bool bShouldBeActive = true;
975 Перебор — for (const UGameplayEffectComponent* GEComponent : GEComponents)
977   Если (GEComponent)
979     Записывает в bShouldBeActive значение GEComponent->OnActiveGameplayEffectAdded(ActiveGEContainer, ActiveGE) && bShouldBeActive
983 Вызывает UE_VLOG_UELOG(ActiveGEContainer.Owner->GetOwnerActor(), LogGameplayEffects, Log, TEXT("Added: %s. Auth: %d. ReplicationID: %d. ShouldBeActive: %d"), *ActiveGE.GetDebugString(), ActiveGEContainer.IsNetAuthority(), ActiveGE.ReplicationID, bShouldBeActive)
985 Возвращает bShouldBeActive
```

<a id="sym-614572"></a>

## UGameplayEffect::OnExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 988 · function

```
void UGameplayEffect::OnExecuted(FActiveGameplayEffectsContainer & ActiveGEContainer,FGameplayEffectSpec & GESpec,FPredictionKey & PredictionKey) const
```

AST · строки 988–999

```
990 Перебор — for (const UGameplayEffectComponent* GEComponent : GEComponents)
992   Если (GEComponent)
994     Вызывает GEComponent->OnGameplayEffectExecuted(ActiveGEContainer, GESpec, PredictionKey)
998 Вызывает UE_VLOG_UELOG(ActiveGEContainer.Owner->GetOwnerActor(), LogGameplayEffects, Log, TEXT("Executed: %s"), *GetNameSafe(GESpec.Def))
```

<a id="sym-614573"></a>

## UGameplayEffect::OnApplied

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1001 · function

```
void UGameplayEffect::OnApplied(FActiveGameplayEffectsContainer & ActiveGEContainer,FGameplayEffectSpec & GESpec,FPredictionKey & PredictionKey) const
```

AST · строки 1001–1012

```
1003 Перебор — for (const UGameplayEffectComponent* GEComponent : GEComponents)
1005   Если (GEComponent)
1007     Вызывает GEComponent->OnGameplayEffectApplied(ActiveGEContainer, GESpec, PredictionKey)
1011 Вызывает UE_LOGF(LogGameplayEffects, Verbose, "Applied: %ls", *GetNameSafe(GESpec.Def))
```

<a id="sym-614574"></a>

## UGameplayEffect::GetStackLimitCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1014 · function

```
int32 UGameplayEffect::GetStackLimitCount() const
```

AST · строки 1014–1017

```
1016 Возвращает StackLimitCount
```

<a id="sym-614575"></a>

## UGameplayEffect::GetStackExpirationPolicy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1019 · function

```
EGameplayEffectStackingExpirationPolicy UGameplayEffect::GetStackExpirationPolicy() const
```

AST · строки 1019–1022

```
1021 Возвращает StackExpirationPolicy
```

<a id="sym-614576"></a>

## UGameplayEffect::FindComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1024 · function

```
const UGameplayEffectComponent * UGameplayEffect::FindComponent(TSubclassOf<UGameplayEffectComponent> ClassToFind) const
```

AST · строки 1024–1035

```
1026 Перебор — for (const TObjectPtr<UGameplayEffectComponent>& GEComponent : GEComponents)
1028   Если (GEComponent && GEComponent->IsA(ClassToFind))
1030     Возвращает GEComponent
1034 Возвращает nullptr
```

<a id="sym-614577"></a>

## FAttributeBasedFloat::CalculateMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1043 · function

```
float FAttributeBasedFloat::CalculateMagnitude(const FGameplayEffectSpec & InRelevantSpec) const
```

AST · строки 1043–1093

```
1045 Объявляет — const FGameplayEffectAttributeCaptureSpec* CaptureSpec = InRelevantSpec.CapturedRelevantAttributes.FindCaptureSpecByDefinition(BackingAttribute, true);
1046 Вызывает checkf(CaptureSpec, TEXT("Attempted to calculate an attribute-based float from spec: %s that did not have the required captured attribute: %s"), *InRelevantSpec.ToSimpleString(), *BackingAttribute.ToSimpleString())
1049 Объявляет — float AttribValue = 0.f;
1052 Если (AttributeCalculationType == EAttributeBasedFloatCalculationType::AttributeBaseValue)
1054   Вызывает CaptureSpec->AttemptCalculateAttributeBaseValue(AttribValue)
1057 Иначе
1059   Объявляет — FAggregatorEvaluateParameters EvaluationParameters;
1060   Записывает в EvaluationParameters.SourceTags значение InRelevantSpec.CapturedSourceTags.GetAggregatedTags()
1061   Записывает в EvaluationParameters.TargetTags значение InRelevantSpec.CapturedTargetTags.GetAggregatedTags()
1062   Записывает в EvaluationParameters.AppliedSourceTagFilter значение SourceTagFilter
1063   Записывает в EvaluationParameters.AppliedTargetTagFilter значение TargetTagFilter
1065   Если (AttributeCalculationType == EAttributeBasedFloatCalculationType::AttributeMagnitude)
1067     Вызывает CaptureSpec->AttemptCalculateAttributeMagnitude(EvaluationParameters, AttribValue)
1069   Иначе
1069     Если (AttributeCalculationType == EAttributeBasedFloatCalculationType::AttributeBonusMagnitude)
1071       Вызывает CaptureSpec->AttemptCalculateAttributeBonusMagnitude(EvaluationParameters, AttribValue)
1073     Иначе
1073       Если (AttributeCalculationType == EAttributeBasedFloatCalculationType::AttributeMagnitudeEvaluatedUpToChannel)
1075         Объявляет — const bool bRequestingValidChannel = UAbilitySystemGlobals::Get().IsGameplayModEvaluationChannelValid(FinalChannel);
1076         Вызывает ensure(bRequestingValidChannel)
1077         Объявляет — const EGameplayModEvaluationChannel ChannelToUse = bRequestingValidChannel ? FinalChannel : EGameplayModEvaluationChannel::Channel0;
1079         Вызывает CaptureSpec->AttemptCalculateAttributeMagnitudeUpToChannel(EvaluationParameters, ChannelToUse, AttribValue)
1084 Объявляет — static const FString CalculateMagnitudeContext(TEXT("FAttributeBasedFloat::CalculateMagnitude"));
1085 Если (AttributeCurve.IsValid(CalculateMagnitudeContext))
1087   Вызывает AttributeCurve.Eval(AttribValue, &AttribValue, CalculateMagnitudeContext)
1090 Объявляет — const float SpecLvl = InRelevantSpec.GetLevel();
1091 Объявляет — FString ContextString = FString::Printf(TEXT("FAttributeBasedFloat::CalculateMagnitude from spec %s"), *InRelevantSpec.ToSimpleString());
1092 Возвращает ((Coefficient.GetValueAtLevel(SpecLvl, &ContextString) * (AttribValue + PreMultiplyAdditiveValue.GetValueAtLevel(SpecLvl, &ContextString))) + PostMultiplyAdditiveValue.GetValueAtLevel(SpecLvl, &ContextString))
```

<a id="sym-614578"></a>

## FAttributeBasedFloat::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1095 · function

```
bool FAttributeBasedFloat::operator ==(const FAttributeBasedFloat & Other) const
```

AST · строки 1095–1119

```
1097 Если (Coefficient != Other.Coefficient || PreMultiplyAdditiveValue != Other.PreMultiplyAdditiveValue || PostMultiplyAdditiveValue != Other.PostMultiplyAdditiveValue || BackingAttribute != Other.BackingAttribute || AttributeCurve != Other.AttributeCurve || AttributeCalculationType != Other.AttributeCalculationType || FinalChannel != Other.FinalChannel)
1105   Возвращает false
1107 Если (SourceTagFilter.Num() != Other.SourceTagFilter.Num() || !SourceTagFilter.HasAllExact(Other.SourceTagFilter))
1110   Возвращает false
1112 Если (TargetTagFilter.Num() != Other.TargetTagFilter.Num() || !TargetTagFilter.HasAllExact(Other.TargetTagFilter))
1115   Возвращает false
1118 Возвращает true
```

<a id="sym-614579"></a>

## FAttributeBasedFloat::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1121 · function

```
bool FAttributeBasedFloat::operator !=(const FAttributeBasedFloat & Other) const
```

AST · строки 1121–1124

```
1123 Возвращает !(*this == Other)
```

<a id="sym-614580"></a>

## FAttributeBasedFloat::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1127 · function

```
EDataValidationResult FAttributeBasedFloat::IsDataValid(FDataValidationContext & Context,const FString & PathName) const
```

AST · строки 1127–1134

```
1129 Объявляет — EDataValidationResult Result = Coefficient.IsDataValid(Context, FString::Printf(TEXT("%s.%s"), *PathName, TEXT("Coefficient")));
1130 Записывает в Result значение CombineDataValidationResults(Result, PreMultiplyAdditiveValue.IsDataValid(Context, FString::Printf(TEXT("%s.%s"), *PathName, TEXT("PreMultiplyAdditiveValue"))))
1131 Записывает в Result значение CombineDataValidationResults(Result, PostMultiplyAdditiveValue.IsDataValid(Context, FString::Printf(TEXT("%s.%s"), *PathName, TEXT("PostMultiplyAdditiveValue"))))
1133 Возвращает Result
```

<a id="sym-614581"></a>

## FCustomCalculationBasedFloat::CalculateMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1143 · function

```
float FCustomCalculationBasedFloat::CalculateMagnitude(const FGameplayEffectSpec & InRelevantSpec) const
```

AST · строки 1143–1160

```
1145 Объявляет — const UGameplayModMagnitudeCalculation* CalcCDO = CalculationClassMagnitude->GetDefaultObject<UGameplayModMagnitudeCalculation>();
1146 Вызывает check(CalcCDO)
1148 Объявляет — float CustomBaseValue = CalcCDO->CalculateBaseMagnitude(InRelevantSpec);
1150 Объявляет — const float SpecLvl = InRelevantSpec.GetLevel();
1151 Объявляет — FString ContextString = FString::Printf(TEXT("FCustomCalculationBasedFloat::CalculateMagnitude from effect %s"), *CalcCDO->GetName());
1153 Объявляет — float FinalValue = ((Coefficient.GetValueAtLevel(SpecLvl, &ContextString) * (CustomBaseValue + PreMultiplyAdditiveValue.GetValueAtLevel(SpecLvl, &ContextString))) + PostMultiplyAdditiveValue.GetValueAtLevel(SpecLvl, &ContextString));
1154 Если (FinalLookupCurve.IsValid(ContextString))
1156   Записывает в FinalValue значение FinalLookupCurve.Eval(FinalValue, ContextString)
1159 Возвращает FinalValue
```

<a id="sym-614582"></a>

## FCustomCalculationBasedFloat::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1163 · function

```
bool FCustomCalculationBasedFloat::operator ==(const FCustomCalculationBasedFloat & Other) const
```

AST · строки 1163–1178

```
1165 Если (CalculationClassMagnitude != Other.CalculationClassMagnitude)
1167   Возвращает false
1169 Если (Coefficient != Other.Coefficient || PreMultiplyAdditiveValue != Other.PreMultiplyAdditiveValue || PostMultiplyAdditiveValue != Other.PostMultiplyAdditiveValue || FinalLookupCurve != Other.FinalLookupCurve)
1174   Возвращает false
1177 Возвращает true
```

<a id="sym-614583"></a>

## FCustomCalculationBasedFloat::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1180 · function

```
bool FCustomCalculationBasedFloat::operator !=(const FCustomCalculationBasedFloat & Other) const
```

AST · строки 1180–1183

```
1182 Возвращает !(*this == Other)
```

<a id="sym-614584"></a>

## FCustomCalculationBasedFloat::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1186 · function

```
EDataValidationResult FCustomCalculationBasedFloat::IsDataValid(FDataValidationContext & Context,const FString & PathName) const
```

AST · строки 1186–1193

```
1188 Объявляет — EDataValidationResult Result = Coefficient.IsDataValid(Context, FString::Printf(TEXT("%s.%s"), *PathName, TEXT("Coefficient")));
1189 Записывает в Result значение CombineDataValidationResults(Result, PreMultiplyAdditiveValue.IsDataValid(Context, FString::Printf(TEXT("%s.%s"), *PathName, TEXT("PreMultiplyAdditiveValue"))))
1190 Записывает в Result значение CombineDataValidationResults(Result, PostMultiplyAdditiveValue.IsDataValid(Context, FString::Printf(TEXT("%s.%s"), *PathName, TEXT("PostMultiplyAdditiveValue"))))
1192 Возвращает Result
```

<a id="sym-614585"></a>

## FGameplayEffectModifierMagnitude::CanCalculateMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1202 · function

```
bool FGameplayEffectModifierMagnitude::CanCalculateMagnitude(const FGameplayEffectSpec & InRelevantSpec) const
```

AST · строки 1202–1211

```
1205 Объявляет — TArray<FGameplayEffectAttributeCaptureDefinition> ReqCaptureDefs;
1206 Вызывает ReqCaptureDefs.Reset()
1208 Вызывает GetAttributeCaptureDefinitions(ReqCaptureDefs)
1210 Возвращает InRelevantSpec.HasValidCapturedAttributes(ReqCaptureDefs)
```

<a id="sym-614586"></a>

## FGameplayEffectModifierMagnitude::AttemptCalculateMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1213 · function

```
bool FGameplayEffectModifierMagnitude::AttemptCalculateMagnitude(const FGameplayEffectSpec & InRelevantSpec,OUT float & OutCalculatedMagnitude,bool WarnIfSetByCallerFail,float DefaultSetbyCaller) const
```

AST с фрагментами · строки 1213–1269

```
1215 Объявляет — const bool bCanCalc = CanCalculateMagnitude(InRelevantSpec);
1216 Если (bCanCalc)
1218   Объявляет — FString ContextString = FString::Printf(TEXT("FGameplayEffectModifierMagnitude::AttemptCalculateMagnitude from effect %s"), *InRelevantSpec.ToSimpleString());
1220   Выбор ветви — switch (MagnitudeCalculationType)
1222     Ветка EGameplayEffectMagnitudeCalculation::ScalableFloat
1224       Записывает в OutCalculatedMagnitude значение ScalableFloatMagnitude.GetValueAtLevel(InRelevantSpec.GetLevel(), &ContextString)
1226       Выходит из ближайшего цикла или switch — break;
1228     Ветка EGameplayEffectMagnitudeCalculation::AttributeBased
1230       Записывает в OutCalculatedMagnitude значение AttributeBasedMagnitude.CalculateMagnitude(InRelevantSpec)
1232       Выходит из ближайшего цикла или switch — break;
1234     Ветка EGameplayEffectMagnitudeCalculation::CustomCalculationClass
1236       Записывает в OutCalculatedMagnitude значение CustomMagnitude.CalculateMagnitude(InRelevantSpec)
1238       Выходит из ближайшего цикла или switch — break;
1240     Ветка EGameplayEffectMagnitudeCalculation::SetByCaller
1242       Если (SetByCallerMagnitude.DataTag.IsValid())
1244         Записывает в OutCalculatedMagnitude значение InRelevantSpec.GetSetByCallerMagnitude(SetByCallerMagnitude.DataTag, WarnIfSetByCallerFail, DefaultSetbyCaller)
1246       Иначе
1248         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OutCalculatedMagnitude = InRelevantSpec.GetSetByCallerMagnitude(SetByCallerMagnitude.DataName, WarnIfSetByCallerFail, DefaultSetbyCaller);
1252         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1255       Выходит из ближайшего цикла или switch — break;
1257     Ветка default
1258       Вызывает UE_LOGF(LogGameplayEffects, Error, "Unknown MagnitudeCalculationType %d in AttemptCalculateMagnitude", (int32)MagnitudeCalculationType)
1259       Записывает в OutCalculatedMagnitude значение 0.f
1260       Выходит из ближайшего цикла или switch — break;
1263 Иначе
1265   Записывает в OutCalculatedMagnitude значение 0.f
1268 Возвращает bCanCalc
```

<a id="sym-614587"></a>

## FGameplayEffectModifierMagnitude::AttemptRecalculateMagnitudeFromDependentAggregatorChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1271 · function

```
bool FGameplayEffectModifierMagnitude::AttemptRecalculateMagnitudeFromDependentAggregatorChange(const FGameplayEffectSpec & InRelevantSpec,OUT float & OutCalculatedMagnitude,const FAggregator * ChangedAggregator) const
```

AST · строки 1271–1292

```
1273 Объявляет — TArray<FGameplayEffectAttributeCaptureDefinition > ReqCaptureDefs;
1274 Вызывает ReqCaptureDefs.Reset()
1276 Вызывает GetAttributeCaptureDefinitions(ReqCaptureDefs)
1279 Перебор — for (const FGameplayEffectAttributeCaptureDefinition& CaptureDef : ReqCaptureDefs)
1281   Если (CaptureDef.bSnapshot == false)
1283     Объявляет — const FGameplayEffectAttributeCaptureSpec* CapturedSpec = InRelevantSpec.CapturedRelevantAttributes.FindCaptureSpecByDefinition(CaptureDef, true);
1284     Если (CapturedSpec && CapturedSpec->ShouldRefreshLinkedAggregator(ChangedAggregator))
1286       Возвращает AttemptCalculateMagnitude(InRelevantSpec, OutCalculatedMagnitude)
1291 Возвращает false
```

<a id="sym-614588"></a>

## FGameplayEffectModifierMagnitude::GetAttributeCaptureDefinitions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1294 · function

```
void FGameplayEffectModifierMagnitude::GetAttributeCaptureDefinitions(OUT TArray<FGameplayEffectAttributeCaptureDefinition> & OutCaptureDefs) const
```

AST · строки 1294–1318

```
1296 Вызывает OutCaptureDefs.Empty()
1298 Выбор ветви — switch (MagnitudeCalculationType)
1300   Ветка EGameplayEffectMagnitudeCalculation::AttributeBased
1302     Вызывает OutCaptureDefs.Add(AttributeBasedMagnitude.BackingAttribute)
1304     Выходит из ближайшего цикла или switch — break;
1306   Ветка EGameplayEffectMagnitudeCalculation::CustomCalculationClass
1308     Если (CustomMagnitude.CalculationClassMagnitude)
1310       Объявляет — const UGameplayModMagnitudeCalculation* CalcCDO = CustomMagnitude.CalculationClassMagnitude->GetDefaultObject<UGameplayModMagnitudeCalculation>();
1311       Вызывает check(CalcCDO)
1313       Вызывает OutCaptureDefs.Append(CalcCDO->GetAttributeCaptureDefinitions())
1316     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-614589"></a>

## FGameplayEffectModifierMagnitude::GetStaticMagnitudeIfPossible

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1320 · function

```
bool FGameplayEffectModifierMagnitude::GetStaticMagnitudeIfPossible(float InLevel,float & OutMagnitude,const FString * ContextString) const
```

AST · строки 1320–1329

```
1322 Если (MagnitudeCalculationType == EGameplayEffectMagnitudeCalculation::ScalableFloat)
1324   Записывает в OutMagnitude значение ScalableFloatMagnitude.GetValueAtLevel(InLevel, ContextString)
1325   Возвращает true
1328 Возвращает false
```

<a id="sym-614590"></a>

## FGameplayEffectModifierMagnitude::GetSetByCallerDataNameIfPossible

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1331 · function

```
bool FGameplayEffectModifierMagnitude::GetSetByCallerDataNameIfPossible(FName & OutDataName) const
```

AST · строки 1331–1340

```
1333 Если (MagnitudeCalculationType == EGameplayEffectMagnitudeCalculation::SetByCaller)
1335   Записывает в OutDataName значение SetByCallerMagnitude.DataName
1336   Возвращает true
1339 Возвращает false
```

<a id="sym-614591"></a>

## FGameplayEffectModifierMagnitude::GetCustomMagnitudeCalculationClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1342 · function

```
TSubclassOf<UGameplayModMagnitudeCalculation> FGameplayEffectModifierMagnitude::GetCustomMagnitudeCalculationClass() const
```

AST · строки 1342–1352

```
1344 Объявляет — TSubclassOf<UGameplayModMagnitudeCalculation> CustomCalcClass = nullptr;
1346 Если (MagnitudeCalculationType == EGameplayEffectMagnitudeCalculation::CustomCalculationClass)
1348   Записывает в CustomCalcClass значение CustomMagnitude.CalculationClassMagnitude
1351 Возвращает CustomCalcClass
```

<a id="sym-614592"></a>

## FGameplayEffectModifierMagnitude::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1354 · function

```
bool FGameplayEffectModifierMagnitude::Serialize(FArchive & Ar)
```

AST · строки 1354–1382

```
1357 Если (Ar.IsSaving() && Ar.IsPersistent() && !Ar.IsTransacting())
1359   Если (MagnitudeCalculationType != EGameplayEffectMagnitudeCalculation::ScalableFloat)
1361     Записывает в ScalableFloatMagnitude значение FScalableFloat()
1364   Если (MagnitudeCalculationType != EGameplayEffectMagnitudeCalculation::AttributeBased)
1366     Записывает в AttributeBasedMagnitude значение FAttributeBasedFloat()
1369   Если (MagnitudeCalculationType != EGameplayEffectMagnitudeCalculation::CustomCalculationClass)
1371     Записывает в CustomMagnitude значение FCustomCalculationBasedFloat()
1374   Если (MagnitudeCalculationType != EGameplayEffectMagnitudeCalculation::SetByCaller)
1376     Записывает в SetByCallerMagnitude значение FSetByCallerFloat()
1381 Возвращает false
```

<a id="sym-614593"></a>

## FGameplayEffectModifierMagnitude::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1384 · function

```
bool FGameplayEffectModifierMagnitude::operator ==(const FGameplayEffectModifierMagnitude & Other) const
```

AST · строки 1384–1420

```
1386 Если (MagnitudeCalculationType != Other.MagnitudeCalculationType)
1388   Возвращает false
1391 Выбор ветви — switch (MagnitudeCalculationType)
1393   Ветка EGameplayEffectMagnitudeCalculation::ScalableFloat
1394     Если (ScalableFloatMagnitude != Other.ScalableFloatMagnitude)
1396       Возвращает false
1398     Выходит из ближайшего цикла или switch — break;
1399   Ветка EGameplayEffectMagnitudeCalculation::AttributeBased
1400     Если (AttributeBasedMagnitude != Other.AttributeBasedMagnitude)
1402       Возвращает false
1404     Выходит из ближайшего цикла или switch — break;
1405   Ветка EGameplayEffectMagnitudeCalculation::CustomCalculationClass
1406     Если (CustomMagnitude != Other.CustomMagnitude)
1408       Возвращает false
1410     Выходит из ближайшего цикла или switch — break;
1411   Ветка EGameplayEffectMagnitudeCalculation::SetByCaller
1412     Если (SetByCallerMagnitude.DataName != Other.SetByCallerMagnitude.DataName)
1414       Возвращает false
1416     Выходит из ближайшего цикла или switch — break;
1419 Возвращает true
```

<a id="sym-614594"></a>

## FGameplayEffectModifierMagnitude::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1422 · function

```
bool FGameplayEffectModifierMagnitude::operator !=(const FGameplayEffectModifierMagnitude & Other) const
```

AST · строки 1422–1425

```
1424 Возвращает !(*this == Other)
```

<a id="sym-614595"></a>

## FGameplayEffectModifierMagnitude::GetValueForEditorDisplay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1428 · function

```
FText FGameplayEffectModifierMagnitude::GetValueForEditorDisplay() const
```

AST · строки 1428–1446

```
1430 Выбор ветви — switch (MagnitudeCalculationType)
1432   Ветка EGameplayEffectMagnitudeCalculation::ScalableFloat
1433     Возвращает FText::Format(NSLOCTEXT("GameplayEffect", "ScalableFloatModifierMagnitude", "{0} s"), FText::AsNumber(ScalableFloatMagnitude.Value))
1435   Ветка EGameplayEffectMagnitudeCalculation::AttributeBased
1436     Возвращает NSLOCTEXT("GameplayEffect", "AttributeBasedModifierMagnitude", "Attribute Based")
1438   Ветка EGameplayEffectMagnitudeCalculation::CustomCalculationClass
1439     Возвращает NSLOCTEXT("GameplayEffect", "CustomCalculationClassModifierMagnitude", "Custom Calculation")
1441   Ветка EGameplayEffectMagnitudeCalculation::SetByCaller
1442     Возвращает NSLOCTEXT("GameplayEffect", "SetByCallerModifierMagnitude", "Set by Caller")
1445 Возвращает NSLOCTEXT("GameplayEffect", "UnknownModifierMagnitude", "Unknown")
```

<a id="sym-614596"></a>

## FGameplayEffectModifierMagnitude::ReportErrors

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1448 · function

```
void FGameplayEffectModifierMagnitude::ReportErrors(const FString & PathName) const
```

AST · строки 1448–1451

```
1449 Пустое тело функции.
```

<a id="sym-614597"></a>

## FGameplayEffectModifierMagnitude::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1453 · function

```
EDataValidationResult FGameplayEffectModifierMagnitude::IsDataValid(FDataValidationContext & Context,const FString & PathName) const
```

AST · строки 1453–1469

```
1455 Если (MagnitudeCalculationType == EGameplayEffectMagnitudeCalculation::ScalableFloat)
1457   Возвращает ScalableFloatMagnitude.IsDataValid(Context, FString::Printf(TEXT("%s.%s"), *PathName, TEXT("ScalableFloatMagnitude")))
1459 Иначе
1459   Если (MagnitudeCalculationType == EGameplayEffectMagnitudeCalculation::AttributeBased)
1461     Возвращает AttributeBasedMagnitude.IsDataValid(Context, FString::Printf(TEXT("%s.%s"), *PathName, TEXT("AttributeBasedMagnitude")))
1463   Иначе
1463     Если (MagnitudeCalculationType == EGameplayEffectMagnitudeCalculation::CustomCalculationClass)
1465       Возвращает CustomMagnitude.IsDataValid(Context, FString::Printf(TEXT("%s.%s"), *PathName, TEXT("CustomMagnitude")))
1468 Возвращает EDataValidationResult::Valid
```

<a id="sym-614598"></a>

## FGameplayEffectExecutionDefinition::GetAttributeCaptureDefinitions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1479 · function

```
void FGameplayEffectExecutionDefinition::GetAttributeCaptureDefinitions(OUT TArray<FGameplayEffectAttributeCaptureDefinition> & OutCaptureDefs) const
```

AST · строки 1479–1499

```
1481 Вызывает OutCaptureDefs.Empty()
1483 Если (CalculationClass)
1485   Объявляет — const UGameplayEffectExecutionCalculation* CalculationCDO = Cast<UGameplayEffectExecutionCalculation>(CalculationClass->GetDefaultObject(false));
1486   Вызывает check(CalculationCDO)
1488   Вызывает OutCaptureDefs.Append(CalculationCDO->GetAttributeCaptureDefinitions())
1492 Перебор — for (const FGameplayEffectExecutionScopedModifierInfo& CurScopedMod : CalculationModifiers)
1494   Объявляет — TArray<FGameplayEffectAttributeCaptureDefinition> ScopedModMagDefs;
1495   Вызывает CurScopedMod.ModifierMagnitude.GetAttributeCaptureDefinitions(ScopedModMagDefs)
1497   Вызывает OutCaptureDefs.Append(ScopedModMagDefs)
```

<a id="sym-614599"></a>

## FConditionalGameplayEffect::CanApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1507 · function

```
bool FConditionalGameplayEffect::CanApply(const FGameplayTagContainer & SourceTags,float SourceLevel) const
```

Возвращает результат SourceTags.HasAll с аргументами RequiredSourceTags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1507–1511

```
1510 Возвращает SourceTags.HasAll(RequiredSourceTags)
```

<a id="sym-614600"></a>

## FConditionalGameplayEffect::CreateSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1513 · function

```
FGameplayEffectSpecHandle FConditionalGameplayEffect::CreateSpec(FGameplayEffectContextHandle EffectContext,float SourceLevel) const
```

AST · строки 1513–1517

```
1515 Объявляет — const UGameplayEffect* EffectCDO = EffectClass ? EffectClass->GetDefaultObject<UGameplayEffect>() : nullptr;
1516 Возвращает EffectCDO ? FGameplayEffectSpecHandle(new FGameplayEffectSpec(EffectCDO, EffectContext, SourceLevel)) : FGameplayEffectSpecHandle()
```

<a id="sym-614601"></a>

## FConditionalGameplayEffect::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1519 · function

```
bool FConditionalGameplayEffect::operator ==(const FConditionalGameplayEffect & Other) const
```

AST · строки 1519–1522

```
1521 Возвращает EffectClass == Other.EffectClass && RequiredSourceTags == Other.RequiredSourceTags && RemovalPolicy == Other.RemovalPolicy && StackCountToRemove == Other.StackCountToRemove
```

<a id="sym-614602"></a>

## FConditionalGameplayEffect::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1524 · function

```
bool FConditionalGameplayEffect::operator !=(const FConditionalGameplayEffect & Other) const
```

AST · строки 1524–1527

```
1526 Возвращает !(*this == Other)
```

<a id="sym-614603"></a>

## FGameplayEffectSpec::FGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1536 · function

```
FGameplayEffectSpec::FGameplayEffectSpec()
```

AST · строки 1536–1546

```
1537 Инициализирует — : Def(nullptr) , Duration(UGameplayEffect::INSTANT_APPLICATION) , Period(UGameplayEffect::NO_PERIOD) , StackCount(1) , bCompletedSourceAttributeCapture(false) , bCompletedTargetAttributeCapture(false) , bDurationLocked(false) , Level(UGameplayEffect::INVALID_LEVEL)
1545 Пустое тело функции.
```

<a id="sym-614604"></a>

## FGameplayEffectSpec::FGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1548 · function

```
FGameplayEffectSpec::FGameplayEffectSpec(const UGameplayEffect * InDef,const FGameplayEffectContextHandle & InEffectContext,float InLevel)
```

AST · строки 1548–1558

```
1549 Инициализирует — : Def(InDef) , Duration(UGameplayEffect::INSTANT_APPLICATION) , Period(UGameplayEffect::NO_PERIOD) , StackCount(1) , bCompletedSourceAttributeCapture(false) , bCompletedTargetAttributeCapture(false) , bDurationLocked(false)
1557 Вызывает Initialize(InDef, InEffectContext, InLevel)
```

<a id="sym-614605"></a>

## FGameplayEffectSpec::FGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1560 · function

```
FGameplayEffectSpec::FGameplayEffectSpec(const FGameplayEffectSpec & Other)
```

AST · строки 1560–1563

```
1562 Записывает в *this значение Other
```

<a id="sym-614606"></a>

## FGameplayEffectSpec::FGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1565 · function

```
FGameplayEffectSpec::FGameplayEffectSpec(const FGameplayEffectSpec & Other,const FGameplayEffectContextHandle & InEffectContext)
```

AST · строки 1565–1569

```
1567 Записывает в *this значение Other
1568 Записывает в EffectContext значение InEffectContext
```

<a id="sym-614607"></a>

## FGameplayEffectSpec::FGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1572 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FGameplayEffectSpec::FGameplayEffectSpec(FGameplayEffectSpec && Other)
```

AST · строки 1572–1595

```
1573 Инициализирует — : Def(Other.Def) , ModifiedAttributes(MoveTemp(Other.ModifiedAttributes)) , CapturedRelevantAttributes(MoveTemp(Other.CapturedRelevantAttributes)) , TargetEffectSpecs(MoveTemp(Other.TargetEffectSpecs)) , Duration(Other.Duration) , Period(Other.Period) , CapturedSourceTags(MoveTemp(Other.CapturedSourceTags)) , CapturedTargetTags(MoveTemp(Other.CapturedTargetTags)) , DynamicGrantedTags(MoveTemp(Other.DynamicGrantedTags)) , DynamicAssetTags(MoveTemp(Other.DynamicAssetTags)) , Modifiers(MoveTemp(Other.Modifiers)) , StackCount(Other.StackCount) , bCompletedSourceAttributeCapture(Other.bCompletedSourceAttributeCapture) , bCompletedTargetAttributeCapture(Other.bCompletedTargetAttributeCapture) , bDurationLocked(Other.bDurationLocked) , GrantedAbilitySpecs(MoveTemp(Other.GrantedAbilitySpecs)) , SetByCallerNameMagnitudes(MoveTemp(Other.SetByCallerNameMagnitudes)) , SetByCallerTagMagnitudes(MoveTemp(Other.SetByCallerTagMagnitudes)) , EffectContext(Other.EffectContext) , Level(Other.Level)
1593 Пустое тело функции.
```

<a id="sym-614608"></a>

## FGameplayEffectSpec::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1599 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FGameplayEffectSpec & FGameplayEffectSpec::operator =(FGameplayEffectSpec && Other)
```

Границы Ctags · строки 1599–1623

```
1601 Записывает в Def значение Other.Def
1602 Записывает в ModifiedAttributes значение MoveTemp(Other.ModifiedAttributes)
1603 Записывает в CapturedRelevantAttributes значение MoveTemp(Other.CapturedRelevantAttributes)
1604 Записывает в TargetEffectSpecs значение MoveTemp(Other.TargetEffectSpecs)
1605 Записывает в Duration значение Other.Duration
1606 Записывает в Period значение Other.Period
1607 Записывает в CapturedSourceTags значение MoveTemp(Other.CapturedSourceTags)
1608 Записывает в CapturedTargetTags значение MoveTemp(Other.CapturedTargetTags)
1609 Записывает в DynamicGrantedTags значение MoveTemp(Other.DynamicGrantedTags)
1610 Записывает в DynamicAssetTags значение MoveTemp(Other.DynamicAssetTags)
1611 Записывает в Modifiers значение MoveTemp(Other.Modifiers)
1612 Записывает в StackCount значение Other.StackCount
1613 Записывает в bCompletedSourceAttributeCapture значение Other.bCompletedSourceAttributeCapture
1614 Записывает в bCompletedTargetAttributeCapture значение Other.bCompletedTargetAttributeCapture
1615 Записывает в bDurationLocked значение Other.bDurationLocked
1616 Записывает в GrantedAbilitySpecs значение MoveTemp(Other.GrantedAbilitySpecs)
1617 Записывает в SetByCallerNameMagnitudes значение MoveTemp(Other.SetByCallerNameMagnitudes)
1618 Записывает в SetByCallerTagMagnitudes значение MoveTemp(Other.SetByCallerTagMagnitudes)
1619 Записывает в EffectContext значение Other.EffectContext
1620 Записывает в Level значение Other.Level
1622 Возвращает *this
```

<a id="sym-614609"></a>

## FGameplayEffectSpec::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1627 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FGameplayEffectSpec & FGameplayEffectSpec::operator =(const FGameplayEffectSpec & Other)
```

Границы Ctags · строки 1627–1651

```
1629 Записывает в Def значение Other.Def
1630 Записывает в ModifiedAttributes значение Other.ModifiedAttributes
1631 Записывает в CapturedRelevantAttributes значение Other.CapturedRelevantAttributes
1632 Записывает в TargetEffectSpecs значение Other.TargetEffectSpecs
1633 Записывает в Duration значение Other.Duration
1634 Записывает в Period значение Other.Period
1635 Записывает в CapturedSourceTags значение Other.CapturedSourceTags
1636 Записывает в CapturedTargetTags значение Other.CapturedTargetTags
1637 Записывает в DynamicGrantedTags значение Other.DynamicGrantedTags
1638 Записывает в DynamicAssetTags значение Other.DynamicAssetTags
1639 Записывает в Modifiers значение Other.Modifiers
1640 Записывает в StackCount значение Other.StackCount
1641 Записывает в bCompletedSourceAttributeCapture значение Other.bCompletedSourceAttributeCapture
1642 Записывает в bCompletedTargetAttributeCapture значение Other.bCompletedTargetAttributeCapture
1643 Записывает в bDurationLocked значение Other.bDurationLocked
1644 Записывает в GrantedAbilitySpecs значение Other.GrantedAbilitySpecs
1645 Записывает в SetByCallerNameMagnitudes значение Other.SetByCallerNameMagnitudes
1646 Записывает в SetByCallerTagMagnitudes значение Other.SetByCallerTagMagnitudes
1647 Записывает в EffectContext значение Other.EffectContext
1648 Записывает в Level значение Other.Level
1650 Возвращает *this
```

<a id="sym-614610"></a>

## FGameplayEffectSpecForRPC::FGameplayEffectSpecForRPC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1654 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FGameplayEffectSpecForRPC::FGameplayEffectSpecForRPC()
```

AST · строки 1654–1659

```
1655 Инициализирует — : Def(nullptr) , Level(UGameplayEffect::INVALID_LEVEL) , AbilityLevel(1)
1658 Пустое тело функции.
```

<a id="sym-614611"></a>

## FGameplayEffectSpecForRPC::FGameplayEffectSpecForRPC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1661 · function

```
FGameplayEffectSpecForRPC::FGameplayEffectSpecForRPC(const FGameplayEffectSpec & InSpec)
```

AST · строки 1661–1684

```
1662 Инициализирует — : Def(InSpec.Def) , ModifiedAttributes() , EffectContext(InSpec.GetEffectContext()) , AggregatedSourceTags(*InSpec.CapturedSourceTags.GetAggregatedTags()) , AggregatedTargetTags(*InSpec.CapturedTargetTags.GetAggregatedTags()) , Level(InSpec.GetLevel()) , AbilityLevel(InSpec.GetEffectContext().GetAbilityLevel())
1671 Цикл — for (int32 i = InSpec.ModifiedAttributes.Num() - 1; i >= 0; i--)
1673   Если (Def)
1675     Перебор — for (const FGameplayEffectCue& CueInfo : Def->GameplayCues)
1677       Если (CueInfo.MagnitudeAttribute == InSpec.ModifiedAttributes[i].Attribute)
1679         Вызывает ModifiedAttributes.Add(InSpec.ModifiedAttributes[i])
```

<a id="sym-614612"></a>

## FGameplayEffectSpec::Initialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1686 · function

```
void FGameplayEffectSpec::Initialize(const UGameplayEffect * InDef,const FGameplayEffectContextHandle & InEffectContext,float InLevel)
```

AST с фрагментами · строки 1686–1736

```
1688 Записывает в Def значение InDef
1689 Вызывает check(Def)
1693 Записывает в Level значение InLevel
1694 Вызывает SetContext(InEffectContext)
1695 Вызывает SetLevel(InLevel)
1698 Вызывает Modifiers.SetNum(Def->Modifiers.Num())
1701 Вызывает SetupAttributeCaptureDefinitions()
1704 Вызывает CapturedSourceTags.GetSpecTags().AppendTags(Def->GetAssetTags())
1707 Вызывает CaptureDataFromSource()
1709 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // ------------------------------------------------ // Granted Abilities // ------------------------------------------------ // Make Granted AbilitySpecs (caller may modify these specs after creating spec, which is why we dont just reference them from the def) // Note: GrantedAbilitySpecs is going to be removed in the future in favor of immutable GameplayEffectComponents. Don't rely on this (dynamic) functionality. GrantedAbilitySpecs.Empty();
1719 Перебор — for (const FGameplayAbilitySpecDef& AbilitySpecDef : InDef->GrantedAbilities)
1722   Если (!AbilitySpecDef.Ability.Get())
1724     Переходит к следующей итерации — continue;
1727   Вызывает UE_LOGF(LogGameplayEffects, Error, "%ls had GrantedAbilities dynamically added to it. This functionality is being deprecated", *GetNameSafe(InDef))
1728   Объявляет — FGameplayAbilitySpecDef& OurCopy = GrantedAbilitySpecs.Emplace_GetRef(AbilitySpecDef);
1730   Если (OurCopy.SourceObject == nullptr)
1732     Записывает в OurCopy.SourceObject значение InEffectContext.GetSourceObject()
1735 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-614613"></a>

## FGameplayEffectSpec::InitializeFromLinkedSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1738 · function

```
void FGameplayEffectSpec::InitializeFromLinkedSpec(const UGameplayEffect * InDef,const FGameplayEffectSpec & OriginalSpec)
```

AST · строки 1738–1758

```
1744 Объявляет — const FGameplayEffectContextHandle& ExpiringSpecContextHandle = OriginalSpec.GetEffectContext();
1745 Объявляет — FGameplayEffectContextHandle NewContextHandle = ExpiringSpecContextHandle.Duplicate();
1748 Записывает в CapturedSourceTags значение OriginalSpec.CapturedSourceTags
1751 Вызывает CapturedSourceTags.GetSpecTags().RemoveTags(OriginalSpec.Def->GetAssetTags())
1754 Вызывает Initialize(InDef, NewContextHandle, OriginalSpec.GetLevel())
1757 Вызывает CopySetByCallerMagnitudes(OriginalSpec)
```

<a id="sym-614614"></a>

## FGameplayEffectSpec::CopySetByCallerMagnitudes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1760 · function

```
void FGameplayEffectSpec::CopySetByCallerMagnitudes(const FGameplayEffectSpec & OriginalSpec)
```

AST · строки 1760–1764

```
1762 Записывает в SetByCallerNameMagnitudes значение OriginalSpec.SetByCallerNameMagnitudes
1763 Записывает в SetByCallerTagMagnitudes значение OriginalSpec.SetByCallerTagMagnitudes
```

<a id="sym-614615"></a>

## FGameplayEffectSpec::MergeSetByCallerMagnitudes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1766 · function

```
void FGameplayEffectSpec::MergeSetByCallerMagnitudes(const TMap<FGameplayTag,float> & Magnitudes)
```

AST · строки 1766–1775

```
1768 Перебор — for (auto It : Magnitudes)
1770   Если (SetByCallerTagMagnitudes.Contains(It.Key) == false)
1772     Записывает в SetByCallerTagMagnitudes.Add(It.Key) значение It.Value
```

<a id="sym-614616"></a>

## FGameplayEffectSpec::SetupAttributeCaptureDefinitions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1777 · function

```
void FGameplayEffectSpec::SetupAttributeCaptureDefinitions()
```

AST · строки 1777–1830

```
1780 Если (Def->DurationPolicy == EGameplayEffectDurationType::HasDuration)
1782   Вызывает CapturedRelevantAttributes.AddCaptureDefinition(UAbilitySystemComponent::GetOutgoingDurationCapture())
1783   Вызывает CapturedRelevantAttributes.AddCaptureDefinition(UAbilitySystemComponent::GetIncomingDurationCapture())
1786 Объявляет — TArray<FGameplayEffectAttributeCaptureDefinition> CaptureDefs;
1790 Вызывает CaptureDefs.Reset()
1791 Вызывает Def->DurationMagnitude.GetAttributeCaptureDefinitions(CaptureDefs)
1792 Перебор — for (const FGameplayEffectAttributeCaptureDefinition& CurDurationCaptureDef : CaptureDefs)
1794   Вызывает CapturedRelevantAttributes.AddCaptureDefinition(CurDurationCaptureDef)
1797 Вызывает CaptureDefs.Reset()
1798 Вызывает Def->MaxDurationMagnitude.GetAttributeCaptureDefinitions(CaptureDefs)
1799 Перебор — for (const FGameplayEffectAttributeCaptureDefinition& CurDurationCaptureDef : CaptureDefs)
1801   Вызывает CapturedRelevantAttributes.AddCaptureDefinition(CurDurationCaptureDef)
1806 Цикл — for (int32 ModIdx = 0; ModIdx < Modifiers.Num(); ++ModIdx)
1808   Объявляет — const FGameplayModifierInfo& ModDef = Def->Modifiers[ModIdx];
1809   Объявляет — const FModifierSpec& ModSpec = Modifiers[ModIdx];
1811   Вызывает CaptureDefs.Reset()
1812   Вызывает ModDef.ModifierMagnitude.GetAttributeCaptureDefinitions(CaptureDefs)
1814   Перебор — for (const FGameplayEffectAttributeCaptureDefinition& CurCaptureDef : CaptureDefs)
1816     Вызывает CapturedRelevantAttributes.AddCaptureDefinition(CurCaptureDef)
1821 Перебор — for (const FGameplayEffectExecutionDefinition& Exec : Def->Executions)
1823   Вызывает CaptureDefs.Reset()
1824   Вызывает Exec.GetAttributeCaptureDefinitions(CaptureDefs)
1825   Перебор — for (const FGameplayEffectAttributeCaptureDefinition& CurExecCaptureDef : CaptureDefs)
1827     Вызывает CapturedRelevantAttributes.AddCaptureDefinition(CurExecCaptureDef)
```

<a id="sym-614617"></a>

## FGameplayEffectSpec::CaptureAttributeDataFromTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1832 · function

```
void FGameplayEffectSpec::CaptureAttributeDataFromTarget(UAbilitySystemComponent * TargetAbilitySystemComponent)
```

AST · строки 1832–1836

```
1834 Вызывает CapturedRelevantAttributes.CaptureAttributes(TargetAbilitySystemComponent, EGameplayEffectAttributeCaptureSource::Target)
1835 Записывает в bCompletedTargetAttributeCapture значение true
```

<a id="sym-614618"></a>

## FGameplayEffectSpec::CaptureDataFromSource

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1838 · function

```
void FGameplayEffectSpec::CaptureDataFromSource(bool bSkipRecaptureSourceActorTags)
```

AST · строки 1838–1858

```
1841 Если (!bSkipRecaptureSourceActorTags)
1843   Вызывает RecaptureSourceActorTags()
1848 Вызывает CapturedRelevantAttributes.CaptureAttributes(EffectContext.GetInstigatorAbilitySystemComponent(), EGameplayEffectAttributeCaptureSource::Source)
1851 Объявляет — float DefCalcDuration = 0.f;
1852 Если (AttemptCalculateDurationFromDef(DefCalcDuration))
1854   Вызывает SetDuration(DefCalcDuration, false)
1857 Записывает в bCompletedSourceAttributeCapture значение true
```

<a id="sym-614619"></a>

## FGameplayEffectSpec::RecaptureSourceActorTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1860 · function

```
void FGameplayEffectSpec::RecaptureSourceActorTags()
```

AST · строки 1860–1864

```
1862 Вызывает CapturedSourceTags.GetActorTags().Reset()
1863 Вызывает EffectContext.GetOwnedGameplayTags(CapturedSourceTags.GetActorTags(), CapturedSourceTags.GetSpecTags())
```

<a id="sym-614620"></a>

## FGameplayEffectSpec::AttemptCalculateDurationRelatedMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1866 · function

```
bool FGameplayEffectSpec::AttemptCalculateDurationRelatedMagnitude(const FGameplayEffectModifierMagnitude & MagnitudeDef,OUT float & OutDurationValue) const
```

AST · строки 1866–1888

```
1868 Объявляет — bool bCalculatedDuration = true;
1870 Объявляет — const EGameplayEffectDurationType DurType = Def->DurationPolicy;
1871 Если (DurType == EGameplayEffectDurationType::Infinite)
1873   Записывает в OutDurationValue значение UGameplayEffect::INFINITE_DURATION
1875 Иначе
1875   Если (DurType == EGameplayEffectDurationType::Instant)
1877     Записывает в OutDurationValue значение UGameplayEffect::INSTANT_APPLICATION
1879   Иначе
1884     Записывает в bCalculatedDuration значение MagnitudeDef.AttemptCalculateMagnitude(*this, OutDurationValue, false, 1.f)
1887 Возвращает bCalculatedDuration
```

<a id="sym-614621"></a>

## FGameplayEffectSpec::AttemptCalculateDurationFromDef

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1890 · function

```
bool FGameplayEffectSpec::AttemptCalculateDurationFromDef(OUT float & OutDefDuration) const
```

AST · строки 1890–1894

```
1892 Вызывает check(Def)
1893 Возвращает AttemptCalculateDurationRelatedMagnitude(Def->DurationMagnitude, OutDefDuration)
```

<a id="sym-614622"></a>

## FGameplayEffectSpec::AttemptCalculateMaxDurationFromDef

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1896 · function

```
bool FGameplayEffectSpec::AttemptCalculateMaxDurationFromDef(OUT float & OutDefMaxDuration) const
```

AST · строки 1896–1900

```
1898 Вызывает check(Def)
1899 Возвращает AttemptCalculateDurationRelatedMagnitude(Def->MaxDurationMagnitude, OutDefMaxDuration)
```

<a id="sym-614623"></a>

## FGameplayEffectSpec::SetLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1902 · function

```
void FGameplayEffectSpec::SetLevel(float InLevel)
```

AST · строки 1902–1916

```
1904 Записывает в Level значение InLevel
1905 Если (Def)
1907   Объявляет — float DefCalcDuration = 0.f;
1908   Если (AttemptCalculateDurationFromDef(DefCalcDuration))
1910     Вызывает SetDuration(DefCalcDuration, false)
1913   Объявляет — FString ContextString = Def->GetName();
1914   Записывает в Period значение Def->Period.GetValueAtLevel(InLevel, &ContextString)
```

<a id="sym-614624"></a>

## FGameplayEffectSpec::GetLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1918 · function

```
float FGameplayEffectSpec::GetLevel() const
```

AST · строки 1918–1921

```
1920 Возвращает Level
```

<a id="sym-614625"></a>

## FGameplayEffectSpec::GetDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1923 · function

```
float FGameplayEffectSpec::GetDuration() const
```

AST · строки 1923–1926

```
1925 Возвращает Duration
```

<a id="sym-614626"></a>

## FGameplayEffectSpec::SetDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1928 · function

```
void FGameplayEffectSpec::SetDuration(float NewDuration,bool bLockDuration)
```

AST · строки 1928–1941

```
1930 Если (!bDurationLocked)
1932   Записывает в Duration значение NewDuration
1933   Записывает в bDurationLocked значение bLockDuration
1934   Если (Duration > 0.f)
1938     Вызывает CapturedRelevantAttributes.AddCaptureDefinition(UAbilitySystemComponent::GetOutgoingDurationCapture())
```

<a id="sym-614627"></a>

## FGameplayEffectSpec::CalculateModifiedDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1943 · function

```
float FGameplayEffectSpec::CalculateModifiedDuration() const
```

AST · строки 1943–1964

```
1945 Объявляет — FAggregator DurationAgg;
1947 Объявляет — const FGameplayEffectAttributeCaptureSpec* OutgoingCaptureSpec = CapturedRelevantAttributes.FindCaptureSpecByDefinition(UAbilitySystemComponent::GetOutgoingDurationCapture(), true);
1948 Если (OutgoingCaptureSpec)
1950   Вызывает OutgoingCaptureSpec->AttemptAddAggregatorModsToAggregator(DurationAgg)
1953 Объявляет — const FGameplayEffectAttributeCaptureSpec* IncomingCaptureSpec = CapturedRelevantAttributes.FindCaptureSpecByDefinition(UAbilitySystemComponent::GetIncomingDurationCapture(), true);
1954 Если (IncomingCaptureSpec)
1956   Вызывает IncomingCaptureSpec->AttemptAddAggregatorModsToAggregator(DurationAgg)
1959 Объявляет — FAggregatorEvaluateParameters Params;
1960 Записывает в Params.SourceTags значение CapturedSourceTags.GetAggregatedTags()
1961 Записывает в Params.TargetTags значение CapturedTargetTags.GetAggregatedTags()
1963 Возвращает DurationAgg.EvaluateWithBase(GetDuration(), Params)
```

<a id="sym-614628"></a>

## FGameplayEffectSpec::AddDynamicAssetTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1966 · function

```
void FGameplayEffectSpec::AddDynamicAssetTag(const FGameplayTag & TagToAdd)
```

AST · строки 1966–1970

```
1968 Вызывает DynamicAssetTags.AddTag(TagToAdd)
1969 Вызывает CapturedSourceTags.GetSpecTags().AddTag(TagToAdd)
```

<a id="sym-614629"></a>

## FGameplayEffectSpec::AppendDynamicAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1972 · function

```
void FGameplayEffectSpec::AppendDynamicAssetTags(const FGameplayTagContainer & TagsToAppend)
```

AST · строки 1972–1976

```
1974 Вызывает DynamicAssetTags.AppendTags(TagsToAppend)
1975 Вызывает CapturedSourceTags.GetSpecTags().AppendTags(TagsToAppend)
```

<a id="sym-614630"></a>

## FGameplayEffectSpec::GetDynamicAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1978 · function

```
const FGameplayTagContainer & FGameplayEffectSpec::GetDynamicAssetTags() const
```

Границы Ctags · строки 1978–1981

```
1980 Возвращает DynamicAssetTags
```

<a id="sym-614631"></a>

## FGameplayEffectSpec::GetPeriod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1983 · function

```
float FGameplayEffectSpec::GetPeriod() const
```

AST · строки 1983–1991

```
1985 Если (Def && Def->DurationPolicy == EGameplayEffectDurationType::Instant)
1987   Возвращает UGameplayEffect::NO_PERIOD
1990 Возвращает Period
```

<a id="sym-614632"></a>

## FGameplayEffectSpec::SetStackCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1993 · function

```
void FGameplayEffectSpec::SetStackCount(int32 NewStackCount)
```

Выполняет присваивание StackCount из NewStackCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1993–1996

```
1995 Записывает в StackCount значение NewStackCount
```

<a id="sym-614633"></a>

## FGameplayEffectSpec::GetStackCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 1998 · function

```
int32 FGameplayEffectSpec::GetStackCount() const
```

AST · строки 1998–2001

```
2000 Возвращает StackCount
```

<a id="sym-614634"></a>

## FGameplayEffectSpec::GetModifierMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2003 · function

```
float FGameplayEffectSpec::GetModifierMagnitude(int32 ModifierIdx,bool bFactorInStackCount) const
```

AST · строки 2003–2016

```
2005 Вызывает check(Modifiers.IsValidIndex(ModifierIdx) && Def && Def->Modifiers.IsValidIndex(ModifierIdx))
2007 Объявляет — const float SingleEvaluatedMagnitude = Modifiers[ModifierIdx].GetEvaluatedMagnitude();
2009 Объявляет — float ModMagnitude = SingleEvaluatedMagnitude;
2010 Если (bFactorInStackCount)
2012   Записывает в ModMagnitude значение GameplayEffectUtilities::ComputeStackedModifierMagnitude(SingleEvaluatedMagnitude, GetStackCount(), Def->Modifiers[ModifierIdx].ModifierOp)
2015 Возвращает ModMagnitude
```

<a id="sym-614635"></a>

## FGameplayEffectSpec::GetModifierMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2018 · function

```
float FGameplayEffectSpec::GetModifierMagnitude(int32 ModifierIdx) const
```

AST · строки 2018–2031

```
2020 Вызывает check(Modifiers.IsValidIndex(ModifierIdx) && Def && Def->Modifiers.IsValidIndex(ModifierIdx))
2022 Объявляет — const float SingleEvaluatedMagnitude = Modifiers[ModifierIdx].GetEvaluatedMagnitude();
2024 Объявляет — float ModMagnitude = SingleEvaluatedMagnitude;
2025 Если (Def->bFactorInStackCount)
2027   Записывает в ModMagnitude значение GameplayEffectUtilities::ComputeStackedModifierMagnitude(SingleEvaluatedMagnitude, GetStackCount(), Def->Modifiers[ModifierIdx].ModifierOp)
2030 Возвращает ModMagnitude
```

<a id="sym-614636"></a>

## FGameplayEffectSpec::CalculateModifierMagnitudes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2033 · function

```
void FGameplayEffectSpec::CalculateModifierMagnitudes()
```

AST · строки 2033–2046

```
2035 Цикл — for(int32 ModIdx = 0; ModIdx < Modifiers.Num(); ++ModIdx)
2037   Объявляет — const FGameplayModifierInfo& ModDef = Def->Modifiers[ModIdx];
2038   Объявляет — FModifierSpec& ModSpec = Modifiers[ModIdx];
2040   Если (ModDef.ModifierMagnitude.AttemptCalculateMagnitude(*this, ModSpec.EvaluatedMagnitude) == false)
2042     Записывает в ModSpec.EvaluatedMagnitude значение 0.f
2043     Вызывает UE_LOGF(LogGameplayEffects, Warning, "Modifier on spec: %ls was asked to CalculateMagnitude and failed, falling back to 0.", *ToSimpleString())
```

<a id="sym-614637"></a>

## FGameplayEffectSpec::HasValidCapturedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2048 · function

```
bool FGameplayEffectSpec::HasValidCapturedAttributes(const TArray<FGameplayEffectAttributeCaptureDefinition> & InCaptureDefsToCheck) const
```

Возвращает результат CapturedRelevantAttributes.HasValidCapturedAttributes с аргументами InCaptureDefsToCheck. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2048–2051

```
2050 Возвращает CapturedRelevantAttributes.HasValidCapturedAttributes(InCaptureDefsToCheck)
```

<a id="sym-614638"></a>

## FGameplayEffectSpec::RecaptureAttributeDataForClone

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2053 · function

```
void FGameplayEffectSpec::RecaptureAttributeDataForClone(UAbilitySystemComponent * OriginalASC,UAbilitySystemComponent * NewASC)
```

AST · строки 2053–2070

```
2055 Если (bCompletedSourceAttributeCapture == false)
2058   Если (EffectContext.GetInstigatorAbilitySystemComponent() == OriginalASC)
2061     Вызывает EffectContext.AddInstigator(NewASC->GetOwner(), EffectContext.GetEffectCauser())
2062     Вызывает CaptureDataFromSource()
2066 Если (bCompletedTargetAttributeCapture == false)
2068   Вызывает CaptureAttributeDataFromTarget(NewASC)
```

<a id="sym-614639"></a>

## FGameplayEffectSpec::GrabVisLogStatus

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2073 · function

```
FVisualLogStatusCategory FGameplayEffectSpec::GrabVisLogStatus() const
```

AST · строки 2073–2198

```
2075 Объявляет — FVisualLogStatusCategory SpecStatus;
2076 Записывает в SpecStatus.Category значение FString::Printf(TEXT("Spec: %s"), *GetNameSafe(Def))
2078 Вызывает SpecStatus.Add(TEXT("Level"), FString::Printf(TEXT("%.2f"), Level))
2080 Если (Duration == UGameplayEffect::INSTANT_APPLICATION)
2082   Вызывает SpecStatus.Add(TEXT("Duration"), TEXT("Instant"))
2084 Иначе
2084   Если (Duration == UGameplayEffect::INFINITE_DURATION)
2086     Вызывает SpecStatus.Add(TEXT("Duration"), TEXT("Infinite"))
2088   Иначе
2090     Вызывает SpecStatus.Add(TEXT("Duration"), FString::Printf(TEXT("%.3f"), Duration))
2093 Если (Period > 0.0f)
2095   Вызывает SpecStatus.Add(TEXT("Period"), FString::Printf(TEXT("%.3f"), Period))
2098 Объявляет — int32 LocalStackCount = GetStackCount();
2099 Если (LocalStackCount > 0)
2101   Вызывает SpecStatus.Add(TEXT("StackCount"), FString::Printf(TEXT("%d"), LocalStackCount))
2104 Если (DynamicGrantedTags.Num() > 0)
2106   Вызывает SpecStatus.Add(TEXT("DynamicGrantedTags"), DynamicGrantedTags.ToStringSimple())
2109 Если (GetDynamicAssetTags().Num() > 0)
2111   Вызывает SpecStatus.Add(TEXT("DynamicAssetTags"), GetDynamicAssetTags().ToStringSimple())
2114 Объявляет — auto AddTagContainerAggregator = [&](FString&& InName, const FTagContainerAggregator& InContainer) { const FGameplayTagContainer* AggregatedTags = InContainer.GetAggregatedTags(); if (InContainer.GetActorTags().Num() || InContainer.GetSpecTags().Num() || (AggregatedTags && AggregatedTags->Num())) { FVisualLogStatusCategory Status; Status.Category = MoveTemp(InName); Status.Add(TEXT("ActorTags"), InContainer.GetActorTags().ToStringSimple()); Status.Add(TEXT("AggregatedTags"), AggregatedTags ? AggregatedTags->ToStringSimple() : FString{}); Status.Add(TEXT("SpecTags"), InContainer.GetSpecTags().ToStringSimple()); SpecStatus.AddChild(Status); } };
2129 Вызывает AddTagContainerAggregator(TEXT("CapturedSourceTags"), CapturedSourceTags)
2130 Вызывает AddTagContainerAggregator(TEXT("CapturedTargetTags"), CapturedTargetTags)
2134 Объявляет — FVisualLogStatusCategory SetByCallersStatus;
2135 Записывает в SetByCallersStatus.Category значение TEXT("SetByCallers")
2136 Перебор — for (const auto& Entry : SetByCallerNameMagnitudes)
2138   Вызывает SetByCallersStatus.Add(Entry.Key.ToString(), FString::Printf(TEXT("%.3f"), Entry.Value))
2141 Перебор — for (const auto& Entry : SetByCallerTagMagnitudes)
2143   Вызывает SetByCallersStatus.Add(Entry.Key.ToString(), FString::Printf(TEXT("%.3f"), Entry.Value))
2147 Если (SetByCallersStatus.Data.Num() > 0)
2149   Вызывает SpecStatus.AddChild(SetByCallersStatus)
2155 Объявляет — FVisualLogStatusCategory EffectContextStatus;
2156 Записывает в EffectContextStatus.Category значение TEXT("Effect Context")
2158 Объявляет — const FGameplayEffectContextHandle& LocalContext = GetEffectContext();
2160 Если (const UGameplayAbility* GrantingAbility = LocalContext.GetAbility())
2162   Вызывает EffectContextStatus.Add(TEXT("Ability"), *GrantingAbility->GetName())
2165 Если (const UObject* SourceObject = LocalContext.GetSourceObject())
2167   Вызывает EffectContextStatus.Add(TEXT("SourceObject"), *SourceObject->GetName())
2170 Если (const AActor* Instigator = LocalContext.GetInstigator())
2172   Вызывает EffectContextStatus.Add(TEXT("Instigator"), *Instigator->GetName())
2175 Если (const AActor* EffectCauser = LocalContext.GetEffectCauser())
2177   Вызывает EffectContextStatus.Add(TEXT("EffectCauser"), *EffectCauser->GetName())
2180 Если (LocalContext.HasOrigin())
2182   Вызывает EffectContextStatus.Add(TEXT("Origin"), *LocalContext.GetOrigin().ToString())
2185 Если (const FHitResult* HitResult = LocalContext.GetHitResult())
2187   Вызывает EffectContextStatus.Add(TEXT("HitResult"), *HitResult->ToString())
2191 Если (EffectContextStatus.Data.Num() > 0)
2193   Вызывает SpecStatus.AddChild(EffectContextStatus)
2197 Возвращает SpecStatus
```

<a id="sym-614640"></a>

## FGameplayEffectSpec::GrabVisLogStatus::__anondf0e834b0102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2115 · function

```
FGameplayEffectSpec::GrabVisLogStatus::__anondf0e834b0102(FString&& InName, const FTagContainerAggregator& InContainer)
```

Лямбда AST · строки 2115–2128

```
2114 Захват лямбды — [&]
2116 Объявляет — const FGameplayTagContainer* AggregatedTags = InContainer.GetAggregatedTags();
2117 Если (InContainer.GetActorTags().Num() || InContainer.GetSpecTags().Num() || (AggregatedTags && AggregatedTags->Num()))
2119   Объявляет — FVisualLogStatusCategory Status;
2120   Записывает в Status.Category значение MoveTemp(InName)
2122   Вызывает Status.Add(TEXT("ActorTags"), InContainer.GetActorTags().ToStringSimple())
2123   Вызывает Status.Add(TEXT("AggregatedTags"), AggregatedTags ? AggregatedTags->ToStringSimple() : FString{})
2124   Вызывает Status.Add(TEXT("SpecTags"), InContainer.GetSpecTags().ToStringSimple())
2126   Вызывает SpecStatus.AddChild(Status)
```

<a id="sym-614641"></a>

## FGameplayEffectSpec::GetModifiedAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2201 · function

```
const FGameplayEffectModifiedAttribute * FGameplayEffectSpec::GetModifiedAttribute(const FGameplayAttribute & Attribute) const
```

AST · строки 2201–2211

```
2203 Перебор — for (const FGameplayEffectModifiedAttribute& ModifiedAttribute : ModifiedAttributes)
2205   Если (ModifiedAttribute.Attribute == Attribute)
2207     Возвращает &ModifiedAttribute
2210 Возвращает NULL
```

<a id="sym-614642"></a>

## FGameplayEffectSpec::GetModifiedAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2213 · function

```
FGameplayEffectModifiedAttribute * FGameplayEffectSpec::GetModifiedAttribute(const FGameplayAttribute & Attribute)
```

AST · строки 2213–2223

```
2215 Перебор — for (FGameplayEffectModifiedAttribute& ModifiedAttribute : ModifiedAttributes)
2217   Если (ModifiedAttribute.Attribute == Attribute)
2219     Возвращает &ModifiedAttribute
2222 Возвращает NULL
```

<a id="sym-614643"></a>

## FGameplayEffectSpecForRPC::GetModifiedAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2225 · function

```
const FGameplayEffectModifiedAttribute * FGameplayEffectSpecForRPC::GetModifiedAttribute(const FGameplayAttribute & Attribute) const
```

AST · строки 2225–2235

```
2227 Перебор — for (const FGameplayEffectModifiedAttribute& ModifiedAttribute : ModifiedAttributes)
2229   Если (ModifiedAttribute.Attribute == Attribute)
2231     Возвращает &ModifiedAttribute
2234 Возвращает NULL
```

<a id="sym-614644"></a>

## FGameplayEffectSpecForRPC::ToSimpleString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2237 · function

```
FString FGameplayEffectSpecForRPC::ToSimpleString() const
```

AST · строки 2237–2240

```
2239 Возвращает FString::Printf(TEXT("%s"), *Def->GetName())
```

<a id="sym-614645"></a>

## FGameplayEffectSpec::AddModifiedAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2242 · function

```
FGameplayEffectModifiedAttribute * FGameplayEffectSpec::AddModifiedAttribute(const FGameplayAttribute & Attribute)
```

AST · строки 2242–2247

```
2244 Объявляет — FGameplayEffectModifiedAttribute NewAttribute;
2245 Записывает в NewAttribute.Attribute значение Attribute
2246 Возвращает &ModifiedAttributes[ModifiedAttributes.Add(NewAttribute)]
```

<a id="sym-614646"></a>

## FGameplayEffectSpec::SetContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2249 · function

```
void FGameplayEffectSpec::SetContext(FGameplayEffectContextHandle NewEffectContext,bool bSkipRecaptureSourceActorTags)
```

AST · строки 2249–2257

```
2251 Объявляет — bool bWasAlreadyInit = EffectContext.IsValid();
2252 Записывает в EffectContext значение NewEffectContext
2253 Если (bWasAlreadyInit)
2255   Вызывает CaptureDataFromSource(bSkipRecaptureSourceActorTags)
```

<a id="sym-614647"></a>

## FGameplayEffectSpec::GetAllGrantedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2259 · function

```
void FGameplayEffectSpec::GetAllGrantedTags(OUT FGameplayTagContainer & OutContainer) const
```

AST · строки 2259–2266

```
2261 Вызывает OutContainer.AppendTags(DynamicGrantedTags)
2262 Если (Def)
2264   Вызывает OutContainer.AppendTags(Def->GetGrantedTags())
```

<a id="sym-614648"></a>

## FGameplayEffectSpec::GetAllBlockedAbilityTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2268 · function

```
void FGameplayEffectSpec::GetAllBlockedAbilityTags(OUT FGameplayTagContainer & OutContainer) const
```

AST · строки 2268–2274

```
2270 Если (Def)
2272   Вызывает OutContainer.AppendTags(Def->GetBlockedAbilityTags())
```

<a id="sym-614649"></a>

## FGameplayEffectSpec::GetAllAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2276 · function

```
void FGameplayEffectSpec::GetAllAssetTags(OUT FGameplayTagContainer & OutContainer) const
```

AST · строки 2276–2283

```
2278 Вызывает OutContainer.AppendTags(GetDynamicAssetTags())
2279 Если (Def)
2281   Вызывает OutContainer.AppendTags(Def->GetAssetTags())
```

<a id="sym-614650"></a>

## FGameplayEffectSpec::SetSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2285 · function

```
void FGameplayEffectSpec::SetSetByCallerMagnitude(FName DataName,float Magnitude)
```

AST · строки 2285–2291

```
2287 Если (DataName != NAME_None)
2289   Записывает в SetByCallerNameMagnitudes.FindOrAdd(DataName) значение Magnitude
```

<a id="sym-614651"></a>

## FGameplayEffectSpec::SetSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2293 · function

```
void FGameplayEffectSpec::SetSetByCallerMagnitude(FGameplayTag DataTag,float Magnitude)
```

AST · строки 2293–2299

```
2295 Если (DataTag.IsValid())
2297   Записывает в SetByCallerTagMagnitudes.FindOrAdd(DataTag) значение Magnitude
```

<a id="sym-614652"></a>

## FGameplayEffectSpec::GetSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2301 · function

```
float FGameplayEffectSpec::GetSetByCallerMagnitude(FName DataName,bool WarnIfNotFound,float DefaultIfNotFound) const
```

AST · строки 2301–2321

```
2303 Объявляет — float Magnitude = DefaultIfNotFound;
2304 Объявляет — const float* Ptr = nullptr;
2306 Если (DataName != NAME_None)
2308   Записывает в Ptr значение SetByCallerNameMagnitudes.Find(DataName)
2311 Если (Ptr)
2313   Записывает в Magnitude значение *Ptr
2315 Иначе
2315   Если (WarnIfNotFound)
2317     Вызывает UE_LOGF(LogGameplayEffects, Error, "FGameplayEffectSpec::GetMagnitude called for Data %ls on Def %ls when magnitude had not yet been set by caller.", *DataName.ToString(), *Def->GetName())
2320 Возвращает Magnitude
```

<a id="sym-614653"></a>

## FGameplayEffectSpec::GetSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2323 · function

```
float FGameplayEffectSpec::GetSetByCallerMagnitude(FGameplayTag DataTag,bool WarnIfNotFound,float DefaultIfNotFound) const
```

AST · строки 2323–2343

```
2325 Объявляет — float Magnitude = DefaultIfNotFound;
2326 Объявляет — const float* Ptr = nullptr;
2328 Если (DataTag.IsValid())
2330   Записывает в Ptr значение SetByCallerTagMagnitudes.Find(DataTag)
2333 Если (Ptr)
2335   Записывает в Magnitude значение *Ptr
2337 Иначе
2337   Если (WarnIfNotFound)
2339     Вызывает UE_LOGF(LogGameplayEffects, Error, "FGameplayEffectSpec::GetMagnitude called for Data %ls on Def %ls when magnitude had not yet been set by caller.", *DataTag.ToString(), *Def->GetName())
2342 Возвращает Magnitude
```

<a id="sym-614654"></a>

## FGameplayEffectAttributeCaptureSpec::FGameplayEffectAttributeCaptureSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2351 · function

```
FGameplayEffectAttributeCaptureSpec::FGameplayEffectAttributeCaptureSpec()
```

AST · строки 2351–2353

```
2352 Пустое тело функции.
```

<a id="sym-614655"></a>

## FGameplayEffectAttributeCaptureSpec::FGameplayEffectAttributeCaptureSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2355 · function

```
FGameplayEffectAttributeCaptureSpec::FGameplayEffectAttributeCaptureSpec(const FGameplayEffectAttributeCaptureDefinition & InDefinition)
```

AST · строки 2355–2358

```
2356 Инициализирует — : BackingDefinition(InDefinition)
2357 Пустое тело функции.
```

<a id="sym-614656"></a>

## FGameplayEffectAttributeCaptureSpec::HasValidCapture

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2360 · function

```
bool FGameplayEffectAttributeCaptureSpec::HasValidCapture() const
```

AST · строки 2360–2363

```
2362 Возвращает (AttributeAggregator.Get() != nullptr)
```

<a id="sym-614657"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2365 · function

```
bool FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeMagnitude(const FAggregatorEvaluateParameters & InEvalParams,OUT float & OutMagnitude) const
```

AST · строки 2365–2375

```
2367 Объявляет — FAggregator* Agg = AttributeAggregator.Get();
2368 Если (Agg)
2370   Записывает в OutMagnitude значение Agg->Evaluate(InEvalParams)
2371   Возвращает true
2374 Возвращает false
```

<a id="sym-614658"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeMagnitudeUpToChannel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2377 · function

```
bool FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeMagnitudeUpToChannel(const FAggregatorEvaluateParameters & InEvalParams,EGameplayModEvaluationChannel FinalChannel,OUT float & OutMagnitude) const
```

AST · строки 2377–2387

```
2379 Объявляет — FAggregator* Agg = AttributeAggregator.Get();
2380 Если (Agg)
2382   Записывает в OutMagnitude значение Agg->EvaluateToChannel(InEvalParams, FinalChannel)
2383   Возвращает true
2386 Возвращает false
```

<a id="sym-614659"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeMagnitudeWithBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2389 · function

```
bool FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeMagnitudeWithBase(const FAggregatorEvaluateParameters & InEvalParams,float InBaseValue,OUT float & OutMagnitude) const
```

AST · строки 2389–2399

```
2391 Объявляет — FAggregator* Agg = AttributeAggregator.Get();
2392 Если (Agg)
2394   Записывает в OutMagnitude значение Agg->EvaluateWithBase(InBaseValue, InEvalParams)
2395   Возвращает true
2398 Возвращает false
```

<a id="sym-614660"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2401 · function

```
bool FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeBaseValue(OUT float & OutBaseValue) const
```

AST · строки 2401–2411

```
2403 Объявляет — FAggregator* Agg = AttributeAggregator.Get();
2404 Если (Agg)
2406   Записывает в OutBaseValue значение Agg->GetBaseValue()
2407   Возвращает true
2410 Возвращает false
```

<a id="sym-614661"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeBonusMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2413 · function

```
bool FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeBonusMagnitude(const FAggregatorEvaluateParameters & InEvalParams,OUT float & OutBonusMagnitude) const
```

AST · строки 2413–2423

```
2415 Объявляет — FAggregator* Agg = AttributeAggregator.Get();
2416 Если (Agg)
2418   Записывает в OutBonusMagnitude значение Agg->EvaluateBonus(InEvalParams)
2419   Возвращает true
2422 Возвращает false
```

<a id="sym-614662"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeContributionMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2425 · function

```
bool FGameplayEffectAttributeCaptureSpec::AttemptCalculateAttributeContributionMagnitude(const FAggregatorEvaluateParameters & InEvalParams,FActiveGameplayEffectHandle ActiveHandle,OUT float & OutBonusMagnitude) const
```

AST · строки 2425–2435

```
2427 Объявляет — FAggregator* Agg = AttributeAggregator.Get();
2428 Если (Agg && ActiveHandle.IsValid())
2430   Записывает в OutBonusMagnitude значение Agg->EvaluateContribution(InEvalParams, ActiveHandle)
2431   Возвращает true
2434 Возвращает false
```

<a id="sym-614663"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptGetAttributeAggregatorSnapshot

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2437 · function

```
bool FGameplayEffectAttributeCaptureSpec::AttemptGetAttributeAggregatorSnapshot(OUT FAggregator & OutAggregatorSnapshot) const
```

AST · строки 2437–2447

```
2439 Объявляет — FAggregator* Agg = AttributeAggregator.Get();
2440 Если (Agg)
2442   Вызывает OutAggregatorSnapshot.TakeSnapshotOf(*Agg)
2443   Возвращает true
2446 Возвращает false
```

<a id="sym-614664"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptAddAggregatorModsToAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2449 · function

```
bool FGameplayEffectAttributeCaptureSpec::AttemptAddAggregatorModsToAggregator(OUT FAggregator & OutAggregatorToAddTo) const
```

AST · строки 2449–2459

```
2451 Объявляет — FAggregator* Agg = AttributeAggregator.Get();
2452 Если (Agg)
2454   Вызывает OutAggregatorToAddTo.AddModsFrom(*Agg)
2455   Возвращает true
2458 Возвращает false
```

<a id="sym-614665"></a>

## FGameplayEffectAttributeCaptureSpec::AttemptGatherAttributeMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2461 · function

```
bool FGameplayEffectAttributeCaptureSpec::AttemptGatherAttributeMods(const FAggregatorEvaluateParameters & InEvalParams,OUT TMap<EGameplayModEvaluationChannel,const TArray<FAggregatorMod> * > & OutModMap) const
```

AST · строки 2461–2472

```
2463 Объявляет — FAggregator* Agg = AttributeAggregator.Get();
2464 Если (Agg)
2466   Вызывает Agg->EvaluateQualificationForAllMods(InEvalParams)
2467   Вызывает Agg->GetAllAggregatorMods(OutModMap)
2468   Возвращает true
2471 Возвращает false
```

<a id="sym-614666"></a>

## FGameplayEffectAttributeCaptureSpec::RegisterLinkedAggregatorCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2474 · function

```
void FGameplayEffectAttributeCaptureSpec::RegisterLinkedAggregatorCallback(FActiveGameplayEffectHandle Handle) const
```

AST · строки 2474–2485

```
2476 Если (BackingDefinition.bSnapshot == false)
2479   Объявляет — FAggregator* Agg = AttributeAggregator.Get();
2480   Если (Agg)
2482     Вызывает Agg->AddDependent(Handle)
```

<a id="sym-614667"></a>

## FGameplayEffectAttributeCaptureSpec::UnregisterLinkedAggregatorCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2487 · function

```
void FGameplayEffectAttributeCaptureSpec::UnregisterLinkedAggregatorCallback(FActiveGameplayEffectHandle Handle) const
```

AST · строки 2487–2494

```
2489 Объявляет — FAggregator* Agg = AttributeAggregator.Get();
2490 Если (Agg)
2492   Вызывает Agg->RemoveDependent(Handle)
```

<a id="sym-614668"></a>

## FGameplayEffectAttributeCaptureSpec::ShouldRefreshLinkedAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2496 · function

```
bool FGameplayEffectAttributeCaptureSpec::ShouldRefreshLinkedAggregator(const FAggregator * ChangedAggregator) const
```

AST · строки 2496–2499

```
2498 Возвращает (BackingDefinition.bSnapshot == false && (ChangedAggregator == nullptr || AttributeAggregator.Get() == ChangedAggregator))
```

<a id="sym-614669"></a>

## FGameplayEffectAttributeCaptureSpec::SwapAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2501 · function

```
void FGameplayEffectAttributeCaptureSpec::SwapAggregator(FAggregatorRef From,FAggregatorRef To)
```

AST · строки 2501–2507

```
2503 Если (AttributeAggregator.Get() == From.Get())
2505   Записывает в AttributeAggregator значение To
```

<a id="sym-614670"></a>

## FGameplayEffectAttributeCaptureSpec::GetBackingDefinition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2509 · function

```
const FGameplayEffectAttributeCaptureDefinition & FGameplayEffectAttributeCaptureSpec::GetBackingDefinition() const
```

Границы Ctags · строки 2509–2512

```
2511 Возвращает BackingDefinition
```

<a id="sym-614671"></a>

## FGameplayEffectAttributeCaptureSpecContainer::FGameplayEffectAttributeCaptureSpecContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2514 · function

```
FGameplayEffectAttributeCaptureSpecContainer::FGameplayEffectAttributeCaptureSpecContainer()
```

AST · строки 2514–2517

```
2515 Инициализирует — : bHasNonSnapshottedAttributes(false)
2516 Пустое тело функции.
```

<a id="sym-614672"></a>

## FGameplayEffectAttributeCaptureSpecContainer::FGameplayEffectAttributeCaptureSpecContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2519 · function

```
FGameplayEffectAttributeCaptureSpecContainer::FGameplayEffectAttributeCaptureSpecContainer(FGameplayEffectAttributeCaptureSpecContainer && Other)
```

AST · строки 2519–2524

```
2520 Инициализирует — : SourceAttributes(MoveTemp(Other.SourceAttributes)) , TargetAttributes(MoveTemp(Other.TargetAttributes)) , bHasNonSnapshottedAttributes(Other.bHasNonSnapshottedAttributes)
2523 Пустое тело функции.
```

<a id="sym-614673"></a>

## FGameplayEffectAttributeCaptureSpecContainer::FGameplayEffectAttributeCaptureSpecContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2526 · function

```
FGameplayEffectAttributeCaptureSpecContainer::FGameplayEffectAttributeCaptureSpecContainer(const FGameplayEffectAttributeCaptureSpecContainer & Other)
```

AST · строки 2526–2531

```
2527 Инициализирует — : SourceAttributes(Other.SourceAttributes) , TargetAttributes(Other.TargetAttributes) , bHasNonSnapshottedAttributes(Other.bHasNonSnapshottedAttributes)
2530 Пустое тело функции.
```

<a id="sym-614674"></a>

## FGameplayEffectAttributeCaptureSpecContainer::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2533 · function

```
FGameplayEffectAttributeCaptureSpecContainer & FGameplayEffectAttributeCaptureSpecContainer::operator =(FGameplayEffectAttributeCaptureSpecContainer && Other)
```

Границы Ctags · строки 2533–2539

```
2535 Записывает в SourceAttributes значение MoveTemp(Other.SourceAttributes)
2536 Записывает в TargetAttributes значение MoveTemp(Other.TargetAttributes)
2537 Записывает в bHasNonSnapshottedAttributes значение Other.bHasNonSnapshottedAttributes
2538 Возвращает *this
```

<a id="sym-614675"></a>

## FGameplayEffectAttributeCaptureSpecContainer::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2541 · function

```
FGameplayEffectAttributeCaptureSpecContainer & FGameplayEffectAttributeCaptureSpecContainer::operator =(const FGameplayEffectAttributeCaptureSpecContainer & Other)
```

Границы Ctags · строки 2541–2547

```
2543 Записывает в SourceAttributes значение Other.SourceAttributes
2544 Записывает в TargetAttributes значение Other.TargetAttributes
2545 Записывает в bHasNonSnapshottedAttributes значение Other.bHasNonSnapshottedAttributes
2546 Возвращает *this
```

<a id="sym-614676"></a>

## FGameplayEffectAttributeCaptureSpecContainer::AddCaptureDefinition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2549 · function

```
void FGameplayEffectAttributeCaptureSpecContainer::AddCaptureDefinition(const FGameplayEffectAttributeCaptureDefinition & InCaptureDefinition)
```

AST · строки 2549–2568

```
2551 Объявляет — const bool bSourceAttribute = (InCaptureDefinition.AttributeSource == EGameplayEffectAttributeCaptureSource::Source);
2552 Объявляет — TArray<FGameplayEffectAttributeCaptureSpec>& AttributeArray = (bSourceAttribute ? SourceAttributes : TargetAttributes);
2555 Если (!AttributeArray.ContainsByPredicate( [&](const FGameplayEffectAttributeCaptureSpec& Element) { return Element.GetBackingDefinition() == InCaptureDefinition; }))
2561   Вызывает AttributeArray.Add(FGameplayEffectAttributeCaptureSpec(InCaptureDefinition))
2563   Если (!InCaptureDefinition.bSnapshot)
2565     Записывает в bHasNonSnapshottedAttributes значение true
```

<a id="sym-614677"></a>

## FGameplayEffectAttributeCaptureSpecContainer::AddCaptureDefinition::__anondf0e834b0202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2557 · function

```
FGameplayEffectAttributeCaptureSpecContainer::AddCaptureDefinition::__anondf0e834b0202(const FGameplayEffectAttributeCaptureSpec& Element)
```

Лямбда AST · строки 2557–2559

```
2556 Захват лямбды — [&]
2558 Возвращает Element.GetBackingDefinition() == InCaptureDefinition
```

<a id="sym-614678"></a>

## FGameplayEffectAttributeCaptureSpecContainer::CaptureAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2570 · function

```
void FGameplayEffectAttributeCaptureSpecContainer::CaptureAttributes(UAbilitySystemComponent * InAbilitySystemComponent,EGameplayEffectAttributeCaptureSource InCaptureSource)
```

AST · строки 2570–2583

```
2572 Если (InAbilitySystemComponent)
2574   Объявляет — const bool bSourceComponent = (InCaptureSource == EGameplayEffectAttributeCaptureSource::Source);
2575   Объявляет — TArray<FGameplayEffectAttributeCaptureSpec>& AttributeArray = (bSourceComponent ? SourceAttributes : TargetAttributes);
2578   Перебор — for (FGameplayEffectAttributeCaptureSpec& CurCaptureSpec : AttributeArray)
2580     Вызывает InAbilitySystemComponent->CaptureAttributeForGameplayEffect(CurCaptureSpec)
```

<a id="sym-614679"></a>

## FGameplayEffectAttributeCaptureSpecContainer::FindCaptureSpecByDefinition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2585 · function

```
const FGameplayEffectAttributeCaptureSpec * FGameplayEffectAttributeCaptureSpecContainer::FindCaptureSpecByDefinition(const FGameplayEffectAttributeCaptureDefinition & InDefinition,bool bOnlyIncludeValidCapture) const
```

AST · строки 2585–2603

```
2587 Объявляет — const bool bSourceAttribute = (InDefinition.AttributeSource == EGameplayEffectAttributeCaptureSource::Source);
2588 Объявляет — const TArray<FGameplayEffectAttributeCaptureSpec>& AttributeArray = (bSourceAttribute ? SourceAttributes : TargetAttributes);
2590 Объявляет — const FGameplayEffectAttributeCaptureSpec* MatchingSpec = AttributeArray.FindByPredicate( [&](const FGameplayEffectAttributeCaptureSpec& Element) { return Element.GetBackingDefinition() == InDefinition; });
2597 Если (MatchingSpec && bOnlyIncludeValidCapture && !MatchingSpec->HasValidCapture())
2599   Записывает в MatchingSpec значение nullptr
2602 Возвращает MatchingSpec
```

<a id="sym-614680"></a>

## FGameplayEffectAttributeCaptureSpecContainer::FindCaptureSpecByDefinition::__anondf0e834b0302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2592 · function

```
FGameplayEffectAttributeCaptureSpecContainer::FindCaptureSpecByDefinition::__anondf0e834b0302(const FGameplayEffectAttributeCaptureSpec& Element)
```

Лямбда AST · строки 2592–2594

```
2591 Захват лямбды — [&]
2593 Возвращает Element.GetBackingDefinition() == InDefinition
```

<a id="sym-614681"></a>

## FGameplayEffectAttributeCaptureSpecContainer::HasValidCapturedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2605 · function

```
bool FGameplayEffectAttributeCaptureSpecContainer::HasValidCapturedAttributes(const TArray<FGameplayEffectAttributeCaptureDefinition> & InCaptureDefsToCheck) const
```

AST · строки 2605–2620

```
2607 Объявляет — bool bHasValid = true;
2609 Перебор — for (const FGameplayEffectAttributeCaptureDefinition& CurDef : InCaptureDefsToCheck)
2611   Объявляет — const FGameplayEffectAttributeCaptureSpec* CaptureSpec = FindCaptureSpecByDefinition(CurDef, true);
2612   Если (!CaptureSpec)
2614     Записывает в bHasValid значение false
2615     Выходит из ближайшего цикла или switch — break;
2619 Возвращает bHasValid
```

<a id="sym-614682"></a>

## FGameplayEffectAttributeCaptureSpecContainer::HasNonSnapshottedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2622 · function

```
bool FGameplayEffectAttributeCaptureSpecContainer::HasNonSnapshottedAttributes() const
```

AST · строки 2622–2625

```
2624 Возвращает bHasNonSnapshottedAttributes
```

<a id="sym-614683"></a>

## FGameplayEffectAttributeCaptureSpecContainer::RegisterLinkedAggregatorCallbacks

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2627 · function

```
void FGameplayEffectAttributeCaptureSpecContainer::RegisterLinkedAggregatorCallbacks(FActiveGameplayEffectHandle Handle) const
```

AST · строки 2627–2638

```
2629 Перебор — for (const FGameplayEffectAttributeCaptureSpec& CaptureSpec : SourceAttributes)
2631   Вызывает CaptureSpec.RegisterLinkedAggregatorCallback(Handle)
2634 Перебор — for (const FGameplayEffectAttributeCaptureSpec& CaptureSpec : TargetAttributes)
2636   Вызывает CaptureSpec.RegisterLinkedAggregatorCallback(Handle)
```

<a id="sym-614684"></a>

## FGameplayEffectAttributeCaptureSpecContainer::UnregisterLinkedAggregatorCallbacks

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2640 · function

```
void FGameplayEffectAttributeCaptureSpecContainer::UnregisterLinkedAggregatorCallbacks(FActiveGameplayEffectHandle Handle) const
```

AST · строки 2640–2651

```
2642 Перебор — for (const FGameplayEffectAttributeCaptureSpec& CaptureSpec : SourceAttributes)
2644   Вызывает CaptureSpec.UnregisterLinkedAggregatorCallback(Handle)
2647 Перебор — for (const FGameplayEffectAttributeCaptureSpec& CaptureSpec : TargetAttributes)
2649   Вызывает CaptureSpec.UnregisterLinkedAggregatorCallback(Handle)
```

<a id="sym-614685"></a>

## FGameplayEffectAttributeCaptureSpecContainer::SwapAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2653 · function

```
void FGameplayEffectAttributeCaptureSpecContainer::SwapAggregator(FAggregatorRef From,FAggregatorRef To)
```

AST · строки 2653–2664

```
2655 Перебор — for (FGameplayEffectAttributeCaptureSpec& CaptureSpec : SourceAttributes)
2657   Вызывает CaptureSpec.SwapAggregator(From, To)
2660 Перебор — for (FGameplayEffectAttributeCaptureSpec& CaptureSpec : TargetAttributes)
2662   Вызывает CaptureSpec.SwapAggregator(From, To)
```

<a id="sym-614686"></a>

## FActiveGameplayEffect::FActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2672 · function

```
FActiveGameplayEffect::FActiveGameplayEffect(const FActiveGameplayEffect & Other)
```

AST · строки 2672–2675

```
2674 Записывает в *this значение Other
```

<a id="sym-614687"></a>

## FActiveGameplayEffect::FActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2677 · function

```
FActiveGameplayEffect::FActiveGameplayEffect(FActiveGameplayEffect && Other)
```

AST · строки 2677–2680

```
2679 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-614688"></a>

## FActiveGameplayEffect::FActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2682 · function

```
FActiveGameplayEffect::FActiveGameplayEffect(FActiveGameplayEffectHandle InHandle,const FGameplayEffectSpec & InSpec,float InCurrentWorldTime,float InStartServerWorldTime,FPredictionKey InPredictionKey)
```

AST · строки 2682–2690

```
2683 Инициализирует — : Handle(InHandle) , Spec(InSpec) , PredictionKey(InPredictionKey) , StartServerWorldTime(InStartServerWorldTime) , CachedStartServerWorldTime(InStartServerWorldTime) , StartWorldTime(InCurrentWorldTime)
2689 Пустое тело функции.
```

<a id="sym-614689"></a>

## FActiveGameplayEffect::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2692 · function

```
FActiveGameplayEffect & FActiveGameplayEffect::operator =(FActiveGameplayEffect && Other)
```

Границы Ctags · строки 2692–2726

```
2694 Объявляет — using namespace UE::GameplayEffect;
2696 Записывает в Handle значение Other.Handle
2697 Записывает в Spec значение MoveTemp(Other.Spec)
2698 Записывает в PredictionKey значение Other.PredictionKey
2699 Записывает в GrantedAbilityHandles значение MoveTemp(Other.GrantedAbilityHandles)
2700 Записывает в StartServerWorldTime значение Other.StartServerWorldTime
2701 Записывает в CachedStartServerWorldTime значение Other.CachedStartServerWorldTime
2702 Записывает в StartWorldTime значение Other.StartWorldTime
2703 Записывает в bIsInhibited значение Other.bIsInhibited
2704 Записывает в bPendingRepOnActiveGC значение Other.bPendingRepOnActiveGC
2705 Записывает в bPendingRepWhileActiveGC значение Other.bPendingRepWhileActiveGC
2706 Записывает в IsPendingRemove значение Other.IsPendingRemove
2707 Записывает в ClientCachedStackCount значение HasActiveGameplayEffectFix(EActiveGameplayEffectFix::MoveClientCachedStackCount) ? Other.ClientCachedStackCount : 0
2708 Записывает в PeriodHandle значение Other.PeriodHandle
2709 Записывает в DurationHandle значение Other.DurationHandle
2712 Записывает в EventSet значение Other.EventSet
2715 Записывает в ReplicationID значение Other.ReplicationID
2716 Записывает в ReplicationKey значение Other.ReplicationKey
2718 Если (HasActiveGameplayEffectFix(EActiveGameplayEffectFix::MostRecentArrayReplicationKey))
2720   Записывает в MostRecentArrayReplicationKey значение Other.MostRecentArrayReplicationKey
2723 Записывает в bPostPredictObject значение Other.bPostPredictObject
2725 Возвращает *this
```

<a id="sym-614690"></a>

## FActiveGameplayEffect::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2728 · function

```
FActiveGameplayEffect & FActiveGameplayEffect::operator =(const FActiveGameplayEffect & Other)
```

Границы Ctags · строки 2728–2765

```
2730 Записывает в Handle значение Other.Handle
2731 Записывает в Spec значение Other.Spec
2732 Записывает в PredictionKey значение Other.PredictionKey
2733 Записывает в GrantedAbilityHandles значение Other.GrantedAbilityHandles
2734 Записывает в StartServerWorldTime значение Other.StartServerWorldTime
2735 Записывает в CachedStartServerWorldTime значение Other.CachedStartServerWorldTime
2736 Записывает в StartWorldTime значение Other.StartWorldTime
2737 Записывает в bIsInhibited значение Other.bIsInhibited
2738 Записывает в bPendingRepOnActiveGC значение Other.bPendingRepOnActiveGC
2739 Записывает в bPendingRepWhileActiveGC значение Other.bPendingRepWhileActiveGC
2740 Записывает в IsPendingRemove значение Other.IsPendingRemove
2741 Записывает в ClientCachedStackCount значение Other.ClientCachedStackCount
2742 Записывает в PeriodHandle значение Other.PeriodHandle
2743 Записывает в DurationHandle значение Other.DurationHandle
2744 Записывает в EventSet значение Other.EventSet
2747 Объявляет — using namespace UE::GameplayEffect;
2748 Если (!HasActiveGameplayEffectFix(EActiveGameplayEffectFix::OmitPendingNextOnCopy))
2750   Записывает в PendingNext значение Other.PendingNext
2754 Записывает в ReplicationID значение Other.ReplicationID
2755 Записывает в ReplicationKey значение Other.ReplicationKey
2757 Если (HasActiveGameplayEffectFix(EActiveGameplayEffectFix::MostRecentArrayReplicationKey))
2759   Записывает в MostRecentArrayReplicationKey значение Other.MostRecentArrayReplicationKey
2762 Записывает в bPostPredictObject значение Other.bPostPredictObject
2764 Возвращает *this
```

<a id="sym-614691"></a>

## FActiveGameplayEffect::PreReplicatedRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2767 · function

```
void FActiveGameplayEffect::PreReplicatedRemove(const struct FActiveGameplayEffectsContainer & InArray)
```

AST · строки 2767–2802

```
2769 Вызывает ensureMsgf(InArray.ScopedLockCount > 0, TEXT("%hs needs to be ScopeLocked.  Previously from UAbilitySystemComponent::PreNetReceive."), __func__)
2771 Объявляет — const int32 PreRemoveIdx = this - InArray.GameplayEffects_Internal.GetData();
2772 Вызывает ensureMsgf(InArray.GameplayEffects_Internal.IsValidIndex(PreRemoveIdx), TEXT("%hs had invalid 'this' pointer which was not part of the passed-in FActiveGameplayEffectsContainer"), __func__)
2774 Если (Spec.Def == nullptr)
2776   Вызывает UE_LOGF(LogGameplayEffects, Error, "Received PreReplicatedRemove with no UGameplayEffect def.")
2777   Завершает вызов без значения
2780 Объявляет — FGameplayEffectRemovalInfo GameplayEffectRemovalInfo;
2781 Записывает в GameplayEffectRemovalInfo.ActiveEffect значение this
2782 Записывает в GameplayEffectRemovalInfo.StackCount значение ClientCachedStackCount
2783 Записывает в GameplayEffectRemovalInfo.OwningASC значение InArray.Owner
2785 Если (DurationHandle.IsValid())
2787   Объявляет — float SecondsRemaining = GetTimeRemaining(const_cast<FActiveGameplayEffectsContainer&>(InArray).GetWorldTime());
2789   Если (SecondsRemaining > 0.f)
2791     Записывает в GameplayEffectRemovalInfo.bPrematureRemoval значение true
2794 Записывает в GameplayEffectRemovalInfo.EffectContext значение Spec.GetEffectContext()
2796 Вызывает UE_VLOG_UELOG(InArray.Owner->GetOwnerActor(), LogGameplayEffects, Verbose, TEXT("%hs (Non-Auth): %s. Premature: %d Inhibited: %d. Pending( Remove: %d OnActive: %d WhileActive: %d )"), __func__, *GetDebugString(), GameplayEffectRemovalInfo.bPrematureRemoval, bIsInhibited, IsPendingRemove, bPendingRepOnActiveGC, bPendingRepWhileActiveGC)
2798 Вызывает const_cast<FActiveGameplayEffectsContainer&>(InArray).InternalOnActiveGameplayEffectRemoved(*this, !bIsInhibited, GameplayEffectRemovalInfo)
2801 Вызывает ensureMsgf(InArray.GameplayEffects_Internal.IsValidIndex(PreRemoveIdx) && &InArray.GameplayEffects_Internal[PreRemoveIdx] == this, TEXT("%hs had realloc of the array holding the item pointed to by 'this'. This will eventually crash"), __func__)
```

<a id="sym-614692"></a>

## FActiveGameplayEffect::PostReplicatedAdd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2804 · function

```
void FActiveGameplayEffect::PostReplicatedAdd(const struct FActiveGameplayEffectsContainer & InArray)
```

AST · строки 2804–2889

```
2806 Вызывает ensureMsgf(InArray.ScopedLockCount > 0, TEXT("%hs needs to be ScopeLocked.  Previously from UAbilitySystemComponent::PreNetReceive."), __func__)
2808 Объявляет — const int32 PreAddIdx = this - InArray.GameplayEffects_Internal.GetData();
2809 Вызывает ensureMsgf(InArray.GameplayEffects_Internal.IsValidIndex(PreAddIdx), TEXT("%hs had invalid 'this' pointer which was not part of the passed-in FActiveGameplayEffectsContainer"), __func__)
2811 Если (Spec.Def == nullptr)
2813   Вызывает UE_LOGF(LogGameplayEffects, Error, "FActiveGameplayEffect::PostReplicatedAdd Received ReplicatedGameplayEffect with no UGameplayEffect def. (%ls)", *Spec.GetEffectContext().ToString())
2814   Завершает вызов без значения
2817 Если (Spec.Modifiers.Num() != Spec.Def->Modifiers.Num())
2820   Вызывает UE_LOGF(LogGameplayEffects, Error, "FActiveGameplayEffect::PostReplicatedAdd: Spec.Modifiers.Num() != Spec.Def->Modifiers.Num(). Spec: %ls", *Spec.ToSimpleString())
2821   Вызывает Spec.Modifiers.Empty()
2822   Завершает вызов без значения
2825 Объявляет — bool ShouldInvokeGameplayCueEvents = true;
2826 Записывает в bPostPredictObject значение PredictionKey.IsLocalClientKey()
2827 Если (bPostPredictObject)
2831   Если (InArray.HasPredictedEffectWithPredictedKey(PredictionKey))
2833     Записывает в ShouldInvokeGameplayCueEvents значение false
2837 Записывает в bPendingRepOnActiveGC значение false
2840 Если (InArray.IsServerWorldTimeAvailable())
2842   Объявляет — static const float MAX_DELTA_TIME = 3.f;
2845   Объявляет — float WorldTimeSeconds = InArray.GetWorldTime();
2846   Объявляет — float ServerWorldTime = InArray.GetServerWorldTime();
2848   Объявляет — float DeltaServerWorldTime = ServerWorldTime - StartServerWorldTime;
2851   Вызывает RecomputeStartWorldTime(WorldTimeSeconds, ServerWorldTime)
2852   Записывает в CachedStartServerWorldTime значение StartServerWorldTime
2855   Если (ShouldInvokeGameplayCueEvents)
2858     Записывает в bPendingRepOnActiveGC значение (ServerWorldTime > 0 && FMath::Abs(DeltaServerWorldTime) < MAX_DELTA_TIME)
2862 Если (ShouldInvokeGameplayCueEvents)
2864   Записывает в bPendingRepWhileActiveGC значение true
2868 Записывает в ClientCachedStackCount значение Spec.GetStackCount()
2871 Записывает в Handle значение FActiveGameplayEffectHandle::GenerateNewHandle(InArray.Owner)
2873 Вызывает UE_VLOG_UELOG( IsValid(InArray.Owner) ? InArray.Owner->GetOwnerActor() : nullptr, LogGameplayEffects, Verbose, TEXT("%s (Non-Auth): %s. Pending( OnActive: %d WhileActive: %d )"), ANSI_TO_TCHAR(__func__), *GetDebugString(), bPendingRepOnActiveGC, bPendingRepWhileActiveGC)
2884 Объявляет — constexpr bool bInvokePredictedEffects = false;
2885 Вызывает const_cast<FActiveGameplayEffectsContainer&>(InArray).InternalOnActiveGameplayEffectAdded(*this, bInvokePredictedEffects)
2888 Вызывает ensureMsgf(InArray.GameplayEffects_Internal.IsValidIndex(PreAddIdx) && &InArray.GameplayEffects_Internal[PreAddIdx] == this, TEXT("%hs had realloc of the array holding the item pointed to by 'this'. This will eventually crash"), __func__)
```

<a id="sym-614693"></a>

## FActiveGameplayEffect::PostReplicatedChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2891 · function

```
void FActiveGameplayEffect::PostReplicatedChange(const struct FActiveGameplayEffectsContainer & InArray)
```

AST · строки 2891–2940

```
2893 Вызывает ensureMsgf(InArray.ScopedLockCount > 0, TEXT("%hs needs to be ScopeLocked.  Previously from UAbilitySystemComponent::PreNetReceive."), __func__)
2895 Объявляет — const int32 PreChangeIdx = this - InArray.GameplayEffects_Internal.GetData();
2896 Вызывает ensureMsgf(InArray.GameplayEffects_Internal.IsValidIndex(PreChangeIdx), TEXT("%hs had invalid 'this' pointer which was not part of the passed-in FActiveGameplayEffectsContainer"), __func__)
2898 Если (Spec.Def == nullptr)
2900   Вызывает UE_LOGF(LogGameplayEffects, Error, "FActiveGameplayEffect::PostReplicatedChange Received ReplicatedGameplayEffect with no UGameplayEffect def. (%ls)", *Spec.GetEffectContext().ToString())
2901   Завершает вызов без значения
2904 Если (Spec.Modifiers.Num() != Spec.Def->Modifiers.Num())
2907   Вызывает Spec.Modifiers.Empty()
2908   Завершает вызов без значения
2911 Вызывает UE_VLOG_UELOG(InArray.Owner->GetOwnerActor(), LogGameplayEffects, Verbose, TEXT("%hs (Non-Auth): %s. Pending( OnActive: %d. WhileActive: %d )"), __func__, *GetDebugString(), bPendingRepOnActiveGC, bPendingRepWhileActiveGC)
2914 Если (CachedStartServerWorldTime != StartServerWorldTime)
2916   Вызывает RecomputeStartWorldTime(InArray)
2917   Записывает в CachedStartServerWorldTime значение StartServerWorldTime
2920   Вызывает const_cast<FActiveGameplayEffectsContainer&>(InArray).OnDurationChange(*this)
2923 Объявляет — int32 StackCount = Spec.GetStackCount();
2924 Если (ClientCachedStackCount != StackCount)
2928   Вызывает const_cast<FActiveGameplayEffectsContainer&>(InArray).OnStackCountChange(*this, ClientCachedStackCount, StackCount)
2929   Записывает в ClientCachedStackCount значение StackCount
2931 Иначе
2935   Вызывает const_cast<FActiveGameplayEffectsContainer&>(InArray).UpdateAllAggregatorModMagnitudes(*this)
2939 Вызывает ensureMsgf(InArray.GameplayEffects_Internal.IsValidIndex(PreChangeIdx) && &InArray.GameplayEffects_Internal[PreChangeIdx] == this, TEXT("%hs had realloc of the array holding the item pointed to by 'this'. This will eventually crash"), __func__)
```

<a id="sym-614694"></a>

## FActiveGameplayEffect::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2942 · function

```
FString FActiveGameplayEffect::GetDebugString()
```

AST · строки 2942–2945

```
2944 Возвращает FString::Printf(TEXT("Def: %s. Handle: %s. PredictionKey: %s"), *GetNameSafe(Spec.Def), *Handle.ToString(), *PredictionKey.ToString())
```

<a id="sym-614695"></a>

## FActiveGameplayEffect::RecomputeStartWorldTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2947 · function

```
void FActiveGameplayEffect::RecomputeStartWorldTime(const FActiveGameplayEffectsContainer & InArray)
```

AST · строки 2947–2950

```
2949 Вызывает RecomputeStartWorldTime(InArray.GetWorldTime(), InArray.GetServerWorldTime())
```

<a id="sym-614696"></a>

## FActiveGameplayEffect::RecomputeStartWorldTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2952 · function

```
void FActiveGameplayEffect::RecomputeStartWorldTime(const float WorldTime,const float ServerWorldTime)
```

AST · строки 2952–2955

```
2954 Записывает в StartWorldTime значение WorldTime - (ServerWorldTime - StartServerWorldTime)
```

<a id="sym-614697"></a>

## FActiveGameplayEffectsContainer::FActiveGameplayEffectsContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2963 · function

```
FActiveGameplayEffectsContainer::FActiveGameplayEffectsContainer()
```

AST · строки 2963–2973

```
2964 Инициализирует — : Owner(nullptr) , OwnerIsNetAuthority(false) , ScopedLockCount(0) , PendingRemoves(0) , PendingGameplayEffectHead(nullptr) , bIsUsingReplicationCondition(false)
2971 Записывает в PendingGameplayEffectNext значение &PendingGameplayEffectHead
2972 Вызывает SetDeltaSerializationEnabled(true)
```

<a id="sym-614698"></a>

## FActiveGameplayEffectsContainer::~FActiveGameplayEffectsContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 2976 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FActiveGameplayEffectsContainer::~FActiveGameplayEffectsContainer()
```

AST · строки 2976–3026

```
2978 Объявляет — using namespace UE::GameplayEffect;
2980 Если (CVarFixAllPendingGameplayEffectsHeadNextsAtTeardown.GetValueOnAnyThread())
2982   Если (HasActiveGameplayEffectFix(EActiveGameplayEffectFix::CleanupAllPendingActiveGEs))
2984     Цикл с условием — while (PendingGameplayEffectHead)
2986       Вызывает DeletePendingActiveGameplayEffect()
2989   Иначе
2991     Вызывает DeletePendingActiveGameplayEffect()
2994 Иначе
2996   Если (!ensureAlwaysMsgf(!PendingGameplayEffectHead || PendingGameplayEffectHead != PendingGameplayEffectHead->PendingNext, TEXT("Pending Gameplay Effect Head is pointing to the same location as Pending Next this shouldn't happen'")))
2998     Вызывает ensure(HasActiveGameplayEffectFix(EActiveGameplayEffectFix::OmitPendingNextOnCopy))
3000     Если (CVarFixPendingGameplayEffectHeadNextAtTeardown.GetValueOnAnyThread())
3003       Записывает в PendingGameplayEffectHead->PendingNext значение nullptr
3007   Если (HasActiveGameplayEffectFix(EActiveGameplayEffectFix::CleanupAllPendingActiveGEs))
3009     Цикл с условием — while (PendingGameplayEffectHead)
3011       Объявляет — FActiveGameplayEffect* Next = PendingGameplayEffectHead->PendingNext;
3012       Операция — delete PendingGameplayEffectHead
3013       Записывает в PendingGameplayEffectHead значение Next
3016   Иначе
3018     Если (PendingGameplayEffectHead)
3020       Объявляет — FActiveGameplayEffect* Next = PendingGameplayEffectHead->PendingNext;
3021       Операция — delete PendingGameplayEffectHead
3022       Записывает в PendingGameplayEffectHead значение Next
```

<a id="sym-614699"></a>

## FActiveGameplayEffectsContainer::DeletePendingActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3029 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FActiveGameplayEffectsContainer::DeletePendingActiveGameplayEffect()
```

AST · строки 3029–3058

```
3031 Объявляет — using namespace UE::GameplayEffect;
3033 Если (!PendingGameplayEffectHead)
3035   Завершает вызов без значения
3038 Если (!ensureAlwaysMsgf(PendingGameplayEffectHead != PendingGameplayEffectHead->PendingNext, TEXT("Pending Gameplay Effect Head is pointing to the same location as Pending Next this shouldn't happen'")))
3040   Вызывает ensure(HasActiveGameplayEffectFix(EActiveGameplayEffectFix::OmitPendingNextOnCopy))
3042   Если (CVarFixPendingGameplayEffectHeadNextAtTeardown.GetValueOnAnyThread())
3044     Вызывает UE_LOGF(LogGameplayEffects, Warning, "Setting PendingNext to null for pointing to self on Pending ActiveGE: %ls", *PendingGameplayEffectHead->GetDebugString())
3046     Записывает в PendingGameplayEffectHead->PendingNext значение nullptr
3050 Если (CVarFixVerboseLogDeletionOfPendingGameplayEffectsHead.GetValueOnAnyThread())
3052   Вызывает UE_LOG(LogGameplayEffects, Log, TEXT("Deleting pending gameplay effect: %s. Pending next effect: %s. Owner: %s."), *PendingGameplayEffectHead->GetDebugString(), PendingGameplayEffectHead->PendingNext ? *PendingGameplayEffectHead->PendingNext->GetDebugString() : TEXT("Next is null"), Owner ? *Owner->GetFullName() : TEXT("Owner is null"))
3055 Объявляет — FActiveGameplayEffect* Next = PendingGameplayEffectHead->PendingNext;
3056 Операция — delete PendingGameplayEffectHead
3057 Записывает в PendingGameplayEffectHead значение Next
```

<a id="sym-614700"></a>

## FActiveGameplayEffectsContainer::RegisterWithOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3060 · function

```
void FActiveGameplayEffectsContainer::RegisterWithOwner(UAbilitySystemComponent * InOwner)
```

AST · строки 3060–3067

```
3062 Если (Owner != InOwner && InOwner != nullptr)
3064   Записывает в Owner значение InOwner
3065   Записывает в OwnerIsNetAuthority значение Owner->IsOwnerActorAuthoritative()
```

<a id="sym-614701"></a>

## FActiveGameplayEffectsContainer::PredictivelyExecuteEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3069 · function

```
void FActiveGameplayEffectsContainer::PredictivelyExecuteEffectSpec(FGameplayEffectSpec & Spec,FPredictionKey PredictionKey,const bool bPredictGameplayCues)
```

AST · строки 3069–3207

```
3071 Если (!Owner)
3073   Завершает вызов без значения
3076 Если (!PredictionKey.IsValidForMorePrediction())
3078   Завершает вызов без значения
3083 Объявляет — const bool bNotInstantEffect = (Spec.GetDuration() > UGameplayEffect::INSTANT_APPLICATION);
3084 Объявляет — const bool bNoPeriodEffect = (Spec.GetPeriod() != UGameplayEffect::NO_PERIOD);
3085 Если (bNotInstantEffect && bNoPeriodEffect)
3087   Завершает вызов без значения
3090 Объявляет — FGameplayEffectSpec& SpecToUse = Spec;
3095 Вызывает SpecToUse.CapturedTargetTags.GetActorTags().Reset()
3096 Вызывает Owner->GetOwnedGameplayTags(SpecToUse.CapturedTargetTags.GetActorTags())
3098 Вызывает SpecToUse.CalculateModifierMagnitudes()
3105 Объявляет — bool ModifierSuccessfullyExecuted = false;
3107 Вызывает ensureMsgf(SpecToUse.Modifiers.Num() == SpecToUse.Def->Modifiers.Num(), TEXT("GE Spec %s modifiers did not match the Definition.  This indicates an error much earlier (when setting up the GESpec)"), *SpecToUse.ToSimpleString())
3108 Цикл — for (int32 ModIdx = 0; ModIdx < SpecToUse.Modifiers.Num(); ++ModIdx)
3110   Объявляет — const FGameplayModifierInfo& ModDef = SpecToUse.Def->Modifiers[ModIdx];
3112   Если (UE::GameplayEffect::bUseModifierTagRequirementsOnAllGameplayEffects)
3116     Если (!ModDef.SourceTags.IsEmpty() && !ModDef.SourceTags.RequirementsMet(Spec.CapturedSourceTags.GetActorTags()))
3118       Переходит к следующей итерации — continue;
3121     Если (!ModDef.TargetTags.IsEmpty() && !ModDef.TargetTags.RequirementsMet(Spec.CapturedTargetTags.GetActorTags()))
3123       Переходит к следующей итерации — continue;
3127   Объявляет — FGameplayModifierEvaluatedData EvalData(ModDef.Attribute, ModDef.ModifierOp, SpecToUse.GetModifierMagnitude(ModIdx));
3128   Обновляет ModifierSuccessfullyExecuted операцией |= с InternalExecuteMod(SpecToUse, EvalData)
3136 Объявляет — bool GameplayCuesWereManuallyHandled = false;
3138 Перебор — for (const FGameplayEffectExecutionDefinition& CurExecDef : SpecToUse.Def->Executions)
3140   Если (CurExecDef.CalculationClass)
3142     Объявляет — const UGameplayEffectExecutionCalculation* ExecCDO = CurExecDef.CalculationClass->GetDefaultObject<UGameplayEffectExecutionCalculation>();
3143     Вызывает check(ExecCDO)
3146     Объявляет — FGameplayEffectCustomExecutionParameters ExecutionParams(SpecToUse, CurExecDef.CalculationModifiers, Owner, CurExecDef.PassedInTags, PredictionKey);
3147     Объявляет — FGameplayEffectCustomExecutionOutput ExecutionOutput;
3148     Вызывает ExecCDO->Execute(ExecutionParams, ExecutionOutput)
3151     Объявляет — TArray<FGameplayModifierEvaluatedData>& OutModifiers = ExecutionOutput.GetOutputModifiersRef();
3153     Объявляет — const bool bApplyStackCountToEmittedMods = !ExecutionOutput.IsStackCountHandledManually();
3154     Объявляет — const int32 SpecStackCount = SpecToUse.GetStackCount();
3156     Перебор — for (FGameplayModifierEvaluatedData& CurExecMod : OutModifiers)
3159       Если (bApplyStackCountToEmittedMods && SpecStackCount > 1)
3161         Записывает в CurExecMod.Magnitude значение GameplayEffectUtilities::ComputeStackedModifierMagnitude(CurExecMod.Magnitude, SpecStackCount, CurExecMod.ModifierOp)
3163       Обновляет ModifierSuccessfullyExecuted операцией |= с InternalExecuteMod(SpecToUse, CurExecMod)
3167     Если (ExecutionOutput.AreGameplayCuesHandledManually())
3169       Записывает в GameplayCuesWereManuallyHandled значение true
3177 Если (bPredictGameplayCues)
3180   Объявляет — const bool bHasModifiers = SpecToUse.Modifiers.Num() > 0;
3181   Объявляет — const bool bHasExecutions = SpecToUse.Def->Executions.Num() > 0;
3182   Объявляет — const bool bHasModifiersOrExecutions = bHasModifiers || bHasExecutions;
3185   Объявляет — bool InvokeGameplayCueExecute = (!bHasModifiersOrExecutions) || !Spec.Def->bRequireModifierSuccessToTriggerCues;
3187   Если (bHasModifiersOrExecutions && ModifierSuccessfullyExecuted)
3189     Записывает в InvokeGameplayCueExecute значение true
3193   Если (GameplayCuesWereManuallyHandled)
3195     Записывает в InvokeGameplayCueExecute значение false
3198   Если (InvokeGameplayCueExecute && SpecToUse.Def->GameplayCues.Num())
3202     Вызывает UE_LOGF(LogGameplayEffects, Log, "Invoking Execute GameplayCue for %ls", *SpecToUse.ToSimpleString())
3204     Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->InvokeGameplayCueExecuted_FromSpec(Owner, SpecToUse, PredictionKey)
```

<a id="sym-614702"></a>

## FActiveGameplayEffectsContainer::ExecuteActiveEffectsFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3210 · function

```
void FActiveGameplayEffectsContainer::ExecuteActiveEffectsFrom(FGameplayEffectSpec & Spec,FPredictionKey PredictionKey)
```

AST · строки 3210–3370

```
3212 Ветка препроцессора — #if WITH_SERVER_CODE
3213   Вызывает SCOPE_CYCLE_COUNTER(STAT_ExecuteActiveEffectsFrom)
3216 Если (!Owner)
3218   Завершает вызов без значения
3221 Объявляет — FGameplayEffectSpec& SpecToUse = Spec;
3226 Вызывает SpecToUse.CapturedTargetTags.GetActorTags().Reset()
3227 Вызывает Owner->GetOwnedGameplayTags(SpecToUse.CapturedTargetTags.GetActorTags())
3229 Вызывает SpecToUse.CalculateModifierMagnitudes()
3236 Объявляет — bool ModifierSuccessfullyExecuted = false;
3238 Вызывает ensureMsgf(SpecToUse.Modifiers.Num() == SpecToUse.Def->Modifiers.Num(), TEXT("GE Spec %s modifiers did not match the Definition.  This indicates an error much earlier (when setting up the GESpec)"), *SpecToUse.ToSimpleString())
3239 Цикл — for (int32 ModIdx = 0; ModIdx < SpecToUse.Modifiers.Num(); ++ModIdx)
3241   Объявляет — const FGameplayModifierInfo& ModDef = SpecToUse.Def->Modifiers[ModIdx];
3243   Если (UE::GameplayEffect::bUseModifierTagRequirementsOnAllGameplayEffects)
3247     Если (!ModDef.SourceTags.IsEmpty() && !ModDef.SourceTags.RequirementsMet(Spec.CapturedSourceTags.GetActorTags()))
3249       Переходит к следующей итерации — continue;
3252     Если (!ModDef.TargetTags.IsEmpty() && !ModDef.TargetTags.RequirementsMet(Spec.CapturedTargetTags.GetActorTags()))
3254       Переходит к следующей итерации — continue;
3258   Объявляет — FGameplayModifierEvaluatedData EvalData(ModDef.Attribute, ModDef.ModifierOp, SpecToUse.GetModifierMagnitude(ModIdx));
3259   Обновляет ModifierSuccessfullyExecuted операцией |= с InternalExecuteMod(SpecToUse, EvalData)
3267 Объявляет — TArray< FGameplayEffectSpecHandle, TInlineAllocator<4> > ConditionalEffectSpecs;
3269 Объявляет — bool GameplayCuesWereManuallyHandled = false;
3271 Перебор — for (const FGameplayEffectExecutionDefinition& CurExecDef : SpecToUse.Def->Executions)
3273   Объявляет — bool bRunConditionalEffects = true;
3275   Если (CurExecDef.CalculationClass)
3277     Объявляет — const UGameplayEffectExecutionCalculation* ExecCDO = CurExecDef.CalculationClass->GetDefaultObject<UGameplayEffectExecutionCalculation>();
3278     Вызывает check(ExecCDO)
3281     Объявляет — FGameplayEffectCustomExecutionParameters ExecutionParams(SpecToUse, CurExecDef.CalculationModifiers, Owner, CurExecDef.PassedInTags, PredictionKey);
3282     Объявляет — FGameplayEffectCustomExecutionOutput ExecutionOutput;
3283     Вызывает ExecCDO->Execute(ExecutionParams, ExecutionOutput)
3285     Записывает в bRunConditionalEffects значение ExecutionOutput.ShouldTriggerConditionalGameplayEffects()
3288     Объявляет — TArray<FGameplayModifierEvaluatedData>& OutModifiers = ExecutionOutput.GetOutputModifiersRef();
3290     Объявляет — const bool bApplyStackCountToEmittedMods = !ExecutionOutput.IsStackCountHandledManually();
3291     Объявляет — const int32 SpecStackCount = SpecToUse.GetStackCount();
3293     Перебор — for (FGameplayModifierEvaluatedData& CurExecMod : OutModifiers)
3296       Если (bApplyStackCountToEmittedMods && SpecStackCount > 1)
3298         Записывает в CurExecMod.Magnitude значение GameplayEffectUtilities::ComputeStackedModifierMagnitude(CurExecMod.Magnitude, SpecStackCount, CurExecMod.ModifierOp)
3300       Обновляет ModifierSuccessfullyExecuted операцией |= с InternalExecuteMod(SpecToUse, CurExecMod)
3304     Если (ExecutionOutput.AreGameplayCuesHandledManually())
3306       Записывает в GameplayCuesWereManuallyHandled значение true
3310   Если (bRunConditionalEffects)
3313     Перебор — for (const FConditionalGameplayEffect& ConditionalEffect : CurExecDef.ConditionalGameplayEffects)
3315       Если (ConditionalEffect.CanApply(SpecToUse.CapturedSourceTags.GetActorTags(), SpecToUse.GetLevel()))
3317         Объявляет — FGameplayEffectSpecHandle SpecHandle = ConditionalEffect.CreateSpec(SpecToUse.GetEffectContext(), SpecToUse.GetLevel());
3318         Если (SpecHandle.IsValid())
3320           Вызывает ConditionalEffectSpecs.Add(SpecHandle)
3332 Объявляет — const bool bHasModifiers = SpecToUse.Modifiers.Num() > 0;
3333 Объявляет — const bool bHasExecutions = SpecToUse.Def->Executions.Num() > 0;
3334 Объявляет — const bool bHasModifiersOrExecutions = bHasModifiers || bHasExecutions;
3337 Объявляет — bool InvokeGameplayCueExecute = (!bHasModifiersOrExecutions) || !Spec.Def->bRequireModifierSuccessToTriggerCues;
3339 Если (bHasModifiersOrExecutions && ModifierSuccessfullyExecuted)
3341   Записывает в InvokeGameplayCueExecute значение true
3345 Если (GameplayCuesWereManuallyHandled)
3347   Записывает в InvokeGameplayCueExecute значение false
3350 Если (InvokeGameplayCueExecute && SpecToUse.Def->GameplayCues.Num())
3354   Вызывает UE_LOGF(LogGameplayEffects, Log, "Invoking Execute GameplayCue for %ls", *SpecToUse.ToSimpleString())
3356   Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->InvokeGameplayCueExecuted_FromSpec(Owner, SpecToUse, PredictionKey)
3360 Перебор — for (const FGameplayEffectSpecHandle& TargetSpec : ConditionalEffectSpecs)
3362   Если (TargetSpec.IsValid())
3364     Вызывает Owner->ApplyGameplayEffectSpecToSelf(*TargetSpec.Data.Get(), PredictionKey)
3369 Вызывает Spec.Def->OnExecuted(*this, Spec, PredictionKey)
```

<a id="sym-614703"></a>

## FActiveGameplayEffectsContainer::ExecutePeriodicGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3372 · function

```
void FActiveGameplayEffectsContainer::ExecutePeriodicGameplayEffect(FActiveGameplayEffectHandle Handle)
```

AST · строки 3372–3382

```
3374 Вызывает GAMEPLAYEFFECT_SCOPE_LOCK()
3376 Объявляет — FActiveGameplayEffect* ActiveEffect = GetActiveGameplayEffect(Handle);
3378 Если (ActiveEffect != nullptr)
3380   Вызывает InternalExecutePeriodicGameplayEffect(*ActiveEffect)
```

<a id="sym-614704"></a>

## FActiveGameplayEffectsContainer::GetActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3384 · function

```
FActiveGameplayEffect * FActiveGameplayEffectsContainer::GetActiveGameplayEffect(const FActiveGameplayEffectHandle Handle)
```

AST · строки 3384–3394

```
3386 Перебор — for (FActiveGameplayEffect& Effect : this)
3388   Если (Effect.Handle == Handle)
3390     Возвращает &Effect
3393 Возвращает nullptr
```

<a id="sym-614705"></a>

## FActiveGameplayEffectsContainer::GetActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3396 · function

```
const FActiveGameplayEffect * FActiveGameplayEffectsContainer::GetActiveGameplayEffect(const FActiveGameplayEffectHandle Handle) const
```

AST · строки 3396–3406

```
3398 Перебор — for (const FActiveGameplayEffect& Effect : this)
3400   Если (Effect.Handle == Handle)
3402     Возвращает &Effect
3405 Возвращает nullptr
```

<a id="sym-614706"></a>

## FActiveGameplayEffectsContainer::FindOrCreateAttributeAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3408 · function

```
FAggregatorRef & FActiveGameplayEffectsContainer::FindOrCreateAttributeAggregator(const FGameplayAttribute & Attribute)
```

Границы Ctags · строки 3408–3433

```
3410 Объявляет — FAggregatorRef* RefPtr = AttributeAggregatorMap.Find(Attribute);
3411 Если (RefPtr)
3413   Возвращает *RefPtr
3417 Объявляет — float CurrentBaseValueOfProperty = Owner->GetNumericAttributeBase(Attribute);
3418 Вызывает UE_LOGF(LogGameplayEffects, Log, "Creating new entry in AttributeAggregatorMap for %ls. CurrentValue: %.2f", *Attribute.GetName(), CurrentBaseValueOfProperty)
3420 Объявляет — FAggregator* NewAttributeAggregator = new FAggregator(CurrentBaseValueOfProperty);
3422 Если (Attribute.IsSystemAttribute() == false)
3424   Вызывает NewAttributeAggregator->OnDirty.AddUObject(Owner, &UAbilitySystemComponent::OnAttributeAggregatorDirty, Attribute, false)
3425   Вызывает NewAttributeAggregator->OnDirtyRecursive.AddUObject(Owner, &UAbilitySystemComponent::OnAttributeAggregatorDirty, Attribute, true)
3428   Объявляет — const UAttributeSet* Set = Owner->GetAttributeSubobject(Attribute.GetAttributeSetClass());
3429   Вызывает Set->OnAttributeAggregatorCreated(Attribute, NewAttributeAggregator)
3432 Возвращает AttributeAggregatorMap.Add(Attribute, FAggregatorRef(NewAttributeAggregator))
```

<a id="sym-614707"></a>

## FActiveGameplayEffectsContainer::CleanupAttributeAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3435 · function

```
void FActiveGameplayEffectsContainer::CleanupAttributeAggregator(const FGameplayAttribute & Attribute)
```

AST · строки 3435–3450

```
3437 Объявляет — FAggregatorRef* RefPtr = AttributeAggregatorMap.Find(Attribute);
3438 Если (RefPtr)
3440   Вызывает UE_LOGF(LogGameplayEffects, Log, "Removing entry in AttributeAggregatorMap for %ls.", *Attribute.GetName())
3443   Вызывает RefPtr->Data->OnDirty.RemoveAll(Owner)
3444   Вызывает RefPtr->Data->OnDirtyRecursive.RemoveAll(Owner)
3448   Вызывает AttributeAggregatorMap.Remove(Attribute)
```

<a id="sym-614708"></a>

## FActiveGameplayEffectsContainer::OnAttributeAggregatorDirty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3452 · function

```
void FActiveGameplayEffectsContainer::OnAttributeAggregatorDirty(FAggregator * Aggregator,FGameplayAttribute Attribute,bool bFromRecursiveCall)
```

AST · строки 3452–3511

```
3454 Вызывает check(AttributeAggregatorMap.FindChecked(Attribute).Get() == Aggregator)
3461 Объявляет — FAggregatorEvaluateParameters EvaluationParameters;
3463 Если (Owner->IsNetSimulating())
3465   Если (FScopedAggregatorOnDirtyBatch::GlobalFromNetworkUpdate && Aggregator->NetUpdateID != FScopedAggregatorOnDirtyBatch::NetUpdateID)
3487     Если (!FGameplayAttribute::IsGameplayAttributeDataProperty(Attribute.GetUProperty()))
3490       Объявляет — const float FinalValue = Owner->GetNumericAttribute(Attribute);
3491       Объявляет — const float BaseValue = Aggregator->ReverseEvaluate(FinalValue, EvaluationParameters);
3492       Вызывает UE_LOGF(LogGameplayEffects, Log, "Reverse Evaluated %ls. FinalValue: %.2f  BaseValue: %2.f.  Setting BaseValue.  (Role: %ls)", *Attribute.GetName(), FinalValue, BaseValue, *UEnum::GetValueAsString(Owner->GetOwnerRole()))
3494       Вызывает Aggregator->SetBaseValue(BaseValue, false)
3497     Записывает в Aggregator->NetUpdateID значение FScopedAggregatorOnDirtyBatch::NetUpdateID
3500   Записывает в EvaluationParameters.IncludePredictiveMods значение true
3503 Объявляет — const float NewValue = Aggregator->Evaluate(EvaluationParameters);
3504 Если (EvaluationParameters.IncludePredictiveMods)
3506   Объявляет — const float OldValue = Owner->GetNumericAttribute(Attribute);
3507   Вызывает UE_LOGF(LogGameplayEffects, Log, "[%ls] Aggregator Evaluated %ls. OldValue: %.2f  NewValue: %.2f", *UEnum::GetValueAsString(Owner->GetOwnerRole()), *Attribute.GetName(), OldValue, NewValue)
3510 Вызывает InternalUpdateNumericalAttribute(Attribute, NewValue, nullptr, bFromRecursiveCall)
```

<a id="sym-614709"></a>

## FActiveGameplayEffectsContainer::OnMagnitudeDependencyChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3513 · function

```
void FActiveGameplayEffectsContainer::OnMagnitudeDependencyChange(FActiveGameplayEffectHandle Handle,const FAggregator * ChangedAgg)
```

AST · строки 3513–3570

```
3515 Если (Handle.IsValid())
3517   Вызывает GAMEPLAYEFFECT_SCOPE_LOCK()
3518   Объявляет — FActiveGameplayEffect* ActiveEffect = GetActiveGameplayEffect(Handle);
3519   Если (ActiveEffect)
3523     Объявляет — FGameplayEffectSpec& Spec = ActiveEffect->Spec;
3526     Объявляет — const bool MustUpdateAttributeAggregators = (ActiveEffect->bIsInhibited == false && (Spec.GetPeriod() <= UGameplayEffect::NO_PERIOD));
3530     Объявляет — TSet<FGameplayAttribute> AttributesToUpdate;
3532     Объявляет — bool bMarkedDirty = false;
3535     Цикл — for(int32 ModIdx = 0; ModIdx < Spec.Modifiers.Num(); ++ModIdx)
3537       Объявляет — const FGameplayModifierInfo& ModDef = Spec.Def->Modifiers[ModIdx];
3538       Объявляет — FModifierSpec& ModSpec = Spec.Modifiers[ModIdx];
3540       Объявляет — float RecalculatedMagnitude = 0.f;
3541       Если (ModDef.ModifierMagnitude.AttemptRecalculateMagnitudeFromDependentAggregatorChange(Spec, RecalculatedMagnitude, ChangedAgg))
3545         Если (!bMarkedDirty)
3547           Записывает в bMarkedDirty значение true
3548           Объявляет — AActor* OwnerActor = Owner ? Owner->GetOwnerActor() : nullptr;
3549           Если (IsNetAuthority() && OwnerActor)
3551             Вызывает OwnerActor->FlushNetDormancy()
3553           Вызывает MarkItemDirty(*ActiveEffect)
3556         Записывает в ModSpec.EvaluatedMagnitude значение RecalculatedMagnitude
3559         Если (MustUpdateAttributeAggregators)
3561           Вызывает AttributesToUpdate.Add(ModDef.Attribute)
3567     Вызывает UpdateAggregatorModMagnitudes(AttributesToUpdate, *ActiveEffect)
```

<a id="sym-614710"></a>

## FActiveGameplayEffectsContainer::OnStackCountChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3572 · function

```
void FActiveGameplayEffectsContainer::OnStackCountChange(FActiveGameplayEffect & ActiveEffect,int32 OldStackCount,int32 NewStackCount)
```

AST · строки 3572–3591

```
3574 Вызывает UE_VLOG_UELOG(Owner->GetOwnerActor(), LogGameplayEffects, Verbose, TEXT("OnStackCountChange: %s. OldStackCount: %d. NewStackCount: %d"), *ActiveEffect.GetDebugString(), OldStackCount, NewStackCount)
3576 Вызывает MarkItemDirty(ActiveEffect)
3577 Если (OldStackCount != NewStackCount)
3580   Вызывает UpdateAllAggregatorModMagnitudes(ActiveEffect)
3583 Если (ActiveEffect.Spec.Def != nullptr)
3585   Вызывает Owner->NotifyTagMap_StackCountChange(ActiveEffect.Spec.Def->GetGrantedTags())
3588 Вызывает Owner->NotifyTagMap_StackCountChange(ActiveEffect.Spec.DynamicGrantedTags)
3590 Вызывает ActiveEffect.EventSet.OnStackChanged.Broadcast(ActiveEffect.Handle, ActiveEffect.Spec.GetStackCount(), OldStackCount)
```

<a id="sym-614711"></a>

## FActiveGameplayEffectsContainer::OnPredictiveGameplayEffectStackCaughtUp

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3593 · function

```
void FActiveGameplayEffectsContainer::OnPredictiveGameplayEffectStackCaughtUp(FActiveGameplayEffectHandle Handle)
```

AST · строки 3593–3614

```
3595 Объявляет — const FActiveGameplayEffect* ActiveGE = GetActiveGameplayEffect(Handle);
3596 Если (ActiveGE)
3598   Объявляет — const int32 CurrentStackCount = ActiveGE->Spec.GetStackCount();
3599   Объявляет — const int32 LastServerReplicatedStackCount = ActiveGE->ClientCachedStackCount;
3602   Объявляет — const int32 DeltaStacks = CurrentStackCount - LastServerReplicatedStackCount;
3603   Если (DeltaStacks != 0)
3606     Вызывает ensure(CurrentStackCount > LastServerReplicatedStackCount)
3610     Вызывает Owner->RemoveActiveGameplayEffect_AllowClientRemoval(Handle, DeltaStacks)
3611     Вызывает UE_LOGF(LogGameplayEffects, Log, "Removing local predicted stacks [%d] in %s. Last Client's stack count [%d] and Current stack count [%d]", DeltaStacks, __func__, LastServerReplicatedStackCount, CurrentStackCount)
```

<a id="sym-614712"></a>

## FActiveGameplayEffectsContainer::OnDurationChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3617 · function

```
void FActiveGameplayEffectsContainer::OnDurationChange(FActiveGameplayEffect & Effect)
```

AST · строки 3617–3621

```
3619 Вызывает Effect.EventSet.OnTimeChanged.Broadcast(Effect.Handle, Effect.StartWorldTime, Effect.GetDuration())
3620 Вызывает Owner->OnGameplayEffectDurationChange(Effect)
```

<a id="sym-614713"></a>

## FActiveGameplayEffectsContainer::UpdateAllAggregatorModMagnitudes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3623 · function

```
void FActiveGameplayEffectsContainer::UpdateAllAggregatorModMagnitudes(FActiveGameplayEffect & ActiveEffect)
```

AST · строки 3623–3654

```
3626 Если (ActiveEffect.Spec.GetPeriod() > UGameplayEffect::NO_PERIOD)
3628   Завершает вызов без значения
3632 Если (ActiveEffect.bIsInhibited)
3634   Завершает вызов без значения
3637 Объявляет — const FGameplayEffectSpec& Spec = ActiveEffect.Spec;
3639 Если (Spec.Def == nullptr)
3641   Вызывает UE_LOGF(LogGameplayEffects, Error, "UpdateAllAggregatorModMagnitudes called with no UGameplayEffect def.")
3642   Завершает вызов без значения
3645 Объявляет — TSet<FGameplayAttribute> AttributesToUpdate;
3647 Цикл — for (int32 ModIdx = 0; ModIdx < Spec.Modifiers.Num(); ++ModIdx)
3649   Объявляет — const FGameplayModifierInfo& ModDef = Spec.Def->Modifiers[ModIdx];
3650   Вызывает AttributesToUpdate.Add(ModDef.Attribute)
3653 Вызывает UpdateAggregatorModMagnitudes(AttributesToUpdate, ActiveEffect)
```

<a id="sym-614714"></a>

## FActiveGameplayEffectsContainer::UpdateAggregatorModMagnitudes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3656 · function

```
void FActiveGameplayEffectsContainer::UpdateAggregatorModMagnitudes(const TSet<FGameplayAttribute> & AttributesToUpdate,FActiveGameplayEffect & ActiveEffect)
```

AST · строки 3656–3673

```
3658 Объявляет — const FGameplayEffectSpec& Spec = ActiveEffect.Spec;
3659 Перебор — for (const FGameplayAttribute& Attribute : AttributesToUpdate)
3662   Если (!Owner || Owner->HasAttributeSetForAttribute(Attribute) == false)
3664     Переходит к следующей итерации — continue;
3667   Объявляет — FAggregator* Aggregator = FindOrCreateAttributeAggregator(Attribute).Get();
3668   Вызывает check(Aggregator)
3671   Вызывает Aggregator->UpdateAggregatorMod(ActiveEffect.Handle, Attribute, Spec, ActiveEffect.PredictionKey.WasLocallyGenerated(), ActiveEffect.Handle)
```

<a id="sym-614715"></a>

## FActiveGameplayEffectsContainer::FindStackableActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3675 · function

```
FActiveGameplayEffect * FActiveGameplayEffectsContainer::FindStackableActiveGameplayEffect(const FGameplayEffectSpec & Spec)
```

AST · строки 3675–3699

```
3677 Объявляет — FActiveGameplayEffect* StackableGE = nullptr;
3678 Объявляет — const UGameplayEffect* GEDef = Spec.Def;
3679 Объявляет — EGameplayEffectStackingType StackingType = GEDef->GetStackingType();
3681 Если ((StackingType != EGameplayEffectStackingType::None) && (GEDef->DurationPolicy != EGameplayEffectDurationType::Instant))
3686   Объявляет — UAbilitySystemComponent* SourceASC = Spec.GetContext().GetInstigatorAbilitySystemComponent();
3687   Перебор — for (FActiveGameplayEffect& ActiveEffect: this)
3690     Если (ActiveEffect.Spec.Def == Spec.Def && ((StackingType == EGameplayEffectStackingType::AggregateByTarget) || (SourceASC && SourceASC == ActiveEffect.Spec.GetContext().GetInstigatorAbilitySystemComponent())))
3692       Записывает в StackableGE значение &ActiveEffect
3693       Выходит из ближайшего цикла или switch — break;
3698 Возвращает StackableGE
```

<a id="sym-614716"></a>

## FActiveGameplayEffectsContainer::HandleActiveGameplayEffectStackOverflow

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3701 · function

```
bool FActiveGameplayEffectsContainer::HandleActiveGameplayEffectStackOverflow(const FActiveGameplayEffect & ActiveStackableGE,const FGameplayEffectSpec & OldSpec,const FGameplayEffectSpec & OverflowingSpec,FPredictionKey PredictionKey)
```

AST · строки 3701–3731

```
3703 Объявляет — const UGameplayEffect* StackedGE = OldSpec.Def;
3704 Объявляет — const bool bAllowOverflowApplication = !(StackedGE->bDenyOverflowApplication);
3707 Объявляет — using namespace UE::GameplayEffect;
3708 Объявляет — const bool bAtStackLimit = OldSpec.GetStackCount() == StackedGE->StackLimitCount;
3709 Объявляет — const bool bRefreshToLimit = !bAtStackLimit && !StackedGE->bClearStackOnOverflow && HasActiveGameplayEffectOverflowBehavior(EActiveGameplayEffectOverflowBehavior::ApplyRemainingStacksWhenOverflow);
3711 Перебор — for (TSubclassOf<UGameplayEffect> OverflowEffect : StackedGE->OverflowEffects)
3713   Если (const UGameplayEffect* CDO = OverflowEffect.GetDefaultObject())
3715     Объявляет — FGameplayEffectSpec NewGESpec;
3716     Вызывает NewGESpec.InitializeFromLinkedSpec(CDO, OverflowingSpec)
3717     Вызывает Owner->ApplyGameplayEffectSpecToSelf(NewGESpec, PredictionKey)
3722 Если (!PredictionKey.IsLocalClientKey() || IsNetAuthority())
3724   Если (!bAllowOverflowApplication && StackedGE->bClearStackOnOverflow)
3726     Вызывает Owner->RemoveActiveGameplayEffect(ActiveStackableGE.Handle)
3730 Возвращает bAllowOverflowApplication || bRefreshToLimit
```

<a id="sym-614717"></a>

## FActiveGameplayEffectsContainer::ShouldUseMinimalReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3733 · function

```
bool FActiveGameplayEffectsContainer::ShouldUseMinimalReplication()
```

AST · строки 3733–3736

```
3735 Возвращает IsNetAuthority() && (Owner->ReplicationMode == EGameplayEffectReplicationMode::Minimal || Owner->ReplicationMode == EGameplayEffectReplicationMode::Mixed)
```

<a id="sym-614718"></a>

## FActiveGameplayEffectsContainer::SetBaseAttributeValueFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3738 · function

```
void FActiveGameplayEffectsContainer::SetBaseAttributeValueFromReplication(const FGameplayAttribute & Attribute,float NewBaseValue,float OldBaseValue)
```

AST · строки 3738–3741

```
3740 Вызывает SetBaseAttributeValueFromReplication(Attribute, FGameplayAttributeData(NewBaseValue), FGameplayAttributeData(OldBaseValue))
```

<a id="sym-614719"></a>

## FActiveGameplayEffectsContainer::SetBaseAttributeValueFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3743 · function

```
void FActiveGameplayEffectsContainer::SetBaseAttributeValueFromReplication(const FGameplayAttribute & Attribute,const FGameplayAttributeData & NewValue,const FGameplayAttributeData & OldValue)
```

AST · строки 3743–3794

```
3745 Объявляет — FAggregatorRef* RefPtr = AttributeAggregatorMap.Find(Attribute);
3746 Если (RefPtr && RefPtr->Get())
3748   Объявляет — FAggregator* Aggregator = RefPtr->Get();
3749   Если (FGameplayAttribute::IsGameplayAttributeDataProperty(Attribute.GetUProperty()))
3751     Объявляет — const float ServerBaseValue = NewValue.GetBaseValue();
3752     Объявляет — const float OldBaseValue = OldValue.GetBaseValue();
3755     Объявляет — constexpr bool bDoNotExecuteCallbacksValue = false;
3756     Вызывает Aggregator->SetBaseValue(OldBaseValue, bDoNotExecuteCallbacksValue)
3759     Объявляет — FAggregatorEvaluateParameters EvaluationParameters;
3760     Записывает в EvaluationParameters.IncludePredictiveMods значение true
3761     Объявляет — float OldEvaluatedValue = Aggregator->Evaluate(EvaluationParameters);
3762     Вызывает Owner->SetNumericAttribute_Internal(Attribute, OldEvaluatedValue)
3765     Вызывает Aggregator->SetBaseValue(ServerBaseValue, bDoNotExecuteCallbacksValue)
3766     Вызывает UE_LOGF(LogGameplayEffects, Log, "SetBaseAttributeValueFromReplication [%ls]: %ls rewound to state NewBaseValue: %.2f  OldCurrentValue: %.2f", OwnerIsNetAuthority ? TEXT("Authority") : TEXT("Client"), *Attribute.AttributeName, ServerBaseValue, OldEvaluatedValue)
3769   Записывает в FScopedAggregatorOnDirtyBatch::GlobalFromNetworkUpdate значение true
3770   Вызывает OnAttributeAggregatorDirty(Aggregator, Attribute)
3771   Записывает в FScopedAggregatorOnDirtyBatch::GlobalFromNetworkUpdate значение false
3773 Иначе
3776   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
3781   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-614720"></a>

## FActiveGameplayEffectsContainer::GetAllActiveGameplayEffectSpecs

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3796 · function

```
void FActiveGameplayEffectsContainer::GetAllActiveGameplayEffectSpecs(TArray<FGameplayEffectSpec> & OutSpecCopies) const
```

AST · строки 3796–3802

```
3798 Перебор — for (const FActiveGameplayEffect& ActiveEffect : this)
3800   Вызывает OutSpecCopies.Add(ActiveEffect.Spec)
```

<a id="sym-614721"></a>

## FActiveGameplayEffectsContainer::GetGameplayEffectStartTimeAndDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3804 · function

```
void FActiveGameplayEffectsContainer::GetGameplayEffectStartTimeAndDuration(FActiveGameplayEffectHandle Handle,float & EffectStartTime,float & EffectDuration) const
```

AST · строки 3804–3823

```
3806 Записывает в EffectStartTime значение UGameplayEffect::INFINITE_DURATION
3807 Записывает в EffectDuration значение UGameplayEffect::INFINITE_DURATION
3809 Если (Handle.IsValid())
3811   Перебор — for (const FActiveGameplayEffect& ActiveEffect : this)
3813     Если (ActiveEffect.Handle == Handle)
3815       Записывает в EffectStartTime значение ActiveEffect.StartWorldTime
3816       Записывает в EffectDuration значение ActiveEffect.GetDuration()
3817       Завершает вызов без значения
3822 Вызывает UE_LOGF(LogGameplayEffects, Warning, "GetGameplayEffectStartTimeAndDuration called with invalid Handle: %ls", *Handle.ToString())
```

<a id="sym-614722"></a>

## FActiveGameplayEffectsContainer::RecomputeStartWorldTimes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3825 · function

```
void FActiveGameplayEffectsContainer::RecomputeStartWorldTimes(const float WorldTime,const float ServerWorldTime)
```

AST · строки 3825–3831

```
3827 Перебор — for (FActiveGameplayEffect& ActiveEffect : this)
3829   Вызывает ActiveEffect.RecomputeStartWorldTime(WorldTime, ServerWorldTime)
```

<a id="sym-614723"></a>

## FActiveGameplayEffectsContainer::GetGameplayEffectMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3833 · function

```
float FActiveGameplayEffectsContainer::GetGameplayEffectMagnitude(FActiveGameplayEffectHandle Handle,FGameplayAttribute Attribute) const
```

AST · строки 3833–3857

```
3835 Перебор — for (const FActiveGameplayEffect& Effect : this)
3837   Если (Effect.Handle == Handle)
3839     Цикл — for(int32 ModIdx = 0; ModIdx < Effect.Spec.Modifiers.Num(); ++ModIdx)
3841       Объявляет — const FGameplayModifierInfo& ModDef = Effect.Spec.Def->Modifiers[ModIdx];
3842       Объявляет — const FModifierSpec& ModSpec = Effect.Spec.Modifiers[ModIdx];
3844       Если (ModDef.Attribute == Attribute)
3846         Возвращает ModSpec.GetEvaluatedMagnitude()
3850     Вызывает UE_LOGF(LogGameplayEffects, Warning, "GetGameplayEffectMagnitude with Handle: %ls did not find Attribute %ls in the modifiers.", *Handle.ToString(), *Attribute.GetName())
3851     Возвращает -1.f
3855 Вызывает UE_LOGF(LogGameplayEffects, Warning, "GetGameplayEffectMagnitude called with invalid Handle: %ls", *Handle.ToString())
3856 Возвращает -1.f
```

<a id="sym-614724"></a>

## FActiveGameplayEffectsContainer::SetActiveGameplayEffectLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3859 · function

```
void FActiveGameplayEffectsContainer::SetActiveGameplayEffectLevel(FActiveGameplayEffectHandle ActiveHandle,int32 NewLevel)
```

AST · строки 3859–3876

```
3861 Перебор — for (FActiveGameplayEffect& Effect : this)
3863   Если (Effect.Handle == ActiveHandle)
3865     Если (Effect.Spec.GetLevel() != NewLevel)
3867       Вызывает Effect.Spec.SetLevel(NewLevel)
3868       Вызывает MarkItemDirty(Effect)
3870       Вызывает Effect.Spec.CalculateModifierMagnitudes()
3871       Вызывает UpdateAllAggregatorModMagnitudes(Effect)
3873     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-614725"></a>

## FActiveGameplayEffectsContainer::UpdateActiveGameplayEffectSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3878 · function

```
void FActiveGameplayEffectsContainer::UpdateActiveGameplayEffectSetByCallerMagnitude(FActiveGameplayEffectHandle ActiveHandle,const FGameplayTag & SetByCallerTag,float NewValue)
```

AST · строки 3878–3888

```
3880 Если (FActiveGameplayEffect* Effect = GetActiveGameplayEffect(ActiveHandle))
3882   Вызывает Effect->Spec.SetSetByCallerMagnitude(SetByCallerTag, NewValue)
3883   Вызывает Effect->Spec.CalculateModifierMagnitudes()
3884   Вызывает MarkItemDirty(*Effect)
3886   Вызывает UpdateAllAggregatorModMagnitudes(*Effect)
```

<a id="sym-614726"></a>

## FActiveGameplayEffectsContainer::UpdateActiveGameplayEffectSetByCallerMagnitudes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3890 · function

```
void FActiveGameplayEffectsContainer::UpdateActiveGameplayEffectSetByCallerMagnitudes(FActiveGameplayEffectHandle ActiveHandle,const TMap<FGameplayTag,float> & NewSetByCallerValues)
```

AST · строки 3890–3903

```
3892 Если (FActiveGameplayEffect* Effect = GetActiveGameplayEffect(ActiveHandle))
3894   Перебор — for (const TPair<FGameplayTag, float>& CurPair : NewSetByCallerValues)
3896     Вызывает Effect->Spec.SetSetByCallerMagnitude(CurPair.Key, CurPair.Value)
3898   Вызывает Effect->Spec.CalculateModifierMagnitudes()
3899   Вызывает MarkItemDirty(*Effect)
3901   Вызывает UpdateAllAggregatorModMagnitudes(*Effect)
```

<a id="sym-614727"></a>

## FActiveGameplayEffectsContainer::GetGameplayEffectSourceTagsFromHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3905 · function

```
const FGameplayTagContainer * FActiveGameplayEffectsContainer::GetGameplayEffectSourceTagsFromHandle(FActiveGameplayEffectHandle Handle) const
```

AST · строки 3905–3917

```
3908 Перебор — for (const FActiveGameplayEffect& Effect : this)
3910   Если (Effect.Handle == Handle)
3912     Возвращает Effect.Spec.CapturedSourceTags.GetAggregatedTags()
3916 Возвращает nullptr
```

<a id="sym-614728"></a>

## FActiveGameplayEffectsContainer::GetGameplayEffectTargetTagsFromHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3919 · function

```
const FGameplayTagContainer * FActiveGameplayEffectsContainer::GetGameplayEffectTargetTagsFromHandle(FActiveGameplayEffectHandle Handle) const
```

AST · строки 3919–3929

```
3922 Объявляет — const FActiveGameplayEffect* Effect = GetActiveGameplayEffect(Handle);
3923 Если (Effect)
3925   Возвращает Effect->Spec.CapturedTargetTags.GetAggregatedTags()
3928 Возвращает nullptr
```

<a id="sym-614729"></a>

## FActiveGameplayEffectsContainer::CaptureAttributeForGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3931 · function

```
void FActiveGameplayEffectsContainer::CaptureAttributeForGameplayEffect(OUT FGameplayEffectAttributeCaptureSpec & OutCaptureSpec)
```

AST · строки 3931–3943

```
3933 Объявляет — FAggregatorRef& AttributeAggregator = FindOrCreateAttributeAggregator(OutCaptureSpec.BackingDefinition.AttributeToCapture);
3935 Если (OutCaptureSpec.BackingDefinition.bSnapshot)
3937   Вызывает OutCaptureSpec.AttributeAggregator.TakeSnapshotOf(AttributeAggregator)
3939 Иначе
3941   Записывает в OutCaptureSpec.AttributeAggregator значение AttributeAggregator
```

<a id="sym-614730"></a>

## FActiveGameplayEffectsContainer::InternalUpdateNumericalAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3945 · function

```
void FActiveGameplayEffectsContainer::InternalUpdateNumericalAttribute(FGameplayAttribute Attribute,float NewValue,const FGameplayEffectModCallbackData * ModData,bool bFromRecursiveCall)
```

AST · строки 3945–3984

```
3947 Объявляет — const float OldValue = Owner->GetNumericAttribute(Attribute);
3948 Вызывает UE_VLOG_UELOG(Owner->GetOwnerActor(), LogGameplayEffects, Log, TEXT("[%s] InternalUpdateNumericalAttribute %s OldValue = %.2f  NewValue = %.2f."), *UEnum::GetValueAsString(Owner->GetOwnerRole()), *Attribute.GetName(), OldValue, NewValue)
3949 Вызывает Owner->SetNumericAttribute_Internal(Attribute, NewValue)
3951 Если (!bFromRecursiveCall)
3954   Записывает в NewValue значение Owner->GetNumericAttribute(Attribute)
3957   Если (ModData && CurrentModcallbackData)
3959     Вызывает UE_LOGF(LogGameplayEffects, Warning, "Had passed in ModData and cached CurrentModcallbackData in FActiveGameplayEffectsContainer::InternalUpdateNumericalAttribute. For attribute %ls on %ls.", *Attribute.GetName(), *Owner->GetFullName() )
3962   Объявляет — const FGameplayEffectModCallbackData* DataToShare = ModData ? ModData : CurrentModcallbackData;
3965   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
3970   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3983 Записывает в CurrentModcallbackData значение nullptr
```

<a id="sym-614731"></a>

## FActiveGameplayEffectsContainer::SetAttributeBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 3986 · function

```
void FActiveGameplayEffectsContainer::SetAttributeBaseValue(FGameplayAttribute Attribute,float NewBaseValue)
```

AST · строки 3986–4040

```
3988 Если (!ensureMsgf(Owner, TEXT("%hs: This ActiveGameplayEffectsContainer has an invalid owner. Unable to set attribute %s"), __FUNCTION__, *Attribute.AttributeName))
3990   Завершает вызов без значения
3993 Объявляет — const UAttributeSet* Set = Owner->GetAttributeSubobject(Attribute.GetAttributeSetClass());
3994 Если (!ensureMsgf(Set, TEXT("FActiveGameplayEffectsContainer::SetAttributeBaseValue: Unable to get attribute set for attribute %s"), *Attribute.AttributeName))
3996   Завершает вызов без значения
3999 Объявляет — float OldBaseValue = 0.0f;
4001 Вызывает Set->PreAttributeBaseChange(Attribute, NewBaseValue)
4004 Объявляет — bool bIsGameplayAttributeDataProperty = FGameplayAttribute::IsGameplayAttributeDataProperty(Attribute.GetUProperty());
4005 Если (bIsGameplayAttributeDataProperty)
4007   Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Attribute.GetUProperty());
4008   Вызывает check(StructProperty)
4009   Объявляет — FGameplayAttributeData* DataPtr = StructProperty->ContainerPtrToValuePtr<FGameplayAttributeData>(const_cast<UAttributeSet*>(Set));
4010   Если (ensure(DataPtr))
4012     Записывает в OldBaseValue значение DataPtr->GetBaseValue()
4013     Вызывает DataPtr->SetBaseValue(NewBaseValue)
4016 Иначе
4019   Записывает в OldBaseValue значение Owner->GetNumericAttribute(Attribute)
4022 Объявляет — FAggregatorRef* RefPtr = AttributeAggregatorMap.Find(Attribute);
4023 Если (RefPtr)
4025   Объявляет — FAggregator* Aggregator = RefPtr->Get();
4026   Вызывает check(Aggregator)
4030   Записывает в OldBaseValue значение Aggregator->GetBaseValue()
4031   Вызывает Aggregator->SetBaseValue(NewBaseValue)
4034 Иначе
4036   Вызывает InternalUpdateNumericalAttribute(Attribute, NewBaseValue, nullptr)
4039 Вызывает Set->PostAttributeBaseChange(Attribute, OldBaseValue, GetAttributeBaseValue(Attribute))
```

<a id="sym-614732"></a>

## FActiveGameplayEffectsContainer::GetAttributeBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 4042 · function

```
float FActiveGameplayEffectsContainer::GetAttributeBaseValue(FGameplayAttribute Attribute) const
```

AST · строки 4042–4082

```
4044 Объявляет — float BaseValue = 0.f;
4045 Если (Owner)
4047   Объявляет — const UAttributeSet* AttributeSet = Owner->GetAttributeSubobject(Attribute.GetAttributeSetClass());
4048   Если (!ensureMsgf(AttributeSet, TEXT("FActiveGameplayEffectsContainer::SetAttributeBaseValue: Unable to get attribute set for attribute %s"), *Attribute.AttributeName))
4050     Возвращает BaseValue
4053   Объявляет — const FAggregatorRef* RefPtr = AttributeAggregatorMap.Find(Attribute);
4055   Если (FGameplayAttribute::IsGameplayAttributeDataProperty(Attribute.GetUProperty()))
4057     Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Attribute.GetUProperty());
4058     Вызывает check(StructProperty)
4059     Объявляет — const FGameplayAttributeData* DataPtr = StructProperty->ContainerPtrToValuePtr<FGameplayAttributeData>(AttributeSet);
4060     Если (DataPtr)
4062       Записывает в BaseValue значение DataPtr->GetBaseValue()
4066   Иначе
4066     Если (RefPtr)
4068       Записывает в BaseValue значение RefPtr->Get()->GetBaseValue()
4071     Иначе
4073       Записывает в BaseValue значение Owner->GetNumericAttribute(Attribute)
4076 Иначе
4078   Вызывает UE_LOGF(LogGameplayEffects, Warning, "No Owner for FActiveGameplayEffectsContainer in GetAttributeBaseValue")
4081 Возвращает BaseValue
```

<a id="sym-614733"></a>

## FActiveGameplayEffectsContainer::GetEffectContribution

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 4084 · function

```
float FActiveGameplayEffectsContainer::GetEffectContribution(const FAggregatorEvaluateParameters & Parameters,FActiveGameplayEffectHandle ActiveHandle,FGameplayAttribute Attribute)
```

AST · строки 4084–4088

```
4086 Объявляет — FAggregatorRef Aggregator = FindOrCreateAttributeAggregator(Attribute);
4087 Возвращает Aggregator.Get()->EvaluateContribution(Parameters, ActiveHandle)
```

<a id="sym-614734"></a>

## FActiveGameplayEffectsContainer::InternalExecuteMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 4090 · function

```
bool FActiveGameplayEffectsContainer::InternalExecuteMod(FGameplayEffectSpec & Spec,FGameplayModifierEvaluatedData & ModEvalData)
```

AST · строки 4090–4153

```
4092 Вызывает SCOPE_CYCLE_COUNTER(STAT_InternalExecuteMod)
4094 Вызывает check(Owner)
4096 Объявляет — bool bExecuted = false;
4098 Объявляет — UAttributeSet* AttributeSet = nullptr;
4099 Объявляет — UClass* AttributeSetClass = ModEvalData.Attribute.GetAttributeSetClass();
4100 Если (AttributeSetClass && AttributeSetClass->IsChildOf(UAttributeSet::StaticClass()))
4102   Записывает в AttributeSet значение const_cast<UAttributeSet*>(Owner->GetAttributeSubobject(AttributeSetClass))
4105 Если (AttributeSet)
4107   Объявляет — FGameplayEffectModCallbackData ExecuteData(Spec, ModEvalData, *Owner);
4112   Если (AttributeSet->PreGameplayEffectExecute(ExecuteData))
4114     Объявляет — float OldValueOfProperty = Owner->GetNumericAttribute(ModEvalData.Attribute);
4115     Вызывает ApplyModToAttribute(ModEvalData.Attribute, ModEvalData.ModifierOp, ModEvalData.Magnitude, &ExecuteData)
4117     Объявляет — FGameplayEffectModifiedAttribute* ModifiedAttribute = Spec.GetModifiedAttribute(ModEvalData.Attribute);
4118     Если (!ModifiedAttribute)
4121       Записывает в ModifiedAttribute значение Spec.AddModifiedAttribute(ModEvalData.Attribute)
4123     Обновляет ModifiedAttribute->TotalMagnitude операцией += с ModEvalData.Magnitude
4126     Вызывает SCOPE_CYCLE_COUNTER(STAT_PostGameplayEffectExecute)
4128     Вызывает AttributeSet->PostGameplayEffectExecute(ExecuteData)
4131     Ветка препроцессора — #if ENABLE_VISUAL_LOG
4132       Если (FVisualLogger::IsRecording())
4134         Объявляет — DebugExecutedGameplayEffectData DebugData;
4135         Записывает в DebugData.GameplayEffectName значение Spec.Def->GetName()
4136         Записывает в DebugData.ActivationState значение "INSTANT"
4137         Записывает в DebugData.Attribute значение ModEvalData.Attribute
4138         Записывает в DebugData.Magnitude значение Owner->GetNumericAttribute(ModEvalData.Attribute) - OldValueOfProperty
4139         Вызывает DebugExecutedGameplayEffects.Add(DebugData)
4143     Записывает в bExecuted значение true
4146 Иначе
4149   Вызывает UE_LOGF(LogGameplayEffects, Log, "%ls does not have attribute %ls. Skipping modifier", *Owner->GetPathName(), *ModEvalData.Attribute.GetName())
4152 Возвращает bExecuted
```

<a id="sym-614735"></a>

## FActiveGameplayEffectsContainer::ApplyModToAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 4155 · function

```
void FActiveGameplayEffectsContainer::ApplyModToAttribute(const FGameplayAttribute & Attribute,TEnumAsByte<EGameplayModOp::Type> ModifierOp,float ModifierMagnitude,const FGameplayEffectModCallbackData * ModData)
```

AST · строки 4155–4169

```
4157 Записывает в CurrentModcallbackData значение ModData
4158 Объявляет — float CurrentBase = GetAttributeBaseValue(Attribute);
4159 Объявляет — float NewBase = FAggregator::StaticExecModOnBaseValue(CurrentBase, ModifierOp, ModifierMagnitude);
4161 Вызывает SetAttributeBaseValue(Attribute, NewBase)
4163 Если (CurrentModcallbackData)
4166   Вызывает UE_LOGF(LogGameplayEffects, Warning, "FActiveGameplayEffectsContainer::ApplyModToAttribute CurrentModcallbackData was not consumed For attribute %ls on %ls.", *Attribute.GetName(), *Owner->GetFullName())
4167   Записывает в CurrentModcallbackData значение nullptr
```

<a id="sym-614736"></a>

## FActiveGameplayEffectsContainer::ApplyGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 4171 · function

```
FActiveGameplayEffect * FActiveGameplayEffectsContainer::ApplyGameplayEffectSpec(const FGameplayEffectSpec & Spec,FPredictionKey & InPredictionKey,bool & bFoundExistingStackableGE)
```

AST с фрагментами · строки 4171–4561

```
4173 Вызывает SCOPE_CYCLE_COUNTER(STAT_ApplyGameplayEffectSpec)
4175 Вызывает GAMEPLAYEFFECT_SCOPE_LOCK()
4177 Если (!ensureMsgf(Spec.Def, TEXT("Tried to apply GE with no Def (context == %s)"), *Spec.GetEffectContext().ToString()))
4179   Возвращает nullptr
4182 Записывает в bFoundExistingStackableGE значение false
4184 Объявляет — AActor* OwnerActor = Owner ? Owner->GetOwnerActor() : nullptr;
4185 Если (IsNetAuthority() && OwnerActor)
4187   Вызывает OwnerActor->FlushNetDormancy()
4190 Объявляет — FActiveGameplayEffect* AppliedActiveGE = nullptr;
4191 Объявляет — FActiveGameplayEffect* ExistingStackableGE = FindStackableActiveGameplayEffect(Spec);
4194 Объявляет — bool bSetDurationTimer = true;
4196 Объявляет — bool bSetPeriodTimer = true;
4198 Объявляет — int32 StartingStackCount = 0;
4199 Объявляет — int32 NewStackCount = Spec.GetStackCount();
4203 Объявляет — float CarryOverDuration = 0.0f;
4208 Объявляет — using namespace UE::GameplayEffect;
4211 Если (ExistingStackableGE)
4213   Если (bAllowPredictiveApplicationOfStackingGameplayEffects == false)
4215     Если (!IsNetAuthority())
4218       Возвращает nullptr
4220     Иначе
4223       Записывает в InPredictionKey значение FPredictionKey()
4227   Записывает в bFoundExistingStackableGE значение true
4229   Объявляет — FGameplayEffectSpec& ExistingSpec = ExistingStackableGE->Spec;
4230   Записывает в StartingStackCount значение ExistingSpec.GetStackCount()
4233   Вызывает UAbilitySystemGlobals::Get().SetCurrentAppliedGE(&ExistingSpec)
4235   Объявляет — const int32 ExistingStackLimit = ExistingSpec.Def->StackLimitCount;
4236   Записывает в NewStackCount значение ExistingSpec.GetStackCount() + Spec.GetStackCount()
4239   Объявляет — const bool bStackCountAtLimit = ExistingSpec.GetStackCount() == ExistingStackLimit;
4242   Объявляет — const bool bWillOverflowStacks = ExistingStackLimit > 0 && NewStackCount > ExistingSpec.Def->StackLimitCount && HasActiveGameplayEffectOverflowBehavior(EActiveGameplayEffectOverflowBehavior::HandleOverflowingStacksAlways);
4245   Если (bStackCountAtLimit || bWillOverflowStacks)
4247     Если (!HandleActiveGameplayEffectStackOverflow(*ExistingStackableGE, ExistingSpec, Spec, InPredictionKey))
4249       Вызывает UE_VLOG_UELOG(Owner, LogGameplayEffects, Log, TEXT("Application of %s denied (StackLimit)"), *Spec.ToSimpleString())
4250       Возвращает nullptr
4254   Если (ExistingStackLimit > 0)
4256     Записывает в NewStackCount значение FMath::Min(NewStackCount, ExistingStackLimit)
4261   Вызывает ExistingSpec.CapturedRelevantAttributes.UnregisterLinkedAggregatorCallbacks(ExistingStackableGE->Handle)
4266   Вызывает ensureMsgf(ExistingSpec.DynamicGrantedTags == Spec.DynamicGrantedTags, TEXT("While adding a stack of the gameplay effect: %s, the old stack and the new application had different dynamically granted tags, which is currently not resolved properly!"), *Spec.Def->GetName())
4267   Вызывает ensureMsgf(ExistingSpec.GetDynamicAssetTags() == Spec.GetDynamicAssetTags(), TEXT("While adding a stack of the gameplay effect: %s, the old stack and the new application had different dynamic asset tags, which is currently not resolved properly! Existing: %s. New: %s"), *Spec.Def->GetName(), *ExistingSpec.GetDynamicAssetTags().ToStringSimple(), *Spec.GetDynamicAssetTags().ToStringSimple())
4271   Если (ExistingSpec.Def->StackDurationRefreshPolicy == EGameplayEffectStackingDurationPolicy::ExtendDuration)
4273     Записывает в CarryOverDuration значение ExistingStackableGE->GetTimeRemaining(GetWorldTime())
4276   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // We only grant abilities on the first apply. So we *dont* want the new spec's GrantedAbilitySpecs list TArray<FGameplayAbilitySpecDef> GrantedSpecTempArray(MoveTemp(ExistingStackableGE->Spec.GrantedAbilitySpecs));
4280   Записывает в ExistingStackableGE->Spec значение Spec
4283   Записывает в ExistingStackableGE->Spec.GrantedAbilitySpecs значение MoveTemp(GrantedSpecTempArray)
4284   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ExistingStackableGE->Spec.SetStackCount(NewStackCount);
4288   Записывает в AppliedActiveGE значение ExistingStackableGE
4290   Объявляет — const UGameplayEffect* GEDef = ExistingSpec.Def;
4294   Если ((InPredictionKey.IsLocalClientKey() && InPredictionKey.WasLocallyGenerated()) || GEDef->StackDurationRefreshPolicy == EGameplayEffectStackingDurationPolicy::NeverRefresh)
4296     Записывает в bSetDurationTimer значение false
4298   Иначе
4301     Вызывает RestartActiveGameplayEffectDuration(*ExistingStackableGE)
4305   Если (GEDef->StackPeriodResetPolicy == EGameplayEffectStackingPeriodPolicy::NeverReset)
4307     Записывает в bSetPeriodTimer значение false
4310 Иначе
4312   Объявляет — FActiveGameplayEffectHandle NewHandle = FActiveGameplayEffectHandle::GenerateNewHandle(Owner);
4314   Если (GameplayEffects_Internal.GetSlack() <= 0)
4325     Вызывает check(PendingGameplayEffectNext)
4326     Объявляет — const FActiveGameplayEffect* PreviousPendingNext = (*PendingGameplayEffectNext) ? (*PendingGameplayEffectNext)->PendingNext : nullptr;
4328     Если (*PendingGameplayEffectNext == nullptr)
4332       Записывает в AppliedActiveGE значение new FActiveGameplayEffect(NewHandle, Spec, GetWorldTime(), GetServerWorldTime(), InPredictionKey)
4333       Записывает в *PendingGameplayEffectNext значение AppliedActiveGE
4335     Иначе
4339       Записывает в **PendingGameplayEffectNext значение FActiveGameplayEffect(NewHandle, Spec, GetWorldTime(), GetServerWorldTime(), InPredictionKey)
4340       Записывает в AppliedActiveGE значение *PendingGameplayEffectNext
4344     Вызывает ensureMsgf(AppliedActiveGE->PendingNext == PreviousPendingNext, TEXT("ApplyGameplayEffectSpec Code Leaked a Pending FActiveGameplayEffect while applying %s"), *AppliedActiveGE->Spec.ToSimpleString())
4347     Записывает в PendingGameplayEffectNext значение &AppliedActiveGE->PendingNext
4349   Иначе
4353     Записывает в AppliedActiveGE значение new(GameplayEffects_Internal) FActiveGameplayEffect(NewHandle, Spec, GetWorldTime(), GetServerWorldTime(), InPredictionKey)
4357   Объявляет — FGameplayEffectSpec SpecCopy = Spec;
4358   Вызывает SpecCopy.SetStackCount(0)
4360   Если (!HandleActiveGameplayEffectStackOverflow(*AppliedActiveGE, SpecCopy, Spec, InPredictionKey))
4362     Вызывает UE_VLOG_UELOG(Owner, LogGameplayEffects, Log, TEXT("Application of %s denied (StackLimit)"), *Spec.ToSimpleString())
4364     Возвращает nullptr
4367   Если (Spec.Def->StackLimitCount > 0)
4369     Записывает в NewStackCount значение FMath::Min(NewStackCount, Spec.Def->StackLimitCount)
4372   Вызывает AppliedActiveGE->Spec.SetStackCount(NewStackCount)
4376 Вызывает UAbilitySystemGlobals::Get().SetCurrentAppliedGE(&AppliedActiveGE->Spec)
4378 Объявляет — FGameplayEffectSpec& AppliedEffectSpec = AppliedActiveGE->Spec;
4379 Вызывает UAbilitySystemGlobals::Get().GlobalPreGameplayEffectSpecApply(AppliedEffectSpec, Owner)
4382 Вызывает AppliedEffectSpec.CapturedTargetTags.GetActorTags().Reset()
4383 Вызывает Owner->GetOwnedGameplayTags(AppliedEffectSpec.CapturedTargetTags.GetActorTags())
4387 Вызывает AppliedEffectSpec.CaptureAttributeDataFromTarget(Owner)
4388 Вызывает AppliedEffectSpec.CalculateModifierMagnitudes()
4393 Объявляет — const bool HasModifiedAttributes = AppliedEffectSpec.ModifiedAttributes.Num() > 0;
4394 Объявляет — const bool HasDurationAndNoPeriod = AppliedEffectSpec.Def->DurationPolicy == EGameplayEffectDurationType::HasDuration && AppliedEffectSpec.GetPeriod() == UGameplayEffect::NO_PERIOD;
4395 Объявляет — const bool HasPeriodAndNoDuration = AppliedEffectSpec.Def->DurationPolicy == EGameplayEffectDurationType::Instant && AppliedEffectSpec.GetPeriod() > UGameplayEffect::NO_PERIOD;
4397 Объявляет — const bool ShouldBuildModifiedAttributeList = !HasModifiedAttributes && (HasDurationAndNoPeriod || HasPeriodAndNoDuration);
4398 Если (ShouldBuildModifiedAttributeList)
4400   Объявляет — int32 ModifierIndex = -1;
4401   Перебор — for (const FGameplayModifierInfo& Mod : AppliedEffectSpec.Def->Modifiers)
4403     Операция — ++ModifierIndex
4406     Объявляет — float Magnitude = 0.0f;
4407     Если (AppliedEffectSpec.Modifiers.IsValidIndex(ModifierIndex))
4409       Объявляет — const FModifierSpec& ModSpec = AppliedEffectSpec.Modifiers[ModifierIndex];
4410       Записывает в Magnitude значение ModSpec.GetEvaluatedMagnitude()
4414     Объявляет — FGameplayEffectModifiedAttribute* ModifiedAttribute = AppliedEffectSpec.GetModifiedAttribute(Mod.Attribute);
4415     Если (!ModifiedAttribute)
4417       Записывает в ModifiedAttribute значение AppliedEffectSpec.AddModifiedAttribute(Mod.Attribute)
4419     Обновляет ModifiedAttribute->TotalMagnitude операцией += с Magnitude
4425 Вызывает AppliedEffectSpec.CapturedRelevantAttributes.RegisterLinkedAggregatorCallbacks(AppliedActiveGE->Handle)
4428 Объявляет — float DefCalcDuration = 0.f;
4429 Если (AppliedEffectSpec.AttemptCalculateDurationFromDef(DefCalcDuration))
4431   Вызывает AppliedEffectSpec.SetDuration(DefCalcDuration, false)
4433 Иначе
4433   Если (AppliedEffectSpec.Def->DurationMagnitude.GetMagnitudeCalculationType() == EGameplayEffectMagnitudeCalculation::SetByCaller)
4435     Вызывает AppliedEffectSpec.Def->DurationMagnitude.AttemptCalculateMagnitude(AppliedEffectSpec, AppliedEffectSpec.Duration)
4438 Объявляет — const float DurationBaseValue = AppliedEffectSpec.GetDuration();
4441 Если (DurationBaseValue > 0.f)
4443   Объявляет — float FinalDuration = AppliedEffectSpec.CalculateModifiedDuration();
4446   Если (CarryOverDuration > 0.0f)
4448     Обновляет FinalDuration операцией += с CarryOverDuration
4453   Объявляет — float SpecMaxDuration = 0.0f;
4454   Если (!AppliedEffectSpec.AttemptCalculateMaxDurationFromDef(SpecMaxDuration))
4456     Если (AppliedEffectSpec.Def->MaxDurationMagnitude.GetMagnitudeCalculationType() == EGameplayEffectMagnitudeCalculation::SetByCaller)
4458       Вызывает AppliedEffectSpec.Def->MaxDurationMagnitude.AttemptCalculateMagnitude(AppliedEffectSpec, SpecMaxDuration)
4463   Если (FinalDuration <= 0.f)
4465     Вызывает UE_LOGF(LogGameplayEffects, Error, "ActiveGE %ls Duration was modified to %.2f. Clamping to 0.1s duration.", *AppliedActiveGE->GetDebugString(), FinalDuration)
4466     Записывает в FinalDuration значение 0.1f
4468   Иначе
4468     Если (SpecMaxDuration > 0.0f && FinalDuration > SpecMaxDuration)
4470       Вызывает UE_LOGF(LogGameplayEffects, Verbose, "ActiveGE %ls Duration (%.2f) exceeds MaxDuration (%.2f). Clamping to MaxDuration.", *AppliedActiveGE->GetDebugString(), FinalDuration, SpecMaxDuration)
4471       Записывает в FinalDuration значение SpecMaxDuration
4475   Вызывает AppliedEffectSpec.SetDuration(FinalDuration, /*bLockDuration=*/false)
4478   Вызывает OnDurationChange(*AppliedActiveGE)
4481   Если (Owner && bSetDurationTimer)
4483     Объявляет — FTimerManager& TimerManager = Owner->GetWorld()->GetTimerManager();
4484     Объявляет — FTimerDelegate Delegate = FTimerDelegate::CreateUObject(Owner, &UAbilitySystemComponent::CheckDurationExpired, AppliedActiveGE->Handle);
4485     Вызывает TimerManager.SetTimer(AppliedActiveGE->DurationHandle, Delegate, FinalDuration, false)
4486     Если (!ensureMsgf(AppliedActiveGE->DurationHandle.IsValid(), TEXT("Invalid Duration Handle after attempting to set duration for GE (%s) @ %.2f"), *AppliedActiveGE->GetDebugString(), FinalDuration))
4490       Вызывает TimerManager.SetTimerForNextTick(Delegate)
4496 Если (bSetPeriodTimer && Owner && (AppliedEffectSpec.GetPeriod() > UGameplayEffect::NO_PERIOD))
4498   Объявляет — FTimerManager& TimerManager = Owner->GetWorld()->GetTimerManager();
4499   Объявляет — FTimerDelegate Delegate = FTimerDelegate::CreateUObject(Owner, &UAbilitySystemComponent::ExecutePeriodicEffect, AppliedActiveGE->Handle);
4502   Если (AppliedEffectSpec.Def->bExecutePeriodicEffectOnApplication)
4504     Вызывает TimerManager.SetTimerForNextTick(Delegate)
4507   Вызывает TimerManager.SetTimer(AppliedActiveGE->PeriodHandle, Delegate, AppliedEffectSpec.GetPeriod(), true)
4510 Если (InPredictionKey.IsLocalClientKey() == false || IsNetAuthority())
4512   Вызывает MarkItemDirty(*AppliedActiveGE)
4514 Иначе
4517   Вызывает MarkArrayDirty()
4521   Если (ExistingStackableGE == nullptr)
4524     Объявляет — constexpr int32 RemoveAllStacks = -1;
4525     Если (!CVarFixPredictedTagApplication.GetValueOnAnyThread())
4527       Вызывает InPredictionKey.NewCaughtUpDelegate().BindUObject(Owner, &UAbilitySystemComponent::OnCaughtUpActiveGameplayEffect, AppliedActiveGE->Handle, RemoveAllStacks)
4528       Вызывает InPredictionKey.NewRejectedDelegate().BindUObject(Owner, &UAbilitySystemComponent::OnRejectedActiveGameplayEffect, AppliedActiveGE->Handle, RemoveAllStacks)
4530     Иначе
4532       Вызывает InPredictionKey.NewRejectOrCaughtUpDelegate(FPredictionKeyEvent::CreateUObject(Owner, &UAbilitySystemComponent::RemoveActiveGameplayEffect_AllowClientRemoval, AppliedActiveGE->Handle, RemoveAllStacks))
4535   Иначе
4538     Вызывает InPredictionKey.NewRejectOrCaughtUpDelegate(FPredictionKeyEvent::CreateUObject(Owner, &UAbilitySystemComponent::OnPredictiveGameplayEffectStackCaughtUp, AppliedActiveGE->Handle))
4542     Объявляет — const int32 StacksAppliedWithinThisApplication = NewStackCount - StartingStackCount;
4543     Вызывает UE_LOGF(LogGameplayEffects, Log, "This Gameplay Effect [%ls] has applied [%d] stacks when it had to stack.", *AppliedActiveGE->GetDebugString(), StacksAppliedWithinThisApplication)
4549 Если (ExistingStackableGE)
4551   Вызывает OnStackCountChange(*ExistingStackableGE, StartingStackCount, NewStackCount)
4553 Иначе
4556   Объявляет — const bool bInvokePredictedEffects = (Spec.Def->DurationPolicy != EGameplayEffectDurationType::Instant);
4557   Вызывает InternalOnActiveGameplayEffectAdded(*AppliedActiveGE, bInvokePredictedEffects)
4560 Возвращает AppliedActiveGE
```

<a id="sym-614737"></a>

## FActiveGameplayEffectsContainer::InternalOnActiveGameplayEffectAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 4564 · function

```
void FActiveGameplayEffectsContainer::InternalOnActiveGameplayEffectAdded(FActiveGameplayEffect & Effect,const bool bInvokePredictedEffects)
```

AST · строки 4564–4591

```
4566 Вызывает SCOPE_CYCLE_COUNTER(STAT_OnActiveGameplayEffectAdded)
4568 Объявляет — const UGameplayEffect* EffectDef = Effect.Spec.Def;
4570 Если (EffectDef == nullptr)
4572   Вызывает UE_LOGF(LogGameplayEffects, Error, "FActiveGameplayEffectsContainer serialized new GameplayEffect with NULL Def!")
4573   Завершает вызов без значения
4576 Вызывает SCOPE_CYCLE_UOBJECT(EffectDef, EffectDef)
4578 Вызывает GAMEPLAYEFFECT_SCOPE_LOCK()
4581 Вызывает AddCustomMagnitudeExternalDependencies(Effect)
4583 Объявляет — const bool bActive = EffectDef->OnAddedToActiveContainer(*this, Effect);
4584 Записывает в Effect.bIsInhibited значение true
4586 Объявляет — FActiveGameplayEffectHandle EffectHandle = Effect.Handle;
4587 Если (IsValid(Owner))
4589   Вызывает Owner->SetActiveGameplayEffectInhibit(MoveTemp(EffectHandle), !bActive, bInvokePredictedEffects)
```

<a id="sym-614738"></a>

## FActiveGameplayEffectsContainer::AddActiveGameplayEffectGrantedTagsAndModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 4593 · function

```
void FActiveGameplayEffectsContainer::AddActiveGameplayEffectGrantedTagsAndModifiers(FActiveGameplayEffect & Effect,bool bInvokePredictedEffects)
```

AST с фрагментами · строки 4593–4741

```
4595 Если (Effect.Spec.Def == nullptr)
4597   Вызывает UE_LOGF(LogGameplayEffects, Error, "AddActiveGameplayEffectGrantedTagsAndModifiers called with null Def!")
4598   Завершает вызов без значения
4601 Если (!Owner)
4603   Вызывает UE_LOGF(LogGameplayEffects, Error, "AddActiveGameplayEffectGrantedTagsAndModifiers called with null Owner!")
4604   Завершает вызов без значения
4607 Вызывает GAMEPLAYEFFECT_SCOPE_LOCK()
4610 Если (Effect.Spec.GetPeriod() <= UGameplayEffect::NO_PERIOD)
4612   Цикл — for (int32 ModIdx = 0; ModIdx < Effect.Spec.Modifiers.Num(); ++ModIdx)
4614     Если (Effect.Spec.Def->Modifiers.IsValidIndex(ModIdx) == false)
4617       Вызывает ensureMsgf(false, TEXT("Spec Modifiers[%d] (max %d) is invalid with Def (%s) modifiers (max %d)"), ModIdx, Effect.Spec.Modifiers.Num(), *GetNameSafe(Effect.Spec.Def), Effect.Spec.Def ? Effect.Spec.Def->Modifiers.Num() : -1)
4618       Переходит к следующей итерации — continue;
4621     Объявляет — const FGameplayModifierInfo &ModInfo = Effect.Spec.Def->Modifiers[ModIdx];
4624     Если (Owner->HasAttributeSetForAttribute(ModInfo.Attribute) == false)
4626       Переходит к следующей итерации — continue;
4632     Объявляет — float EvaluatedMagnitude = Effect.Spec.GetModifierMagnitude(ModIdx);
4634     Объявляет — FAggregator* Aggregator = FindOrCreateAttributeAggregator(Effect.Spec.Def->Modifiers[ModIdx].Attribute).Get();
4635     Если (ensure(Aggregator))
4637       Вызывает Aggregator->AddAggregatorMod(EvaluatedMagnitude, ModInfo.ModifierOp, ModInfo.EvaluationChannelSettings.GetEvaluationChannel(), &ModInfo.SourceTags, &ModInfo.TargetTags, Effect.PredictionKey.WasLocallyGenerated(), Effect.Handle)
4641 Иначе
4643   Если (Effect.Spec.Def->PeriodicInhibitionPolicy != EGameplayEffectPeriodInhibitionRemovedPolicy::NeverReset && Owner->IsOwnerActorAuthoritative())
4645     Объявляет — FTimerManager& TimerManager = Owner->GetWorld()->GetTimerManager();
4646     Объявляет — FTimerDelegate Delegate = FTimerDelegate::CreateUObject(Owner, &UAbilitySystemComponent::ExecutePeriodicEffect, Effect.Handle);
4649     Если (Effect.Spec.Def->PeriodicInhibitionPolicy == EGameplayEffectPeriodInhibitionRemovedPolicy::ExecuteAndResetPeriod)
4651       Вызывает TimerManager.SetTimerForNextTick(Delegate)
4654     Вызывает TimerManager.SetTimer(Effect.PeriodHandle, Delegate, Effect.Spec.GetPeriod(), true)
4658 Если (CVarGESimOnlyTags.GetValueOnAnyThread())
4663   Вызывает Owner->UpdateTagMap(Effect.Spec.Def->GetGrantedTags(), 1, ShouldUseMinimalReplication() ? EGameplayTagReplicationState::SimulatedTagOnly : EGameplayTagReplicationState::None)
4664   Вызывает Owner->UpdateTagMap(Effect.Spec.DynamicGrantedTags, 1, ShouldUseMinimalReplication() ? EGameplayTagReplicationState::SimulatedTagOnly : EGameplayTagReplicationState::None)
4666 Иначе
4671   Объявляет — const bool bIrisWithoutTagCountSerializer = UE::Net::ShouldUseIrisReplication() && !CVarReplicateTagCountContainerWithIris.GetValueOnAnyThread();
4672   Объявляет — const bool bShouldApplyTags = UE::GameplayEffect::CVarFixPredictedTagApplication.GetValueOnAnyThread() ? (bInvokePredictedEffects || bIrisWithoutTagCountSerializer) : (!Effect.bPostPredictObject || bIrisWithoutTagCountSerializer);
4674   Если (bShouldApplyTags)
4677     Вызывает Owner->UpdateTagMap(Effect.Spec.Def->GetGrantedTags(), 1, bIrisWithoutTagCountSerializer ? EGameplayTagReplicationState::TagOnly : EGameplayTagReplicationState::CountToOwner)
4678     Вызывает Owner->UpdateTagMap(Effect.Spec.DynamicGrantedTags, 1, bIrisWithoutTagCountSerializer ? EGameplayTagReplicationState::TagOnly : EGameplayTagReplicationState::CountToOwner)
4683 Вызывает Owner->BlockAbilitiesWithTags(Effect.Spec.Def->GetBlockedAbilityTags())
4685 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Grant abilities if (IsNetAuthority() && !Owner->bSuppressGrantAbility)
4689 Перебор — for (FGameplayAbilitySpecDef& AbilitySpecDef : Effect.Spec.GrantedAbilitySpecs)
4691   Если (!AbilitySpecDef.Ability.Get())
4693     Переходит к следующей итерации — continue;
4698   Если (AbilitySpecDef.AssignedHandle.IsValid() == false)
4701     Записывает в AbilitySpecDef.SetByCallerTagMagnitudes значение Effect.Spec.SetByCallerTagMagnitudes
4703     Вызывает Owner->GiveAbility( FGameplayAbilitySpec(AbilitySpecDef, Effect.Spec.GetLevel(), Effect.Handle) )
4707 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Update GameplayCue tags and events if (!Owner->bSuppressGameplayCues)
4712 Перебор — for (const FGameplayEffectCue& Cue : Effect.Spec.Def->GameplayCues)
4716   Если (ShouldUseMinimalReplication())
4718     Перебор — for (const FGameplayTag& CueTag : Cue.GameplayCueTags)
4722       Вызывает Owner->AddGameplayCue_MinimalReplication(CueTag, Effect.Spec.GetEffectContext())
4725   Иначе
4728     Вызывает Owner->UpdateTagMap(Cue.GameplayCueTags, 1, EGameplayTagReplicationState::None)
4730     Если (bInvokePredictedEffects)
4732       Вызывает Owner->InvokeGameplayCueEvent(Effect.Spec, EGameplayCueEvent::OnActive)
4733       Вызывает Owner->InvokeGameplayCueEvent(Effect.Spec, EGameplayCueEvent::WhileActive)
4740 Вызывает Owner->OnActiveGameplayEffectAddedDelegateToSelf.Broadcast(Owner, Effect.Spec, Effect.Handle)
```

<a id="sym-614739"></a>

## FActiveGameplayEffectsContainer::RemoveActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 4744 · function

```
bool FActiveGameplayEffectsContainer::RemoveActiveGameplayEffect(FActiveGameplayEffectHandle Handle,int32 StacksToRemove,bool bPredictionRejected)
```

AST · строки 4744–4760

```
4747 Объявляет — int32 NumGameplayEffects = GetNumGameplayEffects();
4748 Цикл — for (int32 ActiveGEIdx = 0; ActiveGEIdx < NumGameplayEffects; ++ActiveGEIdx)
4750   Объявляет — FActiveGameplayEffect& Effect = *GetActiveGameplayEffect(ActiveGEIdx);
4751   Если (Effect.Handle == Handle && Effect.IsPendingRemove == false)
4753     Вызывает InternalRemoveActiveGameplayEffect(ActiveGEIdx, StacksToRemove, true, bPredictionRejected)
4754     Возвращает true
4758 Вызывает UE_LOGF(LogGameplayEffects, Log, "RemoveActiveGameplayEffect called with invalid Handle: %ls", *Handle.ToString())
4759 Возвращает false
```

<a id="sym-614740"></a>

## FActiveGameplayEffectsContainer::InternalExecutePeriodicGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 4762 · function

```
void FActiveGameplayEffectsContainer::InternalExecutePeriodicGameplayEffect(FActiveGameplayEffect & ActiveEffect)
```

AST с фрагментами · строки 4762–4794

```
4764 Вызывает GAMEPLAYEFFECT_SCOPE_LOCK()
4765 Если (!ActiveEffect.bIsInhibited)
4767   Объявляет — FScopeCurrentGameplayEffectBeingApplied ScopedGEApplication(&ActiveEffect.Spec, Owner);
4769   Фрагмент с неоднозначным синтаксисом — UE_IFVLOG( AActor * OwnerActor = Owner->GetOwnerActor(); UE_VLOG(OwnerActor, LogGameplayEffects, Log, TEXT("Executed Periodic Effect %s"), *ActiveEffect.Spec.Def->GetFName().ToString())
4771   Операция — ;
4772   Перебор — for (const FGameplayModifierInfo& Modifier : ActiveEffect.Spec.Def->Modifiers)
4774     Объявляет — float Magnitude = 0.f;
4775     Вызывает Modifier.ModifierMagnitude.AttemptCalculateMagnitude(ActiveEffect.Spec, Magnitude)
4776     Вызывает UE_VLOG(OwnerActor, LogGameplayEffects, Log, TEXT("         %s: %s %f"), *Modifier.Attribute.GetName(), *EGameplayModOpToString(Modifier.ModifierOp), Magnitude)
4778   Фрагмент с неоднозначным синтаксисом — )
4778   Операция — ;
4781   Вызывает ActiveEffect.Spec.ModifiedAttributes.Empty()
4784   Вызывает ExecuteActiveEffectsFrom(ActiveEffect.Spec)
4787   Объявляет — UAbilitySystemComponent* SourceASC = ActiveEffect.Spec.GetContext().GetInstigatorAbilitySystemComponent();
4788   Вызывает Owner->OnPeriodicGameplayEffectExecuteOnSelf(SourceASC, ActiveEffect.Spec, ActiveEffect.Handle)
4789   Если (SourceASC)
4791     Вызывает SourceASC->OnPeriodicGameplayEffectExecuteOnTarget(Owner, ActiveEffect.Spec, ActiveEffect.Handle)
```

<a id="sym-614741"></a>

## FActiveGameplayEffectsContainer::InternalRemoveActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 4797 · function

```
bool FActiveGameplayEffectsContainer::InternalRemoveActiveGameplayEffect(int32 Idx,int32 StacksToRemove,bool bPrematureRemoval,bool bPredictionRejected)
```

AST с фрагментами · строки 4797–4918

```
4799 Вызывает SCOPE_CYCLE_COUNTER(STAT_RemoveActiveGameplayEffect)
4801 Объявляет — bool IsLocked = (ScopedLockCount > 0);
4802 Вызывает GAMEPLAYEFFECT_SCOPE_LOCK()
4804 Если (ensure(Idx < GetNumGameplayEffects()))
4806   Объявляет — FActiveGameplayEffect& Effect = *GetActiveGameplayEffect(Idx);
4807   Если (!ensure(!Effect.IsPendingRemove))
4810     Возвращает true
4813   Вызывает UE_LOGF(LogGameplayEffects, Verbose, "Removing: %ls. Auth: %d. NumToRemove: %d", *Effect.GetDebugString(), IsNetAuthority(), StacksToRemove)
4814   Фрагмент с неоднозначным синтаксисом — UE_IFVLOG( AActor * OwnerActor = Owner->GetOwnerActor(); UE_VLOG(OwnerActor, LogGameplayEffects, Log, TEXT("Removing: %s. Auth: %d. NumToRemove: %d"), *Effect.GetDebugString(), IsNetAuthority(), StacksToRemove)
4816   Операция — ;
4817   Перебор — for (const FGameplayModifierInfo& Modifier : Effect.Spec.Def->Modifiers)
4819     Объявляет — float Magnitude = 0.f;
4820     Вызывает Modifier.ModifierMagnitude.AttemptCalculateMagnitude(Effect.Spec, Magnitude)
4821     Вызывает UE_VLOG(OwnerActor, LogGameplayEffects, Log, TEXT("         %s: %s %f"), *Modifier.Attribute.GetName(), *EGameplayModOpToString(Modifier.ModifierOp), Magnitude)
4823   Фрагмент с неоднозначным синтаксисом — )
4823   Операция — ;
4826   Объявляет — FGameplayEffectRemovalInfo GameplayEffectRemovalInfo;
4827   Записывает в GameplayEffectRemovalInfo.ActiveEffect значение &Effect
4828   Записывает в GameplayEffectRemovalInfo.StackCount значение Effect.Spec.GetStackCount()
4829   Записывает в GameplayEffectRemovalInfo.bPrematureRemoval значение bPrematureRemoval
4830   Записывает в GameplayEffectRemovalInfo.bPredictionRejected значение bPredictionRejected
4831   Записывает в GameplayEffectRemovalInfo.EffectContext значение Effect.Spec.GetEffectContext()
4832   Записывает в GameplayEffectRemovalInfo.OwningASC значение Owner
4834   Если (StacksToRemove > 0 && Effect.Spec.GetStackCount() > StacksToRemove)
4837     Объявляет — int32 StartingStackCount = Effect.Spec.GetStackCount();
4838     Вызывает Effect.Spec.SetStackCount(StartingStackCount - StacksToRemove)
4839     Вызывает OnStackCountChange(Effect, StartingStackCount, Effect.Spec.GetStackCount())
4840     Возвращает false
4846   Объявляет — const bool bIsNetAuthority = IsNetAuthority();
4847   Объявляет — AActor* OwnerActor = Owner->GetOwnerActor();
4848   Если (bIsNetAuthority && OwnerActor)
4850     Вызывает OwnerActor->FlushNetDormancy()
4854   Объявляет — bool bShouldInvokeGameplayCueEvent = true;
4855   Если (!bIsNetAuthority && Effect.PredictionKey.IsLocalClientKey() && Effect.PredictionKey.WasReceived() == false)
4858     Если (HasReceivedEffectWithPredictedKey(Effect.PredictionKey))
4860       Записывает в bShouldInvokeGameplayCueEvent значение false
4865   Обновляет bShouldInvokeGameplayCueEvent операцией &= с !Effect.bIsInhibited
4868   Вызывает InternalOnActiveGameplayEffectRemoved(Effect, bShouldInvokeGameplayCueEvent, GameplayEffectRemovalInfo)
4871   Если (UWorld* World = Owner->GetWorld())
4873     Если (Effect.DurationHandle.IsValid())
4875       Вызывает World->GetTimerManager().ClearTimer(Effect.DurationHandle)
4877     Если (Effect.PeriodHandle.IsValid())
4879       Вызывает World->GetTimerManager().ClearTimer(Effect.PeriodHandle)
4883   Объявляет — bool ModifiedArray = false;
4886   Если (IsLocked)
4889     Операция — PendingRemoves++
4891     Вызывает UE_LOGF(LogGameplayEffects, Verbose, "Begin Pending Remove: %ls. Auth: %d", *Effect.GetDebugString(), IsNetAuthority())
4893   Иначе
4900     Вызывает check(Idx < GameplayEffects_Internal.Num())
4902     Вызывает GameplayEffects_Internal.RemoveAtSwap(Idx)
4903     Записывает в ModifiedArray значение true
4906   Вызывает MarkArrayDirty()
4911   Вызывает Owner->GetOwner()->ForceNetUpdate()
4913   Возвращает ModifiedArray
4916 Вызывает UE_LOGF(LogGameplayEffects, Warning, "InternalRemoveActiveGameplayEffect called with invalid index: %d", Idx)
4917 Возвращает false
```

<a id="sym-614742"></a>

## FActiveGameplayEffectsContainer::InternalOnActiveGameplayEffectRemoved

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 4921 · function

```
void FActiveGameplayEffectsContainer::InternalOnActiveGameplayEffectRemoved(FActiveGameplayEffect & Effect,bool bInvokePredictedEffects,const FGameplayEffectRemovalInfo & GameplayEffectRemovalInfo)
```

AST · строки 4921–4947

```
4923 Вызывает SCOPE_CYCLE_COUNTER(STAT_OnActiveGameplayEffectRemoved)
4924 Вызывает SCOPE_CYCLE_UOBJECT(EffectDef, Effect.Spec.Def)
4927 Записывает в Effect.IsPendingRemove значение true
4929 Если (Effect.Spec.Def)
4932   Если (!Effect.bIsInhibited)
4934     Вызывает RemoveActiveGameplayEffectGrantedTagsAndModifiers(Effect, bInvokePredictedEffects, GameplayEffectRemovalInfo.bPredictionRejected)
4937   Вызывает RemoveCustomMagnitudeExternalDependencies(Effect)
4939 Иначе
4941   Вызывает UE_LOGF(LogGameplayEffects, Warning, "InternalOnActiveGameplayEffectRemoved called with no GameplayEffect: %ls", *Effect.Handle.ToString())
4944 Вызывает Effect.EventSet.OnEffectRemoved.Broadcast(GameplayEffectRemovalInfo)
4946 Вызывает OnActiveGameplayEffectRemovedDelegate.Broadcast(Effect)
```

<a id="sym-614743"></a>

## FActiveGameplayEffectsContainer::RemoveActiveGameplayEffectGrantedTagsAndModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 4949 · function

```
void FActiveGameplayEffectsContainer::RemoveActiveGameplayEffectGrantedTagsAndModifiers(const FActiveGameplayEffect & Effect,bool bInvokePredictedEffects,bool bPredictionRejected)
```

AST с фрагментами · строки 4949–5049

```
4952 Если (Effect.Spec.GetPeriod() <= UGameplayEffect::NO_PERIOD)
4954   Перебор — for (const FGameplayModifierInfo& Mod : Effect.Spec.Def->Modifiers)
4956     Если (Mod.Attribute.IsValid())
4958       Если (const FAggregatorRef* RefPtr = AttributeAggregatorMap.Find(Mod.Attribute))
4960         Вызывает RefPtr->Get()->RemoveAggregatorMod(Effect.Handle)
4966 Если (CVarGESimOnlyTags.GetValueOnAnyThread())
4971   Вызывает Owner->UpdateTagMap(Effect.Spec.Def->GetGrantedTags(), -1, ShouldUseMinimalReplication() ? EGameplayTagReplicationState::SimulatedTagOnly : EGameplayTagReplicationState::None)
4972   Вызывает Owner->UpdateTagMap(Effect.Spec.DynamicGrantedTags, -1, ShouldUseMinimalReplication() ? EGameplayTagReplicationState::SimulatedTagOnly : EGameplayTagReplicationState::None)
4974 Иначе
4979   Объявляет — const bool bIrisWithoutTagCountSerializer = UE::Net::ShouldUseIrisReplication() && !CVarReplicateTagCountContainerWithIris.GetValueOnAnyThread();
4980   Объявляет — const bool bShouldApplyTags = UE::GameplayEffect::CVarFixPredictedTagApplication.GetValueOnAnyThread() ? (bInvokePredictedEffects || bIrisWithoutTagCountSerializer) : (IsNetAuthority() || bPredictionRejected || bIrisWithoutTagCountSerializer);
4982   Если (bShouldApplyTags)
4985     Вызывает Owner->UpdateTagMap(Effect.Spec.Def->GetGrantedTags(), -1, bIrisWithoutTagCountSerializer ? EGameplayTagReplicationState::TagOnly : EGameplayTagReplicationState::CountToOwner)
4986     Вызывает Owner->UpdateTagMap(Effect.Spec.DynamicGrantedTags, -1, bIrisWithoutTagCountSerializer ? EGameplayTagReplicationState::TagOnly : EGameplayTagReplicationState::CountToOwner)
4991 Вызывает Owner->UnBlockAbilitiesWithTags(Effect.Spec.Def->GetBlockedAbilityTags())
4993 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
5022 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Update GameplayCue tags and events if (!Owner->bSuppressGameplayCues)
5027 Перебор — for (const FGameplayEffectCue& Cue : Effect.Spec.Def->GameplayCues)
5030   Если (ShouldUseMinimalReplication())
5032     Перебор — for (const FGameplayTag& CueTag : Cue.GameplayCueTags)
5034       Вызывает Owner->RemoveGameplayCue_MinimalReplication(CueTag)
5037   Иначе
5040     Вызывает Owner->UpdateTagMap(Cue.GameplayCueTags, -1, EGameplayTagReplicationState::None)
5042     Если (bInvokePredictedEffects)
5044       Вызывает Owner->InvokeGameplayCueEvent(Effect.Spec, EGameplayCueEvent::Removed)
```

<a id="sym-614744"></a>

## FActiveGameplayEffectsContainer::AddCustomMagnitudeExternalDependencies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5051 · function

```
void FActiveGameplayEffectsContainer::AddCustomMagnitudeExternalDependencies(FActiveGameplayEffect & Effect)
```

AST · строки 5051–5093

```
5053 Объявляет — const UGameplayEffect* GEDef = Effect.Spec.Def;
5054 Если (GEDef)
5056   Объявляет — const bool bIsNetAuthority = IsNetAuthority();
5059   Перебор — for (const FGameplayModifierInfo& CurMod : GEDef->Modifiers)
5061     Объявляет — TSubclassOf<UGameplayModMagnitudeCalculation> ModCalcClass = CurMod.ModifierMagnitude.GetCustomMagnitudeCalculationClass();
5062     Если (ModCalcClass)
5064       Объявляет — const UGameplayModMagnitudeCalculation* ModCalcClassCDO = ModCalcClass->GetDefaultObject<UGameplayModMagnitudeCalculation>();
5065       Если (ModCalcClassCDO)
5069         Объявляет — UWorld* World = Owner ? Owner->GetWorld() : nullptr;
5070         Объявляет — FOnExternalGameplayModifierDependencyChange* ExternalDelegate = ModCalcClassCDO->GetExternalModifierDependencyMulticast(Effect.Spec, World);
5071         Если (ExternalDelegate && (bIsNetAuthority || ModCalcClassCDO->ShouldAllowNonNetAuthorityDependencyRegistration()))
5073           Объявляет — FObjectKey ModCalcClassKey(*ModCalcClass);
5074           Объявляет — FCustomModifierDependencyHandle* ExistingDependencyHandle = CustomMagnitudeClassDependencies.Find(ModCalcClassKey);
5077           Если (ExistingDependencyHandle)
5079             Вызывает ExistingDependencyHandle->ActiveEffectHandles.Add(Effect.Handle)
5082           Иначе
5084             Объявляет — FCustomModifierDependencyHandle& NewDependencyHandle = CustomMagnitudeClassDependencies.Add(ModCalcClassKey);
5085             Записывает в NewDependencyHandle.ActiveDelegateHandle значение ExternalDelegate->AddRaw(this, &FActiveGameplayEffectsContainer::OnCustomMagnitudeExternalDependencyFired, ModCalcClass)
5086             Вызывает NewDependencyHandle.ActiveEffectHandles.Add(Effect.Handle)
```

<a id="sym-614745"></a>

## FActiveGameplayEffectsContainer::RemoveCustomMagnitudeExternalDependencies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5095 · function

```
void FActiveGameplayEffectsContainer::RemoveCustomMagnitudeExternalDependencies(FActiveGameplayEffect & Effect)
```

AST · строки 5095–5133

```
5097 Объявляет — const UGameplayEffect* GEDef = Effect.Spec.Def;
5098 Если (GEDef && CustomMagnitudeClassDependencies.Num() > 0)
5100   Объявляет — const bool bIsNetAuthority = IsNetAuthority();
5101   Перебор — for (const FGameplayModifierInfo& CurMod : GEDef->Modifiers)
5103     Объявляет — TSubclassOf<UGameplayModMagnitudeCalculation> ModCalcClass = CurMod.ModifierMagnitude.GetCustomMagnitudeCalculationClass();
5104     Если (ModCalcClass)
5106       Объявляет — const UGameplayModMagnitudeCalculation* ModCalcClassCDO = ModCalcClass->GetDefaultObject<UGameplayModMagnitudeCalculation>();
5107       Если (ModCalcClassCDO)
5109         Объявляет — UWorld* World = Owner ? Owner->GetWorld() : nullptr;
5110         Объявляет — FOnExternalGameplayModifierDependencyChange* ExternalDelegate = ModCalcClassCDO->GetExternalModifierDependencyMulticast(Effect.Spec, World);
5111         Если (ExternalDelegate && (bIsNetAuthority || ModCalcClassCDO->ShouldAllowNonNetAuthorityDependencyRegistration()))
5113           Объявляет — FObjectKey ModCalcClassKey(*ModCalcClass);
5114           Объявляет — FCustomModifierDependencyHandle* ExistingDependencyHandle = CustomMagnitudeClassDependencies.Find(ModCalcClassKey);
5117           Если (ExistingDependencyHandle)
5119             Вызывает ExistingDependencyHandle->ActiveEffectHandles.Remove(Effect.Handle)
5122             Если (ExistingDependencyHandle->ActiveEffectHandles.Num() == 0)
5124               Вызывает ExternalDelegate->Remove(ExistingDependencyHandle->ActiveDelegateHandle)
5125               Вызывает CustomMagnitudeClassDependencies.Remove(ModCalcClassKey)
```

<a id="sym-614746"></a>

## FActiveGameplayEffectsContainer::OnCustomMagnitudeExternalDependencyFired

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5135 · function

```
void FActiveGameplayEffectsContainer::OnCustomMagnitudeExternalDependencyFired(TSubclassOf<UGameplayModMagnitudeCalculation> MagnitudeCalculationClass)
```

AST · строки 5135–5173

```
5137 Если (MagnitudeCalculationClass)
5139   Объявляет — FObjectKey ModCalcClassKey(*MagnitudeCalculationClass);
5140   Объявляет — FCustomModifierDependencyHandle* ExistingDependencyHandle = CustomMagnitudeClassDependencies.Find(ModCalcClassKey);
5141   Если (ExistingDependencyHandle)
5143     Объявляет — const bool bIsNetAuthority = IsNetAuthority();
5144     Объявляет — const UGameplayModMagnitudeCalculation* CalcClassCDO = MagnitudeCalculationClass->GetDefaultObject<UGameplayModMagnitudeCalculation>();
5145     Объявляет — const bool bRequiresDormancyFlush = CalcClassCDO ? !CalcClassCDO->ShouldAllowNonNetAuthorityDependencyRegistration() : false;
5147     Объявляет — const TSet<FActiveGameplayEffectHandle>& HandlesNeedingUpdate = ExistingDependencyHandle->ActiveEffectHandles;
5150     Перебор — for (FActiveGameplayEffect& Effect : this)
5152       Если (HandlesNeedingUpdate.Contains(Effect.Handle))
5154         Если (bIsNetAuthority)
5158           Объявляет — AActor* OwnerActor = Owner ? Owner->GetOwnerActor() : nullptr;
5159           Если (bRequiresDormancyFlush && OwnerActor)
5161             Вызывает OwnerActor->FlushNetDormancy()
5164           Вызывает MarkItemDirty(Effect)
5167         Вызывает Effect.Spec.CalculateModifierMagnitudes()
5168         Вызывает UpdateAllAggregatorModMagnitudes(Effect)
```

<a id="sym-614747"></a>

## FActiveGameplayEffectsContainer::RestartActiveGameplayEffectDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5175 · function

```
void FActiveGameplayEffectsContainer::RestartActiveGameplayEffectDuration(FActiveGameplayEffect & ActiveGameplayEffect)
```

AST · строки 5175–5181

```
5177 Записывает в ActiveGameplayEffect.StartServerWorldTime значение GetServerWorldTime()
5178 Записывает в ActiveGameplayEffect.CachedStartServerWorldTime значение ActiveGameplayEffect.StartServerWorldTime
5179 Записывает в ActiveGameplayEffect.StartWorldTime значение GetWorldTime()
5180 Вызывает MarkItemDirty(ActiveGameplayEffect)
```

<a id="sym-614748"></a>

## FActiveGameplayEffectsContainer::GetReplicationCondition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5183 · function

```
ELifetimeCondition FActiveGameplayEffectsContainer::GetReplicationCondition() const
```

AST · строки 5183–5217

```
5185 Если (Owner)
5187   Объявляет — const EGameplayEffectReplicationMode ReplicationMode = Owner->ReplicationMode;
5188   Выбор ветви — switch (ReplicationMode)
5190     Ветка EGameplayEffectReplicationMode::Minimal
5192       Возвращает COND_Never
5195     Ветка EGameplayEffectReplicationMode::Mixed
5197       Если (IsNetAuthority())
5199         Возвращает COND_OwnerOnly
5201       Иначе
5203         Возвращает COND_ReplayOrOwner
5207     Ветка EGameplayEffectReplicationMode::Full
5208     Ветка default
5210       Возвращает COND_None
5216 Возвращает COND_None
```

<a id="sym-614749"></a>

## FActiveGameplayEffectsContainer::NetDeltaSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5219 · function

```
bool FActiveGameplayEffectsContainer::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms)
```

AST · строки 5219–5269

```
5223 Если (!IsUsingReplicationCondition() && DeltaParms.Writer != nullptr && Owner != nullptr)
5225   Объявляет — EGameplayEffectReplicationMode ReplicationMode = Owner->ReplicationMode;
5226   Если (ReplicationMode == EGameplayEffectReplicationMode::Minimal)
5228     Возвращает false
5230   Иначе
5230     Если (ReplicationMode == EGameplayEffectReplicationMode::Mixed)
5232       Если (UPackageMapClient* Client = Cast<UPackageMapClient>(DeltaParms.Map))
5234         Объявляет — UNetConnection* Connection = Client->GetConnection();
5237         Если (!Connection->IsReplay() || IsNetAuthority())
5241           Объявляет — const AActor* ParentOwner = Owner->GetOwner();
5242           Объявляет — const UNetConnection* ParentOwnerNetConnection = ParentOwner->GetNetConnection();
5243           Если (!ParentOwner->IsOwnedBy(Connection->OwningActor) && (ParentOwnerNetConnection != Connection))
5245             Объявляет — bool bIsChildConnection = false;
5246             Перебор — for (UChildConnection* ChildConnection : Connection->Children)
5248               Если (ParentOwner->IsOwnedBy(ChildConnection->OwningActor) || (ChildConnection == ParentOwnerNetConnection))
5250                 Записывает в bIsChildConnection значение true
5251                 Выходит из ближайшего цикла или switch — break;
5254             Если (!bIsChildConnection)
5256               Возвращает false
5264 Объявляет — bool RetVal = FastArrayDeltaSerialize<FActiveGameplayEffect>(GameplayEffects_Internal, DeltaParms, *this);
5268 Возвращает RetVal
```

<a id="sym-614750"></a>

## FActiveGameplayEffectsContainer::PostReplicatedReceive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5271 · function

```
void FActiveGameplayEffectsContainer::PostReplicatedReceive(const FFastArraySerializer::FPostReplicatedReceiveParameters & Parameters)
```

AST с фрагментами · строки 5271–5309

```
5275 Если (Owner != nullptr)
5277   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ActiveGameplayEffectsContainer_NetDeltaSerialize_CheckRepGameplayCues)
5279   Если ( LIKELY(UE::GameplayEffect::bSkipUnmappedReferencesCheckForGameplayCues) )
5281     Если (Owner->IsReadyForGameplayCues())
5283       Вызывает Owner->HandleDeferredGameplayCues(this)
5286   Иначе
5289     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!Parameters.bHasMoreUnmappedReferences) // Do not invoke GCs when we have missing information (like AActor*s in EffectContext)
5292     Записывает в NumConsecutiveUnmappedReferencesDebug значение 0
5293     Если (Owner->IsReadyForGameplayCues())
5295       Вызывает Owner->HandleDeferredGameplayCues(this)
5298     Операция — else { ++NumConsecutiveUnmappedReferencesDebug
5302     Объявляет — constexpr uint32 HighNumberOfConsecutiveUnmappedRefs = 30;
5303     Вызывает ensureMsgf(NumConsecutiveUnmappedReferencesDebug < HighNumberOfConsecutiveUnmappedRefs, TEXT("%hs: bHasMoreUnmappedReferences is preventing GameplayCues from firing"), __func__)
5304     Вызывает UE_CLOGF((NumConsecutiveUnmappedReferencesDebug % HighNumberOfConsecutiveUnmappedRefs) == 0, LogAbilitySystem, Error, "%s: bHasMoreUnmappedReferences is preventing GameplayCues from firing (%u consecutive misses)", __func__, NumConsecutiveUnmappedReferencesDebug)
5306   Фрагмент с неоднозначным синтаксисом — PRAGMA_ENABLE_DEPRECATION_WARNINGS }
```

<a id="sym-614751"></a>

## FActiveGameplayEffectsContainer::Uninitialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5311 · function

```
void FActiveGameplayEffectsContainer::Uninitialize()
```

AST · строки 5311–5332

```
5313 Объявляет — UWorld* World = IsValid(Owner) ? Owner->GetWorld() : nullptr;
5314 Перебор — for (FActiveGameplayEffect& CurEffect : this)
5316   Вызывает RemoveCustomMagnitudeExternalDependencies(CurEffect)
5319   Если (World)
5321     Если (CurEffect.DurationHandle.IsValid())
5323       Вызывает World->GetTimerManager().ClearTimer(CurEffect.DurationHandle)
5325     Если (CurEffect.PeriodHandle.IsValid())
5327       Вызывает World->GetTimerManager().ClearTimer(CurEffect.PeriodHandle)
5331 Вызывает ensure(CustomMagnitudeClassDependencies.Num() == 0)
```

<a id="sym-614752"></a>

## FActiveGameplayEffectsContainer::IsServerWorldTimeAvailable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5334 · function

```
bool FActiveGameplayEffectsContainer::IsServerWorldTimeAvailable() const
```

AST · строки 5334–5349

```
5336 Если (!IsValid(Owner))
5338   Возвращает false
5341 Объявляет — UWorld* World = Owner->GetWorld();
5342 Если (!World)
5344   Возвращает false
5347 Объявляет — AGameStateBase* GameState = World->GetGameState();
5348 Возвращает (GameState != nullptr)
```

<a id="sym-614753"></a>

## FActiveGameplayEffectsContainer::GetServerWorldTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5351 · function

```
float FActiveGameplayEffectsContainer::GetServerWorldTime() const
```

AST · строки 5351–5361

```
5353 Объявляет — UWorld* World = Owner->GetWorld();
5354 Объявляет — AGameStateBase* GameState = World->GetGameState();
5355 Если (GameState)
5357   Возвращает GameState->GetServerWorldTimeSeconds()
5360 Возвращает World->GetTimeSeconds()
```

<a id="sym-614754"></a>

## FActiveGameplayEffectsContainer::GetWorldTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5363 · function

```
float FActiveGameplayEffectsContainer::GetWorldTime() const
```

AST · строки 5363–5367

```
5365 Объявляет — UWorld *World = Owner->GetWorld();
5366 Возвращает World->GetTimeSeconds()
```

<a id="sym-614755"></a>

## FActiveGameplayEffectsContainer::CheckDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5369 · function

```
void FActiveGameplayEffectsContainer::CheckDuration(FActiveGameplayEffectHandle Handle)
```

AST · строки 5369–5495

```
5371 Вызывает GAMEPLAYEFFECT_SCOPE_LOCK()
5374 Цикл — for (int32 ActiveGEIdx = 0; ActiveGEIdx < GameplayEffects_Internal.Num(); ++ActiveGEIdx)
5376   Объявляет — FActiveGameplayEffect& Effect = GameplayEffects_Internal[ActiveGEIdx];
5377   Если (Effect.Handle != Handle)
5379     Переходит к следующей итерации — continue;
5382   Если (Effect.IsPendingRemove)
5386     Выходит из ближайшего цикла или switch — break;
5391   Объявляет — float Duration = Effect.GetDuration();
5395   Если (Duration <= 0.0f)
5397     Выходит из ближайшего цикла или switch — break;
5400   Объявляет — float CurrentTime = GetWorldTime();
5402   Объявляет — int32 StacksToRemove = -2;
5403   Объявляет — bool RefreshStartTime = false;
5404   Объявляет — bool RefreshDurationTimer = false;
5405   Объявляет — bool CheckForFinalPeriodicExec = false;
5407   Если (((Effect.StartWorldTime + Duration) < CurrentTime) || FMath::IsNearlyZero(CurrentTime - Duration - Effect.StartWorldTime, KINDA_SMALL_NUMBER))
5410     Выбор ветви — switch(Effect.Spec.Def->GetStackExpirationPolicy())
5412       Ветка EGameplayEffectStackingExpirationPolicy::ClearEntireStack
5413         Записывает в StacksToRemove значение -1
5414         Записывает в CheckForFinalPeriodicExec значение true
5415         Выходит из ближайшего цикла или switch — break;
5417       Ветка EGameplayEffectStackingExpirationPolicy::RemoveSingleStackAndRefreshDuration
5418         Записывает в StacksToRemove значение 1
5419         Записывает в CheckForFinalPeriodicExec значение (Effect.Spec.GetStackCount() == 1)
5420         Записывает в RefreshStartTime значение true
5421         Записывает в RefreshDurationTimer значение true
5422         Выходит из ближайшего цикла или switch — break;
5423       Ветка EGameplayEffectStackingExpirationPolicy::RefreshDuration
5424         Записывает в RefreshStartTime значение true
5425         Записывает в RefreshDurationTimer значение true
5426         Выходит из ближайшего цикла или switch — break;
5427     Операция — ;
5429   Иначе
5432     Записывает в RefreshDurationTimer значение true
5435   Объявляет — FTimerManager& TimerManager = Owner->GetWorld()->GetTimerManager();
5436   Если (CheckForFinalPeriodicExec)
5439     Если (Effect.PeriodHandle.IsValid() && TimerManager.TimerExists(Effect.PeriodHandle))
5441       Объявляет — float PeriodTimeRemaining = TimerManager.GetTimerRemaining(Effect.PeriodHandle);
5442       Если (PeriodTimeRemaining <= KINDA_SMALL_NUMBER && !Effect.bIsInhibited)
5444         Вызывает InternalExecutePeriodicGameplayEffect(Effect)
5449         Если ( Effect.IsPendingRemove )
5451           Выходит из ближайшего цикла или switch — break;
5456       Вызывает TimerManager.ClearTimer(Effect.PeriodHandle)
5460   Если (StacksToRemove >= -1)
5462     Вызывает InternalRemoveActiveGameplayEffect(ActiveGEIdx, StacksToRemove, false)
5465   Если (RefreshStartTime)
5467     Вызывает RestartActiveGameplayEffectDuration(Effect)
5471     Вызывает OnDurationChange(Effect)
5474   Если (RefreshDurationTimer)
5477     Объявляет — FTimerDelegate Delegate = FTimerDelegate::CreateUObject(Owner, &UAbilitySystemComponent::CheckDurationExpired, Effect.Handle);
5479     Объявляет — float NewTimerDuration = (Effect.StartWorldTime + Duration) - CurrentTime;
5480     Вызывает TimerManager.SetTimer(Effect.DurationHandle, Delegate, NewTimerDuration, false)
5482     Если (Effect.DurationHandle.IsValid() == false)
5484       Вызывает UE_LOGF(LogGameplayEffects, Warning, "Failed to set new timer in ::CheckDuration. Timer trying to be set for: %.2f. Removing GE instead", NewTimerDuration)
5485       Если (!Effect.IsPendingRemove)
5487         Вызывает InternalRemoveActiveGameplayEffect(ActiveGEIdx, -1, false)
5489       Вызывает check(Effect.IsPendingRemove)
5493   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-614756"></a>

## FActiveGameplayEffectsContainer::CanApplyAttributeModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5497 · function

```
bool FActiveGameplayEffectsContainer::CanApplyAttributeModifiers(const UGameplayEffect * GameplayEffect,float Level,const FGameplayEffectContextHandle & EffectContext)
```

AST · строки 5497–5528

```
5499 Вызывает SCOPE_CYCLE_COUNTER(STAT_GameplayEffectsCanApplyAttributeModifiers)
5501 Объявляет — FGameplayEffectSpec Spec(GameplayEffect, EffectContext, Level);
5503 Вызывает Spec.CalculateModifierMagnitudes()
5505 Цикл — for(int32 ModIdx = 0; ModIdx < Spec.Modifiers.Num(); ++ModIdx)
5507   Объявляет — const FGameplayModifierInfo& ModDef = Spec.Def->Modifiers[ModIdx];
5508   Объявляет — const FModifierSpec& ModSpec = Spec.Modifiers[ModIdx];
5511   Если (ModDef.ModifierOp == EGameplayModOp::Additive)
5513     Если (!ModDef.Attribute.IsValid())
5515       Переходит к следующей итерации — continue;
5517     Объявляет — const UAttributeSet* Set = Owner->GetAttributeSubobject(ModDef.Attribute.GetAttributeSetClass());
5518     Объявляет — float CurrentValue = ModDef.Attribute.GetNumericValueChecked(Set);
5519     Объявляет — float CostValue = ModSpec.GetEvaluatedMagnitude();
5521     Если (CurrentValue + CostValue < 0.f)
5523       Возвращает false
5527 Возвращает true
```

<a id="sym-614757"></a>

## FActiveGameplayEffectsContainer::GetActiveEffectsTimeRemaining

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5530 · function

```
TArray<float> FActiveGameplayEffectsContainer::GetActiveEffectsTimeRemaining(const FGameplayEffectQuery & Query) const
```

AST · строки 5530–5553

```
5532 Вызывает SCOPE_CYCLE_COUNTER(STAT_GameplayEffectsGetActiveEffectsTimeRemaining)
5534 Объявляет — float CurrentTime = GetWorldTime();
5536 Объявляет — TArray<float> ReturnList;
5538 Перебор — for (const FActiveGameplayEffect& Effect : this)
5540   Если (!Query.Matches(Effect))
5542     Переходит к следующей итерации — continue;
5545   Объявляет — float Elapsed = CurrentTime - Effect.StartWorldTime;
5546   Объявляет — float Duration = Effect.GetDuration();
5548   Вызывает ReturnList.Add(Duration - Elapsed)
5552 Возвращает ReturnList
```

<a id="sym-614758"></a>

## FActiveGameplayEffectsContainer::GetActiveEffectsDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5555 · function

```
TArray<float> FActiveGameplayEffectsContainer::GetActiveEffectsDuration(const FGameplayEffectQuery & Query) const
```

AST · строки 5555–5573

```
5557 Вызывает SCOPE_CYCLE_COUNTER(STAT_GameplayEffectsGetActiveEffectsDuration)
5559 Объявляет — TArray<float> ReturnList;
5561 Перебор — for (const FActiveGameplayEffect& Effect : this)
5563   Если (!Query.Matches(Effect))
5565     Переходит к следующей итерации — continue;
5568   Вызывает ReturnList.Add(Effect.GetDuration())
5572 Возвращает ReturnList
```

<a id="sym-614759"></a>

## FActiveGameplayEffectsContainer::GetActiveEffectsTimeRemainingAndDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5575 · function

```
TArray<TPair<float,float>> FActiveGameplayEffectsContainer::GetActiveEffectsTimeRemainingAndDuration(const FGameplayEffectQuery & Query) const
```

AST · строки 5575–5598

```
5577 Вызывает SCOPE_CYCLE_COUNTER(STAT_GameplayEffectsGetActiveEffectsTimeRemainingAndDuration)
5579 Объявляет — TArray<TPair<float,float>> ReturnList;
5581 Объявляет — float CurrentTime = GetWorldTime();
5583 Перебор — for (const FActiveGameplayEffect& Effect : this)
5585   Если (!Query.Matches(Effect))
5587     Переходит к следующей итерации — continue;
5590   Объявляет — float Elapsed = CurrentTime - Effect.StartWorldTime;
5591   Объявляет — float Duration = Effect.GetDuration();
5593   Вызывает ReturnList.Emplace(Duration - Elapsed, Duration)
5597 Возвращает ReturnList
```

<a id="sym-614760"></a>

## FActiveGameplayEffectsContainer::GetActiveEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5600 · function

```
TArray<FActiveGameplayEffectHandle> FActiveGameplayEffectsContainer::GetActiveEffects(const FGameplayEffectQuery & Query) const
```

AST · строки 5600–5617

```
5602 Вызывает SCOPE_CYCLE_COUNTER(STAT_GameplayEffectsGetActiveEffects)
5604 Объявляет — TArray<FActiveGameplayEffectHandle> ReturnList;
5606 Перебор — for (const FActiveGameplayEffect& Effect : this)
5608   Если (!Query.Matches(Effect))
5610     Переходит к следующей итерации — continue;
5613   Вызывает ReturnList.Add(Effect.Handle)
5616 Возвращает ReturnList
```

<a id="sym-614761"></a>

## FActiveGameplayEffectsContainer::GetActiveEffectsEndTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5619 · function

```
float FActiveGameplayEffectsContainer::GetActiveEffectsEndTime(const FGameplayEffectQuery & Query,TArray<AActor * > & Instigators) const
```

AST · строки 5619–5625

```
5621 Объявляет — float EndTime = 0.f;
5622 Объявляет — float Duration = 0.f;
5623 Вызывает GetActiveEffectsEndTimeAndDuration(Query, EndTime, Duration, Instigators)
5624 Возвращает EndTime
```

<a id="sym-614762"></a>

## FActiveGameplayEffectsContainer::GetActiveEffectsEndTimeAndDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5627 · function

```
bool FActiveGameplayEffectsContainer::GetActiveEffectsEndTimeAndDuration(const FGameplayEffectQuery & Query,float & EndTime,float & Duration,TArray<AActor * > & Instigators) const
```

AST · строки 5627–5658

```
5629 Объявляет — bool FoundSomething = false;
5631 Перебор — for (const FActiveGameplayEffect& Effect : this)
5633   Если (!Query.Matches(Effect))
5635     Переходит к следующей итерации — continue;
5638   Записывает в FoundSomething значение true
5640   Объявляет — float ThisEndTime = Effect.GetEndTime();
5641   Если (ThisEndTime <= UGameplayEffect::INFINITE_DURATION)
5644     Записывает в EndTime значение -1.f
5645     Записывает в Duration значение -1.f
5646     Возвращает true
5649   Если (ThisEndTime > EndTime)
5651     Записывает в EndTime значение ThisEndTime
5652     Записывает в Duration значение Effect.GetDuration()
5655   Вызывает Instigators.AddUnique(Effect.Spec.GetEffectContext().GetOriginalInstigator())
5657 Возвращает FoundSomething
```

<a id="sym-614763"></a>

## FActiveGameplayEffectsContainer::GetAllActiveEffectHandles

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5660 · function

```
TArray<FActiveGameplayEffectHandle> FActiveGameplayEffectsContainer::GetAllActiveEffectHandles() const
```

AST · строки 5660–5672

```
5662 Вызывает SCOPE_CYCLE_COUNTER(STAT_GameplayEffectsGetAllActiveEffectHandles)
5664 Объявляет — TArray<FActiveGameplayEffectHandle> ReturnList;
5666 Перебор — for (const FActiveGameplayEffect& Effect : this)
5668   Вызывает ReturnList.Add(Effect.Handle)
5671 Возвращает ReturnList
```

<a id="sym-614764"></a>

## FActiveGameplayEffectsContainer::ModifyActiveEffectStartTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5674 · function

```
void FActiveGameplayEffectsContainer::ModifyActiveEffectStartTime(FActiveGameplayEffectHandle Handle,float StartTimeDiff)
```

AST · строки 5674–5693

```
5676 Вызывает SCOPE_CYCLE_COUNTER(STAT_GameplayEffectsModifyActiveEffectStartTime)
5678 Объявляет — FActiveGameplayEffect* Effect = GetActiveGameplayEffect(Handle);
5680 Если (Effect)
5682   Обновляет Effect->StartWorldTime операцией += с StartTimeDiff
5683   Обновляет Effect->StartServerWorldTime операцией += с StartTimeDiff
5686   Вызывает CheckDuration(Handle)
5689   Вызывает OnDurationChange(*Effect)
5691   Вызывает MarkItemDirty(*Effect)
```

<a id="sym-614765"></a>

## FActiveGameplayEffectsContainer::RemoveActiveEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5695 · function

```
int32 FActiveGameplayEffectsContainer::RemoveActiveEffects(const FGameplayEffectQuery & Query,int32 StacksToRemove)
```

AST · строки 5695–5712

```
5698 Вызывает GAMEPLAYEFFECT_SCOPE_LOCK()
5699 Объявляет — int32 NumRemoved = 0;
5702 Цикл — for (int32 idx = GetNumGameplayEffects() - 1; idx >= 0; --idx)
5704   Объявляет — const FActiveGameplayEffect& Effect = *GetActiveGameplayEffect(idx);
5705   Если (Effect.IsPendingRemove == false && Query.Matches(Effect))
5707     Вызывает InternalRemoveActiveGameplayEffect(idx, StacksToRemove, true)
5708     Операция — ++NumRemoved
5711 Возвращает NumRemoved
```

<a id="sym-614766"></a>

## FActiveGameplayEffectsContainer::GetActiveEffectCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5714 · function

```
int32 FActiveGameplayEffectsContainer::GetActiveEffectCount(const FGameplayEffectQuery & Query,bool bEnforceOnGoingCheck) const
```

AST · строки 5714–5730

```
5716 Объявляет — int32 Count = 0;
5718 Перебор — for (const FActiveGameplayEffect& Effect : this)
5720   Если (!Effect.bIsInhibited || !bEnforceOnGoingCheck)
5722     Если (Query.Matches(Effect))
5724       Обновляет Count операцией += с Effect.Spec.GetStackCount()
5729 Возвращает Count
```

<a id="sym-614767"></a>

## FActiveGameplayEffectsContainer::RegisterGameplayAttributeEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5732 · function

```
FOnGameplayAttributeChange & FActiveGameplayEffectsContainer::RegisterGameplayAttributeEvent(FGameplayAttribute Attribute)
```

Границы Ctags с фрагментами · строки 5732–5737

```
5734 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return AttributeChangeDelegates.FindOrAdd(Attribute);
5736 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-614768"></a>

## FActiveGameplayEffectsContainer::GetGameplayAttributeValueChangeDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5739 · function

```
FOnGameplayAttributeValueChange & FActiveGameplayEffectsContainer::GetGameplayAttributeValueChangeDelegate(FGameplayAttribute Attribute)
```

Возвращает результат AttributeValueChangeDelegates.FindOrAdd с аргументами Attribute. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5739–5742

```
5741 Возвращает AttributeValueChangeDelegates.FindOrAdd(Attribute)
```

<a id="sym-614769"></a>

## FActiveGameplayEffectsContainer::HasReceivedEffectWithPredictedKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5744 · function

```
bool FActiveGameplayEffectsContainer::HasReceivedEffectWithPredictedKey(FPredictionKey PredictionKey) const
```

AST · строки 5744–5755

```
5746 Перебор — for (const FActiveGameplayEffect& Effect : this)
5748   Если (Effect.PredictionKey == PredictionKey && Effect.PredictionKey.WasReceived() == true)
5750     Возвращает true
5754 Возвращает false
```

<a id="sym-614770"></a>

## FActiveGameplayEffectsContainer::HasPredictedEffectWithPredictedKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5757 · function

```
bool FActiveGameplayEffectsContainer::HasPredictedEffectWithPredictedKey(FPredictionKey PredictionKey) const
```

AST · строки 5757–5768

```
5759 Перебор — for (const FActiveGameplayEffect& Effect : this)
5761   Если (Effect.PredictionKey == PredictionKey && Effect.PredictionKey.WasReceived() == false)
5763     Возвращает true
5767 Возвращает false
```

<a id="sym-614771"></a>

## FActiveGameplayEffectsContainer::GetActiveGameplayEffectDataByAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5770 · function

```
void FActiveGameplayEffectsContainer::GetActiveGameplayEffectDataByAttribute(TMultiMap<FGameplayAttribute,FActiveGameplayEffectsContainer::DebugExecutedGameplayEffectData> & EffectMap) const
```

AST · строки 5770–5804

```
5772 Вызывает EffectMap.Empty()
5775 Перебор — for (const FActiveGameplayEffect& Effect : this)
5777   Если (Effect.Spec.Def && Effect.Spec.Modifiers.Num() == Effect.Spec.Def->Modifiers.Num())
5779     Цикл — for (int32 Idx = 0; Idx < Effect.Spec.Modifiers.Num(); ++Idx)
5781       Объявляет — FActiveGameplayEffectsContainer::DebugExecutedGameplayEffectData Data;
5782       Записывает в Data.Attribute значение Effect.Spec.Def->Modifiers[Idx].Attribute
5783       Записывает в Data.ActivationState значение Effect.bIsInhibited ? TEXT("INHIBITED") : TEXT("ACTIVE")
5784       Записывает в Data.GameplayEffectName значение Effect.Spec.Def->GetName()
5785       Записывает в Data.ModifierOp значение Effect.Spec.Def->Modifiers[Idx].ModifierOp
5786       Записывает в Data.Magnitude значение Effect.Spec.Modifiers[Idx].GetEvaluatedMagnitude()
5787       Если (Effect.Spec.GetStackCount() > 1)
5789         Записывает в Data.Magnitude значение GameplayEffectUtilities::ComputeStackedModifierMagnitude(Data.Magnitude, Effect.Spec.GetStackCount(), Data.ModifierOp)
5791       Записывает в Data.StackCount значение Effect.Spec.GetStackCount()
5793       Вызывает EffectMap.Add(Data.Attribute, Data)
5797 Ветка препроцессора — #if ENABLE_VISUAL_LOG
5799   Перебор — for (FActiveGameplayEffectsContainer::DebugExecutedGameplayEffectData Data : DebugExecutedGameplayEffects)
5801     Вызывает EffectMap.Add(Data.Attribute, Data)
```

<a id="sym-614772"></a>

## FActiveGameplayEffectsContainer::DescribeSelfToVisLog

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5807 · function

```
void FActiveGameplayEffectsContainer::DescribeSelfToVisLog(FVisualLogEntry * Snapshot) const
```

AST · строки 5807–5899

```
5809 Объявляет — TMultiMap<FGameplayAttribute, FActiveGameplayEffectsContainer::DebugExecutedGameplayEffectData> EffectMap;
5811 Вызывает GetActiveGameplayEffectDataByAttribute(EffectMap)
5813 Если (EffectMap.Num() > 0)
5815   Объявляет — FVisualLogStatusCategory AttributeModStatus;
5816   Записывает в AttributeModStatus.Category значение TEXT("Attribute Mods")
5819   Объявляет — TArray<FGameplayAttribute> AttributeKeys;
5820   Вызывает EffectMap.GetKeys(AttributeKeys)
5822   Перебор — for (const FGameplayAttribute& Attribute : AttributeKeys)
5824     Объявляет — FVisualLogStatusCategory AttributeModCategory;
5825     Записывает в AttributeModCategory.Category значение Attribute.GetName()
5827     Объявляет — TArray<FActiveGameplayEffectsContainer::DebugExecutedGameplayEffectData> AttributeEffects;
5828     Вызывает EffectMap.MultiFind(Attribute, AttributeEffects)
5830     Объявляет — float CombinedModifierValue = 0.f;
5831     Перебор — for (const FActiveGameplayEffectsContainer::DebugExecutedGameplayEffectData& DebugData : AttributeEffects)
5833       Вызывает AttributeModCategory.Add(DebugData.GameplayEffectName, DebugData.ActivationState)
5834       Вызывает AttributeModCategory.Add(TEXT("Magnitude"), FString::Printf(TEXT("%f"), DebugData.Magnitude))
5836       Если (DebugData.ActivationState != "INHIBITED")
5838         Обновляет CombinedModifierValue операцией += с DebugData.Magnitude
5842     Вызывает AttributeModCategory.Add(TEXT("Total Modification"), FString::Printf(TEXT("%f"), CombinedModifierValue))
5843     Вызывает AttributeModStatus.AddChild(AttributeModCategory)
5846   Вызывает Snapshot->Status.Add(AttributeModStatus)
5849 Объявляет — FVisualLogStatusCategory ActiveEffectsCategory;
5850 Записывает в ActiveEffectsCategory.Category значение TEXT("Active Effects")
5853 Объявляет — int32 NumGameplayEffects = GetNumGameplayEffects();
5854 Цикл — for (int32 ActiveGEIdx = 0; ActiveGEIdx < NumGameplayEffects; ++ActiveGEIdx)
5856   Объявляет — FVisualLogStatusCategory ActiveGELog;
5858   Объявляет — const FActiveGameplayEffect& Effect = *GetActiveGameplayEffect(ActiveGEIdx);
5859   Записывает в ActiveGELog.Category значение FString::Printf(TEXT("[%s] %s"), *Effect.Handle.ToString(), *Effect.Spec.ToSimpleString())
5861   Объявляет — FVisualLogStatusCategory SpecLogStatus = Effect.Spec.GrabVisLogStatus();
5862   Вызывает ActiveGELog.AddChild(SpecLogStatus)
5864   Если (Effect.StartWorldTime > 0.0f)
5866     Вызывает ActiveGELog.Add(TEXT("StartWorldTime"), FString::Printf(TEXT("%.3f"), Effect.StartWorldTime))
5869   Если (Effect.StartServerWorldTime > 0.0f)
5871     Вызывает ActiveGELog.Add(TEXT("ServerStartWorldTime"), FString::Printf(TEXT("%.3f"), Effect.StartServerWorldTime))
5874   Если (Effect.DurationHandle.IsValid())
5876     Вызывает ActiveGELog.Add(TEXT("Duration"), FString::Printf(TEXT("%.3f"), Effect.GetDuration()))
5877     Вызывает ActiveGELog.Add(TEXT("TimeRemaining"), FString::Printf(TEXT("%.3f"), Effect.GetTimeRemaining(GetWorldTime())))
5880   Если (Effect.PredictionKey.IsValidKey())
5882     Вызывает ActiveGELog.Add(TEXT("PredictionKey"), Effect.PredictionKey.ToString())
5885   Если (Effect.IsPendingRemove)
5887     Вызывает ActiveGELog.Add(TEXT("IsPendingRemove"), TEXT("true"))
5890   Если (Effect.bIsInhibited)
5892     Вызывает ActiveGELog.Add(TEXT("Inhibited"), TEXT("true"))
5895   Вызывает ActiveEffectsCategory.AddChild(ActiveGELog)
5898 Вызывает Snapshot->Status.Add(ActiveEffectsCategory)
```

<a id="sym-614773"></a>

## FActiveGameplayEffectsContainer::DebugCyclicAggregatorBroadcasts

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5902 · function

```
void FActiveGameplayEffectsContainer::DebugCyclicAggregatorBroadcasts(FAggregator * TriggeredAggregator)
```

AST · строки 5902–5933

```
5904 Цикл — for (auto It = AttributeAggregatorMap.CreateIterator(); It; ++It)
5906   Объявляет — FAggregatorRef AggregatorRef = It.Value();
5907   Объявляет — FGameplayAttribute Attribute = It.Key();
5908   Если (FAggregator* Aggregator = AggregatorRef.Get())
5910     Если (Aggregator == TriggeredAggregator)
5912       Вызывает UE_LOGF(LogGameplayEffects, Warning, " Attribute %ls was the triggered aggregator (%ls)", *Attribute.GetName(), *Owner->GetPathName())
5914     Иначе
5914       Если (Aggregator->BroadcastingDirtyCount > 0)
5916         Вызывает UE_LOGF(LogGameplayEffects, Warning, " Attribute %ls is broadcasting dirty (%ls)", *Attribute.GetName(), *Owner->GetPathName())
5918       Иначе
5920         Переходит к следующей итерации — continue;
5923     Перебор — for (FActiveGameplayEffectHandle Handle : Aggregator->Dependents)
5925       Объявляет — UAbilitySystemComponent* ASC = Handle.GetOwningAbilitySystemComponent();
5926       Если (ASC)
5928         Вызывает UE_LOGF(LogGameplayEffects, Warning, "  Dependant (%ls) GE: %ls", *ASC->GetPathName(), *GetNameSafe(ASC->GetGameplayEffectDefForHandle(Handle)))
```

<a id="sym-614774"></a>

## FActiveGameplayEffectsContainer::CloneFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 5935 · function

```
void FActiveGameplayEffectsContainer::CloneFrom(const FActiveGameplayEffectsContainer & Source)
```

AST · строки 5935–6011

```
5938 Записывает в GameplayEffects_Internal значение Source.GameplayEffects_Internal
5941 Вызывает AttributeAggregatorMap.Reset()
5943 Объявляет — TArray< TPair<FAggregatorRef, FAggregatorRef> > SwappedAggregators;
5945 Перебор — for (auto& It : Source.AttributeAggregatorMap)
5947   Объявляет — const FGameplayAttribute& Attribute = It.Key;
5948   Объявляет — const FAggregatorRef& SourceAggregatorRef = It.Value;
5950   Объявляет — FAggregatorRef& NewAggregatorRef = FindOrCreateAttributeAggregator(Attribute);
5951   Объявляет — FAggregator* NewAggregator = NewAggregatorRef.Get();
5952   Объявляет — FAggregator::FOnAggregatorDirty OnDirtyDelegate = NewAggregator->OnDirty;
5955   Записывает в *NewAggregator значение *SourceAggregatorRef.Get()
5958   Записывает в NewAggregator->OnDirty значение OnDirtyDelegate
5960   Объявляет — TPair<FAggregatorRef, FAggregatorRef> SwappedPair;
5961   Записывает в SwappedPair.Key значение SourceAggregatorRef
5962   Записывает в SwappedPair.Value значение NewAggregatorRef
5964   Вызывает SwappedAggregators.Add(SwappedPair)
5968 Объявляет — TMap<FActiveGameplayEffectHandle, FActiveGameplayEffectHandle> SwappedHandles;
5970 Перебор — for (FActiveGameplayEffect& Effect : this)
5973   Вызывает Effect.Spec.DuplicateEffectContext()
5974   Вызывает Effect.Spec.SetupAttributeCaptureDefinitions()
5977   Вызывает Effect.Spec.RecaptureAttributeDataForClone(Source.Owner, Owner)
5979   Объявляет — FActiveGameplayEffectHandle& NewHandleRef = SwappedHandles.Add(Effect.Handle);
5980   Вызывает Effect.Spec.CapturedRelevantAttributes.UnregisterLinkedAggregatorCallbacks(Effect.Handle)
5982   Записывает в Effect.Handle значение FActiveGameplayEffectHandle::GenerateNewHandle(Owner)
5983   Вызывает Effect.Spec.CapturedRelevantAttributes.RegisterLinkedAggregatorCallbacks(Effect.Handle)
5984   Записывает в NewHandleRef значение Effect.Handle
5987   Перебор — for (TPair<FAggregatorRef, FAggregatorRef>& SwapAgg : SwappedAggregators)
5989     Вызывает Effect.Spec.CapturedRelevantAttributes.SwapAggregator( SwapAgg.Key, SwapAgg.Value )
5994 Перебор — for (auto& It : AttributeAggregatorMap)
5996   Объявляет — FGameplayAttribute& Attribute = It.Key;
5997   Объявляет — FAggregatorRef& AggregatorRef = It.Value;
5998   Объявляет — FAggregator* Aggregator = AggregatorRef.Get();
5999   Если (Aggregator)
6001     Вызывает Aggregator->OnActiveEffectDependenciesSwapped(SwappedHandles)
6006 Перебор — for (auto& It : AttributeAggregatorMap)
6008   Объявляет — FAggregatorRef& AggregatorRef = It.Value;
6009   Вызывает AggregatorRef.Get()->BroadcastOnDirty()
```

<a id="sym-614775"></a>

## FGameplayEffectQuery::FGameplayEffectQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6017 · function

```
FGameplayEffectQuery::FGameplayEffectQuery()
```

AST · строки 6017–6021

```
6018 Инициализирует — : EffectSource(nullptr), EffectDefinition(nullptr)
6020 Пустое тело функции.
```

<a id="sym-614776"></a>

## FGameplayEffectQuery::FGameplayEffectQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6023 · function

```
FGameplayEffectQuery::FGameplayEffectQuery(const FGameplayEffectQuery & Other)
```

AST · строки 6023–6026

```
6025 Записывает в *this значение Other
```

<a id="sym-614777"></a>

## FGameplayEffectQuery::FGameplayEffectQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6029 · function

```
FGameplayEffectQuery::FGameplayEffectQuery(FActiveGameplayEffectQueryCustomMatch InCustomMatchDelegate)
```

AST · строки 6029–6034

```
6030 Инициализирует — : CustomMatchDelegate(InCustomMatchDelegate), EffectSource(nullptr), EffectDefinition(nullptr)
6033 Пустое тело функции.
```

<a id="sym-614778"></a>

## FGameplayEffectQuery::FGameplayEffectQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6036 · function

```
FGameplayEffectQuery::FGameplayEffectQuery(FGameplayEffectQuery && Other)
```

AST · строки 6036–6039

```
6038 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-614779"></a>

## FGameplayEffectQuery::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6041 · function

```
FGameplayEffectQuery & FGameplayEffectQuery::operator =(FGameplayEffectQuery && Other)
```

Границы Ctags · строки 6041–6054

```
6043 Записывает в CustomMatchDelegate значение MoveTemp(Other.CustomMatchDelegate)
6044 Записывает в CustomMatchDelegate_BP значение MoveTemp(Other.CustomMatchDelegate_BP)
6045 Записывает в OwningTagQuery значение MoveTemp(Other.OwningTagQuery)
6046 Записывает в EffectTagQuery значение MoveTemp(Other.EffectTagQuery)
6047 Записывает в SourceAggregateTagQuery значение MoveTemp(Other.SourceAggregateTagQuery)
6048 Записывает в SourceTagQuery значение MoveTemp(Other.SourceTagQuery)
6049 Записывает в ModifyingAttribute значение MoveTemp(Other.ModifyingAttribute)
6050 Записывает в EffectSource значение Other.EffectSource
6051 Записывает в EffectDefinition значение Other.EffectDefinition
6052 Записывает в IgnoreHandles значение MoveTemp(Other.IgnoreHandles)
6053 Возвращает *this
```

<a id="sym-614780"></a>

## FGameplayEffectQuery::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6056 · function

```
FGameplayEffectQuery & FGameplayEffectQuery::operator =(const FGameplayEffectQuery & Other)
```

Границы Ctags · строки 6056–6069

```
6058 Записывает в CustomMatchDelegate значение Other.CustomMatchDelegate
6059 Записывает в CustomMatchDelegate_BP значение Other.CustomMatchDelegate_BP
6060 Записывает в OwningTagQuery значение Other.OwningTagQuery
6061 Записывает в EffectTagQuery значение Other.EffectTagQuery
6062 Записывает в SourceAggregateTagQuery значение Other.SourceAggregateTagQuery
6063 Записывает в SourceTagQuery значение Other.SourceTagQuery
6064 Записывает в ModifyingAttribute значение Other.ModifyingAttribute
6065 Записывает в EffectSource значение Other.EffectSource
6066 Записывает в EffectDefinition значение Other.EffectDefinition
6067 Записывает в IgnoreHandles значение Other.IgnoreHandles
6068 Возвращает *this
```

<a id="sym-614781"></a>

## FGameplayEffectQuery::Matches

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6072 · function

```
bool FGameplayEffectQuery::Matches(const FActiveGameplayEffect & Effect) const
```

AST · строки 6072–6103

```
6078 Если (IgnoreHandles.Contains(Effect.Handle))
6080   Возвращает false
6083 Если (CustomMatchDelegate.IsBound())
6085   Если (CustomMatchDelegate.Execute(Effect) == false)
6087     Возвращает false
6091 Если (CustomMatchDelegate_BP.IsBound())
6093   Объявляет — bool bDelegateMatches = false;
6094   Вызывает CustomMatchDelegate_BP.Execute(Effect, bDelegateMatches)
6095   Если (bDelegateMatches == false)
6097     Возвращает false
6101 Возвращает Matches(Effect.Spec)
```

<a id="sym-614782"></a>

## FGameplayEffectQuery::Matches

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6105 · function

```
bool FGameplayEffectQuery::Matches(const FGameplayEffectSpec & Spec) const
```

AST · строки 6105–6209

```
6107 Если (Spec.Def == nullptr)
6109   Возвращает false
6112 Если (OwningTagQuery.IsEmpty() == false)
6116   Вызывает check(IsInGameThread())
6117   Объявляет — static FGameplayTagContainer TargetTags;
6118   Вызывает TargetTags.Reset()
6124   Вызывает Spec.GetAllAssetTags(TargetTags)
6125   Вызывает Spec.GetAllGrantedTags(TargetTags)
6127   Если (OwningTagQuery.Matches(TargetTags) == false)
6129     Возвращает false
6133 Если (EffectTagQuery.IsEmpty() == false)
6137   Вызывает check(IsInGameThread())
6138   Объявляет — static FGameplayTagContainer GETags;
6139   Вызывает GETags.Reset()
6141   Вызывает Spec.GetAllAssetTags(GETags)
6143   Если (EffectTagQuery.Matches(GETags) == false)
6145     Возвращает false
6149 Если (SourceAggregateTagQuery.IsEmpty() == false)
6151   Объявляет — FGameplayTagContainer const& SourceAggregateTags = *Spec.CapturedSourceTags.GetAggregatedTags();
6152   Если (SourceAggregateTagQuery.Matches(SourceAggregateTags) == false)
6154     Возвращает false
6158 Если (SourceTagQuery.IsEmpty() == false)
6160   Объявляет — FGameplayTagContainer const& SourceSpecTags = Spec.CapturedSourceTags.GetSpecTags();
6161   Если (SourceTagQuery.Matches(SourceSpecTags) == false)
6163     Возвращает false
6168 Если (ModifyingAttribute.IsValid())
6170   Объявляет — bool bEffectModifiesThisAttribute = false;
6172   Цикл — for (int32 ModIdx = 0; ModIdx < Spec.Modifiers.Num(); ++ModIdx)
6174     Объявляет — const FGameplayModifierInfo& ModDef = Spec.Def->Modifiers[ModIdx];
6175     Объявляет — const FModifierSpec& ModSpec = Spec.Modifiers[ModIdx];
6177     Если (ModDef.Attribute == ModifyingAttribute)
6179       Записывает в bEffectModifiesThisAttribute значение true
6180       Выходит из ближайшего цикла или switch — break;
6183   Если (bEffectModifiesThisAttribute == false)
6186     Возвращает false
6191 Если (EffectSource != nullptr)
6193   Если (Spec.GetEffectContext().GetSourceObject() != EffectSource)
6195     Возвращает false
6200 Если (EffectDefinition != nullptr)
6202   Если (Spec.Def != EffectDefinition.GetDefaultObject())
6204     Возвращает false
6208 Возвращает true
```

<a id="sym-614783"></a>

## FGameplayEffectQuery::IsEmpty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6211 · function

```
bool FGameplayEffectQuery::IsEmpty() const
```

AST · строки 6211–6225

```
6213 Возвращает ( !CustomMatchDelegate.IsBound() && !CustomMatchDelegate_BP.IsBound() && OwningTagQuery.IsEmpty() && EffectTagQuery.IsEmpty() && SourceAggregateTagQuery.IsEmpty() && SourceTagQuery.IsEmpty() && !ModifyingAttribute.IsValid() && !EffectSource && !EffectDefinition )
```

<a id="sym-614784"></a>

## FGameplayEffectQuery::MakeQuery_MatchAnyOwningTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6228 · function

```
FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchAnyOwningTags(const FGameplayTagContainer & InTags)
```

AST · строки 6228–6234

```
6230 Вызывает SCOPE_CYCLE_COUNTER(STAT_MakeGameplayEffectQuery)
6231 Объявляет — FGameplayEffectQuery OutQuery;
6232 Записывает в OutQuery.OwningTagQuery значение FGameplayTagQuery::MakeQuery_MatchAnyTags(InTags)
6233 Возвращает OutQuery
```

<a id="sym-614785"></a>

## FGameplayEffectQuery::MakeQuery_MatchAllOwningTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6237 · function

```
FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchAllOwningTags(const FGameplayTagContainer & InTags)
```

AST · строки 6237–6243

```
6239 Вызывает SCOPE_CYCLE_COUNTER(STAT_MakeGameplayEffectQuery)
6240 Объявляет — FGameplayEffectQuery OutQuery;
6241 Записывает в OutQuery.OwningTagQuery значение FGameplayTagQuery::MakeQuery_MatchAllTags(InTags)
6242 Возвращает OutQuery
```

<a id="sym-614786"></a>

## FGameplayEffectQuery::MakeQuery_MatchNoOwningTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6246 · function

```
FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchNoOwningTags(const FGameplayTagContainer & InTags)
```

AST · строки 6246–6252

```
6248 Вызывает SCOPE_CYCLE_COUNTER(STAT_MakeGameplayEffectQuery)
6249 Объявляет — FGameplayEffectQuery OutQuery;
6250 Записывает в OutQuery.OwningTagQuery значение FGameplayTagQuery::MakeQuery_MatchNoTags(InTags)
6251 Возвращает OutQuery
```

<a id="sym-614787"></a>

## FGameplayEffectQuery::MakeQuery_MatchAnyEffectTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6255 · function

```
FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchAnyEffectTags(const FGameplayTagContainer & InTags)
```

AST · строки 6255–6261

```
6257 Вызывает SCOPE_CYCLE_COUNTER(STAT_MakeGameplayEffectQuery)
6258 Объявляет — FGameplayEffectQuery OutQuery;
6259 Записывает в OutQuery.EffectTagQuery значение FGameplayTagQuery::MakeQuery_MatchAnyTags(InTags)
6260 Возвращает OutQuery
```

<a id="sym-614788"></a>

## FGameplayEffectQuery::MakeQuery_MatchAllEffectTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6264 · function

```
FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchAllEffectTags(const FGameplayTagContainer & InTags)
```

AST · строки 6264–6270

```
6266 Вызывает SCOPE_CYCLE_COUNTER(STAT_MakeGameplayEffectQuery)
6267 Объявляет — FGameplayEffectQuery OutQuery;
6268 Записывает в OutQuery.EffectTagQuery значение FGameplayTagQuery::MakeQuery_MatchAllTags(InTags)
6269 Возвращает OutQuery
```

<a id="sym-614789"></a>

## FGameplayEffectQuery::MakeQuery_MatchNoEffectTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6273 · function

```
FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchNoEffectTags(const FGameplayTagContainer & InTags)
```

AST · строки 6273–6279

```
6275 Вызывает SCOPE_CYCLE_COUNTER(STAT_MakeGameplayEffectQuery)
6276 Объявляет — FGameplayEffectQuery OutQuery;
6277 Записывает в OutQuery.EffectTagQuery значение FGameplayTagQuery::MakeQuery_MatchNoTags(InTags)
6278 Возвращает OutQuery
```

<a id="sym-614790"></a>

## FGameplayEffectQuery::MakeQuery_MatchAnySourceSpecTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6282 · function

```
FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchAnySourceSpecTags(const FGameplayTagContainer & InTags)
```

AST · строки 6282–6288

```
6284 Вызывает SCOPE_CYCLE_COUNTER(STAT_MakeGameplayEffectQuery)
6285 Объявляет — FGameplayEffectQuery OutQuery;
6286 Записывает в OutQuery.SourceTagQuery значение FGameplayTagQuery::MakeQuery_MatchAnyTags(InTags)
6287 Возвращает OutQuery
```

<a id="sym-614791"></a>

## FGameplayEffectQuery::MakeQuery_MatchAllSourceSpecTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6291 · function

```
FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchAllSourceSpecTags(const FGameplayTagContainer & InTags)
```

AST · строки 6291–6297

```
6293 Вызывает SCOPE_CYCLE_COUNTER(STAT_MakeGameplayEffectQuery)
6294 Объявляет — FGameplayEffectQuery OutQuery;
6295 Записывает в OutQuery.SourceTagQuery значение FGameplayTagQuery::MakeQuery_MatchAllTags(InTags)
6296 Возвращает OutQuery
```

<a id="sym-614792"></a>

## FGameplayEffectQuery::MakeQuery_MatchNoSourceSpecTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6300 · function

```
FGameplayEffectQuery FGameplayEffectQuery::MakeQuery_MatchNoSourceSpecTags(const FGameplayTagContainer & InTags)
```

AST · строки 6300–6306

```
6302 Вызывает SCOPE_CYCLE_COUNTER(STAT_MakeGameplayEffectQuery)
6303 Объявляет — FGameplayEffectQuery OutQuery;
6304 Записывает в OutQuery.SourceTagQuery значение FGameplayTagQuery::MakeQuery_MatchNoTags(InTags)
6305 Возвращает OutQuery
```

<a id="sym-614793"></a>

## FGameplayEffectQuery::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6308 · function

```
bool FGameplayEffectQuery::operator ==(const FGameplayEffectQuery & Other) const
```

AST · строки 6308–6319

```
6310 Возвращает CustomMatchDelegate_BP == Other.CustomMatchDelegate_BP && OwningTagQuery == Other.OwningTagQuery && EffectTagQuery == Other.EffectTagQuery && SourceAggregateTagQuery == Other.SourceAggregateTagQuery && SourceTagQuery == Other.SourceTagQuery && ModifyingAttribute == Other.ModifyingAttribute && EffectSource == Other.EffectSource && EffectDefinition == Other.EffectDefinition && IgnoreHandles == Other.IgnoreHandles
```

<a id="sym-614794"></a>

## FGameplayEffectQuery::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6321 · function

```
bool FGameplayEffectQuery::operator !=(const FGameplayEffectQuery & Other) const
```

AST · строки 6321–6324

```
6323 Возвращает !(*this == Other)
```

<a id="sym-614795"></a>

## FGameplayModifierInfo::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6326 · function

```
bool FGameplayModifierInfo::operator ==(const FGameplayModifierInfo & Other) const
```

AST · строки 6326–6359

```
6328 Если (Attribute != Other.Attribute)
6330   Возвращает false
6333 Если (ModifierOp != Other.ModifierOp)
6335   Возвращает false
6338 Если (ModifierMagnitude != Other.ModifierMagnitude)
6340   Возвращает false
6343 Если (EvaluationChannelSettings != Other.EvaluationChannelSettings)
6345   Возвращает false
6348 Если (SourceTags != Other.SourceTags)
6350   Возвращает false
6353 Если (TargetTags != Other.TargetTags)
6355   Возвращает false
6358 Возвращает true
```

<a id="sym-614796"></a>

## FGameplayModifierInfo::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6361 · function

```
bool FGameplayModifierInfo::operator !=(const FGameplayModifierInfo & Other) const
```

AST · строки 6361–6364

```
6363 Возвращает !(*this == Other)
```

<a id="sym-614797"></a>

## FInheritedTagContainer::UpdateInheritedTagProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6366 · function

```
void FInheritedTagContainer::UpdateInheritedTagProperties(const FInheritedTagContainer * Parent)
```

AST · строки 6366–6400

```
6369 Вызывает CombinedTags.Reset()
6372 Если (Parent)
6374   Цикл — for (auto Itr = Parent->CombinedTags.CreateConstIterator(); Itr; ++Itr)
6376     Если (!Itr->MatchesAny(Removed))
6378       Вызывает CombinedTags.AddTag(*Itr)
6384 Цикл — for (auto Itr = Added.CreateConstIterator(); Itr; ++Itr)
6389   Если (!Removed.HasTagExact(*Itr))
6391     Вызывает CombinedTags.AddTag(*Itr)
6395 Ветка препроцессора — #if WITH_EDITOR
```

<a id="sym-614798"></a>

## FInheritedTagContainer::ApplyTo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6402 · function

```
void FInheritedTagContainer::ApplyTo(FGameplayTagContainer & ApplyToContainer) const
```

AST · строки 6402–6424

```
6404 Если (ApplyToContainer.IsEmpty() && !CombinedTags.IsEmpty())
6408   Записывает в ApplyToContainer значение CombinedTags
6410 Иначе
6417   Объявляет — FGameplayTagContainer RemovesThatApply = Removed.Filter(ApplyToContainer);
6418   Объявляет — FGameplayTagContainer RemoveOverridesAdd = Added.FilterExact(Removed);
6419   Вызывает RemovesThatApply.AppendTags(RemoveOverridesAdd)
6421   Вызывает ApplyToContainer.AppendTags(Added)
6422   Вызывает ApplyToContainer.RemoveTags(RemovesThatApply)
```

<a id="sym-614799"></a>

## FInheritedTagContainer::AddTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6426 · function

```
void FInheritedTagContainer::AddTag(const FGameplayTag & TagToAdd)
```

AST · строки 6426–6431

```
6428 Вызывает Removed.RemoveTag(TagToAdd)
6429 Вызывает Added.AddTag(TagToAdd)
6430 Вызывает CombinedTags.AddTag(TagToAdd)
```

<a id="sym-614800"></a>

## FInheritedTagContainer::RemoveTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6433 · function

```
void FInheritedTagContainer::RemoveTag(const FGameplayTag & TagToRemove)
```

AST · строки 6433–6438

```
6435 Вызывает Added.RemoveTag(TagToRemove)
6436 Вызывает Removed.AddTag(TagToRemove)
6437 Вызывает CombinedTags.RemoveTag(TagToRemove)
```

<a id="sym-614801"></a>

## FInheritedTagContainer::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6440 · function

```
bool FInheritedTagContainer::operator ==(const FInheritedTagContainer & Other) const
```

AST · строки 6440–6445

```
6442 Возвращает CombinedTags == Other.CombinedTags && Added == Other.Added && Removed == Other.Removed
```

<a id="sym-614802"></a>

## FInheritedTagContainer::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6447 · function

```
bool FInheritedTagContainer::operator !=(const FInheritedTagContainer & Other) const
```

AST · строки 6447–6450

```
6449 Возвращает !(*this == Other)
```

<a id="sym-614803"></a>

## FActiveGameplayEffectsContainer::IncrementLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6452 · function

```
void FActiveGameplayEffectsContainer::IncrementLock()
```

AST · строки 6452–6455

```
6454 Операция — ScopedLockCount++
```

<a id="sym-614804"></a>

## FActiveGameplayEffectsContainer::DecrementLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6457 · function

```
void FActiveGameplayEffectsContainer::DecrementLock()
```

AST · строки 6457–6513

```
6459 Если (--ScopedLockCount == 0)
6464   Объявляет — FActiveGameplayEffect* PendingGameplayEffect = PendingGameplayEffectHead;
6465   Объявляет — FActiveGameplayEffect* Stop = *PendingGameplayEffectNext;
6466   Объявляет — bool ModifiedArray = false;
6468   Цикл с условием — while (PendingGameplayEffect != Stop)
6470     Если (!PendingGameplayEffect->IsPendingRemove)
6472       Вызывает GameplayEffects_Internal.Add(MoveTemp(*PendingGameplayEffect))
6473       Записывает в ModifiedArray значение true
6475     Иначе
6477       Операция — PendingRemoves--
6479     Записывает в PendingGameplayEffect значение PendingGameplayEffect->PendingNext
6483   Записывает в PendingGameplayEffectNext значение &PendingGameplayEffectHead
6488   Цикл — for (int32 idx=GameplayEffects_Internal.Num()-1; idx >= 0 && PendingRemoves > 0; --idx)
6490     Объявляет — FActiveGameplayEffect& Effect = GameplayEffects_Internal[idx];
6492     Если (Effect.IsPendingRemove)
6494       Вызывает UE_LOGF(LogGameplayEffects, Verbose, "%ls: Finish PendingRemove: %ls. Auth: %d", *GetNameSafe(Owner->GetOwnerActor()), *Effect.GetDebugString(), IsNetAuthority())
6496       Вызывает GameplayEffects_Internal.RemoveAtSwap(idx, EAllowShrinking::No)
6497       Записывает в ModifiedArray значение true
6498       Операция — PendingRemoves--
6502   Если (!ensure(PendingRemoves == 0))
6504     Вызывает UE_LOGF(LogGameplayEffects, Error, "~FScopedActiveGameplayEffectLock has %d pending removes after a scope lock removal", PendingRemoves)
6505     Записывает в PendingRemoves значение 0
6508   Если (ModifiedArray)
6510     Вызывает MarkArrayDirty()
```

<a id="sym-614805"></a>

## FScopedActiveGameplayEffectLock::FScopedActiveGameplayEffectLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6515 · function

```
FScopedActiveGameplayEffectLock::FScopedActiveGameplayEffectLock(FActiveGameplayEffectsContainer & InContainer)
```

AST · строки 6515–6519

```
6516 Инициализирует — : Container(InContainer)
6518 Вызывает Container.IncrementLock()
```

<a id="sym-614806"></a>

## FScopedActiveGameplayEffectLock::~FScopedActiveGameplayEffectLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffect.cpp, строка 6521 · function

```
FScopedActiveGameplayEffectLock::~FScopedActiveGameplayEffectLock()
```

Передаёт управление Container.DecrementLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6521–6524

```
6523 Вызывает Container.DecrementLock()
```

<a id="sym-614807"></a>

## UE::AbilitySystem::Private::MultiplyMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 12 · function

```
float UE::AbilitySystem::Private::MultiplyMods(const TArray<FAggregatorMod> & InMods)
```

AST · строки 12–25

```
14 Объявляет — float Result = 1.0f;
16 Перебор — for (const FAggregatorMod& Mod : InMods)
18   Если (Mod.Qualifies())
20     Обновляет Result операцией *= с Mod.EvaluatedMagnitude
24 Возвращает Result
```

<a id="sym-614808"></a>

## FAggregatorMod::UpdateQualifies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 28 · function

```
void FAggregatorMod::UpdateQualifies(const FAggregatorEvaluateParameters & Parameters) const
```

AST · строки 28–74

```
30 Объявляет — static const FGameplayTagContainer EmptyTagContainer;
31 Объявляет — const FGameplayTagContainer& SrcTags = Parameters.SourceTags ? *Parameters.SourceTags : EmptyTagContainer;
32 Объявляет — const FGameplayTagContainer& TgtTags = Parameters.TargetTags ? *Parameters.TargetTags : EmptyTagContainer;
33 Объявляет — bool bSourceMet = (!SourceTagReqs || SourceTagReqs->IsEmpty()) || SourceTagReqs->RequirementsMet(SrcTags);
34 Объявляет — bool bTargetMet = (!TargetTagReqs || TargetTagReqs->IsEmpty()) || TargetTagReqs->RequirementsMet(TgtTags);
36 Объявляет — bool bSourceFilterMet = (Parameters.AppliedSourceTagFilter.Num() == 0);
37 Объявляет — bool bTargetFilterMet = (Parameters.AppliedTargetTagFilter.Num() == 0);
39 Если (Parameters.IncludePredictiveMods == false && IsPredicted)
41   Записывает в IsQualified значение false
42   Завершает вызов без значения
45 Если (ActiveHandle.IsValid())
47   Перебор — for (const FActiveGameplayEffectHandle& HandleToIgnore : Parameters.IgnoreHandles)
49     Если (ActiveHandle == HandleToIgnore)
51       Записывает в IsQualified значение false
52       Завершает вызов без значения
57 Объявляет — const UAbilitySystemComponent* HandleComponent = ActiveHandle.GetOwningAbilitySystemComponent();
58 Если (HandleComponent)
60   Если (!bSourceFilterMet)
62     Объявляет — const FGameplayTagContainer* SourceTags = HandleComponent->GetGameplayEffectSourceTagsFromHandle(ActiveHandle);
63     Записывает в bSourceFilterMet значение (SourceTags && SourceTags->HasAll(Parameters.AppliedSourceTagFilter))
66   Если (!bTargetFilterMet)
68     Объявляет — const FGameplayTagContainer* TargetTags = HandleComponent->GetGameplayEffectTargetTagsFromHandle(ActiveHandle);
69     Записывает в bTargetFilterMet значение (TargetTags && TargetTags->HasAll(Parameters.AppliedTargetTagFilter))
73 Записывает в IsQualified значение bSourceMet && bTargetMet && bSourceFilterMet && bTargetFilterMet
```

<a id="sym-614809"></a>

## FAggregatorModChannel::EvaluateWithBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 76 · function

```
float FAggregatorModChannel::EvaluateWithBase(float InlineBaseValue,const FAggregatorEvaluateParameters & Parameters) const
```

AST · строки 76–99

```
78 Перебор — for (const FAggregatorMod& Mod : Mods[EGameplayModOp::Override])
80   Если (Mod.Qualifies())
82     Возвращает Mod.EvaluatedMagnitude
86 Объявляет — float Additive = SumMods(Mods[EGameplayModOp::Additive], GameplayEffectUtilities::GetModifierBiasByModifierOp(EGameplayModOp::Additive), Parameters);
87 Объявляет — float Multiplicitive = SumMods(Mods[EGameplayModOp::Multiplicitive], GameplayEffectUtilities::GetModifierBiasByModifierOp(EGameplayModOp::Multiplicitive), Parameters);
88 Объявляет — float Division = SumMods(Mods[EGameplayModOp::Division], GameplayEffectUtilities::GetModifierBiasByModifierOp(EGameplayModOp::Division), Parameters);
89 Объявляет — float FinalAdd = SumMods(Mods[EGameplayModOp::AddFinal], GameplayEffectUtilities::GetModifierBiasByModifierOp(EGameplayModOp::AddFinal), Parameters);
90 Объявляет — float CompoundMultiply = UE::AbilitySystem::Private::MultiplyMods(Mods[EGameplayModOp::MultiplyCompound]);
92 Если (FMath::IsNearlyZero(Division))
94   Вызывает ABILITY_LOG(Warning, TEXT("Division summation was 0.0f in FAggregatorModChannel."))
95   Записывает в Division значение 1.f
98 Возвращает ((InlineBaseValue + Additive) * Multiplicitive / Division * CompoundMultiply) + FinalAdd
```

<a id="sym-614810"></a>

## FAggregatorModChannel::ReverseEvaluate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 101 · function

```
bool FAggregatorModChannel::ReverseEvaluate(float FinalValue,const FAggregatorEvaluateParameters & Parameters,OUT float & ComputedValue) const
```

AST · строки 101–133

```
103 Перебор — for (const FAggregatorMod& Mod : Mods[EGameplayModOp::Override])
105   Если (Mod.Qualifies())
108     Записывает в ComputedValue значение FinalValue
109     Возвращает false
113 Объявляет — float Additive = SumMods(Mods[EGameplayModOp::Additive], GameplayEffectUtilities::GetModifierBiasByModifierOp(EGameplayModOp::Additive), Parameters);
114 Объявляет — float Multiplicitive = SumMods(Mods[EGameplayModOp::Multiplicitive], GameplayEffectUtilities::GetModifierBiasByModifierOp(EGameplayModOp::Multiplicitive), Parameters);
115 Объявляет — float Division = SumMods(Mods[EGameplayModOp::Division], GameplayEffectUtilities::GetModifierBiasByModifierOp(EGameplayModOp::Division), Parameters);
116 Объявляет — float FinalAdd = SumMods(Mods[EGameplayModOp::AddFinal], GameplayEffectUtilities::GetModifierBiasByModifierOp(EGameplayModOp::AddFinal), Parameters);
117 Объявляет — float CompoundMultiply = UE::AbilitySystem::Private::MultiplyMods(Mods[EGameplayModOp::MultiplyCompound]);
119 Если (FMath::IsNearlyZero(Division))
121   Вызывает ABILITY_LOG(Warning, TEXT("Division summation was 0.0f in FAggregatorModChannel."))
122   Записывает в Division значение 1.f
125 Если (Multiplicitive <= SMALL_NUMBER)
127   Записывает в ComputedValue значение FinalValue
128   Возвращает false
131 Записывает в ComputedValue значение ((FinalValue - FinalAdd) / CompoundMultiply * Division / Multiplicitive) - Additive
132 Возвращает true
```

<a id="sym-614811"></a>

## FAggregatorModChannel::AddMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 135 · function

```
void FAggregatorModChannel::AddMod(float EvaluatedMagnitude,TEnumAsByte<EGameplayModOp::Type> ModOp,const FGameplayTagRequirements * SourceTagReqs,const FGameplayTagRequirements * TargetTagReqs,bool bIsPredicted,const FActiveGameplayEffectHandle & ActiveHandle)
```

AST · строки 135–148

```
137 Объявляет — TArray<FAggregatorMod>& ModList = Mods[ModOp];
139 Объявляет — int32 NewIdx = ModList.AddUninitialized();
140 Объявляет — FAggregatorMod& NewMod = ModList[NewIdx];
142 Записывает в NewMod.SourceTagReqs значение SourceTagReqs
143 Записывает в NewMod.TargetTagReqs значение TargetTagReqs
144 Записывает в NewMod.EvaluatedMagnitude значение EvaluatedMagnitude
145 Записывает в NewMod.StackCount значение 0
146 Записывает в NewMod.ActiveHandle значение ActiveHandle
147 Записывает в NewMod.IsPredicted значение bIsPredicted
```

<a id="sym-614812"></a>

## FAggregatorModChannel::RemoveModsWithActiveHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 150 · function

```
void FAggregatorModChannel::RemoveModsWithActiveHandle(const FActiveGameplayEffectHandle & Handle)
```

AST · строки 150–162

```
152 Вызывает check(Handle.IsValid())
154 Цикл — for (int32 ModOpIdx = 0; ModOpIdx < UE_ARRAY_COUNT(Mods); ++ModOpIdx)
156   Вызывает Mods[ModOpIdx].RemoveAllSwap([&Handle](const FAggregatorMod& Element) { return (Element.ActiveHandle == Handle); }, EAllowShrinking::No)
```

<a id="sym-614813"></a>

## FAggregatorModChannel::RemoveModsWithActiveHandle::__anone88b4aee0102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 157 · function

```
FAggregatorModChannel::RemoveModsWithActiveHandle::__anone88b4aee0102(const FAggregatorMod& Element)
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — [&Handle]
158 Возвращает (Element.ActiveHandle == Handle)
```

<a id="sym-614814"></a>

## FAggregatorModChannel::AddModsFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 164 · function

```
void FAggregatorModChannel::AddModsFrom(const FAggregatorModChannel & Other)
```

AST · строки 164–170

```
166 Цикл — for (int32 ModOpIdx = 0; ModOpIdx < UE_ARRAY_COUNT(Mods); ++ModOpIdx)
168   Вызывает Mods[ModOpIdx].Append(Other.Mods[ModOpIdx])
```

<a id="sym-614815"></a>

## FAggregatorModChannel::UpdateQualifiesOnAllMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 172 · function

```
void FAggregatorModChannel::UpdateQualifiesOnAllMods(const FAggregatorEvaluateParameters & Parameters) const
```

AST · строки 172–181

```
174 Цикл — for (int32 ModOpIdx = 0; ModOpIdx < UE_ARRAY_COUNT(Mods); ++ModOpIdx)
176   Перебор — for (const FAggregatorMod& Mod : Mods[ModOpIdx])
178     Вызывает Mod.UpdateQualifies(Parameters)
```

<a id="sym-614816"></a>

## FAggregatorModChannel::ForEachMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 183 · function

```
void FAggregatorModChannel::ForEachMod(FAggregatorModInfo & Info,TFunction<void (const FAggregatorModInfo &)> Func) const
```

AST · строки 183–194

```
185 Цикл — for (int32 ModOpIdx = 0; ModOpIdx < UE_ARRAY_COUNT(Mods); ++ModOpIdx)
187   Записывает в Info.Op значение (EGameplayModOp::Type)ModOpIdx
188   Перебор — for (const FAggregatorMod& Mod : Mods[ModOpIdx])
190     Записывает в Info.Mod значение &Mod
191     Вызывает Func(Info)
```

<a id="sym-614817"></a>

## FAggregatorModChannel::GetAllAggregatorMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 196 · function

```
void FAggregatorModChannel::GetAllAggregatorMods(EGameplayModEvaluationChannel Channel,OUT TMap<EGameplayModEvaluationChannel,const TArray<FAggregatorMod> * > & OutMods) const
```

Передаёт управление OutMods.Add с аргументами Channel, Mods. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает OutMods.Add(Channel, Mods)
```

<a id="sym-614818"></a>

## FAggregatorModChannel::OnActiveEffectDependenciesSwapped

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 201 · function

```
void FAggregatorModChannel::OnActiveEffectDependenciesSwapped(const TMap<FActiveGameplayEffectHandle,FActiveGameplayEffectHandle> & SwappedDependencies)
```

AST · строки 201–214

```
203 Цикл — for (int32 ModOpIdx = 0; ModOpIdx < UE_ARRAY_COUNT(Mods); ++ModOpIdx)
205   Перебор — for (FAggregatorMod& Mod : Mods[ModOpIdx])
207     Объявляет — const FActiveGameplayEffectHandle* NewHandle = SwappedDependencies.Find(Mod.ActiveHandle);
208     Если (NewHandle)
210       Записывает в Mod.ActiveHandle значение *NewHandle
```

<a id="sym-614819"></a>

## FAggregatorModChannel::SumMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 216 · function

```
float FAggregatorModChannel::SumMods(const TArray<FAggregatorMod> & InMods,float Bias,const FAggregatorEvaluateParameters & Parameters)
```

AST · строки 216–229

```
218 Объявляет — float Sum = Bias;
220 Перебор — for (const FAggregatorMod& Mod : InMods)
222   Если (Mod.Qualifies())
224     Обновляет Sum операцией += с (Mod.EvaluatedMagnitude - Bias)
228 Возвращает Sum
```

<a id="sym-614820"></a>

## FAggregatorModChannelContainer::FindOrAddModChannel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 231 · function

```
FAggregatorModChannel & FAggregatorModChannelContainer::FindOrAddModChannel(EGameplayModEvaluationChannel Channel)
```

Границы Ctags · строки 231–243

```
233 Объявляет — FAggregatorModChannel* FoundChannel = ModChannelsMap.Find(Channel);
234 Если (!FoundChannel)
237   Вызывает ModChannelsMap.Add(Channel)
238   Вызывает ModChannelsMap.KeySort(TLess<EGameplayModEvaluationChannel>())
239   Записывает в FoundChannel значение ModChannelsMap.Find(Channel)
241 Вызывает check(FoundChannel)
242 Возвращает *FoundChannel
```

<a id="sym-614821"></a>

## FAggregatorModChannelContainer::GetNumChannels

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 245 · function

```
int32 FAggregatorModChannelContainer::GetNumChannels() const
```

Возвращает результат ModChannelsMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает ModChannelsMap.Num()
```

<a id="sym-614822"></a>

## FAggregatorModChannelContainer::EvaluateWithBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 250 · function

```
float FAggregatorModChannelContainer::EvaluateWithBase(float InlineBaseValue,const FAggregatorEvaluateParameters & Parameters) const
```

AST · строки 250–261

```
252 Объявляет — float ComputedValue = InlineBaseValue;
254 Перебор — for (auto& ChannelEntry : ModChannelsMap)
256   Объявляет — const FAggregatorModChannel& CurChannel = ChannelEntry.Value;
257   Записывает в ComputedValue значение CurChannel.EvaluateWithBase(ComputedValue, Parameters)
260 Возвращает ComputedValue
```

<a id="sym-614823"></a>

## FAggregatorModChannelContainer::EvaluateWithBaseToChannel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 263 · function

```
float FAggregatorModChannelContainer::EvaluateWithBaseToChannel(float InlineBaseValue,const FAggregatorEvaluateParameters & Parameters,EGameplayModEvaluationChannel FinalChannel) const
```

AST · строки 263–283

```
265 Объявляет — float ComputedValue = InlineBaseValue;
267 Объявляет — const int32 FinalChannelIntVal = static_cast<int32>(FinalChannel);
268 Перебор — for (auto& ChannelEntry : ModChannelsMap)
270   Объявляет — const int32 CurChannelIntVal = static_cast<int32>(ChannelEntry.Key);
271   Если (CurChannelIntVal <= FinalChannelIntVal)
273     Объявляет — const FAggregatorModChannel& CurChannel = ChannelEntry.Value;
274     Записывает в ComputedValue значение CurChannel.EvaluateWithBase(ComputedValue, Parameters)
276   Иначе
278     Выходит из ближайшего цикла или switch — break;
282 Возвращает ComputedValue
```

<a id="sym-614824"></a>

## FAggregatorModChannelContainer::ReverseEvaluate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 285 · function

```
float FAggregatorModChannelContainer::ReverseEvaluate(float FinalValue,const FAggregatorEvaluateParameters & Parameters) const
```

AST · строки 285–305

```
287 Объявляет — float ComputedValue = FinalValue;
291 Объявляет — TArray<EGameplayModEvaluationChannel> ChannelArray;
292 Вызывает ModChannelsMap.GenerateKeyArray(ChannelArray)
294 Цикл — for (int32 ModChannelIdx = ChannelArray.Num() - 1; ModChannelIdx >= 0; --ModChannelIdx)
296   Объявляет — const FAggregatorModChannel& Channel = ModChannelsMap.FindRef(ChannelArray[ModChannelIdx]);
297   Если (!Channel.ReverseEvaluate(ComputedValue, Parameters, ComputedValue))
299     Записывает в ComputedValue значение FinalValue
300     Выходит из ближайшего цикла или switch — break;
304 Возвращает ComputedValue
```

<a id="sym-614825"></a>

## FAggregatorModChannelContainer::EvaluateQualificationForAllMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 307 · function

```
void FAggregatorModChannelContainer::EvaluateQualificationForAllMods(const FAggregatorEvaluateParameters & Parameters) const
```

AST · строки 307–315

```
310 Перебор — for (auto& MapIt : ModChannelsMap)
312   Объявляет — const FAggregatorModChannel& Channel = MapIt.Value;
313   Вызывает Channel.UpdateQualifiesOnAllMods(Parameters)
```

<a id="sym-614826"></a>

## FAggregatorModChannelContainer::RemoveAggregatorMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 318 · function

```
void FAggregatorModChannelContainer::RemoveAggregatorMod(const FActiveGameplayEffectHandle & ActiveHandle)
```

AST · строки 318–328

```
320 Если (ActiveHandle.IsValid())
322   Перебор — for (auto& ChannelEntry : ModChannelsMap)
324     Объявляет — FAggregatorModChannel& CurChannel = ChannelEntry.Value;
325     Вызывает CurChannel.RemoveModsWithActiveHandle(ActiveHandle)
```

<a id="sym-614827"></a>

## FAggregatorModChannelContainer::AddModsFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 330 · function

```
void FAggregatorModChannelContainer::AddModsFrom(const FAggregatorModChannelContainer & Other)
```

AST · строки 330–340

```
332 Перебор — for (const auto& SourceChannelEntry : Other.ModChannelsMap)
334   Объявляет — EGameplayModEvaluationChannel SourceChannelEnum = SourceChannelEntry.Key;
335   Объявляет — const FAggregatorModChannel& SourceChannel = SourceChannelEntry.Value;
337   Объявляет — FAggregatorModChannel& TargetChannel = FindOrAddModChannel(SourceChannelEnum);
338   Вызывает TargetChannel.AddModsFrom(SourceChannel)
```

<a id="sym-614828"></a>

## FAggregatorModChannelContainer::GetAllAggregatorMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 342 · function

```
void FAggregatorModChannelContainer::GetAllAggregatorMods(OUT TMap<EGameplayModEvaluationChannel,const TArray<FAggregatorMod> * > & OutMods) const
```

AST · строки 342–351

```
344 Перебор — for (const auto& ChannelEntry : ModChannelsMap)
346   Объявляет — EGameplayModEvaluationChannel CurChannelEnum = ChannelEntry.Key;
347   Объявляет — const FAggregatorModChannel& CurChannel = ChannelEntry.Value;
349   Вызывает CurChannel.GetAllAggregatorMods(CurChannelEnum, OutMods)
```

<a id="sym-614829"></a>

## FAggregatorModChannelContainer::OnActiveEffectDependenciesSwapped

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 353 · function

```
void FAggregatorModChannelContainer::OnActiveEffectDependenciesSwapped(const TMap<FActiveGameplayEffectHandle,FActiveGameplayEffectHandle> & SwappedDependencies)
```

AST · строки 353–360

```
355 Перебор — for (auto& ChannelEntry : ModChannelsMap)
357   Объявляет — FAggregatorModChannel& CurChannel = ChannelEntry.Value;
358   Вызывает CurChannel.OnActiveEffectDependenciesSwapped(SwappedDependencies)
```

<a id="sym-614830"></a>

## FAggregatorModChannelContainer::ForEachMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 362 · function

```
void FAggregatorModChannelContainer::ForEachMod(TFunction<void (const FAggregatorModInfo &)> Func) const
```

AST · строки 362–371

```
364 Объявляет — FAggregatorModInfo Info;
365 Перебор — for (const auto& MapIt : ModChannelsMap)
367   Записывает в Info.Channel значение MapIt.Key
368   Объявляет — const FAggregatorModChannel& Channel = MapIt.Value;
369   Вызывает Channel.ForEachMod(Info, Func)
```

<a id="sym-614831"></a>

## FAggregator::~FAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 373 · function

```
FAggregator::~FAggregator()
```

AST · строки 373–377

```
375 Объявляет — int32 NumRemoved = FScopedAggregatorOnDirtyBatch::DirtyAggregators.Remove(this);
376 Вызывает ensure(NumRemoved == 0)
```

<a id="sym-614832"></a>

## FAggregator::Evaluate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 379 · function

```
float FAggregator::Evaluate(const FAggregatorEvaluateParameters & Parameters) const
```

AST · строки 379–383

```
381 Вызывает EvaluateQualificationForAllMods(Parameters)
382 Возвращает ModChannels.EvaluateWithBase(BaseValue, Parameters)
```

<a id="sym-614833"></a>

## FAggregator::EvaluateToChannel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 385 · function

```
float FAggregator::EvaluateToChannel(const FAggregatorEvaluateParameters & Parameters,EGameplayModEvaluationChannel FinalChannel) const
```

AST · строки 385–389

```
387 Вызывает EvaluateQualificationForAllMods(Parameters)
388 Возвращает ModChannels.EvaluateWithBaseToChannel(BaseValue, Parameters, FinalChannel)
```

<a id="sym-614834"></a>

## FAggregator::EvaluateWithBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 391 · function

```
float FAggregator::EvaluateWithBase(float InlineBaseValue,const FAggregatorEvaluateParameters & Parameters) const
```

AST · строки 391–395

```
393 Вызывает EvaluateQualificationForAllMods(Parameters)
394 Возвращает ModChannels.EvaluateWithBase(InlineBaseValue, Parameters)
```

<a id="sym-614835"></a>

## FAggregator::ReverseEvaluate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 397 · function

```
float FAggregator::ReverseEvaluate(float FinalValue,const FAggregatorEvaluateParameters & Parameters) const
```

AST · строки 397–401

```
399 Вызывает EvaluateQualificationForAllMods(Parameters)
400 Возвращает ModChannels.ReverseEvaluate(FinalValue, Parameters)
```

<a id="sym-614836"></a>

## FAggregator::EvaluateBonus

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 403 · function

```
float FAggregator::EvaluateBonus(const FAggregatorEvaluateParameters & Parameters) const
```

AST · строки 403–406

```
405 Возвращает (Evaluate(Parameters) - GetBaseValue())
```

<a id="sym-614837"></a>

## FAggregator::EvaluateContribution

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 408 · function

```
float FAggregator::EvaluateContribution(const FAggregatorEvaluateParameters & Parameters,FActiveGameplayEffectHandle ActiveHandle) const
```

AST · строки 408–419

```
410 Если (ActiveHandle.IsValid())
412   Объявляет — FAggregatorEvaluateParameters ParamsExcludingHandle(Parameters);
413   Вызывает ParamsExcludingHandle.IgnoreHandles.Add(ActiveHandle)
415   Возвращает Evaluate(Parameters) - Evaluate(ParamsExcludingHandle)
418 Возвращает 0.f
```

<a id="sym-614838"></a>

## FAggregator::EvaluateQualificationForAllMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 421 · function

```
void FAggregator::EvaluateQualificationForAllMods(const FAggregatorEvaluateParameters & Parameters) const
```

AST · строки 421–431

```
424 Вызывает ModChannels.EvaluateQualificationForAllMods(Parameters)
427 Если (EvaluationMetaData && EvaluationMetaData->CustomQualifiesFunc)
429   Вызывает EvaluationMetaData->CustomQualifiesFunc(Parameters, this)
```

<a id="sym-614839"></a>

## FAggregator::GetBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 433 · function

```
float FAggregator::GetBaseValue() const
```

AST · строки 433–436

```
435 Возвращает BaseValue
```

<a id="sym-614840"></a>

## FAggregator::SetBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 438 · function

```
void FAggregator::SetBaseValue(float NewBaseValue,bool BroadcastDirtyEvent)
```

AST · строки 438–445

```
440 Записывает в BaseValue значение NewBaseValue
441 Если (BroadcastDirtyEvent)
443   Вызывает BroadcastOnDirty()
```

<a id="sym-614841"></a>

## FAggregator::StaticExecModOnBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 447 · function

```
float FAggregator::StaticExecModOnBaseValue(float BaseValue,TEnumAsByte<EGameplayModOp::Type> ModifierOp,float EvaluatedMagnitude)
```

AST · строки 447–479

```
449 Выбор ветви — switch (ModifierOp)
451   Ветка EGameplayModOp::Override
453     Записывает в BaseValue значение EvaluatedMagnitude
454     Выходит из ближайшего цикла или switch — break;
456   Ветка EGameplayModOp::AddBase
457   Ветка EGameplayModOp::AddFinal
459     Обновляет BaseValue операцией += с EvaluatedMagnitude
460     Выходит из ближайшего цикла или switch — break;
462   Ветка EGameplayModOp::MultiplyAdditive
463   Ветка EGameplayModOp::MultiplyCompound
465     Обновляет BaseValue операцией *= с EvaluatedMagnitude
466     Выходит из ближайшего цикла или switch — break;
468   Ветка EGameplayModOp::DivideAdditive
470     Если (FMath::IsNearlyZero(EvaluatedMagnitude) == false)
472       Обновляет BaseValue операцией /= с EvaluatedMagnitude
474     Выходит из ближайшего цикла или switch — break;
478 Возвращает BaseValue
```

<a id="sym-614842"></a>

## FAggregator::ExecModOnBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 481 · function

```
void FAggregator::ExecModOnBaseValue(TEnumAsByte<EGameplayModOp::Type> ModifierOp,float EvaluatedMagnitude)
```

AST · строки 481–485

```
483 Записывает в BaseValue значение StaticExecModOnBaseValue(BaseValue, ModifierOp, EvaluatedMagnitude)
484 Вызывает BroadcastOnDirty()
```

<a id="sym-614843"></a>

## FAggregator::AddAggregatorMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 487 · function

```
void FAggregator::AddAggregatorMod(float EvaluatedMagnitude,TEnumAsByte<EGameplayModOp::Type> ModifierOp,EGameplayModEvaluationChannel ModifierChannel,const FGameplayTagRequirements * SourceTagReqs,const FGameplayTagRequirements * TargetTagReqs,bool IsPredicted,FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 487–493

```
489 Объявляет — FAggregatorModChannel& ModChannelToAddTo = ModChannels.FindOrAddModChannel(ModifierChannel);
490 Вызывает ModChannelToAddTo.AddMod(EvaluatedMagnitude, ModifierOp, SourceTagReqs, TargetTagReqs, IsPredicted, ActiveHandle)
492 Вызывает BroadcastOnDirty()
```

<a id="sym-614844"></a>

## FAggregator::RemoveAggregatorMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 495 · function

```
void FAggregator::RemoveAggregatorMod(FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 495–501

```
497 Вызывает ModChannels.RemoveAggregatorMod(ActiveHandle)
500 Вызывает BroadcastOnDirty()
```

<a id="sym-614845"></a>

## FAggregator::UpdateAggregatorMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 503 · function

```
void FAggregator::UpdateAggregatorMod(FActiveGameplayEffectHandle ActiveHandle,const FGameplayAttribute & Attribute,const FGameplayEffectSpec & Spec,bool bWasLocallyGenerated,FActiveGameplayEffectHandle InHandle)
```

AST · строки 503–521

```
506 Вызывает ModChannels.RemoveAggregatorMod(ActiveHandle)
509 Цикл — for (int32 ModIdx = 0; ModIdx < Spec.Modifiers.Num(); ++ModIdx)
511   Объявляет — const FGameplayModifierInfo& ModDef = Spec.Def->Modifiers[ModIdx];
512   Если (ModDef.Attribute == Attribute)
514     Объявляет — FAggregatorModChannel& ModChannel = ModChannels.FindOrAddModChannel(ModDef.EvaluationChannelSettings.GetEvaluationChannel());
515     Вызывает ModChannel.AddMod(Spec.GetModifierMagnitude(ModIdx), ModDef.ModifierOp, &ModDef.SourceTags, &ModDef.TargetTags, bWasLocallyGenerated, InHandle)
520 Вызывает BroadcastOnDirty()
```

<a id="sym-614846"></a>

## FAggregator::AddModsFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 523 · function

```
void FAggregator::AddModsFrom(const FAggregator & SourceAggregator)
```

Передаёт управление ModChannels.AddModsFrom с аргументами SourceAggregator.ModChannels. Сам вызов записан как отдельная инструкция.

AST · строки 523–527

```
526 Вызывает ModChannels.AddModsFrom(SourceAggregator.ModChannels)
```

<a id="sym-614847"></a>

## FAggregator::AddDependent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 529 · function

```
void FAggregator::AddDependent(FActiveGameplayEffectHandle Handle)
```

Передаёт управление Dependents.Add с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 529–532

```
531 Вызывает Dependents.Add(Handle)
```

<a id="sym-614848"></a>

## FAggregator::RemoveDependent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 534 · function

```
void FAggregator::RemoveDependent(FActiveGameplayEffectHandle Handle)
```

Передаёт управление Dependents.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 534–537

```
536 Вызывает Dependents.Remove(Handle)
```

<a id="sym-614849"></a>

## FAggregator::GetAllAggregatorMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 539 · function

```
void FAggregator::GetAllAggregatorMods(OUT TMap<EGameplayModEvaluationChannel,const TArray<FAggregatorMod> * > & OutMods) const
```

Передаёт управление ModChannels.GetAllAggregatorMods с аргументами OutMods. Сам вызов записан как отдельная инструкция.

AST · строки 539–542

```
541 Вызывает ModChannels.GetAllAggregatorMods(OutMods)
```

<a id="sym-614850"></a>

## FAggregator::OnActiveEffectDependenciesSwapped

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 544 · function

```
void FAggregator::OnActiveEffectDependenciesSwapped(const TMap<FActiveGameplayEffectHandle,FActiveGameplayEffectHandle> & SwappedDependencies)
```

AST · строки 544–572

```
546 Цикл — for (int32 DependentIdx = Dependents.Num() - 1; DependentIdx >= 0; DependentIdx--)
548   Объявляет — FActiveGameplayEffectHandle& DependentHandle = Dependents[DependentIdx];
550   Объявляет — bool bStillValidDependent = false;
553   Объявляет — const FActiveGameplayEffectHandle* NewHandle = SwappedDependencies.Find(DependentHandle);
554   Если (NewHandle)
556     Записывает в bStillValidDependent значение true
557     Записывает в DependentHandle значение *NewHandle
560   Иначе
560     Если (SwappedDependencies.FindKey(DependentHandle))
562       Записывает в bStillValidDependent значение true
565   Если (!bStillValidDependent)
567     Вызывает Dependents.RemoveAtSwap(DependentIdx, EAllowShrinking::No)
570   Вызывает ModChannels.OnActiveEffectDependenciesSwapped(SwappedDependencies)
```

<a id="sym-614851"></a>

## FAggregator::ForEachMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 574 · function

```
void FAggregator::ForEachMod(TFunction<void (const FAggregatorModInfo &)> Func) const
```

Передаёт управление ModChannels.ForEachMod с аргументами Func. Сам вызов записан как отдельная инструкция.

AST · строки 574–577

```
576 Вызывает ModChannels.ForEachMod(Func)
```

<a id="sym-614852"></a>

## FAggregator::TakeSnapshotOf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 579 · function

```
void FAggregator::TakeSnapshotOf(const FAggregator & AggToSnapshot)
```

AST · строки 579–583

```
581 Записывает в BaseValue значение AggToSnapshot.BaseValue
582 Записывает в ModChannels значение AggToSnapshot.ModChannels
```

<a id="sym-614853"></a>

## FAggregator::BroadcastOnDirty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 585 · function

```
void FAggregator::BroadcastOnDirty()
```

AST · строки 585–651

```
590 Если (FScopedAggregatorOnDirtyBatch::GlobalBatchCount > 0 && (Dependents.Num() > 0 || OnDirty.IsBound()))
592   Вызывает FScopedAggregatorOnDirtyBatch::DirtyAggregators.Add(this)
593   Завершает вызов без значения
596 Вызывает SCOPE_CYCLE_COUNTER(STAT_AggregatorBroadcastOnDirty)
609 Объявляет — const int32 MAX_BROADCAST_DIRTY = 10;
611 Если (BroadcastingDirtyCount > MAX_BROADCAST_DIRTY)
614   Вызывает OnDirtyRecursive.Broadcast(this)
616   Вызывает ABILITY_LOG(Warning, TEXT("FAggregator detected cyclic attribute dependencies. We are skipping a recursive dirty call. Its possible the resulting attribute values are not what you expect!"))
618   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
620     Цикл — for (TObjectIterator<UAbilitySystemComponent> It; It; ++It)
622       Вызывает It->DebugCyclicAggregatorBroadcasts(this)
625   Завершает вызов без значения
628 Операция — BroadcastingDirtyCount++
629 Вызывает OnDirty.Broadcast(this)
636 Объявляет — TArray<FActiveGameplayEffectHandle> DependantsLocalCopy = Dependents;
637 Вызывает Dependents.Empty()
639 Перебор — for (FActiveGameplayEffectHandle& Handle : DependantsLocalCopy)
641   Объявляет — UAbilitySystemComponent* ASC = Handle.GetOwningAbilitySystemComponent();
642   Если (ASC)
644     Вызывает ASC->OnMagnitudeDependencyChange(Handle, this)
645     Вызывает Dependents.Add(Handle)
649 Операция — BroadcastingDirtyCount--
```

<a id="sym-614854"></a>

## FAggregatorRef::TakeSnapshotOf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 653 · function

```
void FAggregatorRef::TakeSnapshotOf(const FAggregatorRef & RefToSnapshot)
```

AST · строки 653–666

```
655 Если (RefToSnapshot.Data.IsValid())
657   Объявляет — FAggregator* SrcData = RefToSnapshot.Data.Get();
659   Записывает в Data значение MakeShared<FAggregator>()
660   Вызывает Data->TakeSnapshotOf(*SrcData)
662 Иначе
664   Вызывает Data.Reset()
```

<a id="sym-614855"></a>

## FScopedAggregatorOnDirtyBatch::FScopedAggregatorOnDirtyBatch

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 673 · function

```
FScopedAggregatorOnDirtyBatch::FScopedAggregatorOnDirtyBatch()
```

Передаёт управление BeginLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 673–676

```
675 Вызывает BeginLock()
```

<a id="sym-614856"></a>

## FScopedAggregatorOnDirtyBatch::~FScopedAggregatorOnDirtyBatch

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 678 · function

```
FScopedAggregatorOnDirtyBatch::~FScopedAggregatorOnDirtyBatch()
```

Передаёт управление EndLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 678–681

```
680 Вызывает EndLock()
```

<a id="sym-614857"></a>

## FScopedAggregatorOnDirtyBatch::BeginLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 683 · function

```
void FScopedAggregatorOnDirtyBatch::BeginLock()
```

AST · строки 683–686

```
685 Операция — GlobalBatchCount++
```

<a id="sym-614858"></a>

## FScopedAggregatorOnDirtyBatch::EndLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 687 · function

```
void FScopedAggregatorOnDirtyBatch::EndLock()
```

AST · строки 687–699

```
689 Операция — GlobalBatchCount--
690 Если (GlobalBatchCount == 0)
692   Объявляет — TSet<FAggregator*> LocalSet(MoveTemp(DirtyAggregators));
693   Перебор — for (FAggregator* Agg : LocalSet)
695     Вызывает Agg->BroadcastOnDirty()
697   Вызывает LocalSet.Empty()
```

<a id="sym-614859"></a>

## FScopedAggregatorOnDirtyBatch::BeginNetReceiveLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 702 · function

```
void FScopedAggregatorOnDirtyBatch::BeginNetReceiveLock()
```

Передаёт управление BeginLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 702–705

```
704 Вызывает BeginLock()
```

<a id="sym-614860"></a>

## FScopedAggregatorOnDirtyBatch::EndNetReceiveLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregator.cpp, строка 706 · function

```
void FScopedAggregatorOnDirtyBatch::EndNetReceiveLock()
```

AST · строки 706–718

```
710 Если (GlobalBatchCount > 0)
712   Записывает в GlobalBatchCount значение 1
713   Операция — NetUpdateID++
714   Записывает в GlobalFromNetworkUpdate значение true
715   Вызывает EndLock()
716   Записывает в GlobalFromNetworkUpdate значение false
```

<a id="sym-614861"></a>

## QualifierFunc_MostNegativeMod_AllPositiveMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregatorLibrary.cpp, строка 9 · function

```
void QualifierFunc_MostNegativeMod_AllPositiveMods(const FAggregatorEvaluateParameters & EvalParameters,const FAggregator * Aggregator)
```

AST · строки 9–62

```
12 Объявляет — const FAggregatorMod* MostNegativeMod = nullptr;
13 Объявляет — float CurrentMostNegativeDelta = 0.f;
14 Объявляет — float BaseValue = Aggregator->GetBaseValue();
16 Вызывает Aggregator->ForEachMod( [&](const FAggregatorModInfo& ModInfo) { if (!ModInfo.Mod->Qualifies()) { // Mod doesn't qualify (for other reasons) so ignore return; } float ExpectedDelta = 0.f; switch( ModInfo.Op ) { case EGameplayModOp::AddBase: case EGameplayModOp::AddFinal: ExpectedDelta = ModInfo.Mod->EvaluatedMagnitude; break; case EGameplayModOp::MultiplyAdditive: case EGameplayModOp::MultiplyCompound: ExpectedDelta = (BaseValue * ModInfo.Mod->EvaluatedMagnitude) - BaseValue; break; case EGameplayModOp::DivideAdditive: ExpectedDelta = ModInfo.Mod->EvaluatedMagnitude > 0.f ? ((BaseValue / ModInfo.Mod->EvaluatedMagnitude) - BaseValue) : 0.f; break; case EGameplayModOp::Override: ExpectedDelta = ModInfo.Mod->EvaluatedMagnitude - BaseValue; break; }; // If its a negative mod if (ExpectedDelta < 0.f) { // Turn it off no matter what (we will only enable to most negative at the end) ModInfo.Mod->SetExplicitQualifies(false); // If its the most negative, safe a pointer to it so we can enable it once we finish if (ExpectedDelta < CurrentMostNegativeDelta) { CurrentMostNegativeDelta = ExpectedDelta; MostNegativeMod = ModInfo.Mod; } } })
58 Если (MostNegativeMod)
60   Вызывает MostNegativeMod->SetExplicitQualifies(true)
```

<a id="sym-614862"></a>

## QualifierFunc_MostNegativeMod_AllPositiveMods::__anon9b1fb2830102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregatorLibrary.cpp, строка 17 · function

```
QualifierFunc_MostNegativeMod_AllPositiveMods::__anon9b1fb2830102(const FAggregatorModInfo& ModInfo)
```

Лямбда AST · строки 17–56

```
16 Захват лямбды — [&]
18 Если (!ModInfo.Mod->Qualifies())
21   Завершает вызов без значения
24 Объявляет — float ExpectedDelta = 0.f;
25 Выбор ветви — switch( ModInfo.Op )
27   Ветка EGameplayModOp::AddBase
28   Ветка EGameplayModOp::AddFinal
29     Записывает в ExpectedDelta значение ModInfo.Mod->EvaluatedMagnitude
30     Выходит из ближайшего цикла или switch — break;
31   Ветка EGameplayModOp::MultiplyAdditive
32   Ветка EGameplayModOp::MultiplyCompound
33     Записывает в ExpectedDelta значение (BaseValue * ModInfo.Mod->EvaluatedMagnitude) - BaseValue
34     Выходит из ближайшего цикла или switch — break;
35   Ветка EGameplayModOp::DivideAdditive
36     Записывает в ExpectedDelta значение ModInfo.Mod->EvaluatedMagnitude > 0.f ? ((BaseValue / ModInfo.Mod->EvaluatedMagnitude) - BaseValue) : 0.f
37     Выходит из ближайшего цикла или switch — break;
38   Ветка EGameplayModOp::Override
39     Записывает в ExpectedDelta значение ModInfo.Mod->EvaluatedMagnitude - BaseValue
40     Выходит из ближайшего цикла или switch — break;
41 Операция — ;
44 Если (ExpectedDelta < 0.f)
47   Вызывает ModInfo.Mod->SetExplicitQualifies(false)
50   Если (ExpectedDelta < CurrentMostNegativeDelta)
52     Записывает в CurrentMostNegativeDelta значение ExpectedDelta
53     Записывает в MostNegativeMod значение ModInfo.Mod
```

<a id="sym-614863"></a>

## FAggregatorEvaluateMetaDataLibrary::MostNegativeMod_AllPositiveMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectAggregatorLibrary.cpp, строка 65 · prototype

```
FAggregatorEvaluateMetaData FAggregatorEvaluateMetaDataLibrary::MostNegativeMod_AllPositiveMods(QualifierFunc_MostNegativeMod_AllPositiveMods)
```

Комментарий исходника

```
static FAggregatorEvaluateMetaDatas that use the above functions
```

<a id="sym-614864"></a>

## UGameplayEffectCalculation::UGameplayEffectCalculation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectCalculation.cpp, строка 7 · function

```
UGameplayEffectCalculation::UGameplayEffectCalculation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-614865"></a>

## UGameplayEffectCalculation::GetAttributeCaptureDefinitions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectCalculation.cpp, строка 13 · function

```
const TArray<FGameplayEffectAttributeCaptureDefinition> & UGameplayEffectCalculation::GetAttributeCaptureDefinitions() const
```

Границы Ctags · строки 13–16

```
15 Возвращает RelevantAttributesToCapture
```

<a id="sym-614866"></a>

## UGameplayEffectComponent::UGameplayEffectComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponent.cpp, строка 13 · function

```
UGameplayEffectComponent::UGameplayEffectComponent()
```

AST · строки 13–19

```
15 Ветка препроцессора — #if WITH_EDITORONLY_DATA
16   Записывает в EditorFriendlyName значение FName::NameToDisplayString(GetNameSafe(GetClass()), false)
17   Вызывает EditorFriendlyName.ReplaceInline(TEXT("Gameplay Effect Component"), TEXT(""))
```

<a id="sym-614867"></a>

## UGameplayEffectComponent::GetOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponent.cpp, строка 21 · function

```
UGameplayEffect * UGameplayEffectComponent::GetOwner() const
```

AST · строки 21–24

```
23 Возвращает GetTypedOuter<UGameplayEffect>()
```

<a id="sym-614868"></a>

## UGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponent.cpp, строка 27 · function

```
EDataValidationResult UGameplayEffectComponent::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 27–65

```
29 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
31 Объявляет — TSubclassOf<UGameplayEffectComponent> ThisClass = GetClass();
33 Объявляет — const UGameplayEffect* Owner = GetOwner();
34 Если (Owner)
36   Объявляет — const UGameplayEffectComponent* FirstComponentOfThisType = Owner->FindComponent(ThisClass);
37   Если (!FirstComponentOfThisType)
39     Вызывает Context.AddError(LOCTEXT("ComponentNotOnGE", "Component does not exist in its Owner's GEComponents Array"))
40     Записывает в Result значение EDataValidationResult::Invalid
42   Иначе
42     Если (FirstComponentOfThisType != this)
44       Вызывает Context.AddError(FText::FormatOrdered(LOCTEXT("MultipleComponentsOfSameTypeError", "Two or more types of {0} exist on GE"), FText::FromString(ThisClass->GetName())))
45       Записывает в Result значение EDataValidationResult::Invalid
48 Иначе
50   Объявляет — FText ErrorText = FText::FormatOrdered(LOCTEXT("NoGEOwner", "{0} has invalid Outer: {1}"), FText::FromString(GetNameSafe(this)), FText::FromString(GetNameSafe(GetOuter())));
51   Вызывает Context.AddError(ErrorText)
53   Вызывает UE_LOGF(LogGameplayEffects, Error, "%ls", *ErrorText.ToString())
55   Записывает в Result значение EDataValidationResult::Invalid
59 Если (Result == EDataValidationResult::NotValidated)
61   Записывает в Result значение EDataValidationResult::Valid
64 Возвращает Result
```

<a id="sym-614869"></a>

## operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AbilitiesGameplayEffectComponent.cpp, строка 12 · function

```
bool operator ==(const FGameplayAbilitySpecConfig & Lhs,const FGameplayAbilitySpecConfig & Rhs)
```

AST · строки 12–18

```
14 Возвращает Lhs.Ability == Rhs.Ability && Lhs.InputID == Rhs.InputID && Lhs.LevelScalableFloat == Rhs.LevelScalableFloat && Lhs.RemovalPolicy == Rhs.RemovalPolicy
```

<a id="sym-614870"></a>

## UAbilitiesGameplayEffectComponent::UAbilitiesGameplayEffectComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AbilitiesGameplayEffectComponent.cpp, строка 20 · function

```
UAbilitiesGameplayEffectComponent::UAbilitiesGameplayEffectComponent()
```

AST · строки 20–25

```
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Записывает в EditorFriendlyName значение TEXT("Grant Abilities While Active")
```

<a id="sym-614871"></a>

## UAbilitiesGameplayEffectComponent::AddGrantedAbilityConfig

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AbilitiesGameplayEffectComponent.cpp, строка 27 · function

```
void UAbilitiesGameplayEffectComponent::AddGrantedAbilityConfig(const FGameplayAbilitySpecConfig & Config)
```

Передаёт управление GrantAbilityConfigs.AddUnique с аргументами Config. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает GrantAbilityConfigs.AddUnique(Config)
```

<a id="sym-614872"></a>

## UAbilitiesGameplayEffectComponent::OnInhibitionChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AbilitiesGameplayEffectComponent.cpp, строка 33 · function

```
void UAbilitiesGameplayEffectComponent::OnInhibitionChanged(FActiveGameplayEffectHandle ActiveGEHandle,bool bIsInhibited) const
```

AST · строки 33–57

```
35 Объявляет — UAbilitySystemComponent* ASC = ActiveGEHandle.GetOwningAbilitySystemComponent();
36 Если (!ensure(ASC))
38   Вызывает UE_LOGF(LogGameplayEffects, Error, "%s was passed an ActiveGEHandle %ls which did not have a valid associated AbilitySystemComponent (is it PendingRemove?)", __FUNCTION__, *ActiveGEHandle.ToString())
39   Завершает вызов без значения
42 Объявляет — const FActiveGameplayEffect* ActiveGE = ASC->GetActiveGameplayEffect(ActiveGEHandle);
43 Если (!ensure(ActiveGE))
45   Вызывает UE_LOGF(LogGameplayEffects, Error, "ActiveGEHandle %ls did not corresponds to Active Gameplay Effect on %ls. This is unexpected since GetOwningAbilitySystemComponent succeeded.", *ActiveGEHandle.ToString(), *ASC->GetName())
46   Завершает вызов без значения
49 Если (bIsInhibited)
51   Вызывает RemoveAbilities(*ASC, *ActiveGE)
53 Иначе
55   Вызывает GrantAbilities(*ASC, *ActiveGE)
```

<a id="sym-614873"></a>

## UAbilitiesGameplayEffectComponent::GrantAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AbilitiesGameplayEffectComponent.cpp, строка 60 · function

```
void UAbilitiesGameplayEffectComponent::GrantAbilities(UAbilitySystemComponent & ASC,const FActiveGameplayEffect & ActiveGE) const
```

AST · строки 60–100

```
62 Если (ASC.bSuppressGrantAbility)
64   Вызывает UE_LOGF(LogGameplayEffects, Log, "%ls suppressed by %ls bSuppressGrantAbility", *GetName(), *ASC.GetName())
65   Завершает вызов без значения
69 Объявляет — const FGameplayEffectSpec ActiveGESpec = ActiveGE.Spec;
70 Объявляет — const FActiveGameplayEffectHandle ActiveGEHandle = ActiveGE.Handle;
72 Объявляет — const TArray<FGameplayAbilitySpec>& AllAbilities = ASC.GetActivatableAbilities();
73 Перебор — for (const FGameplayAbilitySpecConfig& AbilityConfig : GrantAbilityConfigs)
76   Объявляет — const UGameplayAbility* AbilityCDO = AbilityConfig.Ability.GetDefaultObject();
77   Если (!AbilityCDO)
79     Переходит к следующей итерации — continue;
84   Объявляет — const bool bAlreadyGrantedAbility = AllAbilities.ContainsByPredicate([AbilityCDO, &ActiveGEHandle](FGameplayAbilitySpec& Spec) { return Spec.Ability == AbilityCDO && Spec.GameplayEffectHandle == ActiveGEHandle; });
85   Если (bAlreadyGrantedAbility)
87     Переходит к следующей итерации — continue;
90   Объявляет — const FString ContextString = FString::Printf(TEXT("%hs for %s from %s"), __FUNCTION__, *AbilityCDO->GetName(), *GetNameSafe(ActiveGESpec.Def));
91   Объявляет — const int32 Level = static_cast<int32>(AbilityConfig.LevelScalableFloat.GetValueAtLevel(ActiveGESpec.GetLevel(), &ContextString));
94   Объявляет — FGameplayAbilitySpec AbilitySpec{ AbilityConfig.Ability, Level, AbilityConfig.InputID, ActiveGESpec.GetEffectContext().GetSourceObject() };
95   Записывает в AbilitySpec.SetByCallerTagMagnitudes значение ActiveGESpec.SetByCallerTagMagnitudes
96   Записывает в AbilitySpec.GameplayEffectHandle значение ActiveGEHandle
98   Вызывает ASC.GiveAbility(AbilitySpec)
```

<a id="sym-614874"></a>

## UAbilitiesGameplayEffectComponent::GrantAbilities::__anonff6904660102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AbilitiesGameplayEffectComponent.cpp, строка 84 · function

```
UAbilitiesGameplayEffectComponent::GrantAbilities::__anonff6904660102(FGameplayAbilitySpec& Spec)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [AbilityCDO, &ActiveGEHandle]
84 Возвращает Spec.Ability == AbilityCDO && Spec.GameplayEffectHandle == ActiveGEHandle
```

<a id="sym-614875"></a>

## UAbilitiesGameplayEffectComponent::RemoveAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AbilitiesGameplayEffectComponent.cpp, строка 104 · function

```
void UAbilitiesGameplayEffectComponent::RemoveAbilities(UAbilitySystemComponent & ASC,const FActiveGameplayEffect & ActiveGE) const
```

AST · строки 104–144

```
106 Объявляет — FScopedAbilityListLock ScopedAbilityListLock(ASC);
107 Объявляет — const TArray<const FGameplayAbilitySpec*> GrantedAbilities = ASC.FindAbilitySpecsFromGEHandle(ScopedAbilityListLock, ActiveGE.Handle, EConsiderPending::All);
108 Перебор — for (const FGameplayAbilitySpecConfig& AbilityConfig : GrantAbilityConfigs)
111   Объявляет — const UGameplayAbility* AbilityCDO = AbilityConfig.Ability.GetDefaultObject();
112   Если (!AbilityCDO)
114     Переходит к следующей итерации — continue;
118   Объявляет — const FGameplayAbilitySpec* const* AbilitySpecItem = GrantedAbilities.FindByPredicate([AbilityCDO](const FGameplayAbilitySpec* Spec) { return Spec->Ability == AbilityCDO; });
119   Если (!AbilitySpecItem || !(*AbilitySpecItem))
121     Переходит к следующей итерации — continue;
123   Объявляет — const FGameplayAbilitySpec& AbilitySpecDef = (**AbilitySpecItem);
125   Выбор ветви — switch (AbilityConfig.RemovalPolicy)
127     Ветка EGameplayEffectGrantedAbilityRemovePolicy::CancelAbilityImmediately
129       Вызывает ASC.ClearAbility(AbilitySpecDef.Handle)
130       Выходит из ближайшего цикла или switch — break;
132     Ветка EGameplayEffectGrantedAbilityRemovePolicy::RemoveAbilityOnEnd
134       Вызывает ASC.SetRemoveAbilityOnEnd(AbilitySpecDef.Handle)
135       Выходит из ближайшего цикла или switch — break;
137     Ветка default
140       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-614876"></a>

## UAbilitiesGameplayEffectComponent::RemoveAbilities::__anonff6904660202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AbilitiesGameplayEffectComponent.cpp, строка 118 · function

```
UAbilitiesGameplayEffectComponent::RemoveAbilities::__anonff6904660202(const FGameplayAbilitySpec* Spec)
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — [AbilityCDO]
118 Возвращает Spec->Ability == AbilityCDO
```

<a id="sym-614877"></a>

## UAbilitiesGameplayEffectComponent::OnActiveGameplayEffectAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AbilitiesGameplayEffectComponent.cpp, строка 146 · function

```
bool UAbilitiesGameplayEffectComponent::OnActiveGameplayEffectAdded(FActiveGameplayEffectsContainer & ActiveGEContainer,FActiveGameplayEffect & ActiveGE) const
```

AST · строки 146–155

```
148 Если (ActiveGEContainer.IsNetAuthority())
150   Вызывает ActiveGE.EventSet.OnEffectRemoved.AddUObject(this, &UAbilitiesGameplayEffectComponent::OnActiveGameplayEffectRemoved)
151   Вызывает ActiveGE.EventSet.OnInhibitionChanged.AddUObject(this, &UAbilitiesGameplayEffectComponent::OnInhibitionChanged)
154 Возвращает true
```

<a id="sym-614878"></a>

## UAbilitiesGameplayEffectComponent::OnActiveGameplayEffectRemoved

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AbilitiesGameplayEffectComponent.cpp, строка 157 · function

```
void UAbilitiesGameplayEffectComponent::OnActiveGameplayEffectRemoved(const FGameplayEffectRemovalInfo & RemovalInfo) const
```

AST · строки 157–171

```
159 Объявляет — const FActiveGameplayEffect* ActiveGE = RemovalInfo.ActiveEffect;
160 Если (!ensure(ActiveGE))
162   Вызывает UE_LOGF(LogGameplayEffects, Error, "FGameplayEffectRemovalInfo::ActiveEffect was not populated in %s", __FUNCTION__)
163   Завершает вызов без значения
166 Объявляет — UAbilitySystemComponent* OwningASC = RemovalInfo.OwningASC;
167 Если (ensure(OwningASC))
169   Вызывает RemoveAbilities(*OwningASC, *ActiveGE)
```

<a id="sym-614879"></a>

## UAbilitiesGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AbilitiesGameplayEffectComponent.cpp, строка 174 · function

```
EDataValidationResult UAbilitiesGameplayEffectComponent::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 174–201

```
176 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
178 Если (GetOwner()->DurationPolicy == EGameplayEffectDurationType::Instant)
180   Если (GrantAbilityConfigs.Num() > 0)
182     Вызывает Context.AddError(FText::FormatOrdered(LOCTEXT("InstantDoesNotWorkWithGrantAbilities", "GrantAbilityConfigs does not work with Instant Effects: {0}."), FText::FromString(GetClass()->GetName())))
183     Записывает в Result значение EDataValidationResult::Invalid
187 Цикл — for (int Index = 0; Index < GrantAbilityConfigs.Num(); ++Index)
189   Объявляет — const TSubclassOf<UGameplayAbility> AbilityClass = GrantAbilityConfigs[Index].Ability;
190   Цикл — for (int CheckIndex = Index + 1; CheckIndex < GrantAbilityConfigs.Num(); ++CheckIndex)
192     Если (AbilityClass == GrantAbilityConfigs[CheckIndex].Ability)
194       Вызывает Context.AddError(FText::FormatOrdered(LOCTEXT("GrantAbilitiesMustBeUnique", "Multiple Abilities of the same type cannot be granted by {0}."), FText::FromString(GetClass()->GetName())))
195       Записывает в Result значение EDataValidationResult::Invalid
200 Возвращает Result
```

<a id="sym-614880"></a>

## UAdditionalEffectsGameplayEffectComponent::OnActiveGameplayEffectAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AdditionalEffectsGameplayEffectComponent.cpp, строка 12 · function

```
bool UAdditionalEffectsGameplayEffectComponent::OnActiveGameplayEffectAdded(FActiveGameplayEffectsContainer & ActiveGEContainer,FActiveGameplayEffect & ActiveGE) const
```

AST · строки 12–22

```
15 Если (ActiveGEContainer.IsNetAuthority())
18   Вызывает ActiveGE.EventSet.OnEffectRemoved.AddUObject(this, &UAdditionalEffectsGameplayEffectComponent::OnActiveGameplayEffectRemoved, &ActiveGEContainer)
21 Возвращает true
```

<a id="sym-614881"></a>

## UAdditionalEffectsGameplayEffectComponent::OnGameplayEffectApplied

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AdditionalEffectsGameplayEffectComponent.cpp, строка 24 · function

```
void UAdditionalEffectsGameplayEffectComponent::OnGameplayEffectApplied(FActiveGameplayEffectsContainer & ActiveGEContainer,FGameplayEffectSpec & GESpec,FPredictionKey & PredictionKey) const
```

AST с фрагментами · строки 24–79

```
26 Если (!ensureMsgf(ActiveGEContainer.Owner, TEXT("OnGameplayEffectApplied is passed an ActiveGEContainer which lives within an ASC but that ASC was somehow null")))
28   Завершает вызов без значения
31 Объявляет — const float GELevel = GESpec.GetLevel();
32 Объявляет — const FGameplayEffectContextHandle& GEContextHandle = GESpec.GetEffectContext();
35 Объявляет — TArray<FGameplayEffectSpecHandle> TargetEffectSpecs;
36 Перебор — for (const FConditionalGameplayEffect& ConditionalEffect : OnApplicationGameplayEffects)
38   Объявляет — const UGameplayEffect* GameplayEffectDef = ConditionalEffect.EffectClass.GetDefaultObject();
39   Если (!GameplayEffectDef)
41     Переходит к следующей итерации — continue;
44   Если (ConditionalEffect.CanApply(GESpec.CapturedSourceTags.GetActorTags(), GELevel))
46     Объявляет — FGameplayEffectSpecHandle SpecHandle;
47     Если (bOnApplicationCopyDataFromOriginalSpec)
49       Записывает в SpecHandle значение FGameplayEffectSpecHandle(new FGameplayEffectSpec())
50       Вызывает SpecHandle.Data->InitializeFromLinkedSpec(GameplayEffectDef, GESpec)
52     Иначе
54       Записывает в SpecHandle значение ConditionalEffect.CreateSpec(GEContextHandle, GELevel)
57     Если (ensure(SpecHandle.IsValid()))
59       Вызывает TargetEffectSpecs.Add(SpecHandle)
67 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TargetEffectSpecs.Append(GESpec.TargetEffectSpecs);
69 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS UAbilitySystemComponent
71 Записывает в & AppliedToASC значение *ActiveGEContainer.Owner
72 Перебор — for (const FGameplayEffectSpecHandle& TargetSpec : TargetEffectSpecs)
74   Если (TargetSpec.IsValid())
76     Вызывает AppliedToASC.ApplyGameplayEffectSpecToSelf(*TargetSpec.Data.Get(), PredictionKey)
```

<a id="sym-614882"></a>

## UAdditionalEffectsGameplayEffectComponent::OnActiveGameplayEffectRemoved

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AdditionalEffectsGameplayEffectComponent.cpp, строка 81 · function

```
void UAdditionalEffectsGameplayEffectComponent::OnActiveGameplayEffectRemoved(const FGameplayEffectRemovalInfo & RemovalInfo,FActiveGameplayEffectsContainer * ActiveGEContainer) const
```

AST · строки 81–128

```
83 Объявляет — FScopedActiveGameplayEffectLock ActiveScopeLock(*ActiveGEContainer);
85 Объявляет — const FActiveGameplayEffect* ActiveGE = RemovalInfo.ActiveEffect;
86 Если (!ensure(ActiveGE))
88   Вызывает UE_LOGF(LogGameplayEffects, Error, "FGameplayEffectRemovalInfo::ActiveEffect was not populated in OnActiveGameplayEffectRemoved")
89   Завершает вызов без значения
92 Объявляет — UAbilitySystemComponent* ASC = ActiveGEContainer->Owner;
93 Если (!ensure(IsValid(ASC)))
95   Вызывает UE_LOGF(LogGameplayEffects, Error, "ActiveGEContainer was invalid in OnActiveGameplayEffectRemoved")
96   Завершает вызов без значения
100 Объявляет — const TArray<TSubclassOf<UGameplayEffect>>& ExpiryEffects = (RemovalInfo.bPrematureRemoval ? OnCompletePrematurely : OnCompleteNormal);
103 Объявляет — TArray<TSubclassOf<UGameplayEffect>> AllGameplayEffects{ ExpiryEffects };
104 Вызывает AllGameplayEffects.Append(OnCompleteAlways)
106 Перебор — for (const TSubclassOf<UGameplayEffect>& CurExpiryEffect : AllGameplayEffects)
108   Если (const UGameplayEffect* CurExpiryCDO = CurExpiryEffect.GetDefaultObject())
110     Объявляет — FGameplayEffectSpec NewSpec;
111     Вызывает NewSpec.InitializeFromLinkedSpec(CurExpiryCDO, ActiveGE->Spec)
113     Вызывает ASC->ApplyGameplayEffectSpecToSelf(NewSpec)
118 Перебор — for (const FConditionalGameplayEffect& ConditionalEffect : OnApplicationGameplayEffects)
120   Если (ConditionalEffect.RemovalPolicy == EGameplayEffectGrantedEffectRemovalPolicy::RemoveGrantedEffectOnEnd && ConditionalEffect.EffectClass != nullptr)
123     Объявляет — FGameplayEffectQuery RemoveQuery;
124     Записывает в RemoveQuery.EffectDefinition значение ConditionalEffect.EffectClass
125     Вызывает ActiveGEContainer->RemoveActiveEffects(RemoveQuery, ConditionalEffect.StackCountToRemove)
```

<a id="sym-614883"></a>

## UAdditionalEffectsGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AdditionalEffectsGameplayEffectComponent.cpp, строка 131 · function

```
EDataValidationResult UAdditionalEffectsGameplayEffectComponent::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 131–184

```
133 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
135 Объявляет — const bool bOwnerIsInstant = (GetOwner()->DurationPolicy == EGameplayEffectDurationType::Instant);
137 Если (bOwnerIsInstant)
139   Объявляет — const bool bHasOnCompleteEffects = (OnCompleteAlways.Num() + OnCompleteNormal.Num() + OnCompletePrematurely.Num() > 0);
140   Если (bHasOnCompleteEffects)
142     Вызывает Context.AddError(FText::FormatOrdered(LOCTEXT("InstantDoesNotWorkWithOnComplete", "Instant GE will never receive OnComplete for {0}."), FText::FromString(GetClass()->GetName())))
143     Записывает в Result значение EDataValidationResult::Invalid
146 Иначе
146   Если (GetOwner()->Period.Value > 0.0f)
148     Если (OnApplicationGameplayEffects.Num() > 0)
150       Вызывает Context.AddWarning(LOCTEXT("IsPeriodicAndHasOnApplication", "Periodic GE has OnApplicationGameplayEffects. Those GE's will only be applied once."))
154 Перебор — for (const FConditionalGameplayEffect& ConditionalEffect : OnApplicationGameplayEffects)
156   Если (ConditionalEffect.RemovalPolicy != EGameplayEffectGrantedEffectRemovalPolicy::RemoveGrantedEffectOnEnd)
158     Переходит к следующей итерации — continue;
161   Если (bOwnerIsInstant)
163     Вызывает Context.AddError(LOCTEXT("RemoveGrantedEffectOnEndWithInstantOwner", "RemoveGrantedEffectOnEnd cannot be used on an Instant owning GE. Instant effects are never added to the ActiveGE container, so the removal callback will never fire."))
165     Записывает в Result значение EDataValidationResult::Invalid
169   Если (ConditionalEffect.EffectClass != nullptr)
171     Если (const UGameplayEffect* GrantedCDO = ConditionalEffect.EffectClass.GetDefaultObject())
173       Если (GrantedCDO->DurationPolicy == EGameplayEffectDurationType::Instant)
175         Вызывает Context.AddError(LOCTEXT("RemoveGrantedEffectOnEndWithInstantChild", "RemoveGrantedEffectOnEnd cannot be used with Instant granted effect. Instant effects are applied and immediately removed; there is nothing to clean up when the owning GE ends."))
177         Записывает в Result значение EDataValidationResult::Invalid
183 Возвращает Result
```

<a id="sym-614884"></a>

## UAssetTagsGameplayEffectComponent::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AssetTagsGameplayEffectComponent.cpp, строка 11 · function

```
void UAssetTagsGameplayEffectComponent::PostInitProperties()
```

AST · строки 11–38

```
13 Вызывает Super::PostInitProperties()
15 Ветка препроцессора — #if WITH_EDITORONLY_DATA
16   Записывает в EditorFriendlyName значение LOCTEXT("AssetTagsOnGE", "Asset Tags (on Gameplay Effect)").ToString()
22 Если (IsInAsyncLoadingThread() || IsInParallelLoadingThread())
24   Завершает вызов без значения
29 Объявляет — const UAssetTagsGameplayEffectComponent* Parent = FindParentComponent(*this);
30 Если (Parent == this)
32   Вызывает UE_LOGFMT(LogAbilitySystem, Warning, "UAssetTagsGameplayEffectComponent got self for parent component when trying to update inherited tag container. {Component}", FSoftObjectPath(this))
34 Иначе
36   Вызывает InheritableAssetTags.UpdateInheritedTagProperties(Parent ? &Parent->InheritableAssetTags : nullptr)
```

<a id="sym-614885"></a>

## UAssetTagsGameplayEffectComponent::OnGameplayEffectChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AssetTagsGameplayEffectComponent.cpp, строка 40 · function

```
void UAssetTagsGameplayEffectComponent::OnGameplayEffectChanged()
```

AST · строки 40–56

```
42 Вызывает Super::OnGameplayEffectChanged()
44 Ветка препроцессора — #if WITH_EDITORONLY_DATA
45   Если (GetOwner())
47     Записывает в EditorFriendlyName значение FText::FormatOrdered(LOCTEXT("AssetTagsOnObj", "Asset Tags (on {0})"), GetOwner()->GetClass()->GetDisplayNameText()).ToString()
49   Иначе
51     Записывает в EditorFriendlyName значение LOCTEXT("AssetTagsOnGE", "Asset Tags (on Gameplay Effect)").ToString()
55 Вызывает SetAndApplyAssetTagChanges(InheritableAssetTags)
```

<a id="sym-614886"></a>

## UAssetTagsGameplayEffectComponent::PostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AssetTagsGameplayEffectComponent.cpp, строка 59 · function

```
void UAssetTagsGameplayEffectComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 59–69

```
61 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
63 Если (PropertyChangedEvent.GetMemberPropertyName() == GetInheritableAssetTagsName())
66   Объявляет — UGameplayEffect* Owner = GetOwner();
67   Вызывает Owner->OnGameplayEffectChanged()
```

<a id="sym-614887"></a>

## UAssetTagsGameplayEffectComponent::SetAndApplyAssetTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AssetTagsGameplayEffectComponent.cpp, строка 72 · function

```
void UAssetTagsGameplayEffectComponent::SetAndApplyAssetTagChanges(const FInheritedTagContainer & TagContainerMods)
```

AST · строки 72–81

```
74 Записывает в InheritableAssetTags значение TagContainerMods
77 Объявляет — const UAssetTagsGameplayEffectComponent* Parent = FindParentComponent(*this);
78 Вызывает InheritableAssetTags.UpdateInheritedTagProperties(Parent ? &Parent->InheritableAssetTags : nullptr)
80 Вызывает ApplyAssetTagChanges()
```

<a id="sym-614888"></a>

## UAssetTagsGameplayEffectComponent::ApplyAssetTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/AssetTagsGameplayEffectComponent.cpp, строка 83 · function

```
void UAssetTagsGameplayEffectComponent::ApplyAssetTagChanges() const
```

AST · строки 83–88

```
86 Объявляет — UGameplayEffect* Owner = GetOwner();
87 Вызывает InheritableAssetTags.ApplyTo(Owner->CachedAssetTags)
```

<a id="sym-614889"></a>

## UBlockAbilityTagsGameplayEffectComponent::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/BlockAbilityTagsGameplayEffectComponent.cpp, строка 10 · function

```
void UBlockAbilityTagsGameplayEffectComponent::PostInitProperties()
```

AST · строки 10–30

```
12 Вызывает Super::PostInitProperties()
14 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15   Записывает в EditorFriendlyName значение TEXT("Block Abilities w/ Tags")
21 Если (IsInAsyncLoadingThread() || IsInParallelLoadingThread())
23   Завершает вызов без значения
28 Объявляет — const UBlockAbilityTagsGameplayEffectComponent* Parent = FindParentComponent(*this);
29 Вызывает InheritableBlockedAbilityTagsContainer.UpdateInheritedTagProperties(Parent ? &Parent->InheritableBlockedAbilityTagsContainer : nullptr)
```

<a id="sym-614890"></a>

## UBlockAbilityTagsGameplayEffectComponent::OnGameplayEffectChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/BlockAbilityTagsGameplayEffectComponent.cpp, строка 32 · function

```
void UBlockAbilityTagsGameplayEffectComponent::OnGameplayEffectChanged()
```

AST · строки 32–36

```
34 Вызывает Super::OnGameplayEffectChanged()
35 Вызывает SetAndApplyBlockedAbilityTagChanges(InheritableBlockedAbilityTagsContainer)
```

<a id="sym-614891"></a>

## UBlockAbilityTagsGameplayEffectComponent::PostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/BlockAbilityTagsGameplayEffectComponent.cpp, строка 39 · function

```
void UBlockAbilityTagsGameplayEffectComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 39–49

```
41 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
43 Если (PropertyChangedEvent.GetMemberPropertyName() == GetInheritableBlockedAbilityTagsContainerPropertyName())
46   Объявляет — UGameplayEffect* Owner = GetOwner();
47   Вызывает Owner->OnGameplayEffectChanged()
```

<a id="sym-614892"></a>

## UBlockAbilityTagsGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/BlockAbilityTagsGameplayEffectComponent.cpp, строка 51 · function

```
EDataValidationResult UBlockAbilityTagsGameplayEffectComponent::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 51–63

```
53 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
55 Объявляет — const bool bInstantEffect = (GetOwner()->DurationPolicy == EGameplayEffectDurationType::Instant);
56 Если (bInstantEffect && !InheritableBlockedAbilityTagsContainer.CombinedTags.IsEmpty())
58   Вызывает Context.AddError(FText::FormatOrdered(LOCTEXT("GEInstantAndBlockAbilityTags", "GE {0} is set to Instant so {1} will not be able to function as expected."), FText::FromString(GetNameSafe(GetOwner())), FText::FromString(EditorFriendlyName)))
59   Записывает в Result значение EDataValidationResult::Invalid
62 Возвращает Result
```

<a id="sym-614893"></a>

## UBlockAbilityTagsGameplayEffectComponent::SetAndApplyBlockedAbilityTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/BlockAbilityTagsGameplayEffectComponent.cpp, строка 67 · function

```
void UBlockAbilityTagsGameplayEffectComponent::SetAndApplyBlockedAbilityTagChanges(const FInheritedTagContainer & TagContainerMods)
```

AST · строки 67–76

```
69 Записывает в InheritableBlockedAbilityTagsContainer значение TagContainerMods
72 Объявляет — const UBlockAbilityTagsGameplayEffectComponent* Parent = FindParentComponent(*this);
73 Вызывает InheritableBlockedAbilityTagsContainer.UpdateInheritedTagProperties(Parent ? &Parent->InheritableBlockedAbilityTagsContainer : nullptr)
75 Вызывает ApplyBlockedAbilityTagChanges()
```

<a id="sym-614894"></a>

## UBlockAbilityTagsGameplayEffectComponent::ApplyBlockedAbilityTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/BlockAbilityTagsGameplayEffectComponent.cpp, строка 78 · function

```
void UBlockAbilityTagsGameplayEffectComponent::ApplyBlockedAbilityTagChanges() const
```

AST · строки 78–83

```
81 Объявляет — UGameplayEffect* Owner = GetOwner();
82 Вызывает InheritableBlockedAbilityTagsContainer.ApplyTo(Owner->CachedBlockedAbilityTags)
```

<a id="sym-614895"></a>

## UCancelAbilityTagsGameplayEffectComponent::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.cpp, строка 12 · function

```
void UCancelAbilityTagsGameplayEffectComponent::PostInitProperties()
```

AST · строки 12–33

```
14 Вызывает Super::PostInitProperties()
16 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17   Записывает в EditorFriendlyName значение TEXT("Cancel Abilities With Tags")
23 Если (IsInAsyncLoadingThread() || IsInParallelLoadingThread())
25   Завершает вызов без значения
30 Объявляет — const UCancelAbilityTagsGameplayEffectComponent* Parent = FindParentComponent(*this);
31 Вызывает InheritableCancelAbilitiesWithTagsContainer.UpdateInheritedTagProperties(Parent ? &Parent->InheritableCancelAbilitiesWithTagsContainer : nullptr)
32 Вызывает InheritableCancelAbilitiesWithoutTagsContainer.UpdateInheritedTagProperties(Parent ? &Parent->InheritableCancelAbilitiesWithoutTagsContainer : nullptr)
```

<a id="sym-614896"></a>

## UCancelAbilityTagsGameplayEffectComponent::OnGameplayEffectApplied

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.cpp, строка 35 · function

```
void UCancelAbilityTagsGameplayEffectComponent::OnGameplayEffectApplied(FActiveGameplayEffectsContainer & ActiveGEContainer,FGameplayEffectSpec & GESpec,FPredictionKey & PredictionKey) const
```

AST · строки 35–45

```
37 Вызывает Super::OnGameplayEffectApplied(ActiveGEContainer, GESpec, PredictionKey)
39 Если (ComponentMode != ECancelAbilityTagsGameplayEffectComponentMode::OnApplication)
41   Завершает вызов без значения
44 Вызывает CancelOwnerAbilities(ActiveGEContainer)
```

<a id="sym-614897"></a>

## UCancelAbilityTagsGameplayEffectComponent::OnGameplayEffectExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.cpp, строка 47 · function

```
void UCancelAbilityTagsGameplayEffectComponent::OnGameplayEffectExecuted(FActiveGameplayEffectsContainer & ActiveGEContainer,FGameplayEffectSpec & GESpec,FPredictionKey & PredictionKey) const
```

AST · строки 47–57

```
49 Вызывает Super::OnGameplayEffectExecuted(ActiveGEContainer, GESpec, PredictionKey)
51 Если (ComponentMode != ECancelAbilityTagsGameplayEffectComponentMode::OnExecution)
53   Завершает вызов без значения
56 Вызывает CancelOwnerAbilities(ActiveGEContainer)
```

<a id="sym-614898"></a>

## UCancelAbilityTagsGameplayEffectComponent::OnGameplayEffectChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.cpp, строка 59 · function

```
void UCancelAbilityTagsGameplayEffectComponent::OnGameplayEffectChanged()
```

AST · строки 59–63

```
61 Вызывает Super::OnGameplayEffectChanged()
62 Вызывает SetAndApplyCanceledAbilityTagChanges(InheritableCancelAbilitiesWithTagsContainer, InheritableCancelAbilitiesWithoutTagsContainer)
```

<a id="sym-614899"></a>

## UCancelAbilityTagsGameplayEffectComponent::SetAndApplyCanceledAbilityTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.cpp, строка 65 · function

```
void UCancelAbilityTagsGameplayEffectComponent::SetAndApplyCanceledAbilityTagChanges(const FInheritedTagContainer & CanceledAbilityWithTagsMods,const FInheritedTagContainer & CanceledAbilityWithoutTagsMods)
```

AST · строки 65–74

```
67 Записывает в InheritableCancelAbilitiesWithTagsContainer значение CanceledAbilityWithTagsMods
68 Записывает в InheritableCancelAbilitiesWithoutTagsContainer значение CanceledAbilityWithoutTagsMods
71 Объявляет — const UCancelAbilityTagsGameplayEffectComponent* Parent = FindParentComponent(*this);
72 Вызывает InheritableCancelAbilitiesWithTagsContainer.UpdateInheritedTagProperties(Parent ? &Parent->InheritableCancelAbilitiesWithTagsContainer : nullptr)
73 Вызывает InheritableCancelAbilitiesWithoutTagsContainer.UpdateInheritedTagProperties(Parent ? &Parent->InheritableCancelAbilitiesWithoutTagsContainer : nullptr)
```

<a id="sym-614900"></a>

## UCancelAbilityTagsGameplayEffectComponent::CancelOwnerAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.cpp, строка 76 · function

```
void UCancelAbilityTagsGameplayEffectComponent::CancelOwnerAbilities(const FActiveGameplayEffectsContainer & ActiveGEContainer) const
```

AST · строки 76–93

```
78 Если (!ActiveGEContainer.OwnerIsNetAuthority)
80   Завершает вызов без значения
83 Объявляет — UAbilitySystemComponent* ASC = ActiveGEContainer.Owner;
84 Если (!ensure(ASC))
86   Завершает вызов без значения
90 Объявляет — const FGameplayTagContainer* WithTags = !InheritableCancelAbilitiesWithTagsContainer.CombinedTags.IsEmpty() ? &InheritableCancelAbilitiesWithTagsContainer.CombinedTags : nullptr;
91 Объявляет — const FGameplayTagContainer* WithoutTags = !InheritableCancelAbilitiesWithoutTagsContainer.CombinedTags.IsEmpty() ? &InheritableCancelAbilitiesWithoutTagsContainer.CombinedTags : nullptr;
92 Вызывает ASC->CancelAbilities(WithTags, WithoutTags)
```

<a id="sym-614901"></a>

## UCancelAbilityTagsGameplayEffectComponent::PostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.cpp, строка 96 · function

```
void UCancelAbilityTagsGameplayEffectComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 96–107

```
98 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
100 Если (PropertyChangedEvent.GetMemberPropertyName() == GetInheritableCancelAbilitiesWithTagsContainerPropertyName() || PropertyChangedEvent.GetMemberPropertyName() == GetInheritableCancelAbilitiesWithoutTagsContainerPropertyName())
104   Объявляет — UGameplayEffect* Owner = GetOwner();
105   Вызывает Owner->OnGameplayEffectChanged()
```

<a id="sym-614902"></a>

## UCancelAbilityTagsGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/CancelAbilityTagsGameplayEffectComponent.cpp, строка 109 · function

```
EDataValidationResult UCancelAbilityTagsGameplayEffectComponent::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 109–126

```
111 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
113 Объявляет — const bool bInstantEffect = (GetOwner()->DurationPolicy == EGameplayEffectDurationType::Instant);
114 Объявляет — const bool bHasPeriod = GetOwner()->Period.Value > 0.0f;
115 Если (!bInstantEffect && !bHasPeriod && ComponentMode == ECancelAbilityTagsGameplayEffectComponentMode::OnExecution && !InheritableCancelAbilitiesWithTagsContainer.CombinedTags.IsEmpty())
117   Вызывает Context.AddError(FText::FormatOrdered( LOCTEXT("GEInstantAndBlockAbilityTags", "GE {0} has a duration and no period while {1} has mode: OnExecution. {1} will not be able to function as expected, change mode to 'OnApplication'."), FText::FromString(GetNameSafe(GetOwner())), FText::FromString(EditorFriendlyName)))
122   Записывает в Result значение EDataValidationResult::Invalid
125 Возвращает Result
```

<a id="sym-614903"></a>

## UChanceToApplyGameplayEffectComponent::PostLoad

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/ChanceToApplyGameplayEffectComponent.cpp, строка 15 · function

```
void UChanceToApplyGameplayEffectComponent::PostLoad()
```

AST · строки 15–21

```
17 Вызывает Super::PostLoad()
18 Ветка препроцессора — #if WITH_EDITOR
19   Вызывает GETCURVE_REPORTERROR_WITHPOSTLOAD(ChanceToApplyToTarget.Curve)
```

<a id="sym-614904"></a>

## UChanceToApplyGameplayEffectComponent::CanGameplayEffectApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/ChanceToApplyGameplayEffectComponent.cpp, строка 23 · function

```
bool UChanceToApplyGameplayEffectComponent::CanGameplayEffectApply(const FActiveGameplayEffectsContainer & ActiveGEContainer,const FGameplayEffectSpec & GESpec) const
```

AST · строки 23–35

```
25 Объявляет — const FString ContextString = GESpec.Def->GetName();
26 Объявляет — const float CalculatedChanceToApplyToTarget = ChanceToApplyToTarget.GetValueAtLevel(GESpec.GetLevel(), &ContextString);
29 Если ((CalculatedChanceToApplyToTarget < 1.f - SMALL_NUMBER) && (FMath::FRand() > CalculatedChanceToApplyToTarget))
31   Возвращает false
34 Возвращает true
```

<a id="sym-614905"></a>

## UChanceToApplyGameplayEffectComponent::SetChanceToApplyToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/ChanceToApplyGameplayEffectComponent.cpp, строка 37 · function

```
void UChanceToApplyGameplayEffectComponent::SetChanceToApplyToTarget(const FScalableFloat & InChanceToApplyToTarget)
```

Выполняет присваивание ChanceToApplyToTarget из InChanceToApplyToTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в ChanceToApplyToTarget значение InChanceToApplyToTarget
```

<a id="sym-614906"></a>

## UCustomCanApplyGameplayEffectComponent::UCustomCanApplyGameplayEffectComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/CustomCanApplyGameplayEffectComponent.cpp, строка 8 · function

```
UCustomCanApplyGameplayEffectComponent::UCustomCanApplyGameplayEffectComponent()
```

AST · строки 8–13

```
10 Ветка препроцессора — #if WITH_EDITORONLY_DATA
11   Записывает в EditorFriendlyName значение TEXT("Custom Can Apply Function (in Blueprint)")
```

<a id="sym-614907"></a>

## UCustomCanApplyGameplayEffectComponent::CanGameplayEffectApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/CustomCanApplyGameplayEffectComponent.cpp, строка 15 · function

```
bool UCustomCanApplyGameplayEffectComponent::CanGameplayEffectApply(const FActiveGameplayEffectsContainer & ActiveGEContainer,const FGameplayEffectSpec & GESpec) const
```

AST · строки 15–27

```
18 Перебор — for (const TSubclassOf<UGameplayEffectCustomApplicationRequirement>& AppReq : ApplicationRequirements)
20   Если (*AppReq && AppReq->GetDefaultObject<UGameplayEffectCustomApplicationRequirement>()->CanApplyGameplayEffect(GESpec.Def, GESpec, ActiveGEContainer.Owner) == false)
22     Возвращает false
26 Возвращает true
```

<a id="sym-614908"></a>

## UImmunityGameplayEffectComponent::UImmunityGameplayEffectComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/ImmunityGameplayEffectComponent.cpp, строка 13 · function

```
UImmunityGameplayEffectComponent::UImmunityGameplayEffectComponent()
```

AST · строки 13–18

```
15 Ветка препроцессора — #if WITH_EDITORONLY_DATA
16   Записывает в EditorFriendlyName значение TEXT("Immunity (Prevent Other GEs)")
```

<a id="sym-614909"></a>

## UImmunityGameplayEffectComponent::OnActiveGameplayEffectAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/ImmunityGameplayEffectComponent.cpp, строка 20 · function

```
bool UImmunityGameplayEffectComponent::OnActiveGameplayEffectAdded(FActiveGameplayEffectsContainer & ActiveGEContainer,FActiveGameplayEffect & ActiveGE) const
```

AST · строки 20–46

```
22 Объявляет — FActiveGameplayEffectHandle& ActiveGEHandle = ActiveGE.Handle;
23 Объявляет — UAbilitySystemComponent* OwnerASC = ActiveGEContainer.Owner;
26 Объявляет — FGameplayEffectApplicationQuery& BoundQuery = OwnerASC->GameplayEffectApplicationQueries.AddDefaulted_GetRef();
27 Вызывает BoundQuery.BindUObject(this, &UImmunityGameplayEffectComponent::AllowGameplayEffectApplication, ActiveGEHandle)
30 Вызывает ActiveGE.EventSet.OnEffectRemoved.AddLambda([OwnerASC, QueryToRemove = BoundQuery.GetHandle()](const FGameplayEffectRemovalInfo& RemovalInfo) { if (ensure(IsValid(OwnerASC))) { TArray<FGameplayEffectApplicationQuery>& GEAppQueries = OwnerASC->GameplayEffectApplicationQueries; for (auto It = GEAppQueries.CreateIterator(); It; ++It) { if (It->GetHandle() == QueryToRemove) { It.RemoveCurrentSwap(); break; } } } })
45 Возвращает true
```

<a id="sym-614910"></a>

## UImmunityGameplayEffectComponent::OnActiveGameplayEffectAdded::__anon237980ec0102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/ImmunityGameplayEffectComponent.cpp, строка 31 · function

```
UImmunityGameplayEffectComponent::OnActiveGameplayEffectAdded::__anon237980ec0102(const FGameplayEffectRemovalInfo& RemovalInfo)
```

Лямбда AST · строки 31–44

```
30 Захват лямбды — [OwnerASC, QueryToRemove = BoundQuery.GetHandle()]
32 Если (ensure(IsValid(OwnerASC)))
34   Объявляет — TArray<FGameplayEffectApplicationQuery>& GEAppQueries = OwnerASC->GameplayEffectApplicationQueries;
35   Цикл — for (auto It = GEAppQueries.CreateIterator(); It; ++It)
37     Если (It->GetHandle() == QueryToRemove)
39       Вызывает It.RemoveCurrentSwap()
40       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-614911"></a>

## UImmunityGameplayEffectComponent::AllowGameplayEffectApplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/ImmunityGameplayEffectComponent.cpp, строка 48 · function

```
bool UImmunityGameplayEffectComponent::AllowGameplayEffectApplication(const FActiveGameplayEffectsContainer & ActiveGEContainer,const FGameplayEffectSpec & GESpecToConsider,FActiveGameplayEffectHandle ImmunityActiveGEHandle) const
```

AST с фрагментами · строки 48–73

```
50 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_HasApplicationImmunityToSpec) const
52 Объявляет — UAbilitySystemComponent* ASC = ActiveGEContainer.Owner;
55 Объявляет — const FActiveGameplayEffect* ActiveGE = ASC->GetActiveGameplayEffect(ImmunityActiveGEHandle);
56 Если (!ActiveGE || ActiveGE->bIsInhibited)
58   Возвращает true
61 Вызывает ensureMsgf(ASC == ImmunityActiveGEHandle.GetOwningAbilitySystemComponent(), TEXT("%hs: FActiveGameplayEffectHandle lost its Owning ASC"), __FUNCTION__)
63 Перебор — for (const FGameplayEffectQuery& ImmunityQuery : ImmunityQueries)
65   Если (!ImmunityQuery.IsEmpty() && ImmunityQuery.Matches(GESpecToConsider))
67     Вызывает ASC->OnImmunityBlockGameplayEffectDelegate.Broadcast(GESpecToConsider, ActiveGE)
68     Возвращает false
72 Возвращает true
```

<a id="sym-614912"></a>

## UImmunityGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/ImmunityGameplayEffectComponent.cpp, строка 76 · function

```
EDataValidationResult UImmunityGameplayEffectComponent::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 76–87

```
78 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
80 Если (GetOwner()->DurationPolicy == EGameplayEffectDurationType::Instant)
82   Вызывает Context.AddError(FText::FormatOrdered(LOCTEXT("IsInstantEffectError", "GE is an Instant Effect and incompatible with {0}"), FText::FromString(GetClass()->GetName())))
83   Записывает в Result значение EDataValidationResult::Invalid
86 Возвращает Result
```

<a id="sym-614913"></a>

## URemoveOtherGameplayEffectComponent::URemoveOtherGameplayEffectComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/RemoveOtherGameplayEffectComponent.cpp, строка 11 · function

```
URemoveOtherGameplayEffectComponent::URemoveOtherGameplayEffectComponent()
```

AST · строки 11–16

```
13 Ветка препроцессора — #if WITH_EDITORONLY_DATA
14   Записывает в EditorFriendlyName значение TEXT("Remove Other Gameplay Effects")
```

<a id="sym-614914"></a>

## URemoveOtherGameplayEffectComponent::OnGameplayEffectApplied

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/RemoveOtherGameplayEffectComponent.cpp, строка 18 · function

```
void URemoveOtherGameplayEffectComponent::OnGameplayEffectApplied(FActiveGameplayEffectsContainer & ActiveGEContainer,FGameplayEffectSpec & GESpec,FPredictionKey & PredictionKey) const
```

AST · строки 18–52

```
20 Если (!ActiveGEContainer.OwnerIsNetAuthority)
22   Завершает вызов без значения
25 Объявляет — FGameplayEffectQuery FindOwnerQuery;
26 Записывает в FindOwnerQuery.EffectDefinition значение GetOwner() ? GetOwner()->GetClass() : nullptr
29 Объявляет — TArray<FActiveGameplayEffectHandle> ActiveGEHandles = ActiveGEContainer.GetActiveEffects(FindOwnerQuery);
31 Объявляет — constexpr int32 RemoveAllStacks = -1;
32 Перебор — for (const FGameplayEffectQuery& RemoveQuery : RemoveGameplayEffectQueries)
34   Если (!RemoveQuery.IsEmpty())
38     Если (ActiveGEHandles.IsEmpty())
41       Вызывает ActiveGEContainer.RemoveActiveEffects(RemoveQuery, RemoveAllStacks)
43     Иначе
45       Объявляет — FGameplayEffectQuery MutableRemoveQuery = RemoveQuery;
46       Записывает в MutableRemoveQuery.IgnoreHandles значение MoveTemp(ActiveGEHandles)
48       Вызывает ActiveGEContainer.RemoveActiveEffects(MutableRemoveQuery, RemoveAllStacks)
```

<a id="sym-614915"></a>

## URemoveOtherGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/RemoveOtherGameplayEffectComponent.cpp, строка 55 · function

```
EDataValidationResult URemoveOtherGameplayEffectComponent::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 55–69

```
57 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
59 Если (GetOwner()->DurationPolicy != EGameplayEffectDurationType::Instant)
61   Если (GetOwner()->Period.Value > 0.0f)
63     Вызывает Context.AddError(FText::FormatOrdered(LOCTEXT("PeriodicEffectError", "GE is Periodic. Remove {0} and use TagRequirements (Ongoing) instead."), FText::FromString(GetClass()->GetName())))
64     Записывает в Result значение EDataValidationResult::Invalid
68 Возвращает Result
```

<a id="sym-614916"></a>

## UTargetTagRequirementsGameplayEffectComponent::UTargetTagRequirementsGameplayEffectComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.cpp, строка 14 · function

```
UTargetTagRequirementsGameplayEffectComponent::UTargetTagRequirementsGameplayEffectComponent()
```

AST · строки 14–19

```
16 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17   Записывает в EditorFriendlyName значение TEXT("Target Tag Reqs (While GE is Active)")
```

<a id="sym-614917"></a>

## UTargetTagRequirementsGameplayEffectComponent::CanGameplayEffectApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.cpp, строка 21 · function

```
bool UTargetTagRequirementsGameplayEffectComponent::CanGameplayEffectApply(const FActiveGameplayEffectsContainer & ActiveGEContainer,const FGameplayEffectSpec & GESpec) const
```

AST · строки 21–37

```
23 Объявляет — FGameplayTagContainer Tags;
24 Вызывает ActiveGEContainer.Owner->GetOwnedGameplayTags(Tags)
26 Если (ApplicationTagRequirements.RequirementsMet(Tags) == false)
28   Возвращает false
31 Если (HaveRemovalRequirementsBeenMet(Tags, ActiveGEContainer.IsNetAuthority()))
33   Возвращает false
36 Возвращает true
```

<a id="sym-614918"></a>

## UTargetTagRequirementsGameplayEffectComponent::OnActiveGameplayEffectAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.cpp, строка 40 · function

```
bool UTargetTagRequirementsGameplayEffectComponent::OnActiveGameplayEffectAdded(FActiveGameplayEffectsContainer & GEContainer,FActiveGameplayEffect & ActiveGE) const
```

AST · строки 40–109

```
42 Объявляет — UAbilitySystemComponent* ASC = GEContainer.Owner;
43 Если (!ensure(ASC))
45   Возвращает false
48 Объявляет — using namespace UE::AbilitySystem::Private;
49 Объявляет — const bool bAllowClientSideRemoval = EnumHasAnyFlags(static_cast<EAllowPredictiveGEFlags>(CVarAllowPredictiveGEFlagsValue), EAllowPredictiveGEFlags::AllowRemovalByTagRequirements);
50 Объявляет — const bool bAuthority = GEContainer.IsNetAuthority();
52 Объявляет — FActiveGameplayEffectHandle ActiveGEHandle = ActiveGE.Handle;
53 Если (FActiveGameplayEffectEvents* EventSet = ASC->GetActiveEffectEventSet(ActiveGEHandle))
56   Объявляет — auto AppendUnique = [](TArray<FGameplayTag>& Destination, const TArray<FGameplayTag>& Source) { // Make sure the array won't allocate during the loop if (Destination.GetSlack() < Source.Num()) { Destination.Reserve(Destination.Num() + Source.Num()); } const TConstArrayView<FGameplayTag> PreModifiedDestinationView{ Destination.GetData(), Destination.Num() }; for (const FGameplayTag& Tag : Source) { if (!Algo::Find(PreModifiedDestinationView, Tag)) { Destination.Emplace(Tag); } } };
75   Объявляет — TArray<FGameplayTag> GameplayTagsToBind;
76   Вызывает AppendUnique(GameplayTagsToBind, OngoingTagRequirements.IgnoreTags.GetGameplayTagArray())
77   Вызывает AppendUnique(GameplayTagsToBind, OngoingTagRequirements.RequireTags.GetGameplayTagArray())
78   Вызывает AppendUnique(GameplayTagsToBind, OngoingTagRequirements.TagQuery.GetGameplayTagArray())
80   Если (bAuthority || bAllowClientSideRemoval)
82     Вызывает AppendUnique(GameplayTagsToBind, RemovalTagRequirements.IgnoreTags.GetGameplayTagArray())
83     Вызывает AppendUnique(GameplayTagsToBind, RemovalTagRequirements.RequireTags.GetGameplayTagArray())
84     Вызывает AppendUnique(GameplayTagsToBind, RemovalTagRequirements.TagQuery.GetGameplayTagArray())
89   Объявляет — TArray<TTuple<FGameplayTag, FDelegateHandle>> AllBoundEvents;
90   Перебор — for (const FGameplayTag& Tag : GameplayTagsToBind)
92     Объявляет — FOnGameplayEffectTagCountChanged& OnTagEvent = ASC->RegisterGameplayTagEvent(Tag, EGameplayTagEventType::NewOrRemoved);
93     Объявляет — FDelegateHandle Handle = OnTagEvent.AddUObject(this, &UTargetTagRequirementsGameplayEffectComponent::OnTagChanged, ActiveGEHandle);
94     Вызывает AllBoundEvents.Emplace(Tag, Handle)
98   Вызывает EventSet->OnEffectRemoved.AddUObject(this, &UTargetTagRequirementsGameplayEffectComponent::OnGameplayEffectRemoved, ASC, MoveTemp(AllBoundEvents))
100 Иначе
102   Вызывает UE_LOGF(LogGameplayEffects, Error, "UTargetTagRequirementsGameplayEffectComponent::OnGameplayEffectAdded called with ActiveGE: %ls which had an invalid FActiveGameplayEffectHandle.", *ActiveGE.GetDebugString())
105 Объявляет — FGameplayTagContainer TagContainer;
106 Вызывает ASC->GetOwnedGameplayTags(TagContainer)
108 Возвращает OngoingTagRequirements.RequirementsMet(TagContainer)
```

<a id="sym-614919"></a>

## UTargetTagRequirementsGameplayEffectComponent::OnActiveGameplayEffectAdded::__anonb9ecedb70102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.cpp, строка 57 · function

```
UTargetTagRequirementsGameplayEffectComponent::OnActiveGameplayEffectAdded::__anonb9ecedb70102(TArray<FGameplayTag>& Destination, const TArray<FGameplayTag>& Source)
```

Лямбда AST · строки 57–72

```
56 Захват лямбды — []
59 Если (Destination.GetSlack() < Source.Num())
61   Вызывает Destination.Reserve(Destination.Num() + Source.Num())
63 Объявляет — const TConstArrayView<FGameplayTag> PreModifiedDestinationView{ Destination.GetData(), Destination.Num() };
65 Перебор — for (const FGameplayTag& Tag : Source)
67   Если (!Algo::Find(PreModifiedDestinationView, Tag))
69     Вызывает Destination.Emplace(Tag)
```

<a id="sym-614920"></a>

## UTargetTagRequirementsGameplayEffectComponent::OnGameplayEffectRemoved

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.cpp, строка 111 · function

```
void UTargetTagRequirementsGameplayEffectComponent::OnGameplayEffectRemoved(const FGameplayEffectRemovalInfo & GERemovalInfo,UAbilitySystemComponent * ASC,TArray<TTuple<FGameplayTag,FDelegateHandle>> AllBoundEvents) const
```

AST · строки 111–118

```
113 Перебор — for (TTuple<FGameplayTag, FDelegateHandle>& Pair : AllBoundEvents)
115   Объявляет — const bool bSuccess = ASC->UnregisterGameplayTagEvent(Pair.Value, Pair.Key, EGameplayTagEventType::NewOrRemoved);
116   Вызывает UE_CLOGF(!bSuccess, LogGameplayEffects, Error, "%ls tried to unregister GameplayTagEvent '%ls' on GameplayEffect '%ls' but failed.", *GetName(), *Pair.Key.ToString(), *GetNameSafe(GetOwner()))
```

<a id="sym-614921"></a>

## UTargetTagRequirementsGameplayEffectComponent::OnTagChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.cpp, строка 120 · function

```
void UTargetTagRequirementsGameplayEffectComponent::OnTagChanged(const FGameplayTag GameplayTag,int32 NewCount,FActiveGameplayEffectHandle ActiveGEHandle) const
```

AST · строки 120–152

```
124 Объявляет — UAbilitySystemComponent* Owner = ActiveGEHandle.GetOwningAbilitySystemComponent();
125 Если (!Owner)
127   Завершает вызов без значения
131 Объявляет — const FActiveGameplayEffect* ActiveGE = Owner->GetActiveGameplayEffect(ActiveGEHandle);
132 Если (ActiveGE)
134   Объявляет — FGameplayTagContainer OwnedTags;
135   Вызывает Owner->GetOwnedGameplayTags(OwnedTags)
137   Объявляет — const bool bRemovalRequirementsMet = HaveRemovalRequirementsBeenMet(OwnedTags, Owner->IsOwnerActorAuthoritative());
138   Если (bRemovalRequirementsMet)
142     Вызывает Owner->RemoveActiveGameplayEffect(ActiveGEHandle)
144   Иначе
147     Объявляет — constexpr bool bInvokeCuesIfStateChanged = true;
148     Объявляет — const bool bOngoingRequirementsMet = OngoingTagRequirements.IsEmpty() || OngoingTagRequirements.RequirementsMet(OwnedTags);
149     Вызывает Owner->SetActiveGameplayEffectInhibit(MoveTemp(ActiveGEHandle), !bOngoingRequirementsMet, bInvokeCuesIfStateChanged)
```

<a id="sym-614922"></a>

## UTargetTagRequirementsGameplayEffectComponent::HaveRemovalRequirementsBeenMet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.cpp, строка 154 · function

```
bool UTargetTagRequirementsGameplayEffectComponent::HaveRemovalRequirementsBeenMet(const FGameplayTagContainer & TargetOwnedTags,bool bNetAuthority) const
```

AST · строки 154–161

```
156 Объявляет — using namespace UE::AbilitySystem::Private;
157 Объявляет — const bool bAllowClientSideRemoval = EnumHasAnyFlags(static_cast<EAllowPredictiveGEFlags>(CVarAllowPredictiveGEFlagsValue), EAllowPredictiveGEFlags::AllowRemovalByTagRequirements);
158 Объявляет — const bool bRemovalRequirementsMet = (bAllowClientSideRemoval || bNetAuthority) && !RemovalTagRequirements.IsEmpty() && RemovalTagRequirements.RequirementsMet(TargetOwnedTags);
160 Возвращает bRemovalRequirementsMet
```

<a id="sym-614923"></a>

## UTargetTagRequirementsGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/TargetTagRequirementsGameplayEffectComponent.cpp, строка 167 · function

```
EDataValidationResult UTargetTagRequirementsGameplayEffectComponent::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 167–179

```
169 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
171 Объявляет — const bool bInstantEffect = (GetOwner()->DurationPolicy == EGameplayEffectDurationType::Instant);
172 Если (bInstantEffect && !OngoingTagRequirements.IsEmpty())
174   Вызывает Context.AddError(LOCTEXT("GEInstantAndOngoing", "GE is instant but has OngoingTagRequirements."))
175   Записывает в Result значение EDataValidationResult::Invalid
178 Возвращает Result
```

<a id="sym-614924"></a>

## UTargetTagsGameplayEffectComponent::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/TargetTagsGameplayEffectComponent.cpp, строка 10 · function

```
void UTargetTagsGameplayEffectComponent::PostInitProperties()
```

AST · строки 10–30

```
12 Вызывает Super::PostInitProperties()
14 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15   Записывает в EditorFriendlyName значение TEXT("Target Tags (Granted to Actor)")
21 Если (IsInAsyncLoadingThread() || IsInParallelLoadingThread())
23   Завершает вызов без значения
28 Объявляет — const UTargetTagsGameplayEffectComponent* Parent = FindParentComponent(*this);
29 Вызывает InheritableGrantedTagsContainer.UpdateInheritedTagProperties(Parent ? &Parent->InheritableGrantedTagsContainer : nullptr)
```

<a id="sym-614925"></a>

## UTargetTagsGameplayEffectComponent::OnGameplayEffectChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/TargetTagsGameplayEffectComponent.cpp, строка 32 · function

```
void UTargetTagsGameplayEffectComponent::OnGameplayEffectChanged()
```

AST · строки 32–36

```
34 Вызывает Super::OnGameplayEffectChanged()
35 Вызывает SetAndApplyTargetTagChanges(InheritableGrantedTagsContainer)
```

<a id="sym-614926"></a>

## UTargetTagsGameplayEffectComponent::PostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/TargetTagsGameplayEffectComponent.cpp, строка 40 · function

```
void UTargetTagsGameplayEffectComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 40–50

```
42 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
44 Если (PropertyChangedEvent.GetMemberPropertyName() == GetInheritableGrantedTagsContainerName())
47   Объявляет — UGameplayEffect* Owner = GetOwner();
48   Вызывает Owner->OnGameplayEffectChanged()
```

<a id="sym-614927"></a>

## UTargetTagsGameplayEffectComponent::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/TargetTagsGameplayEffectComponent.cpp, строка 52 · function

```
EDataValidationResult UTargetTagsGameplayEffectComponent::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 52–64

```
54 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
56 Объявляет — const bool bInstantEffect = (GetOwner()->DurationPolicy == EGameplayEffectDurationType::Instant);
57 Если (bInstantEffect && !InheritableGrantedTagsContainer.CombinedTags.IsEmpty())
59   Вызывает Context.AddError(FText::FormatOrdered(LOCTEXT("GEInstantAndTargetTags", "GE {0} is set to Instant so TargetTagsGameplayEffectComponent will not be able to apply its tags."), FText::FromString(GetNameSafe(GetOwner()))))
60   Записывает в Result значение EDataValidationResult::Invalid
63 Возвращает Result
```

<a id="sym-614928"></a>

## UTargetTagsGameplayEffectComponent::SetAndApplyTargetTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/TargetTagsGameplayEffectComponent.cpp, строка 68 · function

```
void UTargetTagsGameplayEffectComponent::SetAndApplyTargetTagChanges(const FInheritedTagContainer & TagContainerMods)
```

AST · строки 68–78

```
70 Записывает в InheritableGrantedTagsContainer значение TagContainerMods
73 Объявляет — const UTargetTagsGameplayEffectComponent* Parent = FindParentComponent(*this);
74 Вызывает InheritableGrantedTagsContainer.UpdateInheritedTagProperties(Parent ? &Parent->InheritableGrantedTagsContainer : nullptr)
77 Вызывает ApplyTargetTagChanges()
```

<a id="sym-614929"></a>

## UTargetTagsGameplayEffectComponent::ApplyTargetTagChanges

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectComponents/TargetTagsGameplayEffectComponent.cpp, строка 80 · function

```
void UTargetTagsGameplayEffectComponent::ApplyTargetTagChanges() const
```

AST · строки 80–84

```
82 Объявляет — UGameplayEffect* Owner = GetOwner();
83 Вызывает InheritableGrantedTagsContainer.ApplyTo(Owner->CachedGrantedTags)
```

<a id="sym-614930"></a>

## UGameplayEffectCustomApplicationRequirement::CanApplyGameplayEffect_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectCustomApplicationRequirement.cpp, строка 7 · function

```
bool UGameplayEffectCustomApplicationRequirement::CanApplyGameplayEffect_Implementation(const UGameplayEffect * GameplayEffect,const FGameplayEffectSpec & Spec,UAbilitySystemComponent * ASC) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7–10

```
9 Возвращает true
```

<a id="sym-614931"></a>

## FGameplayEffectCustomExecutionParameters::FGameplayEffectCustomExecutionParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 9 · function

```
FGameplayEffectCustomExecutionParameters::FGameplayEffectCustomExecutionParameters()
```

AST · строки 9–14

```
10 Инициализирует — : OwningSpec(nullptr) , TargetAbilitySystemComponent(nullptr) , PassedInTags(FGameplayTagContainer())
13 Пустое тело функции.
```

<a id="sym-614932"></a>

## FGameplayEffectCustomExecutionParameters::FGameplayEffectCustomExecutionParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 16 · function

```
FGameplayEffectCustomExecutionParameters::FGameplayEffectCustomExecutionParameters(FGameplayEffectSpec & InOwningSpec,const TArray<FGameplayEffectExecutionScopedModifierInfo> & InScopedMods,UAbilitySystemComponent * InTargetAbilityComponent,const FGameplayTagContainer & InPassedInTags,const FPredictionKey & InPredictionKey)
```

AST · строки 16–61

```
17 Инициализирует — : OwningSpec(&InOwningSpec) , TargetAbilitySystemComponent(InTargetAbilityComponent) , PassedInTags(InPassedInTags) , PredictionKey(InPredictionKey)
22 Вызывает check(InOwningSpec.Def)
24 Объявляет — FActiveGameplayEffectHandle ModifierHandle = FActiveGameplayEffectHandle::GenerateNewHandle(InTargetAbilityComponent);
26 Перебор — for (const FGameplayEffectExecutionScopedModifierInfo& CurScopedMod : InScopedMods)
28   Объявляет — FAggregator* ScopedAggregator = nullptr;
31   Если (CurScopedMod.AggregatorType == EGameplayEffectScopedModifierAggregatorType::CapturedAttributeBacked)
33     Записывает в ScopedAggregator значение ScopedModifierAggregators.Find(CurScopedMod.CapturedAttribute)
34     Если (!ScopedAggregator)
36       Объявляет — const FGameplayEffectAttributeCaptureSpec* CaptureSpec = InOwningSpec.CapturedRelevantAttributes.FindCaptureSpecByDefinition(CurScopedMod.CapturedAttribute, true);
38       Объявляет — FAggregator SnapshotAgg;
39       Если (CaptureSpec && CaptureSpec->AttemptGetAttributeAggregatorSnapshot(SnapshotAgg))
41         Записывает в ScopedAggregator значение &(ScopedModifierAggregators.Add(CurScopedMod.CapturedAttribute, SnapshotAgg))
46   Иначе
48     Записывает в ScopedAggregator значение &ScopedTransientAggregators.FindOrAdd(CurScopedMod.TransientAggregatorIdentifier)
51   Объявляет — float ModEvalValue = 0.f;
52   Если (ScopedAggregator && CurScopedMod.ModifierMagnitude.AttemptCalculateMagnitude(InOwningSpec, ModEvalValue))
54     Вызывает ScopedAggregator->AddAggregatorMod(ModEvalValue, CurScopedMod.ModifierOp, CurScopedMod.EvaluationChannelSettings.GetEvaluationChannel(), &CurScopedMod.SourceTags, &CurScopedMod.TargetTags, false, ModifierHandle)
56   Иначе
58     Вызывает ABILITY_LOG(Warning, TEXT("Attempted to apply a scoped modifier from %s's %s magnitude calculation that could not be properly calculated. Some attributes necessary for the calculation were missing."), *InOwningSpec.Def->GetName(), *CurScopedMod.CapturedAttribute.ToSimpleString())
```

<a id="sym-614933"></a>

## FGameplayEffectCustomExecutionParameters::FGameplayEffectCustomExecutionParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 63 · function

```
FGameplayEffectCustomExecutionParameters::FGameplayEffectCustomExecutionParameters(FGameplayEffectSpec & InOwningSpec,const TArray<FGameplayEffectExecutionScopedModifierInfo> & InScopedMods,UAbilitySystemComponent * InTargetAbilityComponent,const FGameplayTagContainer & InPassedInTags,const FPredictionKey & InPredictionKey,const TArray<FActiveGameplayEffectHandle> & InIgnoreHandles)
```

AST · строки 63–67

```
64 Инициализирует — : FGameplayEffectCustomExecutionParameters(InOwningSpec, InScopedMods, InTargetAbilityComponent, InPassedInTags, InPredictionKey)
66 Записывает в IgnoreHandles значение InIgnoreHandles
```

<a id="sym-614934"></a>

## FGameplayEffectCustomExecutionParameters::GetOwningSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 69 · function

```
const FGameplayEffectSpec & FGameplayEffectCustomExecutionParameters::GetOwningSpec() const
```

Границы Ctags · строки 69–73

```
71 Вызывает check(OwningSpec)
72 Возвращает *OwningSpec
```

<a id="sym-614935"></a>

## FGameplayEffectCustomExecutionParameters::GetOwningSpecForPreExecuteMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 75 · function

```
FGameplayEffectSpec * FGameplayEffectCustomExecutionParameters::GetOwningSpecForPreExecuteMod() const
```

AST · строки 75–79

```
77 Вызывает check(OwningSpec)
78 Возвращает OwningSpec
```

<a id="sym-614936"></a>

## FGameplayEffectCustomExecutionParameters::GetTargetAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 81 · function

```
UAbilitySystemComponent * FGameplayEffectCustomExecutionParameters::GetTargetAbilitySystemComponent() const
```

Возвращает результат TargetAbilitySystemComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает TargetAbilitySystemComponent.Get()
```

<a id="sym-614937"></a>

## FGameplayEffectCustomExecutionParameters::GetSourceAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 86 · function

```
UAbilitySystemComponent * FGameplayEffectCustomExecutionParameters::GetSourceAbilitySystemComponent() const
```

AST · строки 86–90

```
88 Вызывает check(OwningSpec)
89 Возвращает OwningSpec->GetContext().GetInstigatorAbilitySystemComponent()
```

<a id="sym-614938"></a>

## FGameplayEffectCustomExecutionParameters::GetPassedInTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 92 · function

```
const FGameplayTagContainer & FGameplayEffectCustomExecutionParameters::GetPassedInTags() const
```

Границы Ctags · строки 92–95

```
94 Возвращает PassedInTags
```

<a id="sym-614939"></a>

## FGameplayEffectCustomExecutionParameters::GetIgnoreHandles

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 97 · function

```
TArray<FActiveGameplayEffectHandle> FGameplayEffectCustomExecutionParameters::GetIgnoreHandles() const
```

AST · строки 97–100

```
99 Возвращает IgnoreHandles
```

<a id="sym-614940"></a>

## FGameplayEffectCustomExecutionParameters::GetPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 102 · function

```
FPredictionKey FGameplayEffectCustomExecutionParameters::GetPredictionKey() const
```

AST · строки 102–105

```
104 Возвращает PredictionKey
```

<a id="sym-614941"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 107 · function

```
bool FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeMagnitude(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef,const FAggregatorEvaluateParameters & InEvalParams,OUT float & OutMagnitude) const
```

AST · строки 107–127

```
109 Вызывает check(OwningSpec)
111 Объявляет — const FAggregator* CalcAgg = ScopedModifierAggregators.Find(InCaptureDef);
112 Если (CalcAgg)
114   Записывает в OutMagnitude значение CalcAgg->Evaluate(InEvalParams)
115   Возвращает true
117 Иначе
119   Объявляет — const FGameplayEffectAttributeCaptureSpec* CaptureSpec = OwningSpec->CapturedRelevantAttributes.FindCaptureSpecByDefinition(InCaptureDef, true);
120   Если (CaptureSpec)
122     Возвращает CaptureSpec->AttemptCalculateAttributeMagnitude(InEvalParams, OutMagnitude)
126 Возвращает false
```

<a id="sym-614942"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeMagnitudeWithBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 129 · function

```
bool FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeMagnitudeWithBase(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef,const FAggregatorEvaluateParameters & InEvalParams,float InBaseValue,OUT float & OutMagnitude) const
```

AST · строки 129–149

```
131 Вызывает check(OwningSpec)
133 Объявляет — const FAggregator* CalcAgg = ScopedModifierAggregators.Find(InCaptureDef);
134 Если (CalcAgg)
136   Записывает в OutMagnitude значение CalcAgg->EvaluateWithBase(InBaseValue, InEvalParams)
137   Возвращает true
139 Иначе
141   Объявляет — const FGameplayEffectAttributeCaptureSpec* CaptureSpec = OwningSpec->CapturedRelevantAttributes.FindCaptureSpecByDefinition(InCaptureDef, true);
142   Если (CaptureSpec)
144     Возвращает CaptureSpec->AttemptCalculateAttributeMagnitudeWithBase(InEvalParams, InBaseValue, OutMagnitude)
148 Возвращает false
```

<a id="sym-614943"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 151 · function

```
bool FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeBaseValue(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef,OUT float & OutBaseValue) const
```

AST · строки 151–171

```
153 Вызывает check(OwningSpec)
155 Объявляет — const FAggregator* CalcAgg = ScopedModifierAggregators.Find(InCaptureDef);
156 Если (CalcAgg)
158   Записывает в OutBaseValue значение CalcAgg->GetBaseValue()
159   Возвращает true
161 Иначе
163   Объявляет — const FGameplayEffectAttributeCaptureSpec* CaptureSpec = OwningSpec->CapturedRelevantAttributes.FindCaptureSpecByDefinition(InCaptureDef, true);
164   Если (CaptureSpec)
166     Возвращает CaptureSpec->AttemptCalculateAttributeBaseValue(OutBaseValue)
170 Возвращает false
```

<a id="sym-614944"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeBonusMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 173 · function

```
bool FGameplayEffectCustomExecutionParameters::AttemptCalculateCapturedAttributeBonusMagnitude(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef,const FAggregatorEvaluateParameters & InEvalParams,OUT float & OutBonusMagnitude) const
```

AST · строки 173–193

```
175 Вызывает check(OwningSpec)
177 Объявляет — const FAggregator* CalcAgg = ScopedModifierAggregators.Find(InCaptureDef);
178 Если (CalcAgg)
180   Записывает в OutBonusMagnitude значение CalcAgg->EvaluateBonus(InEvalParams)
181   Возвращает true
183 Иначе
185   Объявляет — const FGameplayEffectAttributeCaptureSpec* CaptureSpec = OwningSpec->CapturedRelevantAttributes.FindCaptureSpecByDefinition(InCaptureDef, true);
186   Если (CaptureSpec)
188     Возвращает CaptureSpec->AttemptCalculateAttributeBonusMagnitude(InEvalParams, OutBonusMagnitude)
192 Возвращает false
```

<a id="sym-614945"></a>

## FGameplayEffectCustomExecutionParameters::AttemptGetCapturedAttributeAggregatorSnapshot

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 195 · function

```
bool FGameplayEffectCustomExecutionParameters::AttemptGetCapturedAttributeAggregatorSnapshot(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef,OUT FAggregator & OutSnapshottedAggregator) const
```

AST · строки 195–215

```
197 Вызывает check(OwningSpec)
199 Объявляет — const FAggregator* CalcAgg = ScopedModifierAggregators.Find(InCaptureDef);
200 Если (CalcAgg)
202   Вызывает OutSnapshottedAggregator.TakeSnapshotOf(*CalcAgg)
203   Возвращает true
205 Иначе
207   Объявляет — const FGameplayEffectAttributeCaptureSpec* CaptureSpec = OwningSpec->CapturedRelevantAttributes.FindCaptureSpecByDefinition(InCaptureDef, true);
208   Если (CaptureSpec)
210     Возвращает CaptureSpec->AttemptGetAttributeAggregatorSnapshot(OutSnapshottedAggregator)
214 Возвращает false
```

<a id="sym-614946"></a>

## FGameplayEffectCustomExecutionParameters::AttemptGatherAttributeMods

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 217 · function

```
bool FGameplayEffectCustomExecutionParameters::AttemptGatherAttributeMods(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef,const FAggregatorEvaluateParameters & InEvalParams,OUT TMap<EGameplayModEvaluationChannel,const TArray<FAggregatorMod> * > & OutModMap) const
```

AST · строки 217–236

```
219 Вызывает check(OwningSpec)
221 Объявляет — const FAggregator* CalcAgg = ScopedModifierAggregators.Find(InCaptureDef);
222 Если (CalcAgg)
224   Вызывает CalcAgg->GetAllAggregatorMods(OutModMap)
226 Иначе
228   Объявляет — const FGameplayEffectAttributeCaptureSpec* CaptureSpec = OwningSpec->CapturedRelevantAttributes.FindCaptureSpecByDefinition(InCaptureDef, true);
229   Если (CaptureSpec)
231     Возвращает CaptureSpec->AttemptGatherAttributeMods(InEvalParams, OutModMap)
235 Возвращает false
```

<a id="sym-614947"></a>

## FGameplayEffectCustomExecutionParameters::ForEachQualifiedAttributeMod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 238 · function

```
bool FGameplayEffectCustomExecutionParameters::ForEachQualifiedAttributeMod(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef,const FAggregatorEvaluateParameters & InEvalParams,TFunction<void (EGameplayModEvaluationChannel,EGameplayModOp::Type,const FAggregatorMod &)> Func) const
```

AST · строки 238–262

```
240 Объявляет — TMap<EGameplayModEvaluationChannel, const TArray<FAggregatorMod>*> ModMap;
241 Если (AttemptGatherAttributeMods(InCaptureDef, InEvalParams, ModMap))
243   Перебор — for (auto It : ModMap)
245     Объявляет — const TArray<FAggregatorMod>* ModList = It.Value;
246     Цикл — for (int32 ModOpIdx = 0; ModOpIdx < EGameplayModOp::Max; ++ModOpIdx)
248       Объявляет — const TArray<FAggregatorMod>& CurModArray = ModList[ModOpIdx];
249       Перебор — for (const FAggregatorMod& AggMod : CurModArray)
251         Если (AggMod.Qualifies())
253           Вызывает Func(It.Key, (EGameplayModOp::Type)ModOpIdx, AggMod)
258   Возвращает true
261 Возвращает false
```

<a id="sym-614948"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 264 · function

```
bool FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorMagnitude(const FGameplayTag & InAggregatorIdentifier,const FAggregatorEvaluateParameters & InEvalParams,OUT float & OutMagnitude) const
```

AST · строки 264–274

```
266 Объявляет — const FAggregator* CalcAgg = ScopedTransientAggregators.Find(InAggregatorIdentifier);
267 Если (CalcAgg)
269   Записывает в OutMagnitude значение CalcAgg->Evaluate(InEvalParams)
270   Возвращает true
273 Возвращает false
```

<a id="sym-614949"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorMagnitudeWithBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 276 · function

```
bool FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorMagnitudeWithBase(const FGameplayTag & InAggregatorIdentifier,const FAggregatorEvaluateParameters & InEvalParams,float InBaseValue,OUT float & OutMagnitude) const
```

AST · строки 276–286

```
278 Объявляет — const FAggregator* CalcAgg = ScopedTransientAggregators.Find(InAggregatorIdentifier);
279 Если (CalcAgg)
281   Записывает в OutMagnitude значение CalcAgg->EvaluateWithBase(InBaseValue, InEvalParams)
282   Возвращает true
285 Возвращает false
```

<a id="sym-614950"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 288 · function

```
bool FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorBaseValue(const FGameplayTag & InAggregatorIdentifier,OUT float & OutBaseValue) const
```

AST · строки 288–298

```
290 Объявляет — const FAggregator* CalcAgg = ScopedTransientAggregators.Find(InAggregatorIdentifier);
291 Если (CalcAgg)
293   Записывает в OutBaseValue значение CalcAgg->GetBaseValue()
294   Возвращает true
297 Возвращает false
```

<a id="sym-614951"></a>

## FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorBonusMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 300 · function

```
bool FGameplayEffectCustomExecutionParameters::AttemptCalculateTransientAggregatorBonusMagnitude(const FGameplayTag & InAggregatorIdentifier,const FAggregatorEvaluateParameters & InEvalParams,OUT float & OutBonusMagnitude) const
```

AST · строки 300–310

```
302 Объявляет — const FAggregator* CalcAgg = ScopedTransientAggregators.Find(InAggregatorIdentifier);
303 Если (CalcAgg)
305   Записывает в OutBonusMagnitude значение CalcAgg->EvaluateBonus(InEvalParams)
306   Возвращает true
309 Возвращает false
```

<a id="sym-614952"></a>

## FGameplayEffectCustomExecutionParameters::AttemptGetCapturedAttributeAggregatorSnapshot

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 312 · function

```
bool FGameplayEffectCustomExecutionParameters::AttemptGetCapturedAttributeAggregatorSnapshot(const FGameplayTag & InAggregatorIdentifier,OUT FAggregator & OutSnapshottedAggregator) const
```

AST · строки 312–322

```
314 Объявляет — const FAggregator* CalcAgg = ScopedTransientAggregators.Find(InAggregatorIdentifier);
315 Если (CalcAgg)
317   Вызывает OutSnapshottedAggregator.TakeSnapshotOf(*CalcAgg)
318   Возвращает true
321 Возвращает false
```

<a id="sym-614953"></a>

## FGameplayEffectCustomExecutionOutput::FGameplayEffectCustomExecutionOutput

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 324 · function

```
FGameplayEffectCustomExecutionOutput::FGameplayEffectCustomExecutionOutput()
```

AST · строки 324–329

```
325 Инициализирует — : bTriggerConditionalGameplayEffects(false) , bHandledStackCountManually(false) , bHandledGameplayCuesManually(false)
328 Пустое тело функции.
```

<a id="sym-614954"></a>

## FGameplayEffectCustomExecutionOutput::MarkStackCountHandledManually

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 331 · function

```
void FGameplayEffectCustomExecutionOutput::MarkStackCountHandledManually()
```

Выполняет присваивание bHandledStackCountManually из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–334

```
333 Записывает в bHandledStackCountManually значение true
```

<a id="sym-614955"></a>

## FGameplayEffectCustomExecutionOutput::IsStackCountHandledManually

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 336 · function

```
bool FGameplayEffectCustomExecutionOutput::IsStackCountHandledManually() const
```

AST · строки 336–339

```
338 Возвращает bHandledStackCountManually
```

<a id="sym-614956"></a>

## FGameplayEffectCustomExecutionOutput::AreGameplayCuesHandledManually

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 341 · function

```
bool FGameplayEffectCustomExecutionOutput::AreGameplayCuesHandledManually() const
```

AST · строки 341–344

```
343 Возвращает bHandledGameplayCuesManually
```

<a id="sym-614957"></a>

## FGameplayEffectCustomExecutionOutput::MarkConditionalGameplayEffectsToTrigger

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 346 · function

```
void FGameplayEffectCustomExecutionOutput::MarkConditionalGameplayEffectsToTrigger()
```

Выполняет присваивание bTriggerConditionalGameplayEffects из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–349

```
348 Записывает в bTriggerConditionalGameplayEffects значение true
```

<a id="sym-614958"></a>

## FGameplayEffectCustomExecutionOutput::MarkGameplayCuesHandledManually

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 351 · function

```
void FGameplayEffectCustomExecutionOutput::MarkGameplayCuesHandledManually()
```

Выполняет присваивание bHandledGameplayCuesManually из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 351–354

```
353 Записывает в bHandledGameplayCuesManually значение true
```

<a id="sym-614959"></a>

## FGameplayEffectCustomExecutionOutput::ShouldTriggerConditionalGameplayEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 356 · function

```
bool FGameplayEffectCustomExecutionOutput::ShouldTriggerConditionalGameplayEffects() const
```

AST · строки 356–359

```
358 Возвращает bTriggerConditionalGameplayEffects
```

<a id="sym-614960"></a>

## FGameplayEffectCustomExecutionOutput::AddOutputModifier

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 361 · function

```
void FGameplayEffectCustomExecutionOutput::AddOutputModifier(const FGameplayModifierEvaluatedData & InOutputMod)
```

Передаёт управление OutputModifiers.Add с аргументами InOutputMod. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает OutputModifiers.Add(InOutputMod)
```

<a id="sym-614961"></a>

## FGameplayEffectCustomExecutionOutput::GetOutputModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 366 · function

```
const TArray<FGameplayModifierEvaluatedData> & FGameplayEffectCustomExecutionOutput::GetOutputModifiers() const
```

Границы Ctags · строки 366–369

```
368 Возвращает OutputModifiers
```

<a id="sym-614962"></a>

## FGameplayEffectCustomExecutionOutput::GetOutputModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 371 · function

```
void FGameplayEffectCustomExecutionOutput::GetOutputModifiers(OUT TArray<FGameplayModifierEvaluatedData> & OutOutputModifiers) const
```

Передаёт управление OutOutputModifiers.Append с аргументами OutputModifiers. Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает OutOutputModifiers.Append(OutputModifiers)
```

<a id="sym-614963"></a>

## UGameplayEffectExecutionCalculation::UGameplayEffectExecutionCalculation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 376 · function

```
UGameplayEffectExecutionCalculation::UGameplayEffectExecutionCalculation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 376–380

```
377 Инициализирует — : Super(ObjectInitializer)
379 Записывает в bRequiresPassedInTags значение false
```

<a id="sym-614964"></a>

## UGameplayEffectExecutionCalculation::GetValidScopedModifierAttributeCaptureDefinitions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 383 · function

```
void UGameplayEffectExecutionCalculation::GetValidScopedModifierAttributeCaptureDefinitions(OUT TArray<FGameplayEffectAttributeCaptureDefinition> & OutScopableModifiers) const
```

AST · строки 383–395

```
385 Вызывает OutScopableModifiers.Empty()
387 Объявляет — const TArray<FGameplayEffectAttributeCaptureDefinition>& DefaultCaptureDefs = GetAttributeCaptureDefinitions();
388 Перебор — for (const FGameplayEffectAttributeCaptureDefinition& CurDef : DefaultCaptureDefs)
390   Если (!InvalidScopedModifierAttributes.Contains(CurDef))
392     Вызывает OutScopableModifiers.Add(CurDef)
```

<a id="sym-614965"></a>

## UGameplayEffectExecutionCalculation::GetValidTransientAggregatorIdentifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 397 · function

```
const FGameplayTagContainer & UGameplayEffectExecutionCalculation::GetValidTransientAggregatorIdentifiers() const
```

Границы Ctags · строки 397–400

```
399 Возвращает ValidTransientAggregatorIdentifiers
```

<a id="sym-614966"></a>

## UGameplayEffectExecutionCalculation::DoesRequirePassedInTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 402 · function

```
bool UGameplayEffectExecutionCalculation::DoesRequirePassedInTags() const
```

AST · строки 402–405

```
404 Возвращает bRequiresPassedInTags
```

<a id="sym-614967"></a>

## UGameplayEffectExecutionCalculation::Execute_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectExecutionCalculation.cpp, строка 408 · function

```
void UGameplayEffectExecutionCalculation::Execute_Implementation(const FGameplayEffectCustomExecutionParameters & ExecutionParams,OUT FGameplayEffectCustomExecutionOutput & OutExecutionOutput) const
```

AST · строки 408–410

```
409 Пустое тело функции.
```

<a id="sym-614968"></a>

## FGameplayModEvaluationChannelSettings::FGameplayModEvaluationChannelSettings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 59 · function

```
FGameplayModEvaluationChannelSettings::FGameplayModEvaluationChannelSettings()
```

AST · строки 59–91

```
61 Объявляет — static const UEnum* EvalChannelEnum = nullptr;
62 Объявляет — static EGameplayModEvaluationChannel DefaultChannel = EGameplayModEvaluationChannel::Channel0;
67 Если (!EvalChannelEnum)
69   Записывает в EvalChannelEnum значение StaticEnum<EGameplayModEvaluationChannel>()
70   Если (ensure(EvalChannelEnum) && ensure(GConfig))
72     Объявляет — const FString INISection(TEXT("/Script/GameplayAbilities.AbilitySystemGlobals"));
73     Объявляет — const FString INIKey(TEXT("DefaultGameplayModEvaluationChannel"));
75     Объявляет — FString DefaultEnumString;
76     Если (GConfig->GetString(*INISection, *INIKey, DefaultEnumString, GGameIni))
78       Если (!DefaultEnumString.IsEmpty())
80         Объявляет — const int32 EnumVal = EvalChannelEnum->GetValueByName(FName(*DefaultEnumString));
81         Если (EnumVal != INDEX_NONE)
83           Записывает в DefaultChannel значение static_cast<EGameplayModEvaluationChannel>(EnumVal)
90 Записывает в Channel значение DefaultChannel
```

<a id="sym-614969"></a>

## FGameplayModEvaluationChannelSettings::GetEvaluationChannel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 93 · function

```
EGameplayModEvaluationChannel FGameplayModEvaluationChannelSettings::GetEvaluationChannel() const
```

AST · строки 93–101

```
95 Если (ensure(UAbilitySystemGlobals::Get().IsGameplayModEvaluationChannelValid(Channel)))
97   Возвращает Channel
100 Возвращает EGameplayModEvaluationChannel::Channel0
```

<a id="sym-614970"></a>

## FGameplayModEvaluationChannelSettings::SetEvaluationChannel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 103 · function

```
void FGameplayModEvaluationChannelSettings::SetEvaluationChannel(EGameplayModEvaluationChannel NewChannel)
```

AST · строки 103–109

```
105 Если (ensure(UAbilitySystemGlobals::Get().IsGameplayModEvaluationChannelValid(NewChannel)))
107   Записывает в Channel значение NewChannel
```

<a id="sym-614971"></a>

## FGameplayModEvaluationChannelSettings::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 111 · function

```
bool FGameplayModEvaluationChannelSettings::operator ==(const FGameplayModEvaluationChannelSettings & Other) const
```

AST · строки 111–114

```
113 Возвращает GetEvaluationChannel() == Other.GetEvaluationChannel()
```

<a id="sym-614972"></a>

## FGameplayModEvaluationChannelSettings::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 116 · function

```
bool FGameplayModEvaluationChannelSettings::operator !=(const FGameplayModEvaluationChannelSettings & Other) const
```

AST · строки 116–119

```
118 Возвращает !(*this == Other)
```

<a id="sym-614973"></a>

## GameplayEffectUtilities::GetModifierBiasByModifierOp

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 121 · function

```
float GameplayEffectUtilities::GetModifierBiasByModifierOp(EGameplayModOp::Type ModOp)
```

AST · строки 121–127

```
123 Объявляет — static const float ModifierOpBiases[EGameplayModOp::Max] = {0.f, 1.f, 1.f, 0.f, 0.f, 0.f};
124 Вызывает check(ModOp >= 0 && ModOp < EGameplayModOp::Max)
126 Возвращает ModifierOpBiases[ModOp]
```

<a id="sym-614974"></a>

## GameplayEffectUtilities::ComputeStackedModifierMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 129 · function

```
float GameplayEffectUtilities::ComputeStackedModifierMagnitude(float BaseComputedMagnitude,int32 StackCount,EGameplayModOp::Type ModOp)
```

AST · строки 129–154

```
131 Объявляет — const float OperationBias = GameplayEffectUtilities::GetModifierBiasByModifierOp(ModOp);
133 Записывает в StackCount значение FMath::Clamp<int32>(StackCount, 0, StackCount)
135 Объявляет — float StackMag = BaseComputedMagnitude;
139 Если (ModOp != EGameplayModOp::Override)
141   Обновляет StackMag операцией -= с OperationBias
142   Если (ModOp == EGameplayModOp::MultiplyCompound)
144     Записывает в StackMag значение FMath::Pow(StackMag, StackCount)
146   Иначе
148     Обновляет StackMag операцией *= с StackCount
150   Обновляет StackMag операцией += с OperationBias
153 Возвращает StackMag
```

<a id="sym-614975"></a>

## FGameplayEffectAttributeCaptureDefinition::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 156 · function

```
bool FGameplayEffectAttributeCaptureDefinition::operator ==(const FGameplayEffectAttributeCaptureDefinition & Other) const
```

AST · строки 156–159

```
158 Возвращает ((AttributeToCapture == Other.AttributeToCapture) && (AttributeSource == Other.AttributeSource) && (bSnapshot == Other.bSnapshot))
```

<a id="sym-614976"></a>

## FGameplayEffectAttributeCaptureDefinition::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 161 · function

```
bool FGameplayEffectAttributeCaptureDefinition::operator !=(const FGameplayEffectAttributeCaptureDefinition & Other) const
```

AST · строки 161–164

```
163 Возвращает ((AttributeToCapture != Other.AttributeToCapture) || (AttributeSource != Other.AttributeSource) || (bSnapshot != Other.bSnapshot))
```

<a id="sym-614977"></a>

## FGameplayEffectAttributeCaptureDefinition::ToSimpleString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 166 · function

```
FString FGameplayEffectAttributeCaptureDefinition::ToSimpleString() const
```

AST · строки 166–169

```
168 Возвращает FString::Printf(TEXT("Attribute: %s, Capture: %s, Snapshot: %d"), *AttributeToCapture.GetName(), AttributeSource == EGameplayEffectAttributeCaptureSource::Source ? TEXT("Source") : TEXT("Target"), bSnapshot)
```

<a id="sym-614978"></a>

## FGameplayEffectContext::CanActorReferenceBeReplicated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 177 · function

```
bool FGameplayEffectContext::CanActorReferenceBeReplicated(const AActor * Actor)
```

AST · строки 177–198

```
180 Если (!Actor || Actor->IsFullNameStableForNetworking())
182   Возвращает true
186 Объявляет — const bool bIsSupportedForNetWorking = Actor->IsSupportedForNetworking();
187 Объявляет — const bool bCanDynamicReferenceBeReplicated = bIsSupportedForNetWorking && Actor->GetIsReplicated();
189 Ветка препроцессора — #if !UE_BUILD_SHIPPING
191   Если (UE::Private::bWarnIfTryingToReplicateNotSupportedActorReference && (!bCanDynamicReferenceBeReplicated && bIsSupportedForNetWorking))
193     Вызывает ABILITY_LOG(Warning, TEXT("Attempted to replicate a reference to dynamically spawned object that is set to not replicate %s."), *(Actor->GetName()))
197 Возвращает bCanDynamicReferenceBeReplicated
```

<a id="sym-614979"></a>

## FGameplayEffectContext::AddInstigator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 200 · function

```
void FGameplayEffectContext::AddInstigator(class AActor * InInstigator,class AActor * InEffectCauser)
```

AST · строки 200–211

```
202 Записывает в Instigator значение InInstigator
203 Записывает в bReplicateInstigator значение CanActorReferenceBeReplicated(InInstigator)
205 Вызывает SetEffectCauser(InEffectCauser)
207 Записывает в InstigatorAbilitySystemComponent значение NULL
210 Записывает в InstigatorAbilitySystemComponent значение UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(Instigator.Get())
```

<a id="sym-614980"></a>

## FGameplayEffectContext::SetAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 213 · function

```
void FGameplayEffectContext::SetAbility(const UGameplayAbility * InGameplayAbility)
```

AST · строки 213–221

```
215 Если (InGameplayAbility)
217   Записывает в AbilityInstanceNotReplicated значение MakeWeakObjectPtr(const_cast<UGameplayAbility*>(InGameplayAbility))
218   Записывает в AbilityCDO значение InGameplayAbility->GetClass()->GetDefaultObject<UGameplayAbility>()
219   Записывает в AbilityLevel значение InGameplayAbility->GetAbilityLevel()
```

<a id="sym-614981"></a>

## FGameplayEffectContext::GetAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 223 · function

```
const UGameplayAbility * FGameplayEffectContext::GetAbility() const
```

Возвращает результат AbilityCDO.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает AbilityCDO.Get()
```

<a id="sym-614982"></a>

## FGameplayEffectContext::GetAbilityInstance_NotReplicated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 228 · function

```
const UGameplayAbility * FGameplayEffectContext::GetAbilityInstance_NotReplicated() const
```

Возвращает результат AbilityInstanceNotReplicated.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает AbilityInstanceNotReplicated.Get()
```

<a id="sym-614983"></a>

## FGameplayEffectContext::AddActors

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 234 · function

```
void FGameplayEffectContext::AddActors(const TArray<TWeakObjectPtr<AActor>> & InActors,bool bReset)
```

AST · строки 234–242

```
236 Если (bReset && Actors.Num())
238   Вызывает Actors.Reset()
241 Вызывает Actors.Append(InActors)
```

<a id="sym-614984"></a>

## FGameplayEffectContext::AddHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 244 · function

```
void FGameplayEffectContext::AddHitResult(const FHitResult & InHitResult,bool bReset)
```

AST · строки 244–258

```
246 Если (bReset && HitResult.IsValid())
248   Вызывает HitResult.Reset()
249   Записывает в bHasWorldOrigin значение false
252 Вызывает check(!HitResult.IsValid())
253 Записывает в HitResult значение TSharedPtr<FHitResult>(new FHitResult(InHitResult))
254 Если (bHasWorldOrigin == false)
256   Вызывает AddOrigin(InHitResult.TraceStart)
```

<a id="sym-614985"></a>

## FGameplayEffectContext::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 260 · function

```
bool FGameplayEffectContext::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 260–349

```
266 Объявляет — uint8 RepBits = 0;
267 Если (Ar.IsSaving())
269   Если (bReplicateInstigator && Instigator.IsValid())
271     Обновляет RepBits операцией |= с 1 << 0
273   Если (bReplicateEffectCauser && EffectCauser.IsValid() )
275     Обновляет RepBits операцией |= с 1 << 1
277   Если (AbilityCDO.IsValid())
279     Обновляет RepBits операцией |= с 1 << 2
281   Если (bReplicateSourceObject && SourceObject.IsValid())
283     Обновляет RepBits операцией |= с 1 << 3
285   Если (Actors.Num() > 0)
287     Обновляет RepBits операцией |= с 1 << 4
289   Если (HitResult.IsValid())
291     Обновляет RepBits операцией |= с 1 << 5
293   Если (bHasWorldOrigin)
295     Обновляет RepBits операцией |= с 1 << 6
299 Вызывает Ar.SerializeBits(&RepBits, 7)
301 Если (RepBits & (1 << 0))
303   Операция — Ar << Instigator
305 Если (RepBits & (1 << 1))
307   Операция — Ar << EffectCauser
309 Если (RepBits & (1 << 2))
311   Операция — Ar << AbilityCDO
313 Если (RepBits & (1 << 3))
315   Операция — Ar << SourceObject
317 Если (RepBits & (1 << 4))
319   Вызывает SafeNetSerializeTArray_Default<31>(Ar, Actors)
321 Если (RepBits & (1 << 5))
323   Если (Ar.IsLoading())
325     Если (!HitResult.IsValid())
327       Записывает в HitResult значение TSharedPtr<FHitResult>(new FHitResult())
330   Вызывает HitResult->NetSerialize(Ar, Map, bOutSuccess)
332 Если (RepBits & (1 << 6))
334   Операция — Ar << WorldOrigin
335   Записывает в bHasWorldOrigin значение true
337 Иначе
339   Записывает в bHasWorldOrigin значение false
342 Если (Ar.IsLoading())
344   Вызывает AddInstigator(Instigator.Get(), EffectCauser.Get())
347 Записывает в bOutSuccess значение true
348 Возвращает true
```

<a id="sym-614986"></a>

## FGameplayEffectContext::ToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 351 · function

```
FString FGameplayEffectContext::ToString() const
```

AST · строки 351–355

```
353 Объявляет — const AActor* InstigatorPtr = Instigator.Get();
354 Возвращает (InstigatorPtr ? InstigatorPtr->GetName() : FString(TEXT("NONE")))
```

<a id="sym-614987"></a>

## FGameplayEffectContext::IsLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 357 · function

```
bool FGameplayEffectContext::IsLocallyControlled() const
```

AST · строки 357–369

```
359 Объявляет — APawn* Pawn = Cast<APawn>(Instigator.Get());
360 Если (!Pawn)
362   Записывает в Pawn значение Cast<APawn>(EffectCauser.Get())
364 Если (Pawn)
366   Возвращает Pawn->IsLocallyControlled()
368 Возвращает false
```

<a id="sym-614988"></a>

## FGameplayEffectContext::IsLocallyControlledPlayer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 371 · function

```
bool FGameplayEffectContext::IsLocallyControlledPlayer() const
```

AST · строки 371–383

```
373 Объявляет — APawn* Pawn = Cast<APawn>(Instigator.Get());
374 Если (!Pawn)
376   Записывает в Pawn значение Cast<APawn>(EffectCauser.Get())
378 Если (Pawn && Pawn->GetController())
380   Возвращает Pawn->GetController()->IsLocalPlayerController()
382 Возвращает false
```

<a id="sym-614989"></a>

## FGameplayEffectContext::AddOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 385 · function

```
void FGameplayEffectContext::AddOrigin(FVector InOrigin)
```

AST · строки 385–389

```
387 Записывает в bHasWorldOrigin значение true
388 Записывает в WorldOrigin значение InOrigin
```

<a id="sym-614990"></a>

## FGameplayEffectContext::GetOwnedGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 391 · function

```
void FGameplayEffectContext::GetOwnedGameplayTags(OUT FGameplayTagContainer & ActorTagContainer,OUT FGameplayTagContainer & SpecTagContainer) const
```

AST · строки 391–402

```
393 Объявляет — IGameplayTagAssetInterface* TagInterface = Cast<IGameplayTagAssetInterface>(Instigator.Get());
394 Если (TagInterface)
396   Вызывает TagInterface->GetOwnedGameplayTags(ActorTagContainer)
398 Иначе
398   Если (UAbilitySystemComponent* ASC = InstigatorAbilitySystemComponent.Get())
400     Вызывает ASC->GetOwnedGameplayTags(ActorTagContainer)
```

<a id="sym-614991"></a>

## FGameplayEffectContextDeleter::operator ()

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 406 · function

```
void FGameplayEffectContextDeleter::operator ()(FGameplayEffectContext * Object) const
```

AST · строки 406–413

```
408 Вызывает check(Object)
409 Объявляет — UScriptStruct* ScriptStruct = Object->GetScriptStruct();
410 Вызывает check(ScriptStruct)
411 Вызывает ScriptStruct->DestroyStruct(Object)
412 Вызывает FMemory::Free(Object)
```

<a id="sym-614992"></a>

## FGameplayEffectContextHandle::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 416 · function

```
bool FGameplayEffectContextHandle::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 416–471

```
418 Объявляет — bool ValidData = Data.IsValid();
419 Вызывает Ar.SerializeBits(&ValidData,1)
421 Если (ValidData)
423   Объявляет — TCheckedObjPtr<UScriptStruct> ScriptStruct = Data.IsValid() ? Data->GetScriptStruct() : nullptr;
425   Вызывает UAbilitySystemGlobals::Get().EffectContextStructCache.NetSerialize(Ar, ScriptStruct.Get())
427   Если (ScriptStruct.IsValid())
429     Если (Ar.IsLoading())
432       Если (!Data.IsValid() || (Data->GetScriptStruct() != ScriptStruct.Get()))
434         Объявляет — FGameplayEffectContext* NewData = (FGameplayEffectContext*)FMemory::Malloc(ScriptStruct->GetStructureSize());
435         Вызывает ScriptStruct->InitializeStruct(NewData)
437         Записывает в Data значение TSharedPtr<FGameplayEffectContext>(NewData, FGameplayEffectContextDeleter())
441     Вызывает check(Data.IsValid())
442     Если (ScriptStruct->StructFlags & STRUCT_NetSerializeNative)
444       Вызывает ScriptStruct->GetCppStructOps()->NetSerialize(Ar, Map, bOutSuccess, Data.Get())
446     Иначе
452       Вызывает ABILITY_LOG(Fatal, TEXT("FGameplayEffectContextHandle::NetSerialize called on data struct %s without a native NetSerialize"), *ScriptStruct->GetName())
455   Иначе
455     Если (ScriptStruct.IsError())
457       Вызывает ABILITY_LOG(Error, TEXT("FGameplayEffectContextHandle::NetSerialize: Bad ScriptStruct serialized, can't recover."))
458       Вызывает Ar.SetError()
459       Вызывает Data.Reset()
460       Записывает в bOutSuccess значение false
461       Возвращает false
464 Иначе
466   Вызывает Data.Reset()
469 Записывает в bOutSuccess значение true
470 Возвращает true
```

<a id="sym-614993"></a>

## EGameplayModOpToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 480 · function

```
FString EGameplayModOpToString(int32 Type)
```

AST · строки 480–484

```
482 Объявляет — static UEnum *e = StaticEnum<EGameplayModOp::Type>();
483 Возвращает e->GetNameStringByValue(Type)
```

<a id="sym-614994"></a>

## EGameplayModToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 486 · function

```
FString EGameplayModToString(int32 Type)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–490

```
489 Возвращает FString()
```

<a id="sym-614995"></a>

## EGameplayModEffectToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 492 · function

```
FString EGameplayModEffectToString(int32 Type)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–496

```
495 Возвращает FString()
```

<a id="sym-614996"></a>

## EGameplayCueEventToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 498 · function

```
FString EGameplayCueEventToString(int32 Type)
```

AST · строки 498–502

```
500 Объявляет — static UEnum *e = StaticEnum<EGameplayCueEvent::Type>();
501 Возвращает e->GetNameStringByValue(Type)
```

<a id="sym-614997"></a>

## FNetGameplayTagCountContainerState::FGameplayTagCountStateItem::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 513 · function

```
bool FNetGameplayTagCountContainerState::FGameplayTagCountStateItem::operator ==(const FGameplayTagCountStateItem & Other) const
```

AST · строки 513–516

```
515 Возвращает Tag == Other.Tag && Count == Other.Count && ReplicationState == Other.ReplicationState
```

<a id="sym-614998"></a>

## FNetGameplayTagCountContainerState::IsStateEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 519 · function

```
bool FNetGameplayTagCountContainerState::IsStateEqual(INetDeltaBaseState * OtherState)
```

AST · строки 519–523

```
521 Объявляет — FNetGameplayTagCountContainerState* Other = static_cast<FNetGameplayTagCountContainerState*>(OtherState);
522 Возвращает (TagStates == Other->TagStates)
```

<a id="sym-614999"></a>

## FGameplayTagCountContainer::NetDeltaSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 528 · function

```
bool FGameplayTagCountContainer::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParams)
```

AST · строки 528–737

```
530 Объявляет — bool bPackCount = false;
533 Объявляет — bool bNetOwner = false;
534 Если (DeltaParams.Connection)
536   Объявляет — AActor* OwnerActor = nullptr;
537   Если (UActorComponent* ParentComponent = Cast<UActorComponent>(DeltaParams.Object))
539     Записывает в OwnerActor значение ParentComponent->GetOwner()
541   Иначе
543     Записывает в OwnerActor значение Cast<AActor>(DeltaParams.Object)
546   Записывает в bNetOwner значение OwnerActor && (OwnerActor->GetNetConnection() == DeltaParams.Connection)
549 Если (DeltaParams.Writer)
551   Объявляет — FBitWriter& Writer = *DeltaParams.Writer;
553   Объявляет — FNetGameplayTagCountContainerState* OldState = static_cast<FNetGameplayTagCountContainerState*>(DeltaParams.OldState);
554   Объявляет — FNetGameplayTagCountContainerState* NewState = new FNetGameplayTagCountContainerState();
557   Объявляет — TArray<int32> ChangeIdx;
559   Вызывает check(DeltaParams.NewState)
560   Записывает в *DeltaParams.NewState значение TSharedPtr<INetDeltaBaseState>(NewState)
561   Вызывает NewState->TagStates.Reserve(Items.Num())
562   Вызывает ChangeIdx.Reserve(Items.Num())
566   Объявляет — uint32 OldChangelistHistory = 0;
567   Объявляет — uint32 OldLastAckedHistory = 0;
569   Объявляет — TArray<FNetGameplayTagCountContainerState::FGameplayTagCountStateItem> Removals = OldState ? OldState->TagStates : TArray<FNetGameplayTagCountContainerState::FGameplayTagCountStateItem>{};
572   Перебор — for (const FGameplayTagCountItem& CountItem : Items)
575     Объявляет — FNetGameplayTagCountContainerState::FGameplayTagCountStateItem* OldItem = Removals.FindByPredicate( [&CountItem](FNetGameplayTagCountContainerState::FGameplayTagCountStateItem& Item) { return Item.Tag == CountItem.Tag; });
582     Вызывает UE_CLOGF(OldItem && OldItem->ReplicationState > CountItem.ReplicationState, LogAbilitySystem, Warning, "Existing tag: %ls with \"%ls\" replication state now serializing with state \"%ls\"", *CountItem.Tag.ToString(), *UEnum::GetDisplayValueAsText(OldItem->ReplicationState).ToString(), *UEnum::GetDisplayValueAsText(CountItem.ReplicationState).ToString())
586     Если (CountItem.ReplicationState == EGameplayTagReplicationState::None)
589       Переходит к следующей итерации — continue;
593     Если (CVarGESimOnlyTags.GetValueOnAnyThread() && CountItem.ReplicationState == EGameplayTagReplicationState::SimulatedTagOnly && bNetOwner)
595       Переходит к следующей итерации — continue;
599     Объявляет — FNetGameplayTagCountContainerState::FGameplayTagCountStateItem& NewItem = NewState->TagStates.AddDefaulted_GetRef();
600     Записывает в NewItem.Tag значение CountItem.Tag
601     Записывает в NewItem.ReplicationState значение CountItem.ReplicationState
603     Записывает в bPackCount значение CountItem.ReplicationState >= (bNetOwner ? EGameplayTagReplicationState::CountToOwner : EGameplayTagReplicationState::TagAndCountToAll)
604     Записывает в NewItem.Count значение bPackCount ? CountItem.Count : 1
606     Если (!OldItem)
609       Вызывает ChangeIdx.Add(NewState->TagStates.Num() - 1)
610       Переходит к следующей итерации — continue;
613     Если (bPackCount && OldItem->Count != NewItem.Count)
616       Вызывает ChangeIdx.Add(NewState->TagStates.Num() - 1)
619     Вызывает Removals.RemoveSingleSwap(*OldItem)
622   Цикл — for (int idx = 0; idx < Removals.Num(); idx++)
625     Если (CVarGESimOnlyTags.GetValueOnAnyThread() && Removals[idx].ReplicationState == EGameplayTagReplicationState::SimulatedTagOnly && bNetOwner)
627       Вызывает Removals.RemoveAtSwap(idx, EAllowShrinking::No)
628       Операция — --idx
631   Объявляет — uint32 NumRemovals = Removals.Num();
634   Если (ChangeIdx.Num() == 0 && NumRemovals == 0)
636     Возвращает false
639   Если (OldState)
641     Записывает в OldChangelistHistory значение DeltaParams.OldState->GetChangelistHistory()
642     Записывает в OldLastAckedHistory значение DeltaParams.OldState->GetLastAckedHistory()
645   Вызывает NewState->SetChangelistHistory(OldChangelistHistory)
646   Вызывает NewState->SetLastAckedHistory(OldLastAckedHistory)
649   Вызывает Writer.SerializeIntPacked(NumRemovals)
650   Объявляет — bool bTagSuccess = true;
651   Если (NumRemovals > 0)
653     Перебор — for (FNetGameplayTagCountContainerState::FGameplayTagCountStateItem& Item : Removals)
655       Вызывает Item.Tag.NetSerialize(Writer, DeltaParams.Map, bTagSuccess)
660   Объявляет — uint32 NumChanges = ChangeIdx.Num();
661   Вызывает Writer.SerializeIntPacked(NumChanges)
663   Объявляет — uint32 TagCount = 0;
664   Перебор — for (int32& Idx : ChangeIdx)
666     Объявляет — FNetGameplayTagCountContainerState::FGameplayTagCountStateItem& NewItem = NewState->TagStates[Idx];
668     Записывает в bPackCount значение NewItem.ReplicationState >= (bNetOwner ? EGameplayTagReplicationState::CountToOwner : EGameplayTagReplicationState::TagAndCountToAll)
669     Вызывает NewItem.Tag.NetSerialize(Writer, DeltaParams.Map, bTagSuccess)
670     Вызывает Writer.SerializeBits(&bPackCount, 1)
671     Если (bPackCount)
673       Записывает в TagCount значение (uint32)NewItem.Count
674       Вызывает Writer.SerializeIntPacked(TagCount)
679 Если (DeltaParams.Reader)
681   Объявляет — FBitReader& Reader = *DeltaParams.Reader;
682   Объявляет — bool bTagSuccess = true;
684   Объявляет — uint32 NumRemovals = 0;
685   Вызывает Reader.SerializeIntPacked(NumRemovals)
686   Если (NumRemovals > 0)
688     Объявляет — FNetGameplayTagCountContainerState::FGameplayTagCountStateItem RemovedItem{};
689     Цикл — for (; NumRemovals > 0; NumRemovals--)
691       Вызывает RemovedItem.Tag.NetSerialize(Reader, DeltaParams.Map, bTagSuccess)
692       Объявляет — int32* Count = GameplayTagCountMap.Find(RemovedItem.Tag);
693       Если (Count && *Count > 0)
695         Вызывает UpdateTagMap_Internal(RemovedItem.Tag, -(*Count), EGameplayTagReplicationState::None)
700   Объявляет — uint32 NumChanges = 0;
701   Вызывает Reader.SerializeIntPacked(NumChanges)
702   Если (NumChanges > 0)
704     Объявляет — FNetGameplayTagCountContainerState::FGameplayTagCountStateItem UpdatedItem{};
705     Объявляет — FGameplayTag UpdatedTag;
706     Объявляет — uint32 NewCount = 1;
707     Цикл — for (; NumChanges > 0; NumChanges--)
709       Записывает в NewCount значение 1
710       Вызывает UpdatedItem.Tag.NetSerialize(Reader, DeltaParams.Map, bTagSuccess)
714       Объявляет — EGameplayTagReplicationState InferredReplicationState = EGameplayTagReplicationState::TagOnly;
716       Вызывает Reader.SerializeBits(&bPackCount, 1)
717       Если (bPackCount)
719         Объявляет — FGameplayTagCountItem* ExistingItem = Items.FindByPredicate( [&UpdatedItem](const FGameplayTagCountItem& ExistingItem) { return ExistingItem.Tag == UpdatedItem.Tag; });
726         Записывает в InferredReplicationState значение bNetOwner ? EGameplayTagReplicationState::CountToOwner : EGameplayTagReplicationState::TagAndCountToAll
727         Записывает в InferredReplicationState значение ExistingItem ? FMath::Max(ExistingItem->ReplicationState, InferredReplicationState) : InferredReplicationState
729         Вызывает Reader.SerializeIntPacked(NewCount)
732       Вызывает SetTagCount(UpdatedItem.Tag, NewCount, InferredReplicationState)
736 Возвращает true
```

<a id="sym-615000"></a>

## FGameplayTagCountContainer::NetDeltaSerialize::__anon413f8c200102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 577 · function

```
FGameplayTagCountContainer::NetDeltaSerialize::__anon413f8c200102(FNetGameplayTagCountContainerState::FGameplayTagCountStateItem& Item)
```

Лямбда AST · строки 577–579

```
576 Захват лямбды — [&CountItem]
578 Возвращает Item.Tag == CountItem.Tag
```

